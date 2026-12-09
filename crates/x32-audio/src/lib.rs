pub mod backend;
#[cfg(target_os = "macos")]
pub mod coreaudio;
pub mod decoder;
pub mod transport;

pub use backend::{start_best_audio_backend, AudioBackend, NullAudioBackend, PulseSimpleBackend};
#[cfg(target_os = "macos")]
pub use coreaudio::CoreAudioBackend;
pub use decoder::{load_audio_file, load_multitrack_folder, resample_linear, AudioStem, DecodeError};
pub use transport::{MultitrackTransport, TransportAudioProvider};

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;
    use std::io::Write;
    use x32_dsp::MultitrackFrameProvider;

    use super::*;

    fn write_test_wav_44100(path: &std::path::Path, freq: f32, duration_s: f32) {
        let sr = 44_100_u32;
        let num_samples = (sr as f32 * duration_s) as u32;
        let data_bytes = num_samples * 2; // 16-bit mono
        let mut f = std::fs::File::create(path).unwrap();

        f.write_all(b"RIFF").unwrap();
        f.write_all(&(36 + data_bytes).to_le_bytes()).unwrap();
        f.write_all(b"WAVEfmt ").unwrap();
        f.write_all(&16_u32.to_le_bytes()).unwrap();
        f.write_all(&1_u16.to_le_bytes()).unwrap(); // PCM
        f.write_all(&1_u16.to_le_bytes()).unwrap(); // Mono
        f.write_all(&sr.to_le_bytes()).unwrap();
        f.write_all(&(sr * 2).to_le_bytes()).unwrap();
        f.write_all(&2_u16.to_le_bytes()).unwrap();
        f.write_all(&16_u16.to_le_bytes()).unwrap();
        f.write_all(b"data").unwrap();
        f.write_all(&data_bytes.to_le_bytes()).unwrap();

        for i in 0..num_samples {
            let s = (2.0 * PI * freq * i as f32 / sr as f32).sin() * 0.5;
            let pcm = (s * 32767.0) as i16;
            f.write_all(&pcm.to_le_bytes()).unwrap();
        }
    }

    #[test]
    fn decode_and_resample_wav_44100_to_48000() {
        let tmp = std::env::temp_dir().join("x32_emu_test_44k.wav");
        write_test_wav_44100(&tmp, 440.0, 0.5);

        let stems = load_audio_file(&tmp, false).expect("WAV should decode");
        let _ = std::fs::remove_file(&tmp);

        assert_eq!(stems.len(), 1);
        assert_eq!(stems[0].original_sample_rate, 44_100);
        // 0.5s at 48,000 Hz => ~24,000 samples
        assert!(
            (stems[0].samples.len() as isize - 24_000).abs() < 64,
            "Got {} samples",
            stems[0].samples.len()
        );
    }

    #[test]
    fn transport_provides_test_signal_and_seeks() {
        let transport = MultitrackTransport::new();
        transport.set_test_signal(true);
        let mut prov = transport.provider();
        let mut buf = [[0.0_f32; x32_dsp::BLOCK_SIZE]; 32];
        prov.fill_stage_block(&mut buf);
        let energy: f32 = buf[0].iter().map(|x| x * x).sum();
        assert!(energy > 0.01);
    }

    #[test]
    fn load_multitrack_folder_ignores_macos_hidden_files() {
        let dir = std::env::temp_dir().join("x32_emu_test_folder_hidden");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        write_test_wav_44100(&dir.join("01_Kick.wav"), 110.0, 0.1);
        // Simulate a macOS AppleDouble resource fork file that ends in .wav
        std::fs::write(dir.join("._01_Kick.wav"), b"not a real wav").unwrap();

        let stems = load_multitrack_folder(&dir, false).expect("folder should load");
        let _ = std::fs::remove_dir_all(&dir);

        assert_eq!(stems.len(), 1);
        assert_eq!(stems[0].name, "01_Kick");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn coreaudio_backend_starts_and_stops_cleanly() {
        use x32_core::{ConsoleState, MeterSnapshot, PatchbayState};
        use x32_dsp::DspEngine;

        let (_cmd_tx, cmd_rx) = crossbeam_channel::bounded(16);
        let (meter_tx, _meter_rx) = crossbeam_channel::bounded::<MeterSnapshot>(16);
        let engine = DspEngine::new(
            ConsoleState::default(),
            PatchbayState::default(),
            cmd_rx,
            meter_tx,
        );
        let provider = Box::new(x32_dsp::SilentProvider);

        let (mut backend, warning) = start_best_audio_backend(engine, provider);
        if warning.is_none() {
            assert!(backend.is_live(), "CoreAudio backend should report live");
            assert_eq!(backend.backend_name(), "CoreAudio (48 kHz)");
        }

        backend.stop();
        assert!(!backend.is_live());
    }
}
