use std::f32::consts::{PI, TAU};

use x32_core::{MicType, ScribbleColor, ScribbleIcon};
use x32_dsp::SAMPLE_RATE;

use crate::decoder::AudioStem;

/// Total loop duration: 8 bars @ 120 BPM = 16.0 seconds (768,000 samples @ 48 kHz).
pub const DEMO_DURATION_SECS: f32 = 16.0;
pub const DEMO_BPM: f32 = 120.0;
pub const DEMO_NUM_SAMPLES: usize = (SAMPLE_RATE * DEMO_DURATION_SECS) as usize;

/// Metadata pairing each generated demo stem with realistic X32 channel defaults.
#[derive(Debug, Clone)]
pub struct DemoStemSpec {
    pub stem: AudioStem,
    pub mic_type: MicType,
    pub color: ScribbleColor,
    pub icon: ScribbleIcon,
    pub default_pan: f32,
    pub default_fader: f32,
}

#[inline]
fn hash_noise(seed: u32) -> f32 {
    let mut x = seed;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    (x as i32) as f32 / (i32::MAX as f32)
}

#[inline]
fn soft_clip(x: f32) -> f32 {
    x.tanh()
}

#[inline]
fn midi_to_hz(note: f32) -> f32 {
    440.0 * 2.0_f32.powf((note - 69.0) / 12.0)
}

/// Simple 1-pole lowpass state for smoothing noise bursts and guitar/bass warmth.
struct OnePoleLp {
    y: f32,
}

impl OnePoleLp {
    fn new() -> Self {
        Self { y: 0.0 }
    }

    #[inline]
    fn process(&mut self, x: f32, coeff: f32) -> f32 {
        self.y += coeff * (x - self.y);
        self.y
    }
}

