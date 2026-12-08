use std::f32::consts::PI;

use x32_core::{db_to_linear, linear_to_db, EqMode, FxSlot, FxType, ISO_31_BANDS_HZ};

use crate::biquad::Biquad;

/// Simple fixed-size ring buffer delay line.
#[derive(Debug, Clone)]
pub struct DelayLine {
    buf: Vec<f32>,
    write_idx: usize,
}

impl DelayLine {
    pub fn new(max_samples: usize) -> Self {
        Self {
            buf: vec![0.0; max_samples.max(8)],
            write_idx: 0,
        }
    }

    pub fn push(&mut self, sample: f32) {
        self.buf[self.write_idx] = if sample.is_finite() { sample } else { 0.0 };
        self.write_idx = (self.write_idx + 1) % self.buf.len();
    }

    pub fn read_int(&self, delay_samples: usize) -> f32 {
        let len = self.buf.len();
        let d = delay_samples.min(len - 1);
        let idx = (self.write_idx + len - d) % len;
        self.buf[idx]
    }

    pub fn read_frac(&self, delay_samples: f32) -> f32 {
        let len = self.buf.len();
        let d = delay_samples.clamp(0.0, (len - 2) as f32);
        let d0 = d.floor() as usize;
        let frac = d - d0 as f32;
        let s0 = self.read_int(d0);
        let s1 = self.read_int(d0 + 1);
        s0 + (s1 - s0) * frac
    }
}

/// 8-channel Hadamard FDN Reverb with input allpass diffusion, stereo Early Reflections,
/// frequency-dependent damping, and multi-phase LFO modulation.
/// Covers Hall, Vintage (EMT250), Plate (EMT140), Vintage Room (Quantec QRS), Ambience, Gated.
#[derive(Debug, Clone)]
pub struct ReverbProcessor {
    pre_delay_l: DelayLine,
    pre_delay_r: DelayLine,
    er_line_l: DelayLine,
    er_line_r: DelayLine,
    in_ap_l: [DelayLine; 4],
    in_ap_r: [DelayLine; 4],
    fdn_lines: [DelayLine; 8],
    fdn_damp: [f32; 8],
    fdn_dc_x: [f32; 8],
    fdn_dc_y: [f32; 8],
    low_cut_l: Biquad,
    low_cut_r: Biquad,
    er_lp_l: f32,
    er_lp_r: f32,
    lfo_phase_a: f32,
    lfo_phase_b: f32,
    gate_env: f32,
    gate_hold_samples: usize,
    gate_gain: f32,
}

impl ReverbProcessor {
    /// Mutually prime, geometrically spaced 8-channel FDN base delay lengths (at 48 kHz).
    const FDN_BASE_LEN: [f32; 8] = [
        1087.0, 1277.0, 1481.0, 1723.0, 1997.0, 2311.0, 2677.0, 3089.0,
    ];
    /// 4-stage cascaded input allpass diffuser lengths (prime, L/R decorrelated).
    const IN_AP_L_LEN: [usize; 4] = [149, 211, 307, 419];
    const IN_AP_R_LEN: [usize; 4] = [157, 223, 317, 431];
    /// Early-reflection tap times in milliseconds & gains (asymmetric stereo room pattern).
    const ER_TAPS_L: [(f32, f32); 6] = [
        (5.3, 0.72),
        (11.7, -0.58),
        (17.9, 0.48),
        (24.3, -0.39),
        (31.7, 0.31),
        (39.1, -0.24),
    ];
    const ER_TAPS_R: [(f32, f32); 6] = [
        (6.7, 0.70),
        (13.1, -0.55),
        (19.3, 0.46),
        (26.9, -0.37),
        (34.1, 0.29),
        (41.9, -0.22),
    ];

    pub fn new(sample_rate: f32) -> Self {
        let max_pre = (0.3 * sample_rate) as usize + 32;
        let max_er = (0.08 * sample_rate) as usize + 64;
        // Generous FDN buffer capacity for largest hall size + full modulation excursion
        let fdn_cap = ((0.11 * sample_rate) as usize).max(4800);
        let sr_scale = (sample_rate / 48_000.0).max(1.0);
        Self {
            pre_delay_l: DelayLine::new(max_pre),
            pre_delay_r: DelayLine::new(max_pre),
            er_line_l: DelayLine::new(max_er),
            er_line_r: DelayLine::new(max_er),
            in_ap_l: Self::IN_AP_L_LEN.map(|l| DelayLine::new((l as f32 * sr_scale) as usize + 64)),
            in_ap_r: Self::IN_AP_R_LEN.map(|l| DelayLine::new((l as f32 * sr_scale) as usize + 64)),
            fdn_lines: std::array::from_fn(|_| DelayLine::new(fdn_cap)),
            fdn_damp: [0.0; 8],
            fdn_dc_x: [0.0; 8],
            fdn_dc_y: [0.0; 8],
            low_cut_l: Biquad::default(),
            low_cut_r: Biquad::default(),
            er_lp_l: 0.0,
            er_lp_r: 0.0,
            lfo_phase_a: 0.0,
            lfo_phase_b: 1.1,
            gate_env: 0.0,
            gate_hold_samples: 0,
            gate_gain: 0.0,
        }
    }

    #[inline]
    fn hadamard8(x: [f32; 8]) -> [f32; 8] {
        // Orthogonal 8x8 Walsh-Hadamard mixing matrix (1 / sqrt(8) = 0.35355339)
        let a0 = x[0] + x[1];
        let a1 = x[0] - x[1];
        let a2 = x[2] + x[3];
        let a3 = x[2] - x[3];
        let a4 = x[4] + x[5];
        let a5 = x[4] - x[5];
        let a6 = x[6] + x[7];
        let a7 = x[6] - x[7];

        let b0 = a0 + a2;
        let b2 = a0 - a2;
        let b1 = a1 + a3;
        let b3 = a1 - a3;
        let b4 = a4 + a6;
        let b6 = a4 - a6;
        let b5 = a5 + a7;
        let b7 = a5 - a7;

        const S: f32 = 0.353_553_38;
        [
            (b0 + b4) * S,
            (b1 + b5) * S,
            (b2 + b6) * S,
            (b3 + b7) * S,
            (b0 - b4) * S,
            (b1 - b5) * S,
            (b2 - b6) * S,
            (b3 - b7) * S,
        ]
    }

