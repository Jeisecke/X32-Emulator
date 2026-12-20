use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use crossbeam_channel::{bounded, Receiver, Sender};
use x32_core::linear_to_db;
use x32_dsp::{UsbTapeHook, BLOCK_SIZE, SAMPLE_RATE};

use crate::decoder::load_audio_file;

const REC_CHANNEL_CAPACITY: usize = 8192;

struct PlaybackTrack {
    left: Vec<f32>,
    right: Vec<f32>,
    name: String,
}

struct UsbRecorderInner {
    rec_tx: Sender<([f32; BLOCK_SIZE], [f32; BLOCK_SIZE])>,
    rec_rx: Receiver<([f32; BLOCK_SIZE], [f32; BLOCK_SIZE])>,
    recording: AtomicBool,
    playing: AtomicBool,
    play_pos_frames: AtomicUsize,
    peak_l_bits: AtomicU32,
    peak_r_bits: AtomicU32,
    recorded_frames: Mutex<Vec<(f32, f32)>>,
    playback: RwLock<PlaybackTrack>,
}

/// Lock-free 48 kHz 16-bit PCM Stereo WAV recorder & playback tape deck for the X32 USB Recorder.
#[derive(Clone)]
pub struct UsbRecorder {
    inner: Arc<UsbRecorderInner>,
}

impl Default for UsbRecorder {
    fn default() -> Self {
        Self::new()
    }
}

impl UsbRecorder {
    pub fn new() -> Self {
        let (rec_tx, rec_rx) = bounded(REC_CHANNEL_CAPACITY);
        Self {
            inner: Arc::new(UsbRecorderInner {
                rec_tx,
                rec_rx,
                recording: AtomicBool::new(false),
                playing: AtomicBool::new(false),
                play_pos_frames: AtomicUsize::new(0),
                peak_l_bits: AtomicU32::new(0.0_f32.to_bits()),
                peak_r_bits: AtomicU32::new(0.0_f32.to_bits()),
                recorded_frames: Mutex::new(Vec::new()),
                playback: RwLock::new(PlaybackTrack {
                    left: Vec::new(),
                    right: Vec::new(),
                    name: "(kein Track)".to_string(),
                }),
            }),
        }
    }

    pub fn audio_hook(&self) -> Box<dyn UsbTapeHook> {
        Box::new(UsbRecorderAudioHook {
            inner: Arc::clone(&self.inner),
        })
    }

    /// Drains queued audio blocks into the host-side recording buffer. Call once per UI frame.
    pub fn poll(&self) {
        if let Ok(mut frames) = self.inner.recorded_frames.try_lock() {
            while let Ok((l, r)) = self.inner.rec_rx.try_recv() {
                for i in 0..BLOCK_SIZE {
                    frames.push((l[i], r[i]));
                }
            }
        }
    }

    pub fn start_recording(&self) {
        if let Ok(mut frames) = self.inner.recorded_frames.lock() {
            frames.clear();
        }
        while self.inner.rec_rx.try_recv().is_ok() {}
        self.inner.recording.store(true, Ordering::Release);
    }

    pub fn stop_recording(&self) {
        self.inner.recording.store(false, Ordering::Release);
        self.poll();
    }

    pub fn is_recording(&self) -> bool {
        self.inner.recording.load(Ordering::Acquire)
    }

    pub fn recorded_frames_count(&self) -> usize {
        self.inner.recorded_frames.lock().map(|f| f.len()).unwrap_or(0)
    }

    pub fn recorded_seconds(&self) -> f32 {
        self.recorded_frames_count() as f32 / SAMPLE_RATE
    }

