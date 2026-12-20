use std::f32::consts::PI;
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc, RwLock,
};

use x32_dsp::{MultitrackFrameProvider, BLOCK_SIZE, SAMPLE_RATE};

use crate::decoder::AudioStem;

/// Shared snapshot of up to 32 multitrack stage stems.
#[derive(Clone)]
pub struct StemRack {
    pub stems: [Option<Arc<AudioStem>>; 32],
    pub max_len_samples: usize,
}

impl Default for StemRack {
    fn default() -> Self {
        Self {
            stems: std::array::from_fn(|_| None),
            max_len_samples: 0,
        }
    }
}

impl StemRack {
    pub fn recompute_max_len(&mut self) {
        self.max_len_samples = self
            .stems
            .iter()
            .filter_map(|s| s.as_ref().map(|a| a.samples.len()))
            .max()
            .unwrap_or(0);
    }
}

/// UI-facing controller for synchronized multitrack stem playback.
#[derive(Clone)]
pub struct MultitrackTransport {
    rack: Arc<RwLock<StemRack>>,
    playing: Arc<AtomicBool>,
    loop_enabled: Arc<AtomicBool>,
    test_signal_enabled: Arc<AtomicBool>,
    position_samples: Arc<AtomicU64>,
    loop_start_samples: Arc<AtomicU64>,
    loop_end_samples: Arc<AtomicU64>,
}

impl Default for MultitrackTransport {
    fn default() -> Self {
        Self::new()
    }
}