    pub fn process_stereo(
        &mut self,
        in_l: f32,
        in_r: f32,
        slot: &FxSlot,
        sample_rate: f32,
    ) -> (f32, f32) {
        self.low_cut_l
            .update(EqMode::LCut, slot.rev_low_cut_hz.clamp(20.0, 600.0), 0.0, 0.707, sample_rate);
        self.low_cut_r
            .update(EqMode::LCut, slot.rev_low_cut_hz.clamp(20.0, 600.0), 0.0, 0.707, sample_rate);

        let x_l = self.low_cut_l.process(in_l);
        let x_r = self.low_cut_r.process(in_r);

        let pre_samples = ((slot.rev_pre_delay_ms.clamp(0.0, 200.0) * 0.001) * sample_rate) as usize;
        self.pre_delay_l.push(x_l);
        self.pre_delay_r.push(x_r);
        let pd_l = self.pre_delay_l.read_int(pre_samples.max(1));
        let pd_r = self.pre_delay_r.read_int(pre_samples.max(1));

        // Topology tuning per X32 Reverb algorithm:
        // (len_scale, decay_max, mod_max_ms, ap_fb, er_mix, tail_mix, damp_scale)
        let size = slot.rev_size.clamp(0.25, 1.35);
        let mod_depth = slot.rev_mod_depth.clamp(0.0, 1.0);
        let (len_scale, decay_max, mod_ms, ap_fb, er_mix, tail_mix, damp_scale) = match slot.fx_type {
            // EMT 250: lush, rich vintage digital hall with generous pitch modulation
            FxType::VintageReverb => (0.94 * (0.72 + 0.36 * size), 6.0, mod_depth * 2.1, 0.62, 0.14, 0.96, 0.90),
            // EMT 140: dense, bright steel plate with immediate build-up and high diffusion
            FxType::PlateReverb => (0.80 * (0.76 + 0.30 * size), 5.0, mod_depth * 1.4, 0.68, 0.08, 1.00, 1.10),
            // Quantec QRS (Vintage Room): warm, organic studio room with prominent Early Reflections
            // and wide, non-metallic 8-ch FDN tail (no tinny short-comb ringing)
            FxType::VintageRoom => (0.72 * (0.68 + 0.44 * size), 3.2, mod_depth * 1.5, 0.56, 0.48, 0.76, 0.78),
            // Ambience: natural close room reflections with soft short tail
            FxType::Ambience => (0.56 * (0.68 + 0.42 * size), 1.8, mod_depth * 1.3, 0.52, 0.62, 0.56, 0.85),
            // Gated Reverb: dense 80s drum chamber with envelope gate (rev_mod_depth acts as HOLD)
            FxType::GatedReverb => (0.76 * (0.72 + 0.36 * size), 4.0, 0.45, 0.64, 0.22, 0.96, 0.95),
            // Hall Reverb: spacious concert hall
            _ => (1.02 * (0.74 + 0.36 * size), 6.0, mod_depth * 1.8, 0.60, 0.18, 0.96, 0.95),
        };

        // Early Reflections (essential for warm, realistic Vintage Room & Ambience)
        self.er_line_l.push(pd_l);
        self.er_line_r.push(pd_r);
        let er_scale = (0.65 + 0.45 * size) * (sample_rate / 1000.0);
        let mut er_l = 0.0_f32;
        let mut er_r = 0.0_f32;
        for &(ms, gain) in &Self::ER_TAPS_L {
            er_l += self.er_line_l.read_frac((ms * er_scale).max(2.0)) * gain;
        }
        for &(ms, gain) in &Self::ER_TAPS_R {
            er_r += self.er_line_r.read_frac((ms * er_scale).max(2.0)) * gain;
        }
        // Subtle stereo cross-reflection & warm room-wall absorption on ER
        let er_raw_l = (er_l * 0.78 + er_r * 0.22) * 0.42;
        let er_raw_r = (er_r * 0.78 + er_l * 0.22) * 0.42;
        let er_lp_hz = (slot.rev_damp_hz * damp_scale * 1.15).clamp(1200.0, 16000.0);
        let er_lp_a = (-2.0 * PI * er_lp_hz / sample_rate).exp();
        self.er_lp_l = er_raw_l * (1.0 - er_lp_a) + self.er_lp_l * er_lp_a;
        self.er_lp_r = er_raw_r * (1.0 - er_lp_a) + self.er_lp_r * er_lp_a;

        // Dual incommensurate LFOs: rate and depth both respond smoothly to MOD
        let lfo_rate_a = if slot.fx_type == FxType::GatedReverb {
            0.75
        } else {
            0.45 + 1.35 * mod_depth
        };
        let lfo_rate_b = lfo_rate_a * 1.37;
        self.lfo_phase_a += (2.0 * PI * lfo_rate_a) / sample_rate;
        if self.lfo_phase_a > 2.0 * PI {
            self.lfo_phase_a -= 2.0 * PI;
        }
        self.lfo_phase_b += (2.0 * PI * lfo_rate_b) / sample_rate;
        if self.lfo_phase_b > 2.0 * PI {
            self.lfo_phase_b -= 2.0 * PI;
        }
        let s_a = self.lfo_phase_a.sin();
        let c_a = self.lfo_phase_a.cos();
        let s_b = self.lfo_phase_b.sin();
        let c_b = self.lfo_phase_b.cos();
        let lfo_vec: [f32; 8] = [s_a, c_a, -s_a, -c_a, s_b, c_b, -s_b, -c_b];

        // 4-stage cascaded input allpass diffusers (breaks up transients before the FDN tank)
        let sr_scale = sample_rate / 48_000.0;
        let ap_mod = (mod_ms * 0.001 * sample_rate) * 0.18;
        let mut diff_l = pd_l * 0.85 + pd_r * 0.15;
        let mut diff_r = pd_r * 0.85 + pd_l * 0.15;
        for i in 0..4 {
            let d_l = (Self::IN_AP_L_LEN[i] as f32 * sr_scale + ap_mod * lfo_vec[i]).max(4.0);
            let buf_l = self.in_ap_l[i].read_frac(d_l);
            let v_l = diff_l + buf_l * ap_fb;
            self.in_ap_l[i].push(v_l);
            diff_l = buf_l - v_l * ap_fb;

            let d_r = (Self::IN_AP_R_LEN[i] as f32 * sr_scale + ap_mod * lfo_vec[i + 4]).max(4.0);
            let buf_r = self.in_ap_r[i].read_frac(d_r);
            let v_r = diff_r + buf_r * ap_fb;
            self.in_ap_r[i].push(v_r);
            diff_r = buf_r - v_r * ap_fb;
        }

        // 8-channel modulated Hadamard FDN tank
        let decay = slot.rev_decay_s.clamp(0.25, decay_max);
        let damp_hz = (slot.rev_damp_hz * damp_scale).clamp(600.0, 18000.0);
        let damp_coeff = (-2.0 * PI * damp_hz / sample_rate).exp();
        let mod_samples = mod_ms * 0.001 * sample_rate;
        let max_fdn_delay = (self.fdn_lines[0].buf.len() - 4) as f32;

        let mut taps = [0.0_f32; 8];
        let mut damped = [0.0_f32; 8];
        for i in 0..8 {
            let base = (Self::FDN_BASE_LEN[i] * sr_scale * len_scale)
                .clamp(160.0, max_fdn_delay - mod_samples - 4.0);
            let d = (base + mod_samples * lfo_vec[i]).clamp(8.0, max_fdn_delay);
            let tap = self.fdn_lines[i].read_frac(d);
            taps[i] = tap;

            // Per-line RT60 feedback gain + one-pole HF damping + subtle DC blocker
            let rt = base / sample_rate;
            let fb = 10.0_f32.powf(-3.0 * rt / decay).clamp(0.10, 0.96);
            self.fdn_damp[i] = tap * (1.0 - damp_coeff) + self.fdn_damp[i] * damp_coeff;
            let dc = self.fdn_damp[i] - self.fdn_dc_x[i] + 0.995 * self.fdn_dc_y[i];
            self.fdn_dc_x[i] = self.fdn_damp[i];
            self.fdn_dc_y[i] = dc;
            damped[i] = dc * fb;
        }

        let mixed = Self::hadamard8(damped);
        let inject: [f32; 8] = [
            diff_l,
            diff_r,
            -diff_l,
            -diff_r,
            diff_l * 0.85 + diff_r * 0.15,
            diff_r * 0.85 + diff_l * 0.15,
            -(diff_l * 0.85 + diff_r * 0.15),
            -(diff_r * 0.85 + diff_l * 0.15),
        ];
        for i in 0..8 {
            self.fdn_lines[i].push(inject[i] * 0.35 + mixed[i]);
        }

        // Orthogonal L/R stereo output tap vectors (decorrelated, mono-compatible)
        let tail_l = (taps[0] - taps[1] + taps[2] - taps[3] + taps[4] - taps[5] + taps[6] - taps[7])
            * 0.32;
        let tail_r = (taps[0] + taps[1] - taps[2] - taps[3] + taps[4] + taps[5] - taps[6] - taps[7])
            * 0.32;

        let mut out_l = self.er_lp_l * er_mix + tail_l * tail_mix;
        let mut out_r = self.er_lp_r * er_mix + tail_r * tail_mix;

        if slot.fx_type == FxType::GatedReverb {
            let level = in_l.abs().max(in_r.abs());
            self.gate_env = self.gate_env * 0.992 + level * 0.008;
            let hold_len = ((0.05 + mod_depth * 0.40) * sample_rate) as usize;
            if self.gate_env > 0.004 {
                self.gate_hold_samples = hold_len;
            } else if self.gate_hold_samples > 0 {
                self.gate_hold_samples -= 1;
            }
            let target_gate = if self.gate_hold_samples > 0 { 1.0 } else { 0.0 };
            let coeff = if target_gate > self.gate_gain { 0.96 } else { 0.996 };
            self.gate_gain = coeff * self.gate_gain + (1.0 - coeff) * target_gate;
            out_l *= self.gate_gain;
            out_r *= self.gate_gain;
        }

        (out_l, out_r)
    }
}