    /// Writes a standard 48 kHz 16-bit PCM Stereo RIFF/WAVE file.
    pub fn save_wav(&self, path: &Path) -> Result<usize, String> {
        self.poll();
        let frames = self
            .inner
            .recorded_frames
            .lock()
            .map_err(|_| "Recorder-Buffer gesperrt".to_string())?;
        if frames.is_empty() {
            return Err("Keine Aufnahme vorhanden".to_string());
        }

        let num_frames = frames.len() as u32;
        let sample_rate = SAMPLE_RATE as u32;
        let channels = 2_u16;
        let bits_per_sample = 16_u16;
        let block_align = channels * (bits_per_sample / 8);
        let byte_rate = sample_rate * block_align as u32;
        let data_bytes = num_frames * block_align as u32;

        let file = File::create(path).map_err(|e| format!("Datei-Fehler: {e}"))?;
        let mut w = BufWriter::new(file);

        w.write_all(b"RIFF").map_err(|e| e.to_string())?;
        w.write_all(&(36 + data_bytes).to_le_bytes())
            .map_err(|e| e.to_string())?;
        w.write_all(b"WAVE").map_err(|e| e.to_string())?;
        w.write_all(b"fmt ").map_err(|e| e.to_string())?;
        w.write_all(&16_u32.to_le_bytes())
            .map_err(|e| e.to_string())?;
        w.write_all(&1_u16.to_le_bytes()) // PCM
            .map_err(|e| e.to_string())?;
        w.write_all(&channels.to_le_bytes())
            .map_err(|e| e.to_string())?;
        w.write_all(&sample_rate.to_le_bytes())
            .map_err(|e| e.to_string())?;
        w.write_all(&byte_rate.to_le_bytes())
            .map_err(|e| e.to_string())?;
        w.write_all(&block_align.to_le_bytes())
            .map_err(|e| e.to_string())?;
        w.write_all(&bits_per_sample.to_le_bytes())
            .map_err(|e| e.to_string())?;
        w.write_all(b"data").map_err(|e| e.to_string())?;
        w.write_all(&data_bytes.to_le_bytes())
            .map_err(|e| e.to_string())?;

        for &(l, r) in frames.iter() {
            let sl = (l.clamp(-1.0, 1.0) * 32767.0) as i16;
            let sr = (r.clamp(-1.0, 1.0) * 32767.0) as i16;
            w.write_all(&sl.to_le_bytes()).map_err(|e| e.to_string())?;
            w.write_all(&sr.to_le_bytes()).map_err(|e| e.to_string())?;
        }
        w.flush().map_err(|e| e.to_string())?;
        Ok(frames.len())
    }

    /// Loads an audio file (WAV/AIFF/FLAC/MP3) into the USB Tape Deck playback buffer.
    pub fn load_wav(&self, path: &Path) -> Result<usize, String> {
        let stems = load_audio_file(path, true).map_err(|e| e.to_string())?;
        if stems.is_empty() {
            return Err("Datei enthält keine Audiokanäle".to_string());
        }
        let left = stems[0].samples.clone();
        let right = if stems.len() > 1 {
            stems[1].samples.clone()
        } else {
            left.clone()
        };
        let len = left.len();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Track.wav")
            .to_string();
        if let Ok(mut track) = self.inner.playback.write() {
            track.left = left;
            track.right = right;
            track.name = name;
        }
        self.inner.play_pos_frames.store(0, Ordering::Release);
        self.inner.playing.store(false, Ordering::Release);
        Ok(len)
    }

    /// Copies the latest recorded stereo buffer into the playback deck for instant review on Aux 7/8.
    pub fn load_recorded_for_playback(&self) {
        self.poll();
        if let Ok(frames) = self.inner.recorded_frames.lock() {
            if let Ok(mut track) = self.inner.playback.write() {
                track.left = frames.iter().map(|&(l, _)| l).collect();
                track.right = frames.iter().map(|&(_, r)| r).collect();
                track.name = "Last Recording".to_string();
            }
            self.inner.play_pos_frames.store(0, Ordering::Release);
            self.inner.playing.store(false, Ordering::Release);
        }
    }

    pub fn set_playing(&self, on: bool) {
        if on && self.playback_duration_seconds() <= 0.0 {
            return;
        }
        self.inner.playing.store(on, Ordering::Release);
    }

    pub fn is_playing(&self) -> bool {
        self.inner.playing.load(Ordering::Acquire)
    }

    pub fn stop_playback(&self) {
        self.inner.playing.store(false, Ordering::Release);
        self.inner.play_pos_frames.store(0, Ordering::Release);
    }

