pub mod backend;
#[cfg(target_os = "macos")]
pub mod coreaudio;
pub mod decoder;
pub mod demo_band;
pub mod live_input;
pub mod recorder;
pub mod show_bundle;
pub mod transport;

pub use backend::{start_best_audio_backend, AudioBackend, NullAudioBackend, PulseSimpleBackend};
#[cfg(target_os = "macos")]
pub use coreaudio::CoreAudioBackend;
pub use decoder::{load_audio_file, load_multitrack_folder, resample_linear, AudioStem, DecodeError};
pub use demo_band::{generate_demo_band, DemoStemSpec, DEMO_BPM, DEMO_DURATION_SECS, DEMO_NUM_SAMPLES};
pub use live_input::LiveAudioInput;
pub use recorder::UsbRecorder;
pub use show_bundle::{load_show_file, save_show_file, LoadedShow, SaveShowSummary};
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

    #[test]
    fn transport_reorder_and_ab_loop_wrap() {
        let transport = MultitrackTransport::new();
        let make_stem = |name: &str, val: f32, len: usize| AudioStem {
            name: name.to_string(),
            path: None,
            samples: vec![val; len],
            original_sample_rate: 48_000,
            original_channels: 1,
        };
        transport.set_stem(0, make_stem("Kick", 0.2, 48_000));
        transport.set_stem(1, make_stem("Snare", 0.4, 48_000));
        transport.set_stem(2, make_stem("Bass", 0.6, 48_000));

        // swap_stems
        transport.swap_stems(0, 2);
        let names = transport.stem_names();
        assert_eq!(names[0].as_ref().unwrap().0, "Bass");
        assert_eq!(names[2].as_ref().unwrap().0, "Kick");

        // move_stem (move Bass from 0 -> 2, shifting Snare->0, Kick->1)
        transport.move_stem(0, 2);
        let names = transport.stem_names();
        assert_eq!(names[0].as_ref().unwrap().0, "Snare");
        assert_eq!(names[1].as_ref().unwrap().0, "Kick");
        assert_eq!(names[2].as_ref().unwrap().0, "Bass");

        // A-B loop control (0.2s .. 0.3s) wraps back to 0.2s
        transport.set_loop(true);
        transport.set_loop_range_seconds(0.2, 0.3);
        let (a, b) = transport.loop_range_seconds();
        assert!((a - 0.2).abs() < 0.002 && (b - 0.3).abs() < 0.002);
        transport.seek_seconds(0.299);
        transport.set_playing(true);

        let mut prov = transport.provider();
        let mut buf = [[0.0_f32; x32_dsp::BLOCK_SIZE]; 32];
        for _ in 0..4 {
            prov.fill_stage_block(&mut buf);
        }
        let pos_after = transport.position_seconds();
        assert!(
            pos_after >= 0.2 && pos_after < 0.25,
            "Playhead must wrap inside A-B loop (got {pos_after})"
        );
    }

    #[test]
    fn usb_wav_recorder_writes_valid_48khz_stereo_wav() {
        let rec = UsbRecorder::new();
        let mut hook = rec.audio_hook();
        rec.start_recording();

        let mut l = [0.0_f32; x32_dsp::BLOCK_SIZE];
        let mut r = [0.0_f32; x32_dsp::BLOCK_SIZE];
        let mut phase = 0.0_f32;
        for _ in 0..40 {
            for i in 0..x32_dsp::BLOCK_SIZE {
                phase += 2.0 * PI * 440.0 / x32_dsp::SAMPLE_RATE;
                l[i] = phase.sin() * 0.4;
                r[i] = phase.cos() * 0.25;
            }
            hook.on_record_block(&l, &r);
        }
        rec.stop_recording();

        let tmp = std::env::temp_dir().join("x32_emu_test_usb_rec.wav");
        let saved = rec.save_wav(&tmp).expect("save_wav must succeed");
        assert_eq!(saved, 40 * x32_dsp::BLOCK_SIZE);

        let stems = load_audio_file(&tmp, true).expect("recorded WAV must decode");
        let _ = std::fs::remove_file(&tmp);

        assert_eq!(stems.len(), 2, "Must be stereo");
        assert_eq!(stems[0].original_sample_rate, 48_000);
        assert_eq!(stems[0].samples.len(), saved);
        let rms_l = (stems[0].samples.iter().map(|x| x * x).sum::<f32>() / saved as f32).sqrt();
        assert!(rms_l > 0.2, "Left channel RMS too low: {rms_l}");
    }

    #[test]
    fn demo_band_generates_12_musical_loopable_stems() {
        let specs = generate_demo_band();
        assert_eq!(specs.len(), 12);
        for spec in &specs {
            assert_eq!(spec.stem.samples.len(), DEMO_NUM_SAMPLES);
            assert!(spec.stem.samples.iter().all(|s| s.is_finite()));
            let rms = (spec.stem.samples.iter().map(|x| x * x).sum::<f32>()
                / spec.stem.samples.len() as f32)
                .sqrt();
            assert!(rms > 0.02, "Demo stem {} RMS too quiet: {rms}", spec.stem.name);
        }
        assert_eq!(specs[2].mic_type, x32_core::MicType::Condenser48V); // HiHat
        assert_eq!(specs[4].mic_type, x32_core::MicType::Condenser48V); // OH_L
        assert_eq!(specs[8].mic_type, x32_core::MicType::Condenser48V); // AcGtr_R
    }
}