/// Stereo, 3-Tap, and Modulation Delay processor.
#[derive(Debug, Clone)]
pub struct StereoDelayProcessor {
    line_l: DelayLine,
    line_r: DelayLine,
    hi_cut_l: Biquad,
    hi_cut_r: Biquad,
    mod_phase: f32,
}

impl StereoDelayProcessor {
    pub fn new(sample_rate: f32) -> Self {
        let max_samples = (2.2 * sample_rate) as usize;
        Self {
            line_l: DelayLine::new(max_samples),
            line_r: DelayLine::new(max_samples),
            hi_cut_l: Biquad::default(),
            hi_cut_r: Biquad::default(),
            mod_phase: 0.0,
        }
    }

    pub fn process_stereo(
        &mut self,
        in_l: f32,
        in_r: f32,
        slot: &FxSlot,
        sample_rate: f32,
    ) -> (f32, f32) {
        self.hi_cut_l.update(
            EqMode::HCut,
            slot.dly_hi_cut_hz.clamp(400.0, sample_rate * 0.45),
            0.0,
            0.707,
            sample_rate,
        );
        self.hi_cut_r.update(
            EqMode::HCut,
            slot.dly_hi_cut_hz.clamp(400.0, sample_rate * 0.45),
            0.0,
            0.707,
            sample_rate,
        );

        let mut dl = (slot.dly_time_l_ms.clamp(5.0, 2000.0) * 0.001) * sample_rate;
        let mut dr = (slot.dly_time_r_ms.clamp(5.0, 2000.0) * 0.001) * sample_rate;

        if slot.fx_type == FxType::ModulationDelay {
            self.mod_phase += (2.0 * PI * slot.cho_rate_hz.clamp(0.1, 6.0)) / sample_rate;
            if self.mod_phase > 2.0 * PI {
                self.mod_phase -= 2.0 * PI;
            }
            let mod_samp = slot.dly_tap3_factor.clamp(0.0, 1.0) * 0.003 * sample_rate;
            dl = (dl + mod_samp * self.mod_phase.sin()).max(4.0);
            dr = (dr + mod_samp * (self.mod_phase + PI * 0.5).sin()).max(4.0);
        }

        let mut tap_l = self.hi_cut_l.process(self.line_l.read_frac(dl));
        let mut tap_r = self.hi_cut_r.process(self.line_r.read_frac(dr));

        if slot.fx_type == FxType::ThreeTapDelay {
            let d_center = dl * slot.dly_tap3_factor.clamp(0.15, 0.95);
            let center_tap =
                0.5 * (self.line_l.read_frac(d_center) + self.line_r.read_frac(d_center));
            tap_l = tap_l * 0.78 + center_tap * 0.45;
            tap_r = tap_r * 0.78 + center_tap * 0.45;
        }

        let fb = slot.dly_feedback.clamp(0.0, 0.88);
        let xfb = slot.dly_cross_fb.clamp(0.0, 0.55);

        self.line_l.push(in_l + tap_l * fb + tap_r * xfb);
        self.line_r.push(in_r + tap_r * fb + tap_l * xfb);

        (tap_l, tap_r)
    }
}

/// Modulation & Pitch processor: Dimensional Chorus, Flanger, 4-stage Phaser, Tremolo/Panner, Granular Pitch Shifter.
#[derive(Debug, Clone)]
pub struct ModulationProcessor {
    line_l: DelayLine,
    line_r: DelayLine,
    pitch_buf_l: DelayLine,
    pitch_buf_r: DelayLine,
    phase: f32,
    rotary_phase_bass: f32,
    grain_phase: f32,
    fb_l: f32,
    fb_r: f32,
    ap_l: [f32; 4],
    ap_r: [f32; 4],
    rotary_lp_l: f32,
    rotary_lp_r: f32,
    mood_env: f32,
    mood_s1_l: f32,
    mood_s2_l: f32,
    mood_s1_r: f32,
    mood_s2_r: f32,
}

impl ModulationProcessor {
    const PITCH_WIN_SAMPLES: f32 = 2048.0;

    pub fn new(sample_rate: f32) -> Self {
        let max_samples = (0.08 * sample_rate) as usize + 32;
        Self {
            line_l: DelayLine::new(max_samples),
            line_r: DelayLine::new(max_samples),
            pitch_buf_l: DelayLine::new(4096),
            pitch_buf_r: DelayLine::new(4096),
            phase: 0.0,
            rotary_phase_bass: 0.0,
            grain_phase: 0.0,
            fb_l: 0.0,
            fb_r: 0.0,
            ap_l: [0.0; 4],
            ap_r: [0.0; 4],
            rotary_lp_l: 0.0,
            rotary_lp_r: 0.0,
            mood_env: 0.0,
            mood_s1_l: 0.0,
            mood_s2_l: 0.0,
            mood_s1_r: 0.0,
            mood_s2_r: 0.0,
        }
    }