/// Generates a seamlessly loopable 12-track live band (`Am - F - C - G`, 8 bars @ 120 BPM, 48 kHz).
pub fn generate_demo_band() -> Vec<DemoStemSpec> {
    let n = DEMO_NUM_SAMPLES;
    let sr = SAMPLE_RATE;
    let beat_s = 60.0 / DEMO_BPM; // 0.5 s per beat
    let bar_s = beat_s * 4.0; // 2.0 s per bar

    let mut kick = vec![0.0_f32; n];
    let mut snare = vec![0.0_f32; n];
    let mut hihat = vec![0.0_f32; n];
    let mut tom = vec![0.0_f32; n];
    let mut oh_l = vec![0.0_f32; n];
    let mut oh_r = vec![0.0_f32; n];
    let mut bass = vec![0.0_f32; n];
    let mut egtr = vec![0.0_f32; n];
    let mut acgtr = vec![0.0_f32; n];
    let mut keys_l = vec![0.0_f32; n];
    let mut keys_r = vec![0.0_f32; n];
    let mut vox = vec![0.0_f32; n];

    // Chords (2 bars each): Am7, Fmaj7, Cmaj7, G6
    let bass_roots = [33.0_f32, 29.0, 36.0, 31.0]; // A1, F1, C2, G1
    let chords: [[f32; 4]; 4] = [
        [57.0, 60.0, 64.0, 67.0], // Am7
        [53.0, 57.0, 60.0, 64.0], // Fmaj7
        [48.0, 55.0, 60.0, 64.0], // Cmaj7
        [55.0, 59.0, 62.0, 64.0], // G6
    ];
    let gtr_chords: [[f32; 3]; 4] = [
        [45.0, 52.0, 57.0], // A5/Am
        [41.0, 48.0, 53.0], // F5
        [48.0, 55.0, 60.0], // C5
        [43.0, 50.0, 55.0], // G5
    ];

    // 1) Drums (Kick, Snare, HiHat, Tom fills, stereo Overheads)
    let mut snare_lp = OnePoleLp::new();
    let mut hat_prev = 0.0_f32;
    let mut kick_phase = 0.0_f32;
    let mut snare_phase = 0.0_f32;
    let mut tom_phase = 0.0_f32;
    let mut kick_age = 10.0_f32;
    let mut snare_age = 10.0_f32;
    let mut hat_age = 10.0_f32;
    let mut hat_open = false;
    let mut tom_age = 10.0_f32;
    let mut tom_freq = 135.0_f32;

    let mut last_sixteenth: isize = -1;
    for i in 0..n {
        let t = i as f32 / sr;
        let step_f = t / (beat_s * 0.25);
        let step = step_f as isize;
        let step_in_bar = (step % 16) as usize;
        let bar = (step / 16) as usize;

        if step != last_sixteenth {
            last_sixteenth = step;
            // Kick on 1, 3, and syncopated 2-and / 4-and
            if step_in_bar == 0 || step_in_bar == 8 || (step_in_bar == 10 && bar % 2 == 1) || (step_in_bar == 6 && bar % 2 == 0) {
                kick_age = 0.0;
                kick_phase = 0.0;
            }
            // Snare on 2 and 4 (+ subtle ghost on bar 3/7 step 15)
            if step_in_bar == 4 || step_in_bar == 12 {
                snare_age = 0.0;
                snare_phase = 0.0;
            }
            // Hi-Hat on every 8th note (open on last 8th of every 2nd bar)
            if step_in_bar % 2 == 0 {
                hat_age = 0.0;
                hat_open = step_in_bar == 14 && bar % 2 == 1;
            }
            // Tom groove + fills on bars 3 and 7 (4th and 8th bar)
            if (bar == 3 || bar == 7) && (step_in_bar == 12 || step_in_bar == 14 || step_in_bar == 15) {
                tom_age = 0.0;
                tom_phase = 0.0;
                tom_freq = match step_in_bar {
                    12 => 165.0,
                    14 => 130.0,
                    _ => 102.0,
                };
            } else if step_in_bar == 10 && bar % 2 == 0 {
                tom_age = 0.0;
                tom_phase = 0.0;
                tom_freq = 122.0;
            }
        }

        let dt = 1.0 / sr;
        let nz = hash_noise((i as u32).wrapping_mul(1664525).wrapping_add(1013904223));

        // Kick synthesis: fast pitch drop 155 -> 52 Hz + transient click
        let k_sig = if kick_age < 0.35 {
            let f = 52.0 + 108.0 * (-kick_age * 38.0).exp();
            kick_phase += TAU * f * dt;
            let body = kick_phase.sin() * (-kick_age * 11.5).exp();
            let click = nz * (-kick_age * 280.0).exp() * 0.25;
            soft_clip((body * 0.9 + click) * 1.15) * 0.72
        } else {
            0.0
        };
        kick_age += dt;
        kick[i] = k_sig;

        // Snare synthesis: resonant shell + bandpass-like noise wires
        let s_sig = if snare_age < 0.32 {
            let f = 192.0 + 55.0 * (-snare_age * 55.0).exp();
            snare_phase += TAU * f * dt;
            let shell = snare_phase.sin() * (-snare_age * 18.0).exp() * 0.42;
            let filtered_nz = snare_lp.process(nz, 0.34);
            let wires = (nz - filtered_nz * 0.45) * (-snare_age * 15.5).exp() * 0.65;
            soft_clip((shell + wires) * 1.05) * 0.56
        } else {
            0.0
        };
        snare_age += dt;
        snare[i] = s_sig;

        // Hi-Hat synthesis: high-passed metallic noise burst
        let hp_nz = nz - hat_prev * 0.88;
        hat_prev = nz;
        let metal = (t * TAU * 4120.0).sin() * 0.22 + (t * TAU * 6290.0).sin() * 0.18;
        let h_decay = if hat_open { 9.0 } else { 42.0 };
        let h_sig = if hat_age < 0.4 {
            (hp_nz * 0.75 + metal * 0.4) * (-hat_age * h_decay).exp() * 0.34
        } else {
            0.0
        };
        hat_age += dt;
        hihat[i] = h_sig;

        // Tom synthesis
        let t_sig = if tom_age < 0.45 {
            let f = tom_freq * (1.0 + 0.38 * (-tom_age * 24.0).exp());
            tom_phase += TAU * f * dt;
            let body = tom_phase.sin() * (-tom_age * 7.5).exp();
            let hit = nz * (-tom_age * 180.0).exp() * 0.15;
            (body * 0.68 + hit) * 0.56
        } else {
            0.0
        };
        tom_age += dt;
        tom[i] = t_sig;

        // Stereo Overheads: realistic L/R kit image
        oh_l[i] = (k_sig * 0.26 + s_sig * 0.30 + h_sig * 0.58 + t_sig * 0.42) * 0.55;
        oh_r[i] = (k_sig * 0.26 + s_sig * 0.24 + h_sig * 0.22 + t_sig * 0.52) * 0.55;
    }

    // 2) Bass DI, Electric Guitar, Acoustic Guitar, Stereo Rhodes Keys, Lead Vocal
    let mut bass_lp = OnePoleLp::new();
    let mut egtr_lp = OnePoleLp::new();
    let mut ac_lp = OnePoleLp::new();
    let mut bass_phase = 0.0_f32;
    let mut vox_phase = 0.0_f32;
    let mut vox_lp = OnePoleLp::new();

    // Expressive vocal melody (step in beats, length in beats, MIDI note)
    let melody: &[(f32, f32, f32)] = &[
        (0.5, 1.0, 69.0),
        (1.5, 0.5, 72.0),
        (2.0, 1.5, 71.0),
        (4.0, 1.5, 69.0),
        (6.0, 1.5, 64.0),
        (8.5, 1.0, 69.0),
        (9.5, 0.5, 72.0),
        (10.0, 1.5, 74.0),
        (12.0, 2.0, 72.0),
        (14.5, 1.0, 69.0),
        (16.5, 1.0, 67.0),
        (17.5, 0.5, 69.0),
        (18.0, 1.5, 72.0),
        (20.0, 2.0, 76.0),
        (22.0, 1.5, 74.0),
        (24.5, 1.0, 74.0),
        (25.5, 0.5, 71.0),
        (26.0, 1.5, 67.0),
        (28.0, 2.5, 69.0),
    ];
    let mut mel_idx = 0usize;

    for i in 0..n {
        let t = i as f32 / sr;
        let beat_pos = t / beat_s;
        let bar_f = t / bar_s;
        let chord_idx = ((bar_f as usize) / 2).min(3);
        let note_in_beat = beat_pos.fract();

        // Bass DI: 8th-note driving pulse with octave bounce
        let eighth_pos = (beat_pos * 2.0).fract();
        let is_oct = (beat_pos * 2.0) as usize % 8 == 7;
        let b_hz = midi_to_hz(bass_roots[chord_idx] + if is_oct { 12.0 } else { 0.0 });
        bass_phase += TAU * b_hz / sr;
        if bass_phase > TAU {
            bass_phase -= TAU;
        }
        let b_env = (eighth_pos * 60.0).min(1.0) * (-eighth_pos * 2.6).exp();
        let b_raw = bass_phase.sin() * 0.75 + (bass_phase * 2.0).sin() * 0.25 + (bass_phase * 3.0).sin() * 0.12;
        bass[i] = bass_lp.process(soft_clip(b_raw * 1.15), 0.14) * b_env * 0.52;

        // Rhythm Electric Guitar (muted rock 8ths with soft overdrive)
        let strum_env = (eighth_pos * 85.0).min(1.0) * (-eighth_pos * 6.5).exp();
        let mut g_sum = 0.0_f32;
        for &m in &gtr_chords[chord_idx] {
            let f = midi_to_hz(m);
            let s1 = (t * TAU * f).sin();
            let s2 = (t * TAU * f * 2.0).sin() * 0.45;
            let s3 = (t * TAU * f * 3.0).sin() * 0.25;
            g_sum += (s1 + s2 + s3) * 0.32;
        }
        egtr[i] = egtr_lp.process(soft_clip(g_sum * 2.4), 0.24) * strum_env * 0.36;

        // Acoustic Guitar (bright quarter-note strums with slight arpeggio offset)
        let mut a_sum = 0.0_f32;
        for (s_i, &m) in chords[chord_idx].iter().enumerate() {
            let delay = s_i as f32 * 0.03;
            let loc = (note_in_beat - delay).rem_euclid(1.0);
            let env = (loc * 120.0).min(1.0) * (-loc * 5.2).exp();
            let f = midi_to_hz(m + 12.0 * (s_i == 0) as i32 as f32);
            let str_sig = (t * TAU * f).sin() * 0.6
                + (t * TAU * f * 2.0).sin() * 0.28
                + (t * TAU * f * 3.0).sin() * 0.15;
            a_sum += str_sig * env * 0.22;
        }
        acgtr[i] = ac_lp.process(a_sum, 0.42) * 0.48;

        // Stereo Rhodes Electric Piano (2-bar sustained chords + gentle stereo tremolo)
        let chord_local_t = t % (bar_s * 2.0);
        let k_env = (chord_local_t * 35.0).min(1.0) * (-chord_local_t * 0.52).exp();
        let mut k_sum = 0.0_f32;
        for &m in &chords[chord_idx] {
            let f = midi_to_hz(m);
            let tine = (t * TAU * f * 4.0).sin() * (-chord_local_t * 4.5).exp() * 0.16;
            k_sum += ((t * TAU * f).sin() * 0.72 + (t * TAU * f * 2.0).sin() * 0.18 + tine) * 0.25;
        }
        let trem_l = 0.78 + 0.22 * (t * TAU * 3.0).sin();
        let trem_r = 0.78 + 0.22 * (t * TAU * 3.0 + PI).sin();
        keys_l[i] = k_sum * k_env * trem_l * 0.52;
        keys_r[i] = k_sum * k_env * trem_r * 0.52;

        // Lead Vocal (expressive 3-harmonic formant synth with vibrato)
        while mel_idx < melody.len() && beat_pos >= melody[mel_idx].0 + melody[mel_idx].1 {
            mel_idx += 1;
        }
        if mel_idx < melody.len() {
            let (st_b, len_b, note) = melody[mel_idx];
            if beat_pos >= st_b && beat_pos < st_b + len_b {
                let u = (beat_pos - st_b) / len_b;
                let atk = (u * 10.0).min(1.0);
                let rel = ((1.0 - u) * 7.0).min(1.0);
                let env = atk * rel;
                let vib = (t * TAU * 5.6).sin() * 0.22 * (u * 3.0).min(1.0);
                let f = midi_to_hz(note + vib);
                vox_phase += TAU * f / sr;
                if vox_phase > TAU {
                    vox_phase -= TAU;
                }
                let raw_v = vox_phase.sin() * 0.45
                    + (vox_phase * 2.0).sin() * 0.32
                    + (vox_phase * 3.0).sin() * 0.22
                    + (vox_phase * 5.0).sin() * 0.10;
                vox[i] = vox_lp.process(raw_v, 0.22) * env * 0.48;
            }
        }
    }

    // Gentle 8 ms fade at loop boundaries for click-free looping
    let fade = (sr * 0.008) as usize;
    let all_bufs: [&mut [f32]; 12] = [
        &mut kick, &mut snare, &mut hihat, &mut tom, &mut oh_l, &mut oh_r,
        &mut bass, &mut egtr, &mut acgtr, &mut keys_l, &mut keys_r, &mut vox,
    ];
    for buf in all_bufs {
        for i in 0..fade {
            let g = i as f32 / fade as f32;
            buf[i] *= g;
            buf[n - 1 - i] *= g;
        }
    }

    let mk = |name: &str,
              samples: Vec<f32>,
              mic_type: MicType,
              color: ScribbleColor,
              icon: ScribbleIcon,
              default_pan: f32,
              default_fader: f32| DemoStemSpec {
        stem: AudioStem {
            name: name.to_string(),
            path: None,
            samples,
            original_sample_rate: sr as u32,
            original_channels: 1,
        },
        mic_type,
        color,
        icon,
        default_pan,
        default_fader,
    };

    vec![
        mk("01_Kick", kick, MicType::Dynamic, ScribbleColor::Red, ScribbleIcon::Kick, 0.0, 0.72),
        mk("02_Snare", snare, MicType::Dynamic, ScribbleColor::Yellow, ScribbleIcon::Snare, 0.0, 0.70),
        mk("03_HiHat", hihat, MicType::Condenser48V, ScribbleColor::Yellow, ScribbleIcon::HiHat, -0.35, 0.52),
        mk("04_Tom", tom, MicType::Dynamic, ScribbleColor::Yellow, ScribbleIcon::Tom, 0.25, 0.65),
        mk("05_OH_L", oh_l, MicType::Condenser48V, ScribbleColor::Yellow, ScribbleIcon::Overhead, -0.85, 0.55),
        mk("06_OH_R", oh_r, MicType::Condenser48V, ScribbleColor::Yellow, ScribbleIcon::Overhead, 0.85, 0.55),
        mk("07_Bass_DI", bass, MicType::Line, ScribbleColor::Blue, ScribbleIcon::Bass, 0.0, 0.70),
        mk("08_EGtr_L", egtr, MicType::Dynamic, ScribbleColor::Green, ScribbleIcon::Guitar, -0.45, 0.58),
        mk("09_AcGtr_R", acgtr, MicType::Condenser48V, ScribbleColor::Cyan, ScribbleIcon::Guitar, 0.45, 0.58),
        mk("10_Keys_L", keys_l, MicType::Line, ScribbleColor::Cyan, ScribbleIcon::Keys, -0.75, 0.58),
        mk("11_Keys_R", keys_r, MicType::Line, ScribbleColor::Cyan, ScribbleIcon::Keys, 0.75, 0.58),
        mk("12_Lead_Vox", vox, MicType::Dynamic, ScribbleColor::Magenta, ScribbleIcon::Vocal, 0.0, 0.75),
    ]
}