    pub fn seek_seconds(&self, sec: f32) {
        let target = (sec.max(0.0) * SAMPLE_RATE) as usize;
        let max_len = self
            .inner
            .playback
            .read()
            .map(|t| t.left.len())
            .unwrap_or(0);
        self.inner
            .play_pos_frames
            .store(target.min(max_len), Ordering::Release);
    }

    pub fn playback_position_seconds(&self) -> f32 {
        self.inner.play_pos_frames.load(Ordering::Acquire) as f32 / SAMPLE_RATE
    }

    pub fn playback_duration_seconds(&self) -> f32 {
        self.inner
            .playback
            .read()
            .map(|t| t.left.len() as f32 / SAMPLE_RATE)
            .unwrap_or(0.0)
    }

    pub fn playback_name(&self) -> String {
        self.inner
            .playback
            .read()
            .map(|t| t.name.clone())
            .unwrap_or_default()
    }

    /// Returns a snapshot of the loaded USB playback track if non-empty.
    pub fn snapshot_playback(&self) -> Option<(String, Vec<f32>, Vec<f32>)> {
        let track = self.inner.playback.read().ok()?;
        if track.left.is_empty() {
            return None;
        }
        Some((track.name.clone(), track.left.clone(), track.right.clone()))
    }

    /// Replaces the USB playback track buffers and resets playback position.
    pub fn set_playback_samples(&self, name: String, left: Vec<f32>, right: Vec<f32>) {
        if let Ok(mut track) = self.inner.playback.write() {
            track.name = name;
            track.left = left;
            track.right = right;
        }
        self.inner.play_pos_frames.store(0, Ordering::Release);
        self.inner.playing.store(false, Ordering::Release);
    }

    pub fn level_db(&self) -> [f32; 2] {
        let l = f32::from_bits(self.inner.peak_l_bits.load(Ordering::Relaxed));
        let r = f32::from_bits(self.inner.peak_r_bits.load(Ordering::Relaxed));
        [linear_to_db(l), linear_to_db(r)]
    }
}

struct UsbRecorderAudioHook {
    inner: Arc<UsbRecorderInner>,
}

impl UsbTapeHook for UsbRecorderAudioHook {
    fn on_record_block(&mut self, l: &[f32; BLOCK_SIZE], r: &[f32; BLOCK_SIZE]) {
        let mut pk_l = 0.0_f32;
        let mut pk_r = 0.0_f32;
        for i in 0..BLOCK_SIZE {
            pk_l = pk_l.max(l[i].abs());
            pk_r = pk_r.max(r[i].abs());
        }
        self.inner
            .peak_l_bits
            .store(pk_l.to_bits(), Ordering::Relaxed);
        self.inner
            .peak_r_bits
            .store(pk_r.to_bits(), Ordering::Relaxed);

        if self.inner.recording.load(Ordering::Acquire) {
            let _ = self.inner.rec_tx.try_send((*l, *r));
        }
    }

    fn fill_playback_block(&mut self, l: &mut [f32; BLOCK_SIZE], r: &mut [f32; BLOCK_SIZE]) -> bool {
        if !self.inner.playing.load(Ordering::Acquire) {
            return false;
        }
        let Ok(track) = self.inner.playback.try_read() else {
            return false;
        };
        let len = track.left.len().min(track.right.len());
        if len == 0 {
            self.inner.playing.store(false, Ordering::Release);
            return false;
        }
        let pos = self.inner.play_pos_frames.load(Ordering::Acquire);
        if pos >= len {
            self.inner.playing.store(false, Ordering::Release);
            self.inner.play_pos_frames.store(0, Ordering::Release);
            return false;
        }
        for i in 0..BLOCK_SIZE {
            let idx = pos + i;
            if idx < len {
                l[i] = track.left[idx];
                r[i] = track.right[idx];
            } else {
                l[i] = 0.0;
                r[i] = 0.0;
            }
        }
        let next = pos + BLOCK_SIZE;
        if next >= len {
            self.inner.playing.store(false, Ordering::Release);
            self.inner.play_pos_frames.store(0, Ordering::Release);
        } else {
            self.inner.play_pos_frames.store(next, Ordering::Release);
        }
        true
    }
}