    pub fn process_stereo(
        &mut self,
        in_l: f32,
        in_r: f32,
        slot: &FxSlot,
        sample_rate: f32,
    ) -> (f32, f32) {
        let rate = slot.cho_rate_hz.clamp(0.05, 12.0);
        self.phase += (2.0 * PI * rate) / sample_rate;
        if self.phase > 2.0 * PI {
            self.phase -= 2.0 * PI;
        }
        let mix = slot.cho_mix.clamp(0.0, 1.0);
        let depth = slot.cho_depth.clamp(0.0, 1.0);

        match slot.fx_type {
            FxType::VintageChorus => {
                self.line_l.push(in_l);
                self.line_r.push(in_r);
                let depth_ms = depth * 8.0;
                let mod_l = 11.0 + depth_ms * self.phase.sin();
                let mod_r = 11.0 + depth_ms * (self.phase + PI * 0.5).sin();
                let wet_l = self.line_l.read_frac(mod_l * 0.001 * sample_rate);
                let wet_r = self.line_r.read_frac(mod_r * 0.001 * sample_rate);
                (
                    in_l * (1.0 - mix) + wet_l * mix,
                    in_r * (1.0 - mix) + wet_r * mix,
                )
            }
            FxType::StereoFlanger => {
                let fb = slot.mod_feedback.clamp(-0.85, 0.85);
                self.line_l.push(in_l + self.fb_l * fb);
                self.line_r.push(in_r + self.fb_r * fb);
                let sweep_ms = 0.6 + depth * 6.5 * (0.5 + 0.5 * self.phase.sin());
                let sweep_r_ms = 0.6 + depth * 6.5 * (0.5 + 0.5 * (self.phase + PI * 0.4).sin());
                let wet_l = self.line_l.read_frac(sweep_ms * 0.001 * sample_rate);
                let wet_r = self.line_r.read_frac(sweep_r_ms * 0.001 * sample_rate);
                self.fb_l = wet_l;
                self.fb_r = wet_r;
                (
                    in_l * (1.0 - mix * 0.5) + wet_l * (mix * 0.5),
                    in_r * (1.0 - mix * 0.5) + wet_r * (mix * 0.5),
                )
            }
            FxType::StereoPhaser => {
                let res = slot.mod_feedback.clamp(0.0, 0.82);
                let lfo_l = 0.5 + 0.5 * self.phase.sin();
                let lfo_r = 0.5 + 0.5 * (self.phase + PI * 0.5).sin();
                let min_hz = 220.0;
                let max_hz = slot.mod_tone_hz.clamp(800.0, 6000.0);
                let fc_l = min_hz + (max_hz - min_hz) * depth * lfo_l;
                let fc_r = min_hz + (max_hz - min_hz) * depth * lfo_r;
                let a_l = ((PI * fc_l / sample_rate).tan() - 1.0)
                    / ((PI * fc_l / sample_rate).tan() + 1.0);
                let a_r = ((PI * fc_r / sample_rate).tan() - 1.0)
                    / ((PI * fc_r / sample_rate).tan() + 1.0);

                let mut y_l = in_l + self.fb_l * res;
                let mut y_r = in_r + self.fb_r * res;
                for st in 0..4 {
                    let out_l = -a_l * y_l + self.ap_l[st];
                    self.ap_l[st] = y_l + a_l * out_l;
                    y_l = out_l;

                    let out_r = -a_r * y_r + self.ap_r[st];
                    self.ap_r[st] = y_r + a_r * out_r;
                    y_r = out_r;
                }
                self.fb_l = y_l;
                self.fb_r = y_r;
                (
                    in_l * (1.0 - mix * 0.5) + y_l * (mix * 0.5),
                    in_r * (1.0 - mix * 0.5) + y_r * (mix * 0.5),
                )
            }
            FxType::TremoloPanner => {
                let pan_spread = slot.mod_feedback.clamp(0.0, 1.0) * PI;
                let mod_l = 1.0 - depth * (0.5 + 0.5 * self.phase.sin());
                let mod_r = 1.0 - depth * (0.5 + 0.5 * (self.phase + pan_spread).sin());
                let wet_l = in_l * mod_l;
                let wet_r = in_r * mod_r;
                (
                    in_l * (1.0 - mix) + wet_l * mix,
                    in_r * (1.0 - mix) + wet_r * mix,
                )
            }
            FxType::StereoPitch => {
                self.pitch_buf_l.push(in_l);
                self.pitch_buf_r.push(in_r);

                let ratio_l =
                    2.0_f32.powf((slot.pitch_semitones + slot.pitch_cents / 100.0) / 12.0);
                let ratio_r =
                    2.0_f32.powf((slot.pitch_semitones - slot.pitch_cents / 100.0) / 12.0);
                // Average rate advance drives dual overlap-add grains cleanly
                let step = (1.0 - (ratio_l + ratio_r) * 0.5) / Self::PITCH_WIN_SAMPLES;
                self.grain_phase = (self.grain_phase + step).rem_euclid(1.0);

                let p0 = self.grain_phase;
                let p1 = (self.grain_phase + 0.5).rem_euclid(1.0);
                let w0 = 0.5 - 0.5 * (2.0 * PI * p0).cos();
                let w1 = 0.5 - 0.5 * (2.0 * PI * p1).cos();

                let wet_l = self.pitch_buf_l.read_frac(4.0 + p0 * Self::PITCH_WIN_SAMPLES) * w0
                    + self.pitch_buf_l.read_frac(4.0 + p1 * Self::PITCH_WIN_SAMPLES) * w1;
                let wet_r = self.pitch_buf_r.read_frac(4.0 + p0 * Self::PITCH_WIN_SAMPLES) * w0
                    + self.pitch_buf_r.read_frac(4.0 + p1 * Self::PITCH_WIN_SAMPLES) * w1;

                (
                    in_l * (1.0 - mix) + wet_l * mix,
                    in_r * (1.0 - mix) + wet_r * mix,
                )
            }
            FxType::RotarySpeaker => {
                // Leslie rotary cabinet: 800 Hz crossover between slow bass drum & fast treble horn
                let lp_a = (-2.0 * PI * 800.0 / sample_rate).exp();
                self.rotary_lp_l = (1.0 - lp_a) * in_l + lp_a * self.rotary_lp_l;
                self.rotary_lp_r = (1.0 - lp_a) * in_r + lp_a * self.rotary_lp_r;
                let lo_m = (self.rotary_lp_l + self.rotary_lp_r) * 0.5;
                let hi_m = ((in_l - self.rotary_lp_l) + (in_r - self.rotary_lp_r)) * 0.5;

                // Horn rotates faster than bass drum (factor ~0.72)
                self.rotary_phase_bass += (2.0 * PI * rate * 0.72) / sample_rate;
                if self.rotary_phase_bass > 2.0 * PI {
                    self.rotary_phase_bass -= 2.0 * PI;
                }

                // Micro Doppler delay modulation for horn
                self.line_l.push(hi_m);
                let dop_l = (1.8 + depth * 1.4 * self.phase.sin()) * 0.001 * sample_rate;
                let dop_r = (1.8 + depth * 1.4 * (self.phase + PI).sin()) * 0.001 * sample_rate;
                let horn_d_l = self.line_l.read_frac(dop_l);
                let horn_d_r = self.line_l.read_frac(dop_r);

                let horn_pan_l = 0.65 + 0.35 * depth * self.phase.sin();
                let horn_pan_r = 0.65 + 0.35 * depth * (self.phase + PI * 0.75).sin();
                let drum_pan_l = 0.72 + 0.28 * depth * self.rotary_phase_bass.sin();
                let drum_pan_r = 0.72 + 0.28 * depth * (self.rotary_phase_bass + PI * 0.65).sin();

                let drv = 1.0 + slot.dyn_extra.clamp(0.0, 1.0) * 2.5;
                let wet_l = ((lo_m * drum_pan_l + horn_d_l * horn_pan_l) * drv).tanh() / drv.sqrt();
                let wet_r = ((lo_m * drum_pan_r + horn_d_r * horn_pan_r) * drv).tanh() / drv.sqrt();
                (
                    in_l * (1.0 - mix) + wet_l * mix,
                    in_r * (1.0 - mix) + wet_r * mix,
                )
            }
            FxType::MoodFilter => {
                // Resonant 2-stage lowpass VCF modulated by LFO + envelope follower
                let rect = in_l.abs().max(in_r.abs());
                self.mood_env = self.mood_env * 0.996 + rect * 0.004;

                let base_hz = slot.mod_tone_hz.clamp(80.0, 12000.0);
                let lfo = 0.5 + 0.5 * self.phase.sin();
                let mod_oct = depth * (lfo - 0.5) * 3.0 + slot.dyn_extra.clamp(0.0, 1.0) * self.mood_env * 8.0;
                let fc = (base_hz * 2.0_f32.powf(mod_oct)).clamp(60.0, 16000.0);
                let g = (PI * fc / sample_rate).min(0.62);
                let res = slot.mod_feedback.clamp(0.0, 0.85) * 1.45;

                // Stage 1 & 2 cascaded 1-pole ladder with soft-clipped resonance feedback
                let u_l = in_l - res * self.mood_s2_l.tanh();
                self.mood_s1_l += g * (u_l - self.mood_s1_l);
                self.mood_s2_l += g * (self.mood_s1_l - self.mood_s2_l);

                let u_r = in_r - res * self.mood_s2_r.tanh();
                self.mood_s1_r += g * (u_r - self.mood_s1_r);
                self.mood_s2_r += g * (self.mood_s1_r - self.mood_s2_r);

                (
                    in_l * (1.0 - mix) + self.mood_s2_l * mix,
                    in_r * (1.0 - mix) + self.mood_s2_r * mix,
                )
            }
            _ => (in_l, in_r),
        }
    }
}