impl MultitrackTransport {
    pub fn new() -> Self {
        Self {
            rack: Arc::new(RwLock::new(StemRack::default())),
            playing: Arc::new(AtomicBool::new(false)),
            loop_enabled: Arc::new(AtomicBool::new(true)),
            test_signal_enabled: Arc::new(AtomicBool::new(false)),
            position_samples: Arc::new(AtomicU64::new(0)),
            loop_start_samples: Arc::new(AtomicU64::new(0)),
            loop_end_samples: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn provider(&self) -> TransportAudioProvider {
        TransportAudioProvider {
            rack: Arc::clone(&self.rack),
            playing: Arc::clone(&self.playing),
            loop_enabled: Arc::clone(&self.loop_enabled),
            test_signal_enabled: Arc::clone(&self.test_signal_enabled),
            position_samples: Arc::clone(&self.position_samples),
            loop_start_samples: Arc::clone(&self.loop_start_samples),
            loop_end_samples: Arc::clone(&self.loop_end_samples),
            test_phase: [0.0; 4],
        }
    }

    pub fn set_stem(&self, slot: usize, stem: AudioStem) {
        if slot >= 32 {
            return;
        }
        if let Ok(mut rack) = self.rack.write() {
            let prev_max = rack.max_len_samples as u64;
            rack.stems[slot] = Some(Arc::new(stem));
            rack.recompute_max_len();
            let new_max = rack.max_len_samples as u64;
            let cur_end = self.loop_end_samples.load(Ordering::Relaxed);
            if cur_end == 0 || cur_end == prev_max || cur_end > new_max {
                self.loop_end_samples.store(new_max, Ordering::Relaxed);
            }
        }
    }

    pub fn clear_stem(&self, slot: usize) {
        if slot >= 32 {
            return;
        }
        if let Ok(mut rack) = self.rack.write() {
            rack.stems[slot] = None;
            rack.recompute_max_len();
            let new_max = rack.max_len_samples as u64;
            if self.loop_end_samples.load(Ordering::Relaxed) > new_max {
                self.loop_end_samples.store(new_max, Ordering::Relaxed);
            }
            if self.loop_start_samples.load(Ordering::Relaxed) > new_max {
                self.loop_start_samples.store(0, Ordering::Relaxed);
            }
        }
    }

    /// Swaps the stems in two slots (`0..32`) atomically.
    pub fn swap_stems(&self, a: usize, b: usize) {
        if a >= 32 || b >= 32 || a == b {
            return;
        }
        if let Ok(mut rack) = self.rack.write() {
            rack.stems.swap(a, b);
        }
    }

    /// Moves a stem from `from` to `to`, shifting intervening slots by 1.
    pub fn move_stem(&self, from: usize, to: usize) {
        if from >= 32 || to >= 32 || from == to {
            return;
        }
        if let Ok(mut rack) = self.rack.write() {
            let item = rack.stems[from].take();
            if from < to {
                for i in from..to {
                    rack.stems[i] = rack.stems[i + 1].take();
                }
            } else {
                for i in (to..from).rev() {
                    rack.stems[i + 1] = rack.stems[i].take();
                }
            }
            rack.stems[to] = item;
        }
    }

    /// Reorders all 32 slots according to `order` (where `new_slot[i] = old_slot[order[i]]`).
    pub fn reorder_stems(&self, order: &[usize; 32]) {
        if let Ok(mut rack) = self.rack.write() {
            let prev = rack.stems.clone();
            for (dst, &src) in order.iter().enumerate() {
                rack.stems[dst] = if src < 32 { prev[src].clone() } else { None };
            }
        }
    }

    pub fn clear_all(&self) {
        if let Ok(mut rack) = self.rack.write() {
            rack.stems = std::array::from_fn(|_| None);
            rack.max_len_samples = 0;
        }
        self.position_samples.store(0, Ordering::Relaxed);
        self.loop_start_samples.store(0, Ordering::Relaxed);
        self.loop_end_samples.store(0, Ordering::Relaxed);
    }

    pub fn stem_names(&self) -> [Option<(String, f32)>; 32] {
        if let Ok(rack) = self.rack.read() {
            std::array::from_fn(|i| {
                rack.stems[i]
                    .as_ref()
                    .map(|s| (s.name.clone(), s.duration_seconds()))
            })
        } else {
            std::array::from_fn(|_| None)
        }
    }

    /// Returns a cheap `Arc`-cloned snapshot of all 32 stem slots.
    pub fn snapshot_stems(&self) -> [Option<Arc<AudioStem>>; 32] {
        if let Ok(rack) = self.rack.read() {
            std::array::from_fn(|i| rack.stems[i].clone())
        } else {
            std::array::from_fn(|_| None)
        }
    }

    pub fn loaded_count(&self) -> usize {
        if let Ok(rack) = self.rack.read() {
            rack.stems.iter().filter(|s| s.is_some()).count()
        } else {
            0
        }
    }

    pub fn max_duration_seconds(&self) -> f32 {
        if let Ok(rack) = self.rack.read() {
            rack.max_len_samples as f32 / SAMPLE_RATE
        } else {
            0.0
        }
    }

    pub fn is_playing(&self) -> bool {
        self.playing.load(Ordering::Relaxed)
    }

    pub fn set_playing(&self, play: bool) {
        self.playing.store(play, Ordering::Relaxed);
    }

    pub fn stop(&self) {
        self.playing.store(false, Ordering::Relaxed);
        self.position_samples.store(0, Ordering::Relaxed);
    }

    pub fn is_loop(&self) -> bool {
        self.loop_enabled.load(Ordering::Relaxed)
    }

    pub fn set_loop(&self, loop_on: bool) {
        self.loop_enabled.store(loop_on, Ordering::Relaxed);
    }

    pub fn is_test_signal(&self) -> bool {
        self.test_signal_enabled.load(Ordering::Relaxed)
    }

    pub fn set_test_signal(&self, on: bool) {
        self.test_signal_enabled.store(on, Ordering::Relaxed);
    }

    pub fn position_seconds(&self) -> f32 {
        self.position_samples.load(Ordering::Relaxed) as f32 / SAMPLE_RATE
    }

    pub fn seek_seconds(&self, secs: f32) {
        let max_s = self.max_duration_seconds().max(0.0);
        let clamped = secs.clamp(0.0, max_s);
        self.position_samples
            .store((clamped * SAMPLE_RATE) as u64, Ordering::Relaxed);
    }

    pub fn loop_range_seconds(&self) -> (f32, f32) {
        let a = self.loop_start_samples.load(Ordering::Relaxed) as f32 / SAMPLE_RATE;
        let b = self.loop_end_samples.load(Ordering::Relaxed) as f32 / SAMPLE_RATE;
        (a, b)
    }

    pub fn set_loop_range_seconds(&self, start_s: f32, end_s: f32) {
        let max_s = self.max_duration_seconds().max(0.0);
        let a_s = start_s.clamp(0.0, max_s);
        let min_span = if max_s > 0.1 { 0.1 } else { 0.0 };
        let b_s = end_s.clamp((a_s + min_span).min(max_s), max_s);
        let a = (a_s * SAMPLE_RATE) as u64;
        let b = (b_s * SAMPLE_RATE) as u64;
        self.loop_start_samples.store(a, Ordering::Relaxed);
        self.loop_end_samples.store(b, Ordering::Relaxed);
    }

    pub fn reset_loop_range(&self) {
        let max_s = self.max_duration_seconds().max(0.0);
        self.loop_start_samples.store(0, Ordering::Relaxed);
        self.loop_end_samples
            .store((max_s * SAMPLE_RATE) as u64, Ordering::Relaxed);
    }

    pub fn seek_to_loop_start(&self) {
        let a = self.loop_start_samples.load(Ordering::Relaxed);
        self.position_samples.store(a, Ordering::Relaxed);
    }

    /// Generates and loads the built-in 12-track synthetic live band into slots 0..12.
    pub fn load_demo_band(&self) -> Vec<crate::demo_band::DemoStemSpec> {
        let specs = crate::demo_band::generate_demo_band();
        self.clear_all();
        for (idx, spec) in specs.iter().enumerate().take(32) {
            self.set_stem(idx, spec.stem.clone());
        }
        self.set_test_signal(false);
        self.set_loop(true);
        self.reset_loop_range();
        self.seek_seconds(0.0);
        specs
    }
}

/// Real-time thread reader for `MultitrackTransport`.
pub struct TransportAudioProvider {
    rack: Arc<RwLock<StemRack>>,
    playing: Arc<AtomicBool>,
    loop_enabled: Arc<AtomicBool>,
    test_signal_enabled: Arc<AtomicBool>,
    position_samples: Arc<AtomicU64>,
    loop_start_samples: Arc<AtomicU64>,
    loop_end_samples: Arc<AtomicU64>,
    test_phase: [f32; 4],
}

impl MultitrackFrameProvider for TransportAudioProvider {
    fn fill_stage_block(&mut self, stems: &mut [[f32; BLOCK_SIZE]; 32]) {
        for ch in stems.iter_mut() {
            ch.fill(0.0);
        }

        // Optional built-in 4-channel diagnostic test signal (helps test cables before loading files)
        if self.test_signal_enabled.load(Ordering::Relaxed) {
            let freqs = [110.0_f32, 220.0, 440.0, 660.0];
            for s in 0..BLOCK_SIZE {
                for ch in 0..4 {
                    self.test_phase[ch] += 2.0 * PI * freqs[ch] / SAMPLE_RATE;
                    if self.test_phase[ch] > 2.0 * PI {
                        self.test_phase[ch] -= 2.0 * PI;
                    }
                    // Gentle rhythmic pulse + tone
                    let env = if (self.test_phase[0] * 0.25).sin() > -0.3 {
                        0.18
                    } else {
                        0.04
                    };
                    stems[ch][s] = self.test_phase[ch].sin() * env;
                }
            }
            return;
        }

        if !self.playing.load(Ordering::Relaxed) {
            return;
        }

        let Ok(rack) = self.rack.try_read() else {
            return;
        };

        if rack.max_len_samples == 0 {
            return;
        }

        let mut pos = self.position_samples.load(Ordering::Relaxed) as usize;
        let loop_on = self.loop_enabled.load(Ordering::Relaxed);
        let loop_a = self.loop_start_samples.load(Ordering::Relaxed) as usize;
        let mut loop_b = self.loop_end_samples.load(Ordering::Relaxed) as usize;
        if loop_b <= loop_a || loop_b > rack.max_len_samples {
            loop_b = rack.max_len_samples;
        }

        for s in 0..BLOCK_SIZE {
            if pos >= loop_b {
                if loop_on {
                    pos = loop_a;
                } else {
                    self.playing.store(false, Ordering::Relaxed);
                    break;
                }
            }
            for ch in 0..32 {
                if let Some(ref stem) = rack.stems[ch] {
                    if pos < stem.samples.len() {
                        stems[ch][s] = stem.samples[pos];
                    }
                }
            }
            pos += 1;
        }

        self.position_samples.store(pos as u64, Ordering::Relaxed);
    }
}
