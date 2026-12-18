use std::fs::File;
use std::path::{Path, PathBuf};

use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use thiserror::Error;
use x32_dsp::SAMPLE_RATE;

#[derive(Debug, Error)]
pub enum DecodeError {
    #[error("Datei konnte nicht geöffnet werden: {0}")]
    Io(#[from] std::io::Error),
    #[error("Audio-Format wird nicht unterstützt oder ist defekt: {0}")]
    Symphonia(#[from] SymphoniaError),
    #[error("Keine unterstützte Audiospur gefunden")]
    NoAudioTrack,
    #[error("Audiodatei enthält keine Samples")]
    EmptyAudio,
}

/// Decoded mono audio stem resampled to 48,000 Hz `f32`.
#[derive(Debug, Clone)]
pub struct AudioStem {
    pub name: String,
    pub path: Option<PathBuf>,
    pub samples: Vec<f32>,
    pub original_sample_rate: u32,
    pub original_channels: usize,
}

impl AudioStem {
    pub fn duration_seconds(&self) -> f32 {
        self.samples.len() as f32 / SAMPLE_RATE
    }
}

/// Linearly resamples mono `f32` samples from `src_rate` to `dst_rate` (48,000 Hz).
pub fn resample_linear(input: &[f32], src_rate: u32, dst_rate: u32) -> Vec<f32> {
    if input.is_empty() || src_rate == 0 || src_rate == dst_rate {
        return input.to_vec();
    }
    let ratio = src_rate as f64 / dst_rate as f64;
    let out_len = ((input.len() as f64) / ratio).ceil() as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let src_pos = i as f64 * ratio;
        let idx = src_pos.floor() as usize;
        let frac = (src_pos - idx as f64) as f32;
        let s0 = input.get(idx).copied().unwrap_or(0.0);
        let s1 = input.get(idx + 1).copied().unwrap_or(s0);
        out.push(s0 + (s1 - s0) * frac);
    }
    out
}

/// Decodes a WAV, MP3, or FLAC file into one (mono/downmix) or two (stereo L/R) 48 kHz stems.
pub fn load_audio_file(path: &Path, split_stereo: bool) -> Result<Vec<AudioStem>, DecodeError> {
    let file = File::open(path)?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let probed = symphonia::default::get_probe().format(
        &hint,
        mss,
        &FormatOptions::default(),
        &MetadataOptions::default(),
    )?;

    let mut format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or(DecodeError::NoAudioTrack)?;
    let track_id = track.id;
    let orig_sr = track.codec_params.sample_rate.unwrap_or(48_000);
    let orig_ch = track.codec_params.channels.map(|c| c.count()).unwrap_or(1).max(1);

    let mut decoder =
        symphonia::default::get_codecs().make(&track.codec_params, &DecoderOptions::default())?;

    let mut left = Vec::<f32>::new();
    let mut right = Vec::<f32>::new();

    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(SymphoniaError::IoError(err))
                if err.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break;
            }
            Err(SymphoniaError::ResetRequired) => break,
            Err(err) => return Err(DecodeError::Symphonia(err)),
        };

        if packet.track_id() != track_id {
            continue;
        }

        let decoded = match decoder.decode(&packet) {
            Ok(d) => d,
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(err) => return Err(DecodeError::Symphonia(err)),
        };

        let spec = *decoded.spec();
        let ch_count = spec.channels.count().max(1);
        let mut sbuf = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
        sbuf.copy_interleaved_ref(decoded);
        let samples = sbuf.samples();

        for frame in samples.chunks_exact(ch_count) {
            if ch_count == 1 {
                left.push(frame[0]);
            } else if split_stereo {
                left.push(frame[0]);
                right.push(frame[1]);
            } else {
                let sum: f32 = frame.iter().sum();
                left.push(sum / ch_count as f32);
            }
        }
    }

    if left.is_empty() {
        return Err(DecodeError::EmptyAudio);
    }

    let base_name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Stem")
        .to_string();

    let target_sr = SAMPLE_RATE as u32;
    if split_stereo && !right.is_empty() {
        Ok(vec![
            AudioStem {
                name: format!("{base_name} L"),
                path: Some(path.to_path_buf()),
                samples: resample_linear(&left, orig_sr, target_sr),
                original_sample_rate: orig_sr,
                original_channels: orig_ch,
            },
            AudioStem {
                name: format!("{base_name} R"),
                path: Some(path.to_path_buf()),
                samples: resample_linear(&right, orig_sr, target_sr),
                original_sample_rate: orig_sr,
                original_channels: orig_ch,
            },
        ])
    } else {
        Ok(vec![AudioStem {
            name: base_name,
            path: Some(path.to_path_buf()),
            samples: resample_linear(&left, orig_sr, target_sr),
            original_sample_rate: orig_sr,
            original_channels: orig_ch,
        }])
    }
}

/// Loads all WAV/MP3/FLAC files in a directory sorted alphabetically (up to 32 stems).
pub fn load_multitrack_folder(dir: &Path, split_stereo: bool) -> Result<Vec<AudioStem>, DecodeError> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|entry| entry.path()))
        .filter(|p| {
            let not_hidden = p
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| !n.starts_with('.'))
                .unwrap_or(false);
            p.is_file()
                && not_hidden
                && p.extension()
                    .and_then(|e| e.to_str())
                    .map(|ext| {
                        matches!(
                            ext.to_ascii_lowercase().as_str(),
                            "wav" | "aiff" | "aif" | "mp3" | "flac"
                        )
                    })
                    .unwrap_or(false)
        })
        .collect();
    files.sort();

    let mut stems = Vec::new();
    for path in files {
        if stems.len() >= 32 {
            break;
        }
        if let Ok(loaded) = load_audio_file(&path, split_stereo) {
            for s in loaded {
                if stems.len() < 32 {
                    stems.push(s);
                }
            }
        }
    }
    Ok(stems)
}