/// Dual 31-band ISO Graphic Equalizer (`DualGeq31` fixed Q / `TruEq31` proportional Q).
#[derive(Debug, Clone)]
pub struct DualGeq31Processor {
    bands_l: Vec<Biquad>,
    bands_r: Vec<Biquad>,
}

impl Default for DualGeq31Processor {
    fn default() -> Self {
        Self {
            bands_l: vec![Biquad::default(); 31],
            bands_r: vec![Biquad::default(); 31],
        }
    }
}

impl DualGeq31Processor {
    pub fn process_stereo(
        &mut self,
        mut l: f32,
        mut r: f32,
        slot: &FxSlot,
        sample_rate: f32,
        proportional_q: bool,
    ) -> (f32, f32) {
        for i in 0..31 {
            let gl = slot.geq_left[i];
            if gl.abs() > 0.05 {
                let q = if proportional_q {
                    (1.8 + gl.abs() * 0.35).clamp(1.8, 6.5)
                } else {
                    4.3
                };
                self.bands_l[i].update(EqMode::PEQ, ISO_31_BANDS_HZ[i], gl, q, sample_rate);
                l = self.bands_l[i].process(l);
            } else {
                self.bands_l[i].reset();
            }
            let gr = if slot.geq_stereo_link {
                slot.geq_left[i]
            } else {
                slot.geq_right[i]
            };
            if gr.abs() > 0.05 {
                let q = if proportional_q {
                    (1.8 + gr.abs() * 0.35).clamp(1.8, 6.5)
                } else {
                    4.3
                };
                self.bands_r[i].update(EqMode::PEQ, ISO_31_BANDS_HZ[i], gr, q, sample_rate);
                r = self.bands_r[i].process(r);
            } else {
                self.bands_r[i].reset();
            }
        }
        (l, r)
    }
}

/// Stereo Dynamics rack processor: Ultimo (1176), Leisure (LA-2A), FairComp (670), Combinator (5-band), Precision Limiter, DeEsser.
#[derive(Debug, Clone)]
pub struct DynamicsFxProcessor {
    gr_db: f32,
    band_gr_db: [f32; 5],
    // 4 cascading 1-pole crossover lowpass states per channel for 5-band Combinator
    lp_l: [f32; 4],
    lp_r: [f32; 4],
    // DeEsser detector & dynamic cut filter
    deess_bp_l: Biquad,
    deess_bp_r: Biquad,
    deess_shelf_l: Biquad,
    deess_shelf_r: Biquad,
    pub last_gr_db: f32,
    pub last_band_gr_db: [f32; 5],
}

impl Default for DynamicsFxProcessor {
    fn default() -> Self {
        Self {
            gr_db: 0.0,
            band_gr_db: [0.0; 5],
            lp_l: [0.0; 4],
            lp_r: [0.0; 4],
            deess_bp_l: Biquad::default(),
            deess_bp_r: Biquad::default(),
            deess_shelf_l: Biquad::default(),
            deess_shelf_r: Biquad::default(),
            last_gr_db: 0.0,
            last_band_gr_db: [0.0; 5],
        }
    }
}

