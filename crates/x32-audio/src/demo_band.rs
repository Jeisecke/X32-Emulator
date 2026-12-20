use std::f32::consts::PI;

use x32_core::{MicType, ScribbleColor};
use x32_dsp::SAMPLE_RATE;

use crate::decoder::AudioStem;

pub struct DemoBandTrack {
    pub stem: AudioStem,
    pub mic_type: MicType,
    pub scribble_name: &'static str,
    pub color: ScribbleColor,
    pub default_fader: f32,
    pub default_pan: f32,
}

#[inline]
fn next_noise(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    ((*seed >> 9) as f32 / (1u32 << 23) as f32) * 2.0 - 1.0
}

#[inline]
fn midi_to_hz(note: f32) -> f32 {
    440.0 * 2.0_f32.powf((note - 69.0) / 12.0)
}

/// Generates 9 musical, loopable 48 kHz live-band multitrack stems (8 bars @ 120 BPM = 16.0 s).
/// Chord progression: Em7 -> Cmaj7 -> G -> D (2 bars each).
pub fn generate_demo_band() -> Vec<DemoBandTrack> {
    let sr = SAMPLE_RATE;
    let total_samples = (16.0 * sr) as usize; // 8 bars @ 120 BPM
    let beat_len = (0.5 * sr) as usize; // 120 BPM = 0.5 s/beat
    let step_len = beat_len / 4; // 16th-note step = 0.125 s

    let mut kick = vec![0.0_f32; total_samples];
    let mut snare = vec![0.0_f32; total_samples];
    let mut hihat = vec![0.0_f32; total_samples];
    let mut oh_l = vec![0.0_f32; total_samples];
    let mut oh_r = vec![0.0_f32; total_samples];
    let mut bass = vec![0.0_f32; total_samples];
    let mut guitar = vec![0.0_f32; total_samples];
    let mut keys = vec![0.0_f32; total_samples];
    let mut vox = vec![0.0_f32; total_samples];

    // 1. Kick & Snare & Hi-Hat & Overheads
    let mut seed = 0x5EED_1234_u32;
    let mut kick_phase = 0.0_f32;
    let mut kick_env = 0.0_f32;
    let mut kick_pitch_env = 0.0_f32;
    let mut snare_phase = 0.0_f32;
    let mut snare_env = 0.0_f32;
    let mut snare_vel = 0.0_f32;
    let mut snare_hp_prev = 0.0_f32;
    let mut snare_hp_out = 0.0_f32;
    let mut hh_env = 0.0_f32;
    let mut hh_hp_prev = 0.0_f32;
    let mut hh_hp_out = 0.0_f32;
    let mut crash_env = 0.0_f32;
    let mut crash_hp_l = 0.0_f32;
    let mut crash_hp_r = 0.0_f32;

    for i in 0..total_samples {
        let step_in_bar = (i / step_len) % 16;
        let is_step_start = i.is_multiple_of(step_len);
        let bar = (i / (step_len * 16)) % 8;

        if is_step_start {
            // Kick pattern: 1, 2+, 3, (and syncopated 4e on even bars)
            if matches!(step_in_bar, 0 | 6 | 8) || (bar % 2 == 1 && step_in_bar == 14) {
                kick_env = 1.0;
                kick_pitch_env = 1.0;
                kick_phase = 0.0;
            }
            // Snare on 2 & 4 + ghost note on 15
            if matches!(step_in_bar, 4 | 12) {
                snare_env = 1.0;
                snare_vel = 1.0;
            } else if bar % 2 == 1 && step_in_bar == 15 {
                snare_env = 0.45;
                snare_vel = 0.35;
            }
            // Hi-Hat 8th/16th groove
            if step_in_bar.is_multiple_of(2) || step_in_bar == 11 {
                hh_env = if step_in_bar.is_multiple_of(4) { 0.85 } else { 0.42 };
            }
            // Crash on bar 0 & 4 beat 1
            if (bar == 0 || bar == 4) && step_in_bar == 0 {
                crash_env = 0.9;
            }
        }

        // Kick synth
        let kick_hz = 46.0 + 110.0 * kick_pitch_env;
        kick_phase += 2.0 * PI * kick_hz / sr;
        let click = if kick_pitch_env > 0.72 {
            next_noise(&mut seed) * 0.25
        } else {
            0.0
        };
        kick[i] = (kick_phase.sin() * 0.82 + click) * kick_env;
        kick_env *= 0.99945;
        kick_pitch_env *= 0.9965;

        // Snare synth (190 Hz shell + highpassed noise wires)
        snare_phase += 2.0 * PI * 190.0 / sr;
        let n_sn = next_noise(&mut seed);
        snare_hp_out = 0.82 * (snare_hp_out + n_sn - snare_hp_prev);
        snare_hp_prev = n_sn;
        let body = snare_phase.sin() * (-6.0 * (1.0 - snare_env)).exp() * 0.45;
        snare[i] = (body + snare_hp_out * 0.55) * snare_env * snare_vel;
        snare_env *= 0.9991;

        // Hi-Hat synth
        let n_hh = next_noise(&mut seed);
        hh_hp_out = 0.72 * (hh_hp_out + n_hh - hh_hp_prev);
        hh_hp_prev = n_hh;
        let t = i as f32 / sr;
        let metal = (2.0 * PI * 3140.0 * t).sin() * 0.25 + (2.0 * PI * 4820.0 * t).sin() * 0.25;
        hihat[i] = (hh_hp_out * 0.55 + metal) * hh_env * 0.42;
        hh_env *= 0.9978;

        // Overheads (stereo kit room + crash)
        let n_cr = next_noise(&mut seed);
        crash_hp_l = 0.78 * (crash_hp_l + n_cr - 0.5 * snare_hp_prev);
        let n_cr_r = next_noise(&mut seed);
        crash_hp_r = 0.78 * (crash_hp_r + n_cr_r - 0.5 * hh_hp_prev);
        oh_l[i] = (crash_hp_l * crash_env * 0.35 + hihat[i] * 0.45 + snare[i] * 0.28).clamp(-0.9, 0.9);
        oh_r[i] = (crash_hp_r * crash_env * 0.35 + hihat[i] * 0.22 + snare[i] * 0.32).clamp(-0.9, 0.9);
        crash_env *= 0.99988;
    }

    // Chord progression (each chord lasts 2 bars = 4096 ms = 8 beats)
    // Em7 (E2=40), Cmaj7 (C2=36), G (G1=31/43), D (D2=38)
    let bass_notes: [f32; 4] = [40.0, 36.0, 43.0, 38.0];
    let chord_roots: [[f32; 4]; 4] = [
        [52.0, 59.0, 62.0, 67.0], // Em7
        [48.0, 55.0, 60.0, 64.0], // Cmaj7
        [55.0, 59.0, 62.0, 67.0], // G
        [50.0, 57.0, 62.0, 66.0], // D
    ];

    // 2. Bass, Guitar, Keys
    let mut bass_phase = 0.0_f32;
    let mut bass_env = 0.0_f32;
    let mut gtr_lp = 0.0_f32;
    let mut gtr_env = 0.0_f32;
    let mut ep_phases = [0.0_f32; 4];
    let mut ep_env = 0.0_f32;

    for i in 0..total_samples {
        let bar = (i / (step_len * 16)) % 8;
        let chord_idx = bar / 2;
        let step_in_bar = (i / step_len) % 16;
        let is_step_start = i.is_multiple_of(step_len);

        if is_step_start {
            // Bass 8th-note groove
            if matches!(step_in_bar, 0 | 3 | 6 | 8 | 10 | 14) {
                bass_env = if step_in_bar == 0 { 1.0 } else { 0.72 };
            }
            // Guitar rhythmic strums
            if matches!(step_in_bar, 0 | 4 | 6 | 10 | 12) {
                gtr_env = if step_in_bar == 0 || step_in_bar == 10 { 0.9 } else { 0.6 };
            }
            // Keys hit on chord changes + bar 2 beat 3
            if (bar % 2 == 0 && step_in_bar == 0) || (bar % 2 == 1 && step_in_bar == 8) {
                ep_env = 0.9;
            }
        }

        // Bass
        let b_hz = midi_to_hz(bass_notes[chord_idx]);
        bass_phase += 2.0 * PI * b_hz / sr;
        let b_sig = (bass_phase.sin() * 0.75 + (bass_phase * 2.0).sin() * 0.28) * bass_env * 0.55;
        bass[i] = b_sig;
        bass_env *= 0.9996;

        // Guitar powerchord + amp cab LPF
        let t = i as f32 / sr;
        let root_hz = midi_to_hz(bass_notes[chord_idx] + 12.0);
        let fifth_hz = midi_to_hz(bass_notes[chord_idx] + 19.0);
        let raw_g = ((2.0 * PI * root_hz * t).sin() + 0.7 * (2.0 * PI * fifth_hz * t).sin()) * 1.8;
        let driven = raw_g.tanh() * gtr_env * 0.42;
        gtr_lp = gtr_lp * 0.78 + driven * 0.22;
        guitar[i] = gtr_lp;
        gtr_env *= 0.99935;

        // Electric Piano (warm FM bell + sine body)
        let mut ep_sum = 0.0_f32;
        for (k, &note) in chord_roots[chord_idx].iter().enumerate() {
            let hz = midi_to_hz(note);
            ep_phases[k] += 2.0 * PI * hz / sr;
            let bell = (ep_phases[k] * 4.0).sin() * ep_env * ep_env * 0.25;
            ep_sum += (ep_phases[k] + bell).sin();
        }
        keys[i] = ep_sum * 0.14 * ep_env;
        ep_env *= 0.99993;
    }

    // 3. Lead Vocal (formant-filtered melody with natural phrasing & pauses)
    let vox_melody: [(f32, usize, usize); 10] = [
        (67.0, 2, 10),  // G4
        (71.0, 12, 22), // B4
        (69.0, 24, 30), // A4
        (67.0, 34, 44), // G4
        (64.0, 48, 58), // E4
        (67.0, 66, 74), // G4
        (74.0, 76, 88), // D5
        (72.0, 90, 98), // C5
        (71.0, 100, 110), // B4
        (69.0, 112, 124), // A4
    ];
    let mut vox_phase = 0.0_f32;
    let mut vox_lp1 = 0.0_f32;
    let mut vox_lp2 = 0.0_f32;
    for i in 0..total_samples {
        let step = i / step_len;
        let mut active_note = None;
        let mut env = 0.0_f32;
        for &(note, s_start, s_end) in &vox_melody {
            if step >= s_start && step < s_end {
                active_note = Some(note);
                let pos_in_phrase = (i - s_start * step_len) as f32;
                let total_phrase = ((s_end - s_start) * step_len) as f32;
                let att = (pos_in_phrase / (0.04 * sr)).min(1.0);
                let rel = ((total_phrase - pos_in_phrase) / (0.06 * sr)).min(1.0);
                env = att * rel;
                break;
            }
        }
        if let Some(note) = active_note {
            let t = i as f32 / sr;
            let vibrato = (2.0 * PI * 5.2 * t).sin() * 0.14;
            let f0 = midi_to_hz(note + vibrato);
            vox_phase = (vox_phase + f0 / sr) % 1.0;
            // Rich saw-like glottal pulse -> 2-pole warm vocal formant LPF
            let glottal = (vox_phase * 2.0 - 1.0) * 0.55 + (2.0 * PI * vox_phase).sin() * 0.45;
            vox_lp1 = vox_lp1 * 0.84 + glottal * 0.16;
            vox_lp2 = vox_lp2 * 0.72 + vox_lp1 * 0.28;
            vox[i] = vox_lp2 * env * 0.65;
        }
    }

    let make_stem = |name: &str, samples: Vec<f32>| AudioStem {
        name: name.to_string(),
        path: None,
        samples,
        original_sample_rate: sr as u32,
        original_channels: 1,
    };

    vec![
        DemoBandTrack {
            stem: make_stem("Kick", kick),
            mic_type: MicType::Dynamic,
            scribble_name: "Kick",
            color: ScribbleColor::Red,
            default_fader: 0.75,
            default_pan: 0.0,
        },
        DemoBandTrack {
            stem: make_stem("Snare", snare),
            mic_type: MicType::Dynamic,
            scribble_name: "Snare",
            color: ScribbleColor::Red,
            default_fader: 0.72,
            default_pan: 0.0,
        },
        DemoBandTrack {
            stem: make_stem("HiHat", hihat),
            mic_type: MicType::Condenser48V,
            scribble_name: "HiHat",
            color: ScribbleColor::Yellow,
            default_fader: 0.62,
            default_pan: -0.25,
        },
        DemoBandTrack {
            stem: make_stem("OH L", oh_l),
            mic_type: MicType::Condenser48V,
            scribble_name: "OH L",
            color: ScribbleColor::Yellow,
            default_fader: 0.65,
            default_pan: -0.75,
        },
        DemoBandTrack {
            stem: make_stem("OH R", oh_r),
            mic_type: MicType::Condenser48V,
            scribble_name: "OH R",
            color: ScribbleColor::Yellow,
            default_fader: 0.65,
            default_pan: 0.75,
        },
        DemoBandTrack {
            stem: make_stem("Bass", bass),
            mic_type: MicType::Line,
            scribble_name: "Bass",
            color: ScribbleColor::Blue,
            default_fader: 0.73,
            default_pan: 0.0,
        },
        DemoBandTrack {
            stem: make_stem("E-Guitar", guitar),
            mic_type: MicType::Dynamic,
            scribble_name: "E-Gtr",
            color: ScribbleColor::Green,
            default_fader: 0.66,
            default_pan: -0.35,
        },
        DemoBandTrack {
            stem: make_stem("Keys EP", keys),
            mic_type: MicType::Line,
            scribble_name: "Keys",
            color: ScribbleColor::Cyan,
            default_fader: 0.66,
            default_pan: 0.35,
        },
        DemoBandTrack {
            stem: make_stem("Lead Vox", vox),
            mic_type: MicType::Dynamic,
            scribble_name: "LeadVox",
            color: ScribbleColor::Magenta,
            default_fader: 0.76,
            default_pan: 0.0,
        },
    ]
}