impl DynamicsFxProcessor {
    pub fn process_stereo(
        &mut self,
        in_l: f32,
        in_r: f32,
        slot: &FxSlot,
        sample_rate: f32,
    ) -> (f32, f32) {
        self.last_band_gr_db = [0.0; 5];

        match slot.fx_type {
            FxType::Combinator => self.process_combinator(in_l, in_r, slot, sample_rate),
            FxType::DeEsser => self.process_deesser(in_l, in_r, slot, sample_rate),
            _ => {
                let in_gain = db_to_linear(slot.dyn_input_db);
                let xl = in_l * in_gain;
                let xr = in_r * in_gain;
                let peak_db = linear_to_db(xl.abs().max(xr.abs()));

                let (ratio, att_ms, rel_ms, sat) = match slot.fx_type {
                    FxType::PrecisionLimiter => (60.0, 0.15, 45.0, 0.0),
                    FxType::LeisureComp => {
                        let r = if slot.dyn_knee_or_bias >= 0.5 { 15.0 } else { 3.5 };
                        (r, 10.0, 120.0 + slot.dyn_release * 450.0, 0.08)
                    }
                    FxType::FairComp => {
                        let over_est = (peak_db - slot.dyn_threshold_db).max(0.0);
                        let vari_ratio = (2.0 + over_est * 0.35 + slot.dyn_ratio * 0.25).clamp(2.0, 20.0);
                        let tc = 35.0 + slot.dyn_release * 350.0;
                        (vari_ratio, (0.2 + slot.dyn_attack * 2.0), tc, 0.15)
                    }
                    _ => {
                        // UltimoComp (1176)
                        (
                            slot.dyn_ratio.clamp(2.0, 100.0),
                            (0.04 + (1.0 - slot.dyn_attack.clamp(0.0, 1.0)) * 0.8),
                            (30.0 + (1.0 - slot.dyn_release.clamp(0.0, 1.0)) * 600.0),
                            0.10,
                        )
                    }
                };

                let over = peak_db - slot.dyn_threshold_db;
                let target_gr = if over > 0.0 {
                    over * (1.0 - 1.0 / ratio)
                } else {
                    0.0
                };

                let coeff = if target_gr > self.gr_db {
                    (-1.0 / (att_ms * 0.001 * sample_rate)).exp()
                } else {
                    (-1.0 / (rel_ms * 0.001 * sample_rate)).exp()
                };
                self.gr_db = coeff * self.gr_db + (1.0 - coeff) * target_gr;
                self.last_gr_db = self.gr_db;

                let gain = db_to_linear(-self.gr_db + slot.dyn_output_db);
                let mut yl = xl * gain;
                let mut yr = xr * gain;

                if sat > 0.0 {
                    yl = yl * (1.0 - sat) + (yl * 1.4).tanh() * sat;
                    yr = yr * (1.0 - sat) + (yr * 1.4).tanh() * sat;
                }
                if slot.fx_type == FxType::PrecisionLimiter {
                    let ceil = db_to_linear(slot.dyn_output_db.min(0.0));
                    yl = yl.clamp(-ceil, ceil);
                    yr = yr.clamp(-ceil, ceil);
                }

                let mix = slot.fx_mix.clamp(0.0, 1.0);
                (
                    in_l * (1.0 - mix) + yl * mix,
                    in_r * (1.0 - mix) + yr * mix,
                )
            }
        }
    }

    fn process_combinator(
        &mut self,
        in_l: f32,
        in_r: f32,
        slot: &FxSlot,
        sample_rate: f32,
    ) -> (f32, f32) {
        const XOVER_HZ: [f32; 4] = [120.0, 500.0, 2000.0, 8000.0];
        let mut bands_l = [0.0_f32; 5];
        let mut bands_r = [0.0_f32; 5];

        let mut prev_l = in_l;
        let mut prev_r = in_r;
        for i in 0..4 {
            let a = (-2.0 * PI * XOVER_HZ[i] / sample_rate).exp();
            self.lp_l[i] = (1.0 - a) * in_l + a * self.lp_l[i];
            self.lp_r[i] = (1.0 - a) * in_r + a * self.lp_r[i];
            if i == 0 {
                bands_l[0] = self.lp_l[0];
                bands_r[0] = self.lp_r[0];
            } else {
                bands_l[i] = self.lp_l[i] - self.lp_l[i - 1];
                bands_r[i] = self.lp_r[i] - self.lp_r[i - 1];
            }
            prev_l = in_l - self.lp_l[i];
            prev_r = in_r - self.lp_r[i];
        }
        bands_l[4] = prev_l;
        bands_r[4] = prev_r;

        let att_coeff = (-1.0 / ((0.5 + slot.dyn_attack * 20.0) * 0.001 * sample_rate)).exp();
        let rel_coeff = (-1.0 / ((40.0 + slot.dyn_release * 250.0) * 0.001 * sample_rate)).exp();
        let ratio = slot.dyn_ratio.clamp(1.2, 12.0);
        let tilt = (slot.dyn_knee_or_bias - 0.5) * 6.0; // spectral balance tilt dB

        let mut sum_l = 0.0_f32;
        let mut sum_r = 0.0_f32;
        let mut max_gr = 0.0_f32;
        let in_gain = db_to_linear(slot.dyn_input_db);

        for b in 0..5 {
            let bl = bands_l[b] * in_gain;
            let br = bands_r[b] * in_gain;
            let db = linear_to_db(bl.abs().max(br.abs()));
            let band_thresh = slot.dyn_threshold_db - (b as f32 - 2.0) * 1.5;
            let over = db - band_thresh;
            let target_gr = if over > 0.0 {
                over * (1.0 - 1.0 / ratio)
            } else {
                0.0
            };
            let c = if target_gr > self.band_gr_db[b] {
                att_coeff
            } else {
                rel_coeff
            };
            self.band_gr_db[b] = c * self.band_gr_db[b] + (1.0 - c) * target_gr;
            self.last_band_gr_db[b] = self.band_gr_db[b];
            max_gr = max_gr.max(self.band_gr_db[b]);

            let band_tilt_db = (b as f32 - 2.0) * 0.5 * tilt;
            let g = db_to_linear(-self.band_gr_db[b] + band_tilt_db + slot.dyn_output_db);
            sum_l += bl * g;
            sum_r += br * g;
        }

        self.last_gr_db = max_gr;
        let mix = slot.fx_mix.clamp(0.0, 1.0);
        (
            in_l * (1.0 - mix) + sum_l * mix,
            in_r * (1.0 - mix) + sum_r * mix,
        )
    }

    fn process_deesser(
        &mut self,
        in_l: f32,
        in_r: f32,
        slot: &FxSlot,
        sample_rate: f32,
    ) -> (f32, f32) {
        let freq = slot.mod_tone_hz.clamp(2200.0, 11000.0);
        self.deess_bp_l.update(EqMode::PEQ, freq, 10.0, 2.5, sample_rate);
        self.deess_bp_r.update(EqMode::PEQ, freq, 10.0, 2.5, sample_rate);

        let sc_l = self.deess_bp_l.process(in_l) - in_l;
        let sc_r = self.deess_bp_r.process(in_r) - in_r;
        let sib_db = linear_to_db(sc_l.abs().max(sc_r.abs()));
        let over = sib_db - slot.dyn_threshold_db;
        let max_cut = slot.dyn_ratio.clamp(1.0, 18.0);
        let target_gr = if over > 0.0 {
            (over * 0.85).min(max_cut)
        } else {
            0.0
        };
        let coeff = if target_gr > self.gr_db { 0.85 } else { 0.992 };
        self.gr_db = coeff * self.gr_db + (1.0 - coeff) * target_gr;
        self.last_gr_db = self.gr_db;

        let cut_db = -self.gr_db;
        self.deess_shelf_l.update(EqMode::HShv, freq * 0.8, cut_db, 0.707, sample_rate);
        self.deess_shelf_r.update(EqMode::HShv, freq * 0.8, cut_db, 0.707, sample_rate);
        (self.deess_shelf_l.process(in_l), self.deess_shelf_r.process(in_r))
    }
}

/// Enhancer / Transient / Tube / XTEC EQ / Sub / Stereo Imager FX processor.
#[derive(Debug, Clone, Default)]
pub struct EnhancerFxProcessor {
    fast_env: f32,
    slow_env: f32,
    hp_l: Biquad,
    hp_r: Biquad,
    lp_l: Biquad,
    lp_r: Biquad,
    xtec_lo_b_l: Biquad,
    xtec_lo_b_r: Biquad,
    xtec_lo_a_l: Biquad,
    xtec_lo_a_r: Biquad,
    xtec_mid_l: Biquad,
    xtec_mid_r: Biquad,
    xtec_hi_b_l: Biquad,
    xtec_hi_b_r: Biquad,
    xtec_hi_a_l: Biquad,
    xtec_hi_a_r: Biquad,
    sub_lp_l: f32,
    sub_lp_r: f32,
    prev_sign_l: bool,
    prev_sign_r: bool,
    div2_l: f32,
    div4_l: f32,
    div2_r: f32,
    div4_r: f32,
}

impl EnhancerFxProcessor {
    pub fn process_stereo(
        &mut self,
        in_l: f32,
        in_r: f32,
        slot: &FxSlot,
        sample_rate: f32,
    ) -> (f32, f32) {
        let mix = slot.fx_mix.clamp(0.0, 1.0);
        match slot.fx_type {
            FxType::WaveDesigner => {
                let rect = in_l.abs().max(in_r.abs());
                self.fast_env = self.fast_env * 0.96 + rect * 0.04;
                self.slow_env = self.slow_env * 0.9992 + rect * 0.0008;
                let diff = self.fast_env - self.slow_env;
                let atk_amt = (slot.dyn_extra - 0.5) * 2.0; // -1..+1
                let sus_amt = (slot.dyn_knee_or_bias - 0.5) * 2.0;
                let mut gain_db = 0.0_f32;
                if diff > 0.002 {
                    gain_db += atk_amt * (diff * 45.0).min(12.0);
                } else {
                    gain_db += sus_amt * ((-diff).max(0.0) * 35.0).min(10.0);
                }
                let g = db_to_linear(gain_db + slot.dyn_output_db);
                (
                    in_l * (1.0 - mix) + (in_l * g) * mix,
                    in_r * (1.0 - mix) + (in_r * g) * mix,
                )
            }
            FxType::StereoExciter => {
                let hz = slot.mod_tone_hz.clamp(1200.0, 10000.0);
                self.hp_l.update(EqMode::LCut, hz, 0.0, 0.707, sample_rate);
                self.hp_r.update(EqMode::LCut, hz, 0.0, 0.707, sample_rate);
                let drive = 1.0 + slot.dyn_extra.clamp(0.0, 1.0) * 6.0;
                let hl = self.hp_l.process(in_l);
                let hr = self.hp_r.process(in_r);
                let exc_l = ((hl * drive + 0.12 * hl * hl).tanh() - hl) * 0.45;
                let exc_r = ((hr * drive + 0.12 * hr * hr).tanh() - hr) * 0.45;
                (in_l + exc_l * mix, in_r + exc_r * mix)
            }
            FxType::TubeStage => {
                let drive = 1.0 + slot.dyn_extra.clamp(0.0, 1.0) * 8.0;
                let bias = (slot.dyn_knee_or_bias - 0.5) * 0.35;
                let tone = slot.mod_tone_hz.clamp(1200.0, 16000.0);
                self.lp_l.update(EqMode::HCut, tone, 0.0, 0.707, sample_rate);
                self.lp_r.update(EqMode::HCut, tone, 0.0, 0.707, sample_rate);
                let out_gain = db_to_linear(slot.dyn_output_db);
                let sat_l = self.lp_l.process((in_l * drive + bias).tanh() - bias.tanh()) * out_gain / drive.sqrt();
                let sat_r = self.lp_r.process((in_r * drive + bias).tanh() - bias.tanh()) * out_gain / drive.sqrt();
                (
                    in_l * (1.0 - mix) + sat_l * mix,
                    in_r * (1.0 - mix) + sat_r * mix,
                )
            }
            FxType::SubOctaver => {
                let lp_a = (-2.0 * PI * 140.0 / sample_rate).exp();
                self.sub_lp_l = (1.0 - lp_a) * in_l + lp_a * self.sub_lp_l;
                self.sub_lp_r = (1.0 - lp_a) * in_r + lp_a * self.sub_lp_r;

                let s_l = self.sub_lp_l >= 0.0;
                if s_l && !self.prev_sign_l {
                    self.div2_l = if self.div2_l > 0.0 { -1.0 } else { 1.0 };
                    if self.div2_l > 0.0 {
                        self.div4_l = if self.div4_l > 0.0 { -1.0 } else { 1.0 };
                    }
                }
                self.prev_sign_l = s_l;

                let s_r = self.sub_lp_r >= 0.0;
                if s_r && !self.prev_sign_r {
                    self.div2_r = if self.div2_r > 0.0 { -1.0 } else { 1.0 };
                    if self.div2_r > 0.0 {
                        self.div4_r = if self.div4_r > 0.0 { -1.0 } else { 1.0 };
                    }
                }
                self.prev_sign_r = s_r;

                let oct1 = slot.dyn_extra.clamp(0.0, 1.0);
                let oct2 = slot.dyn_knee_or_bias.clamp(0.0, 1.0);
                let sub_l = self.sub_lp_l.abs() * (self.div2_l * oct1 + self.div4_l * oct2 * 0.7);
                let sub_r = self.sub_lp_r.abs() * (self.div2_r * oct1 + self.div4_r * oct2 * 0.7);
                let dry = mix;
                (in_l * dry + sub_l, in_r * dry + sub_r)
            }
            FxType::StereoImager => {
                let mid = (in_l + in_r) * 0.5;
                let side = (in_l - in_r) * 0.5;
                let width = slot.dyn_extra.clamp(0.0, 1.0) * 2.0; // 0..200%
                let bal = (slot.dyn_knee_or_bias - 0.5) * 2.0; // -1..+1
                let g = db_to_linear(slot.dyn_output_db);
                let out_l = (mid + side * width) * (1.0 - bal.max(0.0) * 0.5) * g;
                let out_r = (mid - side * width) * (1.0 + bal.min(0.0) * 0.5) * g;
                (out_l, out_r)
            }
            FxType::XtecEq1 => {
                // Pultec EQP-1A: Low Shelf Boost + slightly higher Low Shelf Atten ("Pultec trick") + High Peak Boost + High Shelf Atten
                let low_f = slot.rev_low_cut_hz.clamp(20.0, 120.0);
                let low_boost = slot.dyn_input_db.clamp(0.0, 12.0);
                let low_atten = -slot.dyn_extra.clamp(0.0, 1.0) * 12.0;
                let high_f = slot.mod_tone_hz.clamp(3000.0, 16000.0);
                let high_boost = slot.dyn_output_db.clamp(0.0, 12.0);
                let high_atten = -slot.dyn_knee_or_bias.clamp(0.0, 1.0) * 12.0;
                let bw_q = (0.5 + (1.0 - slot.dyn_attack.clamp(0.0, 1.0)) * 2.2).clamp(0.5, 2.7);

                self.xtec_lo_b_l.update(EqMode::LShv, low_f, low_boost, 0.707, sample_rate);
                self.xtec_lo_b_r.update(EqMode::LShv, low_f, low_boost, 0.707, sample_rate);
                self.xtec_lo_a_l.update(EqMode::LShv, low_f * 1.65, low_atten, 0.707, sample_rate);
                self.xtec_lo_a_r.update(EqMode::LShv, low_f * 1.65, low_atten, 0.707, sample_rate);
                self.xtec_hi_b_l.update(EqMode::PEQ, high_f, high_boost, bw_q, sample_rate);
                self.xtec_hi_b_r.update(EqMode::PEQ, high_f, high_boost, bw_q, sample_rate);
                self.xtec_hi_a_l.update(EqMode::HShv, 10000.0, high_atten, 0.707, sample_rate);
                self.xtec_hi_a_r.update(EqMode::HShv, 10000.0, high_atten, 0.707, sample_rate);

                let yl = self.xtec_hi_a_l.process(
                    self.xtec_hi_b_l.process(self.xtec_lo_a_l.process(self.xtec_lo_b_l.process(in_l))),
                );
                let yr = self.xtec_hi_a_r.process(
                    self.xtec_hi_b_r.process(self.xtec_lo_a_r.process(self.xtec_lo_b_r.process(in_r))),
                );
                // Subtle tube output stage warmth
                ((yl * 1.08).tanh() / 1.05, (yr * 1.08).tanh() / 1.05)
            }
            FxType::XtecEq5 => {
                // Pultec MEQ-5 passive midrange EQ: Low Peak + Mid Dip + High Peak
                let lo_f = slot.rev_low_cut_hz.clamp(200.0, 1000.0);
                let lo_g = slot.dyn_input_db.clamp(0.0, 10.0);
                let mid_f = slot.mod_tone_hz.clamp(200.0, 7000.0);
                let mid_g = slot.dyn_threshold_db.clamp(-10.0, 0.0);
                let hi_f = slot.rev_damp_hz.clamp(1500.0, 5000.0);
                let hi_g = slot.dyn_output_db.clamp(0.0, 10.0);

                self.xtec_lo_b_l.update(EqMode::PEQ, lo_f, lo_g, 0.9, sample_rate);
                self.xtec_lo_b_r.update(EqMode::PEQ, lo_f, lo_g, 0.9, sample_rate);
                self.xtec_mid_l.update(EqMode::PEQ, mid_f, mid_g, 1.1, sample_rate);
                self.xtec_mid_r.update(EqMode::PEQ, mid_f, mid_g, 1.1, sample_rate);
                self.xtec_hi_b_l.update(EqMode::PEQ, hi_f, hi_g, 0.9, sample_rate);
                self.xtec_hi_b_r.update(EqMode::PEQ, hi_f, hi_g, 0.9, sample_rate);

                let yl = self.xtec_hi_b_l.process(self.xtec_mid_l.process(self.xtec_lo_b_l.process(in_l)));
                let yr = self.xtec_hi_b_r.process(self.xtec_mid_r.process(self.xtec_lo_b_r.process(in_r)));
                ((yl * 1.06).tanh() / 1.04, (yr * 1.06).tanh() / 1.04)
            }
            _ => (in_l, in_r),
        }
    }
}

/// Per-slot FX processor instance covering all 32 FX algorithms + Bypass.
#[derive(Debug, Clone)]
pub struct FxSlotProcessor {
    reverb: ReverbProcessor,
    delay: StereoDelayProcessor,
    modulation: ModulationProcessor,
    geq: DualGeq31Processor,
    dynamics: DynamicsFxProcessor,
    enhancer: EnhancerFxProcessor,
    pub last_gr_db: f32,
    pub last_band_gr_db: [f32; 5],
}

impl FxSlotProcessor {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            reverb: ReverbProcessor::new(sample_rate),
            delay: StereoDelayProcessor::new(sample_rate),
            modulation: ModulationProcessor::new(sample_rate),
            geq: DualGeq31Processor::default(),
            dynamics: DynamicsFxProcessor::default(),
            enhancer: EnhancerFxProcessor::default(),
            last_gr_db: 0.0,
            last_band_gr_db: [0.0; 5],
        }
    }

    pub fn process_stereo(
        &mut self,
        in_l: f32,
        in_r: f32,
        slot: &FxSlot,
        sample_rate: f32,
    ) -> (f32, f32) {
        self.last_gr_db = 0.0;
        self.last_band_gr_db = [0.0; 5];

        match slot.fx_type {
            FxType::HallReverb
            | FxType::VintageReverb
            | FxType::PlateReverb
            | FxType::VintageRoom
            | FxType::Ambience
            | FxType::GatedReverb => self.reverb.process_stereo(in_l, in_r, slot, sample_rate),

            FxType::StereoDelay | FxType::ThreeTapDelay | FxType::ModulationDelay => {
                self.delay.process_stereo(in_l, in_r, slot, sample_rate)
            }

            FxType::DelayChamber => {
                let (dl, dr) = self.delay.process_stereo(in_l, in_r, slot, sample_rate);
                let (rl, rr) =
                    self.reverb
                        .process_stereo(in_l + dl * 0.55, in_r + dr * 0.55, slot, sample_rate);
                let chm = slot.fx_mix.clamp(0.0, 1.0);
                (
                    dl * (1.0 - chm * 0.65) + rl * (0.35 + chm * 0.65),
                    dr * (1.0 - chm * 0.65) + rr * (0.35 + chm * 0.65),
                )
            }

            FxType::VintageChorus
            | FxType::StereoFlanger
            | FxType::StereoPhaser
            | FxType::TremoloPanner
            | FxType::StereoPitch
            | FxType::RotarySpeaker
            | FxType::MoodFilter => {
                self.modulation.process_stereo(in_l, in_r, slot, sample_rate)
            }

            FxType::DualGeq31 => self.geq.process_stereo(in_l, in_r, slot, sample_rate, false),
            FxType::TruEq31 => self.geq.process_stereo(in_l, in_r, slot, sample_rate, true),

            FxType::UltimoComp
            | FxType::LeisureComp
            | FxType::FairComp
            | FxType::Combinator
            | FxType::PrecisionLimiter
            | FxType::DeEsser => {
                let out = self.dynamics.process_stereo(in_l, in_r, slot, sample_rate);
                self.last_gr_db = self.dynamics.last_gr_db;
                self.last_band_gr_db = self.dynamics.last_band_gr_db;
                out
            }

            FxType::XtecEq1
            | FxType::XtecEq5
            | FxType::WaveDesigner
            | FxType::StereoExciter
            | FxType::TubeStage
            | FxType::SubOctaver
            | FxType::StereoImager => self.enhancer.process_stereo(in_l, in_r, slot, sample_rate),

            FxType::Bypass => (in_l, in_r),
        }
    }
}
