use std::f32::consts::PI;

use x32_core::{
    db_to_linear, linear_to_db, EqMode, FxSlot, FxType, InsertSide, DLY_FACTOR_MULTS,
    ISO_31_BANDS_HZ,
};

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
    fdn_lo: [f32; 8],
    fdn_dc_x: [f32; 8],
    fdn_dc_y: [f32; 8],
    low_cut_l: Biquad,
    low_cut_r: Biquad,
    hi_cut_l: Biquad,
    hi_cut_r: Biquad,
    hi_shelf_l: Biquad,
    hi_shelf_r: Biquad,
    er_lp_l: f32,
    er_lp_r: f32,
    lfo_phase_a: f32,
    lfo_phase_b: f32,
    gate_env: f32,
    gate_hold_samples: usize,
    gate_gain: f32,
    rev_env_buf_l: DelayLine,
    rev_env_buf_r: DelayLine,
    rev_env_phase: f32,
    noise_state: u32,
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
        let max_er = (0.26 * sample_rate) as usize + 64;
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
            fdn_lo: [0.0; 8],
            fdn_dc_x: [0.0; 8],
            fdn_dc_y: [0.0; 8],
            low_cut_l: Biquad::default(),
            low_cut_r: Biquad::default(),
            hi_cut_l: Biquad::default(),
            hi_cut_r: Biquad::default(),
            hi_shelf_l: Biquad::default(),
            hi_shelf_r: Biquad::default(),
            er_lp_l: 0.0,
            er_lp_r: 0.0,
            lfo_phase_a: 0.0,
            lfo_phase_b: 1.1,
            gate_env: 0.0,
            gate_hold_samples: 0,
            gate_gain: 0.0,
            rev_env_buf_l: DelayLine::new((1.1 * sample_rate) as usize + 64),
            rev_env_buf_r: DelayLine::new((1.1 * sample_rate) as usize + 64),
            rev_env_phase: 0.0,
            noise_state: 0x1234_5678,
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
            .update(EqMode::LCut, slot.rev_low_cut_hz.clamp(10.0, 600.0), 0.0, 0.707, sample_rate);
        self.low_cut_r
            .update(EqMode::LCut, slot.rev_low_cut_hz.clamp(10.0, 600.0), 0.0, 0.707, sample_rate);

        let x_l = self.low_cut_l.process(in_l);
        let x_r = self.low_cut_r.process(in_r);

        let pre_samples = ((slot.rev_pre_delay_ms.clamp(0.0, 200.0) * 0.001) * sample_rate) as usize;
        self.pre_delay_l.push(x_l);
        self.pre_delay_r.push(x_r);
        let pd_l = self.pre_delay_l.read_int(pre_samples.max(1));
        let pd_r = self.pre_delay_r.read_int(pre_samples.max(1));

        let is_vroom = slot.fx_type == FxType::VintageRoom;
        let is_vrev = slot.fx_type == FxType::VintageReverb;
        let is_revrev = slot.fx_type == FxType::ReverseReverb;
        let vroom_freeze = is_vroom && slot.vroom_freeze;
        let vroom_size_norm = ((slot.vroom_size - 2.0) / 98.0).clamp(0.0, 1.0);
        let vroom_dens_norm = ((slot.vroom_density - 1.0) / 29.0).clamp(0.0, 1.0);
        let vroom_er_gain = (slot.vroom_er_level / 100.0).clamp(0.0, 1.0);
        let diff_norm = (slot.rev_diff / 100.0).clamp(0.0, 1.0);
        let dens_norm = (slot.rev_density / 100.0).clamp(0.0, 1.0);
        let tail_gain_norm = (slot.rev_tail_gain / 100.0).clamp(0.0, 1.0);

        // Topology tuning per X32 Reverb algorithm:
        // (len_scale, decay_min, decay_max, mod_max_ms, ap_fb, er_mix, tail_mix, damp_scale)
        let size = slot.rev_size.clamp(0.25, 1.35);
        let mod_depth = slot.rev_mod_depth.clamp(0.0, 1.0);
        let (len_scale, decay_min, decay_max, mod_ms, ap_fb, er_mix, tail_mix, damp_scale) =
            match slot.fx_type {
                // EMT 250: lush, rich vintage digital hall with generous pitch modulation
                FxType::VintageReverb => (
                    0.94 * (0.72 + 0.36 * size),
                    0.25,
                    6.0,
                    mod_depth * 2.1,
                    0.62,
                    0.14,
                    0.96,
                    0.90,
                ),
                // EMT 140: dense, bright steel plate with immediate build-up and high diffusion
                FxType::PlateReverb => (
                    0.80 * (0.76 + 0.30 * size),
                    0.25,
                    10.0,
                    mod_depth * 1.4,
                    0.46 + 0.30 * diff_norm,
                    0.08,
                    1.00,
                    1.10,
                ),
                // Quantec QRS (Vintage Room): Layer 1 & Layer 2 hardware controls
                FxType::VintageRoom => (
                    0.55 + 0.60 * vroom_size_norm,
                    0.10,
                    20.0,
                    mod_depth * 1.5,
                    0.35 + 0.37 * vroom_dens_norm,
                    if vroom_freeze { 0.0 } else { 0.90 * vroom_er_gain },
                    0.78,
                    0.85,
                ),
                // Ambience: natural close room reflections with soft short tail
                FxType::Ambience => (
                    0.56 * (0.68 + 0.42 * size),
                    0.20,
                    5.0,
                    mod_depth * 1.3,
                    0.36 + 0.32 * diff_norm,
                    0.65,
                    0.25 + 0.75 * tail_gain_norm,
                    0.85,
                ),
                // Gated Reverb: dense 80s drum chamber with envelope gate
                FxType::GatedReverb => (
                    0.76 * (0.72 + 0.36 * size),
                    0.15,
                    4.0,
                    0.45,
                    0.42 + 0.34 * diff_norm,
                    0.18 + 0.25 * dens_norm,
                    0.96,
                    0.95,
                ),
                // Reverse Reverb (480L): diffused chamber feeding a rising reverse-envelope buffer
                FxType::ReverseReverb => (
                    0.82 * (0.74 + 0.30 * size),
                    0.15,
                    1.2,
                    0.55,
                    0.45 + 0.32 * diff_norm,
                    0.14,
                    1.00,
                    0.95,
                ),
                // Hall Reverb / Combo Chambers: spacious concert hall
                _ => (
                    1.02 * (0.74 + 0.36 * size),
                    0.25,
                    10.0,
                    mod_depth * 1.8,
                    0.40 + 0.32 * diff_norm,
                    0.18,
                    0.96,
                    0.95,
                ),
            };

        // Early Reflections (essential for warm, realistic Vintage Room & Ambience)
        self.er_line_l.push(pd_l);
        self.er_line_r.push(pd_r);
        let ms_to_samp = sample_rate / 1000.0;
        let er_scale = if is_vroom {
            (0.60 + 0.40 * vroom_size_norm) * ms_to_samp
        } else {
            (0.65 + 0.45 * size) * ms_to_samp
        };
        let er_off_l = if is_vroom {
            slot.vroom_er_l_ms.clamp(0.0, 200.0) * ms_to_samp
        } else {
            0.0
        };
        let er_off_r = if is_vroom {
            slot.vroom_er_r_ms.clamp(0.0, 200.0) * ms_to_samp
        } else {
            0.0
        };
        let max_er_d = (self.er_line_l.buf.len() - 4) as f32;
        let mut er_l = 0.0_f32;
        let mut er_r = 0.0_f32;
        for &(ms, gain) in &Self::ER_TAPS_L {
            let d = (er_off_l + ms * er_scale).clamp(2.0, max_er_d);
            er_l += self.er_line_l.read_frac(d) * gain;
        }
        for &(ms, gain) in &Self::ER_TAPS_R {
            let d = (er_off_r + ms * er_scale).clamp(2.0, max_er_d);
            er_r += self.er_line_r.read_frac(d) * gain;
        }
        // Subtle stereo cross-reflection & warm room-wall absorption on ER
        let er_raw_l = (er_l * 0.78 + er_r * 0.22) * 0.42;
        let er_raw_r = (er_r * 0.78 + er_l * 0.22) * 0.42;
        let er_lp_hz = if is_vroom {
            slot.vroom_hi_cut_hz.clamp(10_000.0, 20_000.0).min(12_000.0)
        } else {
            (slot.rev_damp_hz * damp_scale * 1.15).clamp(1200.0, 16000.0)
        };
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
        const EMT_DECAY_S: [f32; 16] = [
            0.4, 0.6, 0.8, 1.0, 1.2, 1.5, 1.8, 2.0, 2.2, 2.5, 2.8, 3.0, 3.3, 3.6, 4.0, 4.5,
        ];
        let decay = if is_vrev {
            EMT_DECAY_S[(slot.vrev_decay_idx as usize).min(15)]
        } else {
            slot.rev_decay_s.clamp(decay_min, decay_max)
        };
        const LO_MULTS: [f32; 4] = [0.5, 1.0, 1.5, 2.0];
        const HI_MULTS: [f32; 4] = [0.25, 0.33, 0.5, 1.0];
        let lo_mult = if is_vroom {
            LO_MULTS[(slot.vroom_lo_mult_idx as usize).min(3)]
        } else if is_vrev {
            LO_MULTS[(slot.vrev_lo_mult_idx as usize).min(3)]
        } else {
            slot.rev_bass_mult.clamp(0.25, 4.0)
        };
        let hi_mult = if is_vroom {
            HI_MULTS[(slot.vroom_hi_mult_idx as usize).min(3)]
        } else if is_vrev {
            HI_MULTS[(slot.vrev_hi_mult_idx as usize).min(3)]
        } else {
            1.0
        };
        let damp_hz = if is_vroom || is_vrev {
            (2200.0 + hi_mult * 11_800.0).clamp(1800.0, 14_000.0)
        } else {
            (slot.rev_damp_hz * damp_scale).clamp(600.0, 18000.0)
        };
        let damp_coeff = (-2.0 * PI * damp_hz / sample_rate).exp();
        let xover_hz = if is_vroom || is_vrev {
            300.0
        } else {
            slot.rev_xover_hz.clamp(50.0, 500.0)
        };
        let lo_xover_coeff = (-2.0 * PI * xover_hz / sample_rate).exp();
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

            // Per-line RT60 feedback gain + one-pole HF damping + DC blocker
            let rt = base / sample_rate;
            if vroom_freeze {
                // Infinite sustain in Freeze mode with soft tanh limiting to prevent runaway
                let dc = tap - self.fdn_dc_x[i] + 0.995 * self.fdn_dc_y[i];
                self.fdn_dc_x[i] = tap;
                self.fdn_dc_y[i] = dc;
                damped[i] = (dc * 0.9992).tanh();
            } else if is_vroom || is_vrev || matches!(slot.fx_type, FxType::PlateReverb | FxType::HallReverb) {
                let fb_main = 10.0_f32.powf(-3.0 * rt / decay).clamp(0.10, 0.985);
                let fb_lo = 10.0_f32.powf(-3.0 * rt / (decay * lo_mult).max(0.08)).clamp(0.10, 0.985);
                self.fdn_damp[i] = tap * (1.0 - damp_coeff) + self.fdn_damp[i] * damp_coeff;
                let dc = self.fdn_damp[i] - self.fdn_dc_x[i] + 0.995 * self.fdn_dc_y[i];
                self.fdn_dc_x[i] = self.fdn_damp[i];
                self.fdn_dc_y[i] = dc;
                self.fdn_lo[i] = dc * (1.0 - lo_xover_coeff) + self.fdn_lo[i] * lo_xover_coeff;
                let hi_part = dc - self.fdn_lo[i];
                damped[i] = self.fdn_lo[i] * fb_lo + hi_part * fb_main;
            } else {
                let fb = 10.0_f32.powf(-3.0 * rt / decay).clamp(0.10, 0.96);
                self.fdn_damp[i] = tap * (1.0 - damp_coeff) + self.fdn_damp[i] * damp_coeff;
                let dc = self.fdn_damp[i] - self.fdn_dc_x[i] + 0.995 * self.fdn_dc_y[i];
                self.fdn_dc_x[i] = self.fdn_damp[i];
                self.fdn_dc_y[i] = dc;
                damped[i] = dc * fb;
            }
        }

        let mixed = Self::hadamard8(damped);
        let inj_scale = if vroom_freeze { 0.0 } else { 0.35 };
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
            self.fdn_lines[i].push(inject[i] * inj_scale + mixed[i]);
        }

        // Orthogonal L/R stereo output tap vectors (decorrelated, mono-compatible)
        // VintageReverb Rear mode switches to the alternate quadraphonic FDN tap pair
        let (tail_l, tail_r) = if is_vrev && slot.vrev_rear {
            (
                (taps[0] + taps[2] - taps[4] - taps[6] + taps[1] - taps[3] + taps[5] - taps[7])
                    * 0.32,
                (-taps[0] + taps[2] + taps[4] - taps[6] + taps[1] + taps[3] - taps[5] - taps[7])
                    * 0.32,
            )
        } else {
            (
                (taps[0] - taps[1] + taps[2] - taps[3] + taps[4] - taps[5] + taps[6] - taps[7])
                    * 0.32,
                (taps[0] + taps[1] - taps[2] - taps[3] + taps[4] + taps[5] - taps[6] - taps[7])
                    * 0.32,
            )
        };

        let mut out_l = self.er_lp_l * er_mix + tail_l * tail_mix;
        let mut out_r = self.er_lp_r * er_mix + tail_r * tail_mix;

        if is_vroom {
            let hc = slot.vroom_hi_cut_hz.clamp(10_000.0, 20_000.0);
            self.hi_cut_l.update(EqMode::HCut, hc, 0.0, 0.707, sample_rate);
            self.hi_cut_r.update(EqMode::HCut, hc, 0.0, 0.707, sample_rate);
            let lvl = db_to_linear(slot.vroom_level_db.clamp(-12.0, 12.0));
            out_l = self.hi_cut_l.process(out_l) * lvl;
            out_r = self.hi_cut_r.process(out_r) * lvl;
        } else if is_vrev {
            let hc = slot.vrev_hi_cut_hz.clamp(10_000.0, 20_000.0);
            self.hi_cut_l.update(EqMode::HCut, hc, 0.0, 0.707, sample_rate);
            self.hi_cut_r.update(EqMode::HCut, hc, 0.0, 0.707, sample_rate);
            let lvl = db_to_linear(slot.vrev_level_db.clamp(-12.0, 12.0));
            out_l = self.hi_cut_l.process(out_l) * lvl;
            out_r = self.hi_cut_r.process(out_r) * lvl;
            if slot.vrev_vintage {
                // Subtle EMT 250 early-digital vintage noise floor & warm saturation (gated off when silent)
                let env = out_l.abs().max(out_r.abs());
                if env > 1e-5 {
                    self.noise_state = self.noise_state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let n = ((self.noise_state as f32 / u32::MAX as f32) - 0.5) * 0.00025;
                    out_l = (out_l * 1.03).tanh() + n;
                    out_r = (out_r * 1.03).tanh() - n;
                }
            }
        } else {
            // Hi Cut, High Shelf (Gated/Reverse), Stereo Spread & Output Level for Hall/Plate/Ambience/Gated/Reverse
            let hc = slot.rev_hi_cut_hz.clamp(1000.0, 20_000.0);
            self.hi_cut_l.update(EqMode::HCut, hc, 0.0, 0.707, sample_rate);
            self.hi_cut_r.update(EqMode::HCut, hc, 0.0, 0.707, sample_rate);
            out_l = self.hi_cut_l.process(out_l);
            out_r = self.hi_cut_r.process(out_r);
            if matches!(slot.fx_type, FxType::GatedReverb | FxType::ReverseReverb) {
                let sf = slot.rev_hi_shelf_hz.clamp(1000.0, 16_000.0);
                let sg = slot.rev_hi_shelf_db.clamp(-12.0, 12.0);
                if sg.abs() > 0.05 {
                    self.hi_shelf_l.update(EqMode::HShv, sf, sg, 0.707, sample_rate);
                    self.hi_shelf_r.update(EqMode::HShv, sf, sg, 0.707, sample_rate);
                    out_l = self.hi_shelf_l.process(out_l);
                    out_r = self.hi_shelf_r.process(out_r);
                }
                let spread = (slot.rev_spread / 50.0).clamp(0.0, 1.0);
                let mid = (out_l + out_r) * 0.5;
                let side = (out_l - out_r) * 0.5 * (0.4 + spread * 1.1);
                out_l = mid + side;
                out_r = mid - side;
            }
            let lvl = db_to_linear(slot.rev_level_db.clamp(-12.0, 12.0));
            out_l *= lvl;
            out_r *= lvl;
        }

        if slot.fx_type == FxType::GatedReverb {
            let level = in_l.abs().max(in_r.abs());
            self.gate_env = self.gate_env * 0.992 + level * 0.008;
            let hold_s = (slot.rev_decay_s.clamp(0.14, 1.2) * 0.5 + mod_depth * 0.25).clamp(0.05, 0.9);
            let hold_len = (hold_s * sample_rate) as usize;
            if self.gate_env > 0.004 {
                self.gate_hold_samples = hold_len;
            } else if self.gate_hold_samples > 0 {
                self.gate_hold_samples -= 1;
            }
            let target_gate = if self.gate_hold_samples > 0 { 1.0 } else { 0.0 };
            let atk_c = (-1.0 / ((slot.rev_attack_ms.max(0.5)) * 0.001 * sample_rate)).exp();
            let coeff = if target_gate > self.gate_gain { atk_c } else { 0.996 };
            self.gate_gain = coeff * self.gate_gain + (1.0 - coeff) * target_gate;
            out_l *= self.gate_gain;
            out_r *= self.gate_gain;
        } else if is_revrev {
            // Reverse Reverb (480L): diffused multi-tap reverse swell reading backwards within active window
            let env_in = out_l.abs().max(out_r.abs());
            self.rev_env_buf_l.push(out_l);
            self.rev_env_buf_r.push(out_r);
            let rev_len_s = slot.rev_decay_s.clamp(0.148, 0.961);
            let rise_norm = (slot.rev_rise_ms.clamp(10.0, 500.0) / 500.0).clamp(0.1, 1.0);
            let win_samp = (rev_len_s * sample_rate).clamp(2048.0, (self.rev_env_buf_l.buf.len() - 16) as f32);
            if env_in > 1e-6 || self.gate_env > 1e-6 {
                self.gate_env = self.gate_env * 0.998 + env_in * 0.002;
                let phase_step = 1.0 / (win_samp * 0.5).max(512.0);
                self.rev_env_phase = (self.rev_env_phase + phase_step) % 1.0;
                // Layered dual reverse-envelope taps ensure immediate audible swell with zero dead gap
                let p0 = self.rev_env_phase;
                let p1 = (p0 + 0.5) % 1.0;
                let shape = |p: f32| -> f32 {
                    if p < 0.88 {
                        (p / 0.88).powf(1.2 + rise_norm * 1.8)
                    } else {
                        ((1.0 - p) / 0.12).clamp(0.0, 1.0)
                    }
                };
                let max_tap = (win_samp * 0.25).min(6000.0);
                let d0 = 4.0 + (1.0 - p0) * max_tap;
                let d1 = 4.0 + (1.0 - p1) * max_tap;
                let w0 = shape(p0);
                let w1 = shape(p1);
                let rev_l = (self.rev_env_buf_l.read_frac(d0) * w0 + self.rev_env_buf_l.read_frac(d1) * w1) * 0.95;
                let rev_r = (self.rev_env_buf_r.read_frac(d0) * w0 + self.rev_env_buf_r.read_frac(d1) * w1) * 0.95;
                // Blend subtle immediate onset with rising reverse swell for musical feel
                out_l = out_l * 0.25 + rev_l * 1.15;
                out_r = out_r * 0.25 + rev_r * 1.15;
            } else {
                out_l = 0.0;
                out_r = 0.0;
            }
        }

        (out_l, out_r)
    }
}

/// Stereo, 3-Tap, Modulation, and Combo Pattern Delay processor (up to 3000 ms).
#[derive(Debug, Clone)]
pub struct StereoDelayProcessor {
    line_l: DelayLine,
    line_r: DelayLine,
    in_lo_cut_l: Biquad,
    in_lo_cut_r: Biquad,
    in_hi_cut_l: Biquad,
    in_hi_cut_r: Biquad,
    fb_lo_cut_l: Biquad,
    fb_lo_cut_r: Biquad,
    hi_cut_l: Biquad,
    hi_cut_r: Biquad,
    mod_phase: f32,
}

impl StereoDelayProcessor {
    pub fn new(sample_rate: f32) -> Self {
        let max_samples = (3.2 * sample_rate) as usize;
        Self {
            line_l: DelayLine::new(max_samples),
            line_r: DelayLine::new(max_samples),
            in_lo_cut_l: Biquad::default(),
            in_lo_cut_r: Biquad::default(),
            in_hi_cut_l: Biquad::default(),
            in_hi_cut_r: Biquad::default(),
            fb_lo_cut_l: Biquad::default(),
            fb_lo_cut_r: Biquad::default(),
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
        let lo_c = slot.dly_lo_cut_hz.clamp(10.0, 500.0);
        let in_hc = slot.dly_hi_cut_hz.clamp(400.0, sample_rate * 0.45);
        let fb_lc = slot.dly_feed_lo_cut_hz.clamp(10.0, 500.0);
        let fb_hc = slot.dly_feed_hi_cut_hz.clamp(200.0, sample_rate * 0.45);

        self.in_lo_cut_l.update(EqMode::LCut, lo_c, 0.0, 0.707, sample_rate);
        self.in_lo_cut_r.update(EqMode::LCut, lo_c, 0.0, 0.707, sample_rate);
        self.in_hi_cut_l.update(EqMode::HCut, in_hc, 0.0, 0.707, sample_rate);
        self.in_hi_cut_r.update(EqMode::HCut, in_hc, 0.0, 0.707, sample_rate);
        self.fb_lo_cut_l.update(EqMode::LCut, fb_lc, 0.0, 0.707, sample_rate);
        self.fb_lo_cut_r.update(EqMode::LCut, fb_lc, 0.0, 0.707, sample_rate);
        self.hi_cut_l.update(EqMode::HCut, fb_hc, 0.0, 0.707, sample_rate);
        self.hi_cut_r.update(EqMode::HCut, fb_hc, 0.0, 0.707, sample_rate);

        let src_l = self.in_hi_cut_l.process(self.in_lo_cut_l.process(in_l));
        let src_r = self.in_hi_cut_r.process(self.in_lo_cut_r.process(in_r));

        let fl = DLY_FACTOR_MULTS[(slot.dly_factor_l_idx as usize).min(DLY_FACTOR_MULTS.len() - 1)];
        let fr = DLY_FACTOR_MULTS[(slot.dly_factor_r_idx as usize).min(DLY_FACTOR_MULTS.len() - 1)];
        let off_ms = slot.dly_offset_lr_ms.clamp(-100.0, 100.0);

        let is_combo = matches!(
            slot.fx_type,
            FxType::DelayChamber | FxType::DelayChorus | FxType::DelayFlanger
        );
        let base_l_ms = slot.dly_time_l_ms.clamp(5.0, 3000.0);
        let base_r_ms = if is_combo {
            // Rhythmic pattern ratio for D-Two style combo delays
            const PAT_R: [f32; 12] = [1.0, 0.75, 0.5, 0.667, 1.5, 0.333, 0.875, 1.25, 0.6, 0.4, 0.9, 1.333];
            (base_l_ms * PAT_R[(slot.dly_pattern_idx as usize).min(11)]).clamp(5.0, 3000.0)
        } else {
            slot.dly_time_r_ms.clamp(5.0, 3000.0)
        };

        let mut dl = ((base_l_ms * fl + off_ms.min(0.0).abs()).clamp(2.0, 3000.0) * 0.001) * sample_rate;
        let mut dr = ((base_r_ms * fr + off_ms.max(0.0)).clamp(2.0, 3000.0) * 0.001) * sample_rate;

        if slot.fx_type == FxType::ModulationDelay {
            self.mod_phase += (2.0 * PI * slot.cho_rate_hz.clamp(0.1, 6.0)) / sample_rate;
            if self.mod_phase > 2.0 * PI {
                self.mod_phase -= 2.0 * PI;
            }
            let mod_samp = slot.dly_tap3_factor.clamp(0.0, 1.0) * 0.003 * sample_rate;
            dl = (dl + mod_samp * self.mod_phase.sin()).max(4.0);
            dr = (dr + mod_samp * (self.mod_phase + PI * 0.5).sin()).max(4.0);
        }

        let raw_l = self.line_l.read_frac(dl);
        let raw_r = self.line_r.read_frac(dr);
        let mut fb_sig_l = self.hi_cut_l.process(self.fb_lo_cut_l.process(raw_l));
        let mut fb_sig_r = self.hi_cut_r.process(self.fb_lo_cut_r.process(raw_r));
        let mut tap_l = raw_l;
        let mut tap_r = raw_r;

        if slot.fx_type == FxType::ThreeTapDelay {
            let base_d = (base_l_ms * 0.001 * sample_rate).clamp(4.0, (self.line_l.buf.len() - 4) as f32);
            let da = (base_d * slot.dly_tap_a_factor.clamp(0.125, 2.0)).clamp(4.0, (self.line_l.buf.len() - 4) as f32);
            let db = (base_d * slot.dly_tap_b_factor.clamp(0.125, 2.0)).clamp(4.0, (self.line_l.buf.len() - 4) as f32);
            let mono_in = 0.5 * (src_l + src_r);
            let t_base = if slot.dly_mono { 0.5 * (self.line_l.read_frac(base_d) + self.line_r.read_frac(base_d)) } else { self.line_l.read_frac(base_d) };
            let t_a = 0.5 * (self.line_l.read_frac(da) + self.line_r.read_frac(da));
            let t_b = 0.5 * (self.line_l.read_frac(db) + self.line_r.read_frac(db));
            let pan_lr = |p: f32| -> (f32, f32) {
                let p = p.clamp(-1.0, 1.0);
                (((1.0 - p) * 0.5).sqrt(), ((1.0 + p) * 0.5).sqrt())
            };
            let (bl, br) = pan_lr(slot.dly_base_pan);
            let (al, ar) = pan_lr(slot.dly_tap_a_pan);
            let (cl, cr) = pan_lr(slot.dly_tap_b_pan);
            tap_l = t_base * slot.dly_base_gain * bl + t_a * slot.dly_tap_a_gain * al + t_b * slot.dly_tap_b_gain * cl;
            tap_r = t_base * slot.dly_base_gain * br + t_a * slot.dly_tap_a_gain * ar + t_b * slot.dly_tap_b_gain * cr;
            fb_sig_l = self.hi_cut_l.process(self.fb_lo_cut_l.process(if slot.dly_mono { mono_in * 0.0 + t_base } else { raw_l }));
            fb_sig_r = self.hi_cut_r.process(self.fb_lo_cut_r.process(if slot.dly_mono { t_base } else { raw_r }));
        }

        let fb_l = slot.dly_feedback.clamp(0.0, 0.92);
        let fb_r = if is_combo || slot.fx_type == FxType::ThreeTapDelay {
            fb_l
        } else {
            slot.dly_feed_r.clamp(0.0, 0.92)
        };
        let xfb = slot.dly_cross_fb.clamp(0.0, 0.65);

        match slot.dly_mode {
            // X: ping-pong cross-fed stereo delay
            1 => {
                self.line_l.push(src_l + fb_sig_r * fb_l);
                self.line_r.push(src_r + fb_sig_l * fb_r);
            }
            // M: mono-summed input, alternating stereo echo
            2 => {
                let m = 0.5 * (src_l + src_r);
                self.line_l.push(m + fb_sig_l * fb_l + fb_sig_r * xfb);
                self.line_r.push(m + fb_sig_r * fb_r + fb_sig_l * xfb);
            }
            // ST: true stereo dual delay with cross-feedback
            _ => {
                self.line_l.push(src_l + fb_sig_l * fb_l + fb_sig_r * xfb);
                self.line_r.push(src_r + fb_sig_r * fb_r + fb_sig_l * xfb);
            }
        }

        let dry = slot.dly_dry.clamp(0.0, 1.0);
        let mix = slot.fx_mix.clamp(0.0, 1.0);
        if slot.fx_type == FxType::ThreeTapDelay {
            (in_l * dry + tap_l * mix, in_r * dry + tap_r * mix)
        } else if is_combo {
            (tap_l, tap_r)
        } else {
            (in_l * dry + tap_l * mix, in_r * dry + tap_r * mix)
        }
    }
}

/// Modulation & Pitch processor: Dimensional Chorus, Flanger, up to 12-stage Phaser, Tremolo/Panner,
/// independent-L/R Granular Pitch Shifter, inertial Leslie Rotary Speaker, and 2/4-pole multi-mode Mood Filter.
#[derive(Debug, Clone)]
pub struct ModulationProcessor {
    line_l: DelayLine,
    line_r: DelayLine,
    pitch_pre_l: DelayLine,
    pitch_pre_r: DelayLine,
    pitch_buf_l: DelayLine,
    pitch_buf_r: DelayLine,
    lo_cut_l: Biquad,
    lo_cut_r: Biquad,
    hi_cut_l: Biquad,
    hi_cut_r: Biquad,
    phase: f32,
    rotary_phase_bass: f32,
    rotary_cur_speed: f32,
    grain_phase_l: f32,
    grain_phase_r: f32,
    fb_l: f32,
    fb_r: f32,
    ap_l: [f32; 12],
    ap_r: [f32; 12],
    rotary_lp_l: f32,
    rotary_lp_r: f32,
    mood_env: f32,
    mood_s1_l: f32,
    mood_s2_l: f32,
    mood_s3_l: f32,
    mood_s4_l: f32,
    mood_s1_r: f32,
    mood_s2_r: f32,
    mood_s3_r: f32,
    mood_s4_r: f32,
    rng_state: u32,
}

impl ModulationProcessor {
    const PITCH_WIN_SAMPLES: f32 = 2048.0;

    pub fn new(sample_rate: f32) -> Self {
        let max_samples = (0.09 * sample_rate) as usize + 32;
        let pre_pitch = (0.52 * sample_rate) as usize + 32;
        Self {
            line_l: DelayLine::new(max_samples),
            line_r: DelayLine::new(max_samples),
            pitch_pre_l: DelayLine::new(pre_pitch),
            pitch_pre_r: DelayLine::new(pre_pitch),
            pitch_buf_l: DelayLine::new(4096),
            pitch_buf_r: DelayLine::new(4096),
            lo_cut_l: Biquad::default(),
            lo_cut_r: Biquad::default(),
            hi_cut_l: Biquad::default(),
            hi_cut_r: Biquad::default(),
            phase: 0.0,
            rotary_phase_bass: 0.0,
            rotary_cur_speed: 0.7,
            grain_phase_l: 0.0,
            grain_phase_r: 0.0,
            fb_l: 0.0,
            fb_r: 0.0,
            ap_l: [0.0; 12],
            ap_r: [0.0; 12],
            rotary_lp_l: 0.0,
            rotary_lp_r: 0.0,
            mood_env: 0.0,
            mood_s1_l: 0.0,
            mood_s2_l: 0.0,
            mood_s3_l: 0.0,
            mood_s4_l: 0.0,
            mood_s1_r: 0.0,
            mood_s2_r: 0.0,
            mood_s3_r: 0.0,
            mood_s4_r: 0.0,
            rng_state: 0x9E37_79B9,
        }
    }

    #[inline]
    fn eval_wave(&mut self, phase: f32, wave_idx: u8) -> f32 {
        let p = phase.rem_euclid(2.0 * PI);
        let u = p / (2.0 * PI);
        match wave_idx {
            // 0: Sine
            0 => p.sin(),
            // 1: Triangle
            1 => if u < 0.5 { 4.0 * u - 1.0 } else { 3.0 - 4.0 * u },
            // 2: Saw Up
            2 => 2.0 * u - 1.0,
            // 3: Saw Down
            3 => 1.0 - 2.0 * u,
            // 4: Square
            4 => if u < 0.5 { 1.0 } else { -1.0 },
            // 5: Pulse (25%)
            5 => if u < 0.25 { 1.0 } else { -1.0 },
            // 6: Random S&H
            _ => {
                if u < 0.005 {
                    self.rng_state = self.rng_state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                }
                (self.rng_state as f32 / u32::MAX as f32) * 2.0 - 1.0
            }
        }
    }

    pub fn process_stereo(
        &mut self,
        in_l: f32,
        in_r: f32,
        slot: &FxSlot,
        sample_rate: f32,
    ) -> (f32, f32) {
        let rect = in_l.abs().max(in_r.abs());
        let env_atk = (-1.0 / (slot.mod_attack_ms.clamp(1.0, 1000.0) * 0.001 * sample_rate)).exp();
        let env_rel = (-1.0 / (slot.mod_release_ms.clamp(5.0, 2000.0) * 0.001 * sample_rate)).exp();
        let env_c = if rect > self.mood_env { env_atk } else { env_rel };
        self.mood_env = env_c * self.mood_env + (1.0 - env_c) * rect;

        let env_spd_mult = (1.0 + (slot.mod_env_spd / 100.0) * self.mood_env * 6.0).clamp(0.15, 6.0);
        let rate = (slot.cho_rate_hz.clamp(0.05, 12.0) * env_spd_mult).clamp(0.05, 18.0);
        self.phase += (2.0 * PI * rate) / sample_rate;
        if self.phase > 2.0 * PI {
            self.phase -= 2.0 * PI;
        }
        let mix = slot.cho_mix.clamp(0.0, 1.0);
        let depth = slot.cho_depth.clamp(0.0, 1.0);
        let phase_off = slot.mod_phase_deg.clamp(0.0, 180.0).to_radians();

        let is_chorus = matches!(
            slot.fx_type,
            FxType::VintageChorus | FxType::ChorusChamber | FxType::DelayChorus
        );
        let is_flanger = matches!(
            slot.fx_type,
            FxType::StereoFlanger | FxType::FlangerChamber | FxType::DelayFlanger
        );

        if is_chorus {
            let lc = slot.mod_lo_cut_hz.clamp(10.0, 500.0);
            let hc = slot.mod_hi_cut_hz.clamp(400.0, sample_rate * 0.45);
            self.lo_cut_l.update(EqMode::LCut, lc, 0.0, 0.707, sample_rate);
            self.lo_cut_r.update(EqMode::LCut, lc, 0.0, 0.707, sample_rate);
            self.hi_cut_l.update(EqMode::HCut, hc, 0.0, 0.707, sample_rate);
            self.hi_cut_r.update(EqMode::HCut, hc, 0.0, 0.707, sample_rate);
            let xl = self.hi_cut_l.process(self.lo_cut_l.process(in_l));
            let xr = self.hi_cut_r.process(self.lo_cut_r.process(in_r));
            self.line_l.push(xl);
            self.line_r.push(xr);
            let wl_ms = (slot.mod_width_l.clamp(0.0, 100.0) / 100.0) * 10.0 * depth.max(0.25);
            let wr_ms = (slot.mod_width_r.clamp(0.0, 100.0) / 100.0) * 10.0 * depth.max(0.25);
            let dl_ms = slot.mod_delay_l.clamp(0.5, 45.0);
            let dr_ms = slot.mod_delay_r.clamp(0.5, 45.0);
            let w_l = self.eval_wave(self.phase, slot.mod_wave_idx);
            let w_r = self.eval_wave(self.phase + phase_off, slot.mod_wave_idx);
            let wet_l = self.line_l.read_frac((dl_ms + wl_ms * (0.5 + 0.5 * w_l)).clamp(0.5, 75.0) * 0.001 * sample_rate);
            let wet_r = self.line_r.read_frac((dr_ms + wr_ms * (0.5 + 0.5 * w_r)).clamp(0.5, 75.0) * 0.001 * sample_rate);
            let spread = (slot.mod_spread / 100.0).clamp(0.0, 1.0);
            let m = 0.5 * (wet_l + wet_r);
            let s = 0.5 * (wet_l - wet_r) * (0.4 + spread * 0.9);
            let out_l = m + s;
            let out_r = m - s;
            return (in_l * (1.0 - mix) + out_l * mix, in_r * (1.0 - mix) + out_r * mix);
        }

        if is_flanger {
            let fb = slot.mod_feedback.clamp(-0.90, 0.90);
            let lc = slot.mod_lo_cut_hz.clamp(10.0, 500.0);
            let hc = slot.mod_hi_cut_hz.clamp(400.0, sample_rate * 0.45);
            self.lo_cut_l.update(EqMode::LCut, lc, 0.0, 0.707, sample_rate);
            self.lo_cut_r.update(EqMode::LCut, lc, 0.0, 0.707, sample_rate);
            self.hi_cut_l.update(EqMode::HCut, hc, 0.0, 0.707, sample_rate);
            self.hi_cut_r.update(EqMode::HCut, hc, 0.0, 0.707, sample_rate);
            let fb_l = self.hi_cut_l.process(self.lo_cut_l.process(self.fb_l));
            let fb_r = self.hi_cut_r.process(self.lo_cut_r.process(self.fb_r));
            self.line_l.push(in_l + fb_l * fb);
            self.line_r.push(in_r + fb_r * fb);
            let w_l = self.eval_wave(self.phase, slot.mod_wave_idx);
            let w_r = self.eval_wave(self.phase + phase_off, slot.mod_wave_idx);
            let sweep_l = (0.4 + slot.mod_delay_l.clamp(0.4, 20.0) * 0.4 + (slot.mod_width_l / 100.0) * 6.5 * (0.5 + 0.5 * w_l)).clamp(0.4, 40.0);
            let sweep_r = (0.4 + slot.mod_delay_r.clamp(0.4, 20.0) * 0.4 + (slot.mod_width_r / 100.0) * 6.5 * (0.5 + 0.5 * w_r)).clamp(0.4, 40.0);
            let wet_l = self.line_l.read_frac(sweep_l * 0.001 * sample_rate);
            let wet_r = self.line_r.read_frac(sweep_r * 0.001 * sample_rate);
            self.fb_l = wet_l;
            self.fb_r = wet_r;
            return (
                in_l * (1.0 - mix * 0.5) + wet_l * (mix * 0.5),
                in_r * (1.0 - mix * 0.5) + wet_r * (mix * 0.5),
            );
        }

        match slot.fx_type {
            FxType::StereoPhaser => {
                let res = slot.mod_feedback.clamp(0.0, 0.85);
                let env_oct = (slot.mod_env_mod / 100.0) * self.mood_env * 6.0;
                let w_l = 0.5 + 0.5 * self.eval_wave(self.phase, slot.mod_wave_idx);
                let w_r = 0.5 + 0.5 * self.eval_wave(self.phase + phase_off, slot.mod_wave_idx);
                let min_hz = 160.0;
                let max_hz = slot.mod_tone_hz.clamp(600.0, 8000.0);
                let fc_l = ((min_hz + (max_hz - min_hz) * depth * w_l) * 2.0_f32.powf(env_oct)).clamp(80.0, 14_000.0);
                let fc_r = ((min_hz + (max_hz - min_hz) * depth * w_r) * 2.0_f32.powf(env_oct)).clamp(80.0, 14_000.0);
                let a_l = ((PI * fc_l / sample_rate).tan() - 1.0)
                    / ((PI * fc_l / sample_rate).tan() + 1.0);
                let a_r = ((PI * fc_r / sample_rate).tan() - 1.0)
                    / ((PI * fc_r / sample_rate).tan() + 1.0);
                let stages = (slot.mod_stages as usize).clamp(2, 12);

                let mut y_l = in_l + self.fb_l * res;
                let mut y_r = in_r + self.fb_r * res;
                for st in 0..stages {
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
                let env_depth = (depth + (slot.mod_env_mod / 100.0) * self.mood_env * 2.0).clamp(0.0, 1.0);
                let w_l = 0.5 + 0.5 * self.eval_wave(self.phase, slot.mod_wave_idx);
                let w_r = 0.5 + 0.5 * self.eval_wave(self.phase + phase_off, slot.mod_wave_idx);
                let wet_l = in_l * (1.0 - env_depth * w_l);
                let wet_r = in_r * (1.0 - env_depth * w_r);
                (
                    in_l * (1.0 - mix) + wet_l * mix,
                    in_r * (1.0 - mix) + wet_r * mix,
                )
            }
            FxType::StereoPitch => {
                let lc = slot.mod_lo_cut_hz.clamp(10.0, 500.0);
                let hc = slot.mod_hi_cut_hz.clamp(400.0, sample_rate * 0.45);
                self.lo_cut_l.update(EqMode::LCut, lc, 0.0, 0.707, sample_rate);
                self.lo_cut_r.update(EqMode::LCut, lc, 0.0, 0.707, sample_rate);
                self.hi_cut_l.update(EqMode::HCut, hc, 0.0, 0.707, sample_rate);
                self.hi_cut_r.update(EqMode::HCut, hc, 0.0, 0.707, sample_rate);

                let pre_samp = (slot.pitch_delay_ms.clamp(0.0, 500.0) * 0.001 * sample_rate).max(1.0);
                self.pitch_pre_l.push(in_l);
                self.pitch_pre_r.push(in_r);
                let pl = self.pitch_pre_l.read_frac(pre_samp);
                let pr = self.pitch_pre_r.read_frac(pre_samp);
                self.pitch_buf_l.push(pl);
                self.pitch_buf_r.push(pr);

                let ratio_l = 2.0_f32.powf((slot.pitch_semitones + slot.pitch_cents / 100.0) / 12.0);
                let ratio_r = 2.0_f32.powf((slot.pitch_semitones - slot.pitch_cents / 100.0) / 12.0);
                let step_l = (1.0 - ratio_l) / Self::PITCH_WIN_SAMPLES;
                let step_r = (1.0 - ratio_r) / Self::PITCH_WIN_SAMPLES;
                self.grain_phase_l = (self.grain_phase_l + step_l).rem_euclid(1.0);
                self.grain_phase_r = (self.grain_phase_r + step_r).rem_euclid(1.0);

                let p0l = self.grain_phase_l;
                let p1l = (p0l + 0.5).rem_euclid(1.0);
                let w0l = 0.5 - 0.5 * (2.0 * PI * p0l).cos();
                let w1l = 0.5 - 0.5 * (2.0 * PI * p1l).cos();
                let raw_wl = self.pitch_buf_l.read_frac(4.0 + p0l * Self::PITCH_WIN_SAMPLES) * w0l
                    + self.pitch_buf_l.read_frac(4.0 + p1l * Self::PITCH_WIN_SAMPLES) * w1l;

                let p0r = self.grain_phase_r;
                let p1r = (p0r + 0.5).rem_euclid(1.0);
                let w0r = 0.5 - 0.5 * (2.0 * PI * p0r).cos();
                let w1r = 0.5 - 0.5 * (2.0 * PI * p1r).cos();
                let raw_wr = self.pitch_buf_r.read_frac(4.0 + p0r * Self::PITCH_WIN_SAMPLES) * w0r
                    + self.pitch_buf_r.read_frac(4.0 + p1r * Self::PITCH_WIN_SAMPLES) * w1r;

                let wet_l = self.hi_cut_l.process(self.lo_cut_l.process(raw_wl));
                let wet_r = self.hi_cut_r.process(self.lo_cut_r.process(raw_wr));

                (
                    in_l * (1.0 - mix) + wet_l * mix,
                    in_r * (1.0 - mix) + wet_r * mix,
                )
            }
            FxType::RotarySpeaker => {
                // Physical inertia ramp between STOP, LO SPEED, and HI SPEED
                let target_spd = if slot.rotary_stop {
                    0.0
                } else if slot.rotary_fast {
                    slot.rotary_hi_speed.clamp(1.5, 10.0)
                } else {
                    slot.rotary_lo_speed.clamp(0.1, 4.0)
                };
                let accel_s = 0.35 + (1.0 - (slot.rotary_accel.clamp(0.0, 100.0) / 100.0)) * 3.0;
                let ramp_c = (-1.0 / (accel_s * sample_rate)).exp();
                self.rotary_cur_speed = ramp_c * self.rotary_cur_speed + (1.0 - ramp_c) * target_spd;

                let lp_a = (-2.0 * PI * 800.0 / sample_rate).exp();
                self.rotary_lp_l = (1.0 - lp_a) * in_l + lp_a * self.rotary_lp_l;
                self.rotary_lp_r = (1.0 - lp_a) * in_r + lp_a * self.rotary_lp_r;
                let lo_m = (self.rotary_lp_l + self.rotary_lp_r) * 0.5;
                let hi_m = ((in_l - self.rotary_lp_l) + (in_r - self.rotary_lp_r)) * 0.5;

                // Overwrite phase advance with true inertial rotor speed
                self.phase += (2.0 * PI * self.rotary_cur_speed) / sample_rate;
                if self.phase > 2.0 * PI {
                    self.phase -= 2.0 * PI;
                }
                self.rotary_phase_bass += (2.0 * PI * self.rotary_cur_speed * 0.72) / sample_rate;
                if self.rotary_phase_bass > 2.0 * PI {
                    self.rotary_phase_bass -= 2.0 * PI;
                }

                let dist = (slot.rotary_distance / 100.0).clamp(0.0, 1.0);
                let bal = (slot.rotary_balance / 100.0).clamp(-1.0, 1.0);
                let horn_g = 1.0 + bal.max(0.0) * 0.5 - (-bal).max(0.0) * 0.5;
                let drum_g = 1.0 + (-bal).max(0.0) * 0.5 - bal.max(0.0) * 0.5;
                let spread = 1.0 - dist * 0.55;

                self.line_l.push(hi_m);
                let dop_l = (1.8 + depth * 1.4 * self.phase.sin()) * 0.001 * sample_rate;
                let dop_r = (1.8 + depth * 1.4 * (self.phase + PI).sin()) * 0.001 * sample_rate;
                let horn_d_l = self.line_l.read_frac(dop_l);
                let horn_d_r = self.line_l.read_frac(dop_r);

                let horn_pan_l = (0.65 + 0.35 * spread * self.phase.sin()) * horn_g;
                let horn_pan_r = (0.65 + 0.35 * spread * (self.phase + PI * 0.75).sin()) * horn_g;
                let drum_pan_l = (0.72 + 0.28 * spread * self.rotary_phase_bass.sin()) * drum_g;
                let drum_pan_r = (0.72 + 0.28 * spread * (self.rotary_phase_bass + PI * 0.65).sin()) * drum_g;

                let drv = 1.0 + slot.dyn_extra.clamp(0.0, 1.0) * 2.5;
                let wet_l = ((lo_m * drum_pan_l + horn_d_l * horn_pan_l) * drv).tanh() / drv.sqrt();
                let wet_r = ((lo_m * drum_pan_r + horn_d_r * horn_pan_r) * drv).tanh() / drv.sqrt();
                (
                    in_l * (1.0 - mix) + wet_l * mix,
                    in_r * (1.0 - mix) + wet_r * mix,
                )
            }
            FxType::MoodFilter => {
                // Resonant 2-pole or 4-pole ladder VCF with LP/HP/BP/Notch modes + 7 LFO waveforms + envelope mod + drive
                let base_hz = slot.mod_tone_hz.clamp(60.0, 14_000.0);
                let lfo = self.eval_wave(self.phase, slot.mod_wave_idx);
                let env_amt = (slot.mod_env_mod / 100.0) * 8.0 + slot.dyn_extra.clamp(0.0, 1.0) * 2.0;
                let mod_oct = depth * lfo * 2.5 + env_amt * self.mood_env;
                let fc = (base_hz * 2.0_f32.powf(mod_oct)).clamp(50.0, 16_000.0);
                let g = (PI * fc / sample_rate).min(0.62);
                let res = slot.mod_feedback.clamp(0.0, 0.90) * if slot.mod_4pole { 2.2 } else { 1.35 };
                let drv = 1.0 + slot.dyn_extra.clamp(0.0, 1.0) * 2.2;

                let u_l = (in_l * drv - res * self.mood_s4_l.tanh()).tanh();
                self.mood_s1_l += g * (u_l - self.mood_s1_l);
                self.mood_s2_l += g * (self.mood_s1_l - self.mood_s2_l);
                self.mood_s3_l += g * (self.mood_s2_l - self.mood_s3_l);
                self.mood_s4_l += g * (self.mood_s3_l - self.mood_s4_l);

                let u_r = (in_r * drv - res * self.mood_s4_r.tanh()).tanh();
                self.mood_s1_r += g * (u_r - self.mood_s1_r);
                self.mood_s2_r += g * (self.mood_s1_r - self.mood_s2_r);
                self.mood_s3_r += g * (self.mood_s2_r - self.mood_s3_r);
                self.mood_s4_r += g * (self.mood_s3_r - self.mood_s4_r);

                let (lp_l, lp_r) = if slot.mod_4pole {
                    (self.mood_s4_l, self.mood_s4_r)
                } else {
                    (self.mood_s2_l, self.mood_s2_r)
                };
                let (wet_l, wet_r) = match slot.mod_filter_mode {
                    1 => (u_l - lp_l, u_r - lp_r), // HP
                    2 => ((self.mood_s1_l - lp_l) * 1.8, (self.mood_s1_r - lp_r) * 1.8), // BP
                    3 => (lp_l + (u_l - self.mood_s1_l), lp_r + (u_r - self.mood_s1_r)), // Notch
                    _ => (lp_l, lp_r), // LP
                };
                (
                    in_l * (1.0 - mix) + wet_l * mix,
                    in_r * (1.0 - mix) + wet_r * mix,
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

/// Computes effective TruEQ per-band gains with overlapping-band compensation (X32 Manual p. 25).
pub fn trueq_compensated_gains(raw: &[f32; 31]) -> [f32; 31] {
    let mut eff = [0.0_f32; 31];
    for i in 0..31 {
        let g = raw[i];
        if g.abs() < 0.05 {
            continue;
        }
        let sign = g.signum();
        let mut overlap = 0.0_f32;
        if i >= 1 && raw[i - 1].signum() == sign {
            overlap += raw[i - 1].abs().min(g.abs()) * 0.28;
        }
        if i + 1 < 31 && raw[i + 1].signum() == sign {
            overlap += raw[i + 1].abs().min(g.abs()) * 0.28;
        }
        if i >= 2 && raw[i - 2].signum() == sign {
            overlap += raw[i - 2].abs().min(g.abs()) * 0.08;
        }
        if i + 2 < 31 && raw[i + 2].signum() == sign {
            overlap += raw[i + 2].abs().min(g.abs()) * 0.08;
        }
        eff[i] = sign * (g.abs() - overlap).max(g.abs() * 0.30);
    }
    eff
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
        let raw_r = if slot.geq_stereo_link {
            &slot.geq_left
        } else {
            &slot.geq_right
        };
        let gains_l = if proportional_q {
            trueq_compensated_gains(&slot.geq_left)
        } else {
            slot.geq_left
        };
        let gains_r = if proportional_q {
            trueq_compensated_gains(raw_r)
        } else {
            *raw_r
        };

        for i in 0..31 {
            let gl = gains_l[i];
            if gl.abs() > 0.05 {
                let q = if proportional_q {
                    (2.2 + slot.geq_left[i].abs() * 0.28).clamp(2.2, 6.2)
                } else {
                    4.3
                };
                self.bands_l[i].update(EqMode::PEQ, ISO_31_BANDS_HZ[i], gl, q, sample_rate);
                l = self.bands_l[i].process(l);
            } else {
                self.bands_l[i].reset();
            }
            let gr = gains_r[i];
            if gr.abs() > 0.05 {
                let q = if proportional_q {
                    (2.2 + raw_r[i].abs() * 0.28).clamp(2.2, 6.2)
                } else {
                    4.3
                };
                self.bands_r[i].update(EqMode::PEQ, ISO_31_BANDS_HZ[i], gr, q, sample_rate);
                r = self.bands_r[i].process(r);
            } else {
                self.bands_r[i].reset();
            }
        }
        let mg_l = db_to_linear(slot.geq_master_gain_a_db.clamp(-15.0, 15.0));
        let mg_r = db_to_linear(if slot.geq_stereo_link {
            slot.geq_master_gain_a_db
        } else {
            slot.geq_master_gain_b_db
        }.clamp(-15.0, 15.0));
        (l * mg_l, r * mg_r)
    }
}

/// Stereo Dynamics rack processor: Ultimo (1176), Leisure (LA-2A), FairComp (670), Combinator (5-band), Precision Limiter, DeEsser.
#[derive(Debug, Clone)]
pub struct DynamicsFxProcessor {
    gr_db: f32,
    gr_db_l: f32,
    gr_db_r: f32,
    auto_env: f32,
    band_gr_db: [f32; 5],
    // 4 cascading 1-pole crossover lowpass states per channel for 5-band Combinator (2 stages for 48dB/oct feel)
    lp_l: [f32; 4],
    lp_r: [f32; 4],
    lp2_l: [f32; 4],
    lp2_r: [f32; 4],
    sbc_gain_db: [f32; 5],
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
            gr_db_l: 0.0,
            gr_db_r: 0.0,
            auto_env: 0.1,
            band_gr_db: [0.0; 5],
            lp_l: [0.0; 4],
            lp_r: [0.0; 4],
            lp2_l: [0.0; 4],
            lp2_r: [0.0; 4],
            sbc_gain_db: [0.0; 5],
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
            FxType::PrecisionLimiter => {
                self.process_precision_limiter(in_l, in_r, slot, sample_rate)
            }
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
                        // Fairchild 670 Vari-Mu: Bias widens knee / softens ratio; 6 discrete Time programs
                        let bias_norm = (slot.fair_bias_pct / 100.0).clamp(0.0, 1.0);
                        let over_est = (peak_db - (slot.dyn_threshold_db - bias_norm * 4.0)).max(0.0);
                        let vari_ratio = (2.0 + over_est * (0.45 - bias_norm * 0.22)).clamp(1.8, 20.0);
                        // Program 1..6 attack/release feel
                        let tc_idx = ((slot.dyn_release.clamp(0.0, 1.0) * 5.0).round() as usize).min(5);
                        const TC_ATT_MS: [f32; 6] = [0.2, 0.2, 0.4, 0.8, 0.4, 0.2];
                        const TC_REL_MS: [f32; 6] = [300.0, 800.0, 2000.0, 5000.0, 1200.0, 2500.0];
                        (vari_ratio, TC_ATT_MS[tc_idx], TC_REL_MS[tc_idx], 0.14)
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
                let (mut yl, mut yr) = if slot.fx_type == FxType::FairComp && slot.fair_ms_mode {
                    let mid = (xl + xr) * 0.5;
                    let side = (xl - xr) * 0.5;
                    let bal_off = ((slot.fair_balance_pct - 50.0) / 50.0).clamp(-1.0, 1.0) * 0.08;
                    let m_out = mid * gain * (1.0 + bal_off);
                    let s_out = side * db_to_linear(-self.gr_db * 0.65 + slot.dyn_output_db);
                    (m_out + s_out, m_out - s_out)
                } else if slot.fx_type == FxType::FairComp {
                    let bal_off = ((slot.fair_balance_pct - 50.0) / 50.0).clamp(-1.0, 1.0) * 0.04;
                    (xl * gain * (1.0 - bal_off), xr * gain * (1.0 + bal_off))
                } else {
                    (xl * gain, xr * gain)
                };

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

    fn process_precision_limiter(
        &mut self,
        in_l: f32,
        in_r: f32,
        slot: &FxSlot,
        sample_rate: f32,
    ) -> (f32, f32) {
        // +0.5 dB hardware insert gain + Input Gain (0..+18 dB)
        let in_gain = db_to_linear(slot.lim_input_db.clamp(0.0, 18.0) + 0.5);
        // Squeeze (0..100%) adds up to +4.97 dB presence loudness matching Smaart measurements
        let sq = (slot.lim_squeeze / 100.0).clamp(0.0, 1.0);
        let squeeze_db = 4.97 * sq.powf(0.88);
        let sq_gain = db_to_linear(squeeze_db);

        let mut xl = in_l * in_gain * sq_gain;
        let mut xr = in_r * in_gain * sq_gain;
        if sq > 0.001 {
            let amt = sq * 0.14;
            xl = xl * (1.0 - amt) + (xl * 1.35).tanh() * amt;
            xr = xr * (1.0 - amt) + (xr * 1.35).tanh() * amt;
        }

        // Auto Gain: gentle ~350 ms program level riding toward -6 dBFS
        if slot.lim_auto_gain {
            let inst = xl.abs().max(xr.abs()).max(1e-4);
            let env_c = (-1.0 / (0.350 * sample_rate)).exp();
            self.auto_env = env_c * self.auto_env + (1.0 - env_c) * inst;
            let auto_db = (-6.0 - linear_to_db(self.auto_env)).clamp(-9.0, 9.0) * 0.55;
            let ag = db_to_linear(auto_db);
            xl *= ag;
            xr *= ag;
        }

        let knee = slot.lim_knee_db.clamp(0.0, 10.0);
        let att_c = (-1.0 / (slot.lim_attack_ms.clamp(0.05, 1.0) * 0.001 * sample_rate)).exp();
        let rel_c = (-1.0 / (slot.lim_release_ms.clamp(20.0, 2000.0) * 0.001 * sample_rate)).exp();

        let soft_over = |db: f32| -> f32 {
            if knee > 0.01 {
                let half_k = knee * 0.5;
                if db <= -half_k {
                    0.0
                } else if db >= half_k {
                    db
                } else {
                    let x = db + half_k;
                    (x * x) / (2.0 * knee)
                }
            } else {
                db.max(0.0)
            }
        };

        if slot.lim_stereo_link {
            let peak_db = linear_to_db(xl.abs().max(xr.abs()));
            let target_gr = soft_over(peak_db);
            let c = if target_gr > self.gr_db_l { att_c } else { rel_c };
            self.gr_db_l = c * self.gr_db_l + (1.0 - c) * target_gr;
            self.gr_db_r = self.gr_db_l;
        } else {
            let tgt_l = soft_over(linear_to_db(xl.abs()));
            let cl = if tgt_l > self.gr_db_l { att_c } else { rel_c };
            self.gr_db_l = cl * self.gr_db_l + (1.0 - cl) * tgt_l;

            let tgt_r = soft_over(linear_to_db(xr.abs()));
            let cr = if tgt_r > self.gr_db_r { att_c } else { rel_c };
            self.gr_db_r = cr * self.gr_db_r + (1.0 - cr) * tgt_r;
        }

        self.gr_db = self.gr_db_l.max(self.gr_db_r);
        self.last_gr_db = self.gr_db;

        let out_db = slot.lim_output_db.clamp(-18.0, 0.0);
        let gl = db_to_linear(-self.gr_db_l + out_db);
        let gr = db_to_linear(-self.gr_db_r + out_db);
        let ceil = db_to_linear(out_db);
        let yl = (xl * gl).clamp(-ceil, ceil);
        let yr = (xr * gr).clamp(-ceil, ceil);
        (yl, yr)
    }

    fn process_combinator(
        &mut self,
        in_l: f32,
        in_r: f32,
        slot: &FxSlot,
        sample_rate: f32,
    ) -> (f32, f32) {
        const BASE_XOVER_HZ: [f32; 4] = [120.0, 450.0, 1600.0, 6000.0];
        const RATIOS: [f32; 14] = [
            1.1, 1.2, 1.3, 1.5, 1.7, 2.0, 2.5, 3.0, 3.5, 4.0, 5.0, 7.0, 10.0, 100.0,
        ];
        let xo_scale = 2.0_f32.powf((slot.comb_xover.clamp(-50.0, 50.0) / 50.0) * 0.65);

        let mut bands_l = [0.0_f32; 5];
        let mut bands_r = [0.0_f32; 5];
        let mut prev_l = in_l;
        let mut prev_r = in_r;
        let use_steep = slot.comb_slope_48db;
        for i in 0..4 {
            let hz = (BASE_XOVER_HZ[i] * xo_scale).clamp(35.0, 16_000.0);
            let a = (-2.0 * PI * hz / sample_rate).exp();
            self.lp_l[i] = (1.0 - a) * in_l + a * self.lp_l[i];
            self.lp_r[i] = (1.0 - a) * in_r + a * self.lp_r[i];
            let (tap_l, tap_r) = if use_steep {
                self.lp2_l[i] = (1.0 - a) * self.lp_l[i] + a * self.lp2_l[i];
                self.lp2_r[i] = (1.0 - a) * self.lp_r[i] + a * self.lp2_r[i];
                (self.lp2_l[i], self.lp2_r[i])
            } else {
                (self.lp_l[i], self.lp_r[i])
            };
            if i == 0 {
                bands_l[0] = tap_l;
                bands_r[0] = tap_r;
            } else {
                let prev_tap_l = if use_steep { self.lp2_l[i - 1] } else { self.lp_l[i - 1] };
                let prev_tap_r = if use_steep { self.lp2_r[i - 1] } else { self.lp_r[i - 1] };
                bands_l[i] = tap_l - prev_tap_l;
                bands_r[i] = tap_r - prev_tap_r;
            }
            prev_l = in_l - tap_l;
            prev_r = in_r - tap_r;
        }
        bands_l[4] = prev_l;
        bands_r[4] = prev_r;

        // Attack 0..19 (0 = 1.5 ms, 19 = 0.25 ms)
        let att_ms = 1.5 - (slot.comb_attack.clamp(0.0, 19.0) / 19.0) * 1.25;
        let att_coeff = (-1.0 / (att_ms * 0.001 * sample_rate)).exp();
        let rel_ms = if slot.comb_auto_rel {
            240.0
        } else {
            slot.comb_release_ms.clamp(20.0, 3000.0)
        };
        let rel_coeff = (-1.0 / (rel_ms * 0.001 * sample_rate)).exp();
        let ratio = RATIOS[(slot.comb_ratio_idx as usize).min(13)];
        let sbc_spd = slot.comb_sbc_speed.clamp(1.0, 10.0);
        // SBC Speed 1 = ~2.6s, 10 = ~0.4s
        let sbc_time_s = 2.6 - ((sbc_spd - 1.0) / 9.0) * 2.2;
        let sbc_coeff = (-1.0 / (sbc_time_s * sample_rate)).exp();
        let sel_band = (slot.comb_band_sel as usize).min(4);

        let mut sum_l = 0.0_f32;
        let mut sum_r = 0.0_f32;
        let mut max_gr = 0.0_f32;

        for b in 0..5 {
            if slot.comb_band_solo && b != sel_band {
                self.last_band_gr_db[b] = 0.0;
                continue;
            }
            let bl = bands_l[b];
            let br = bands_r[b];
            if slot.comb_band_lock[b] {
                // Locked band bypasses compression & SBC, preserves Band Gain + global output Gain
                self.band_gr_db[b] = 0.0;
                self.sbc_gain_db[b] = 0.0;
                self.last_band_gr_db[b] = 0.0;
                let g = db_to_linear(slot.dyn_output_db.clamp(-10.0, 10.0) + slot.comb_band_gain[b].clamp(-10.0, 10.0));
                sum_l += bl * g;
                sum_r += br * g;
                continue;
            }
            let db = linear_to_db(bl.abs().max(br.abs()));
            let band_thresh = slot.dyn_threshold_db.clamp(-40.0, 0.0) + slot.comb_band_thr[b].clamp(-10.0, 10.0);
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
            let sbc_target = if slot.comb_sbc_on {
                self.band_gr_db[b].min(10.0)
            } else {
                0.0
            };
            self.sbc_gain_db[b] = sbc_coeff * self.sbc_gain_db[b] + (1.0 - sbc_coeff) * sbc_target;
            self.last_band_gr_db[b] = self.band_gr_db[b];
            max_gr = max_gr.max(self.band_gr_db[b]);

            let g = db_to_linear(
                -self.band_gr_db[b]
                    + self.sbc_gain_db[b]
                    + slot.dyn_output_db.clamp(-10.0, 10.0)
                    + slot.comb_band_gain[b].clamp(-10.0, 10.0),
            );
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
        // Independent Dual A (Left) & B (Right) sibilance suppression
        let freq_a = if slot.deess_male_a { 4600.0 } else { slot.mod_tone_hz.clamp(4500.0, 10_000.0) };
        let freq_b = if slot.deess_male_b { 4600.0 } else { slot.mod_tone_hz.clamp(4500.0, 10_000.0) };

        let out_l = if slot.fx_active {
            self.deess_bp_l.update(EqMode::PEQ, freq_a, 10.0, 2.4, sample_rate);
            let sc_l = self.deess_bp_l.process(in_l) - in_l;
            let sib_db_l = linear_to_db(sc_l.abs());
            let thr_a = -42.0 + (100.0 - slot.deess_hi_a.clamp(0.0, 100.0)) * 0.36;
            let max_cut_a = 2.0 + (slot.deess_lo_a.clamp(0.0, 100.0) / 100.0) * 16.0;
            let tgt_l = if sib_db_l > thr_a { ((sib_db_l - thr_a) * 0.9).min(max_cut_a) } else { 0.0 };
            let cl = if tgt_l > self.gr_db_l { 0.85 } else { 0.992 };
            self.gr_db_l = cl * self.gr_db_l + (1.0 - cl) * tgt_l;
            self.deess_shelf_l.update(EqMode::HShv, freq_a * 0.8, -self.gr_db_l, 0.707, sample_rate);
            self.deess_shelf_l.process(in_l)
        } else {
            self.gr_db_l = 0.0;
            in_l
        };

        let out_r = if slot.fx_active_b {
            self.deess_bp_r.update(EqMode::PEQ, freq_b, 10.0, 2.4, sample_rate);
            let sc_r = self.deess_bp_r.process(in_r) - in_r;
            let sib_db_r = linear_to_db(sc_r.abs());
            let thr_b = -42.0 + (100.0 - slot.deess_hi_b.clamp(0.0, 100.0)) * 0.36;
            let max_cut_b = 2.0 + (slot.deess_lo_b.clamp(0.0, 100.0) / 100.0) * 16.0;
            let tgt_r = if sib_db_r > thr_b { ((sib_db_r - thr_b) * 0.9).min(max_cut_b) } else { 0.0 };
            let cr = if tgt_r > self.gr_db_r { 0.85 } else { 0.992 };
            self.gr_db_r = cr * self.gr_db_r + (1.0 - cr) * tgt_r;
            self.deess_shelf_r.update(EqMode::HShv, freq_b * 0.8, -self.gr_db_r, 0.707, sample_rate);
            self.deess_shelf_r.process(in_r)
        } else {
            self.gr_db_r = 0.0;
            in_r
        };

        self.gr_db = self.gr_db_l.max(self.gr_db_r);
        self.last_gr_db = self.gr_db;
        (out_l, out_r)
    }
}

/// Enhancer / Transient / Tube / XTEC EQ / Sub / Stereo Imager FX processor.
#[derive(Debug, Clone, Default)]
pub struct EnhancerFxProcessor {
    fast_env: f32,
    slow_env: f32,
    fast_env_r: f32,
    slow_env_r: f32,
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
    sub_smooth_l: f32,
    sub_smooth_r: f32,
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
                // Independent Dual-Channel A (Left) & B (Right) SPL Transient Designer
                let atk_a = (slot.wd_attack_a / 100.0).clamp(-1.0, 1.0);
                let sus_a = (slot.wd_sustain_a / 100.0).clamp(-1.0, 1.0);
                let gain_a = db_to_linear(slot.wd_gain_a.clamp(-24.0, 24.0));
                let rect_l = in_l.abs();
                self.fast_env = self.fast_env * 0.96 + rect_l * 0.04;
                self.slow_env = self.slow_env * 0.9992 + rect_l * 0.0008;
                let diff_l = self.fast_env - self.slow_env;
                let mut db_l = 0.0_f32;
                if diff_l > 0.002 {
                    db_l += atk_a * (diff_l * 45.0).min(12.0);
                } else {
                    db_l += sus_a * ((-diff_l).max(0.0) * 35.0).min(10.0);
                }
                let out_l = in_l * db_to_linear(db_l) * gain_a;

                let atk_b = (slot.wd_attack_b / 100.0).clamp(-1.0, 1.0);
                let sus_b = (slot.wd_sustain_b / 100.0).clamp(-1.0, 1.0);
                let gain_b = db_to_linear(slot.wd_gain_b.clamp(-24.0, 24.0));
                let rect_r = in_r.abs();
                self.fast_env_r = self.fast_env_r * 0.96 + rect_r * 0.04;
                self.slow_env_r = self.slow_env_r * 0.9992 + rect_r * 0.0008;
                let diff_r = self.fast_env_r - self.slow_env_r;
                let mut db_r = 0.0_f32;
                if diff_r > 0.002 {
                    db_r += atk_b * (diff_r * 45.0).min(12.0);
                } else {
                    db_r += sus_b * ((-diff_r).max(0.0) * 35.0).min(10.0);
                }
                let out_r = in_r * db_to_linear(db_r) * gain_b;

                (out_l, out_r)
            }
            FxType::StereoExciter => {
                // Aphex Aural Exciter (Tune, Peak, Zero Fill, Timbre, Harmonics, Solo Mode, Mix)
                let tune_hz = slot.exc_tune_hz.clamp(1000.0, 10_000.0);
                let peak_q = 0.65 + (slot.exc_peak / 100.0) * 3.0;
                self.hp_l.update(EqMode::LCut, tune_hz, 0.0, peak_q, sample_rate);
                self.hp_r.update(EqMode::LCut, tune_hz, 0.0, peak_q, sample_rate);
                let drive = 1.0 + (slot.exc_harmonics.clamp(0.0, 100.0) / 100.0) * 7.0;
                let zfill = (slot.exc_zero_fill / 100.0) * 0.35;
                let timbre = (slot.exc_timbre / 50.0).clamp(-1.0, 1.0); // -1 even/warm, +1 odd/bright
                let hl = self.hp_l.process(in_l);
                let hr = self.hp_r.process(in_r);
                let shape_exc = |h: f32| -> f32 {
                    let even = (h * drive + 0.18).tanh() - 0.18_f32.tanh();
                    let odd = (h * drive * 1.4).tanh();
                    let w_odd = 0.5 + 0.4 * timbre;
                    let exc = even * (1.0 - w_odd) + odd * w_odd;
                    (exc + h * zfill) * 0.45
                };
                let exc_l = shape_exc(hl);
                let exc_r = shape_exc(hr);
                if slot.exc_solo {
                    (exc_l * (0.5 + mix), exc_r * (0.5 + mix))
                } else {
                    (in_l + exc_l * mix, in_r + exc_r * mix)
                }
            }
            FxType::SoundMaxer => {
                // Dual-channel BBE Sonic Maximizer emulation (Ch A = Left, Ch B = Right):
                // Phase-coherent warm low-shelf (Lo Contour 0..10), high-frequency clarity shelf
                // + subtle harmonic polish (Process 0..10), and independent output Gain (-12..+12 dB).
                let out_l = if slot.fx_active {
                    let lo_db = slot.maxer_lo_a.clamp(0.0, 10.0) * 1.05;
                    let hi_db = slot.maxer_proc_a.clamp(0.0, 10.0) * 1.05;
                    let g = db_to_linear(slot.maxer_gain_a.clamp(-12.0, 12.0));
                    self.xtec_lo_b_l.update(EqMode::LShv, 65.0, lo_db, 0.707, sample_rate);
                    self.xtec_hi_a_l.update(EqMode::HShv, 3200.0, hi_db, 0.707, sample_rate);
                    let shaped = self.xtec_hi_a_l.process(self.xtec_lo_b_l.process(in_l));
                    let sheen = (shaped * (1.0 + slot.maxer_proc_a.clamp(0.0, 10.0) * 0.04)).tanh();
                    (shaped * 0.90 + sheen * 0.10) * g
                } else {
                    in_l
                };
                let out_r = if slot.fx_active_b {
                    let lo_db = slot.maxer_lo_b.clamp(0.0, 10.0) * 1.05;
                    let hi_db = slot.maxer_proc_b.clamp(0.0, 10.0) * 1.05;
                    let g = db_to_linear(slot.maxer_gain_b.clamp(-12.0, 12.0));
                    self.xtec_lo_b_r.update(EqMode::LShv, 65.0, lo_db, 0.707, sample_rate);
                    self.xtec_hi_a_r.update(EqMode::HShv, 3200.0, hi_db, 0.707, sample_rate);
                    let shaped = self.xtec_hi_a_r.process(self.xtec_lo_b_r.process(in_r));
                    let sheen = (shaped * (1.0 + slot.maxer_proc_b.clamp(0.0, 10.0) * 0.04)).tanh();
                    (shaped * 0.90 + sheen * 0.10) * g
                } else {
                    in_r
                };
                (out_l, out_r)
            }
            FxType::TubeStage => {
                // Layer 1: Low Cut HPF (20..200 Hz), Drive / Even / Odd harmonics, High Cut LPF (4..20 kHz), Post Gain
                // Layer 2: Low Shelf EQ (50..400 Hz, -12..+12 dB), High Shelf EQ (1..10 kHz, -12..+12 dB)
                let lo_cut = slot.tube_lo_cut_hz.clamp(20.0, 200.0);
                let hi_cut = slot.tube_hi_cut_hz.clamp(4000.0, 20000.0);
                self.hp_l.update(EqMode::LCut, lo_cut, 0.0, 0.707, sample_rate);
                self.hp_r.update(EqMode::LCut, lo_cut, 0.0, 0.707, sample_rate);
                self.lp_l.update(EqMode::HCut, hi_cut, 0.0, 0.707, sample_rate);
                self.lp_r.update(EqMode::HCut, hi_cut, 0.0, 0.707, sample_rate);

                let xl = self.hp_l.process(in_l);
                let xr = self.hp_r.process(in_r);

                let drive = 1.0 + (slot.tube_drive.clamp(0.0, 100.0) / 100.0) * 8.0;
                let even_bias = (slot.tube_even.clamp(0.0, 100.0) / 100.0) * 0.65;
                let odd_amt = slot.tube_odd.clamp(0.0, 100.0) / 100.0;
                let bias_tanh = even_bias.tanh();
                let norm = drive.sqrt().max(1.0);
                let presence = db_to_linear(1.5);

                let shape = |x: f32| -> f32 {
                    let even_sig = (x * drive + even_bias).tanh() - bias_tanh;
                    let odd_sig = (x * drive * (1.0 + odd_amt * 2.0)).tanh();
                    let w_odd = 0.25 + odd_amt * 0.55;
                    let w_even = 1.0 - w_odd;
                    ((even_sig * w_even + odd_sig * w_odd) / norm) * presence
                };

                let sl = self.lp_l.process(shape(xl));
                let sr = self.lp_r.process(shape(xr));

                let lo_f = slot.tube_lo_freq_hz.clamp(50.0, 400.0);
                let lo_g = slot.tube_lo_gain_db.clamp(-12.0, 12.0);
                let hi_f = slot.tube_hi_freq_hz.clamp(1000.0, 10000.0);
                let hi_g = slot.tube_hi_gain_db.clamp(-12.0, 12.0);
                self.xtec_lo_b_l.update(EqMode::LShv, lo_f, lo_g, 0.707, sample_rate);
                self.xtec_lo_b_r.update(EqMode::LShv, lo_f, lo_g, 0.707, sample_rate);
                self.xtec_hi_b_l.update(EqMode::HShv, hi_f, hi_g, 0.707, sample_rate);
                self.xtec_hi_b_r.update(EqMode::HShv, hi_f, hi_g, 0.707, sample_rate);

                let out_gain = db_to_linear(slot.tube_gain_db.clamp(-12.0, 12.0));
                let out_l = self.xtec_hi_b_l.process(self.xtec_lo_b_l.process(sl)) * out_gain;
                let out_r = self.xtec_hi_b_r.process(self.xtec_lo_b_r.process(sr)) * out_gain;
                (out_l, out_r)
            }
            FxType::SubOctaver => {
                // Independent Dual Mono Channel A (Left) & Channel B (Right)
                let range_hz = |r: u8| -> f32 {
                    match r {
                        0 => 120.0,
                        1 => 220.0,
                        _ => 380.0,
                    }
                };
                let smooth_a = (-2.0 * PI * 180.0 / sample_rate).exp();

                // Channel A (Left)
                let out_l = if slot.fx_active {
                    let xo_a = (-2.0 * PI * range_hz(slot.sub_range_a) / sample_rate).exp();
                    self.sub_lp_l = (1.0 - xo_a) * in_l + xo_a * self.sub_lp_l;
                    let high_l = in_l - self.sub_lp_l;
                    let s_l = self.sub_lp_l >= 0.0;
                    if s_l && !self.prev_sign_l {
                        self.div2_l = if self.div2_l > 0.0 { -1.0 } else { 1.0 };
                        if self.div2_l > 0.0 {
                            self.div4_l = if self.div4_l > 0.0 { -1.0 } else { 1.0 };
                        }
                    }
                    self.prev_sign_l = s_l;
                    let oct1 = (slot.sub_oct1_a / 100.0).clamp(0.0, 1.0);
                    let oct2 = (slot.sub_oct2_a / 100.0).clamp(0.0, 1.0);
                    let raw_sub = self.sub_lp_l.abs() * (self.div2_l * oct1 + self.div4_l * oct2 * 0.75);
                    self.sub_smooth_l = (1.0 - smooth_a) * raw_sub + smooth_a * self.sub_smooth_l;
                    let dry = (slot.sub_dry_a / 100.0).clamp(0.0, 1.0);
                    (high_l + self.sub_lp_l * 0.85) * dry + self.sub_smooth_l
                } else {
                    in_l
                };

                // Channel B (Right)
                let out_r = if slot.fx_active_b {
                    let xo_b = (-2.0 * PI * range_hz(slot.sub_range_b) / sample_rate).exp();
                    self.sub_lp_r = (1.0 - xo_b) * in_r + xo_b * self.sub_lp_r;
                    let high_r = in_r - self.sub_lp_r;
                    let s_r = self.sub_lp_r >= 0.0;
                    if s_r && !self.prev_sign_r {
                        self.div2_r = if self.div2_r > 0.0 { -1.0 } else { 1.0 };
                        if self.div2_r > 0.0 {
                            self.div4_r = if self.div4_r > 0.0 { -1.0 } else { 1.0 };
                        }
                    }
                    self.prev_sign_r = s_r;
                    let oct1 = (slot.sub_oct1_b / 100.0).clamp(0.0, 1.0);
                    let oct2 = (slot.sub_oct2_b / 100.0).clamp(0.0, 1.0);
                    let raw_sub = self.sub_lp_r.abs() * (self.div2_r * oct1 + self.div4_r * oct2 * 0.75);
                    self.sub_smooth_r = (1.0 - smooth_a) * raw_sub + smooth_a * self.sub_smooth_r;
                    let dry = (slot.sub_dry_b / 100.0).clamp(0.0, 1.0);
                    (high_r + self.sub_lp_r * 0.85) * dry + self.sub_smooth_r
                } else {
                    in_r
                };

                (out_l, out_r)
            }
            FxType::StereoImager => {
                // Behringer Edison (Out Gain, Balance, Mono Pan, Stereo Pan, Shv Gain/Freq/Q)
                let mid = (in_l + in_r) * 0.5;
                let mut side = (in_l - in_r) * 0.5;
                // Side-channel shelf EQ for spatial clarity
                let sf = slot.img_shv_freq.clamp(100.0, 10_000.0);
                let sg = slot.img_shv_gain.clamp(-12.0, 12.0);
                let sq = slot.img_shv_q.clamp(0.5, 5.0);
                if sg.abs() > 0.05 {
                    self.xtec_hi_a_l.update(EqMode::HShv, sf, sg, sq, sample_rate);
                    side = self.xtec_hi_a_l.process(side);
                }
                let width = slot.dyn_extra.clamp(0.0, 1.0) * 2.0; // 0..200%
                let m_pan = (slot.img_mono_pan / 100.0).clamp(-1.0, 1.0);
                let s_pan = (slot.img_stereo_pan / 100.0).clamp(-1.0, 1.0);
                let bal = (slot.dyn_knee_or_bias - 0.5) * 2.0; // -1..+1
                let g = db_to_linear(slot.dyn_output_db.clamp(-12.0, 12.0));
                let out_l = (mid * (1.0 - m_pan.max(0.0)) + side * width * (1.0 - s_pan.max(0.0)))
                    * (1.0 - bal.max(0.0) * 0.5)
                    * g;
                let out_r = (mid * (1.0 + m_pan.min(0.0)) - side * width * (1.0 + s_pan.min(0.0)))
                    * (1.0 + bal.min(0.0) * 0.5)
                    * g;
                (out_l, out_r)
            }
            FxType::XtecEq1 => {
                // Pultec EQP-1A: discrete frequency selectors + Boost/Atten + Bandwidth + Output Gain + Transformer
                const LO_FREQS: [f32; 4] = [20.0, 30.0, 60.0, 100.0];
                const HI_FREQS: [f32; 7] = [3000.0, 4000.0, 5000.0, 8000.0, 10000.0, 12000.0, 16000.0];
                const ATT_FREQS: [f32; 3] = [5000.0, 10000.0, 20000.0];

                let low_f = LO_FREQS[(slot.xtec1_lo_freq_idx as usize).min(3)];
                let low_boost = slot.xtec1_lo_boost.clamp(0.0, 10.0) * 1.2;
                let low_atten = -slot.xtec1_lo_att.clamp(0.0, 10.0) * 1.2;
                let high_f = HI_FREQS[(slot.xtec1_hi_freq_idx as usize).min(6)];
                let high_boost = slot.xtec1_hi_boost.clamp(0.0, 10.0) * 1.2;
                let att_f = ATT_FREQS[(slot.xtec1_att_sel_idx as usize).min(2)];
                let high_atten = -slot.xtec1_hi_att.clamp(0.0, 10.0) * 1.2;
                let bw_q = (2.7 - (slot.xtec1_hi_bw.clamp(0.0, 10.0) / 10.0) * 2.2).clamp(0.5, 2.7);

                self.xtec_lo_b_l.update(EqMode::LShv, low_f, low_boost, 0.707, sample_rate);
                self.xtec_lo_b_r.update(EqMode::LShv, low_f, low_boost, 0.707, sample_rate);
                self.xtec_lo_a_l.update(EqMode::LShv, low_f * 1.65, low_atten, 0.707, sample_rate);
                self.xtec_lo_a_r.update(EqMode::LShv, low_f * 1.65, low_atten, 0.707, sample_rate);
                self.xtec_hi_b_l.update(EqMode::PEQ, high_f, high_boost, bw_q, sample_rate);
                self.xtec_hi_b_r.update(EqMode::PEQ, high_f, high_boost, bw_q, sample_rate);
                self.xtec_hi_a_l.update(EqMode::HShv, att_f, high_atten, 0.707, sample_rate);
                self.xtec_hi_a_r.update(EqMode::HShv, att_f, high_atten, 0.707, sample_rate);

                let g = db_to_linear(slot.xtec_gain_db.clamp(-12.0, 12.0) + 0.85);
                let yl = self.xtec_hi_a_l.process(
                    self.xtec_hi_b_l.process(self.xtec_lo_a_l.process(self.xtec_lo_b_l.process(in_l))),
                ) * g;
                let yr = self.xtec_hi_a_r.process(
                    self.xtec_hi_b_r.process(self.xtec_lo_a_r.process(self.xtec_lo_b_r.process(in_r))),
                ) * g;
                if slot.xtec_transformer {
                    ((yl * 1.06).tanh() / 1.04, (yr * 1.06).tanh() / 1.04)
                } else {
                    (yl, yr)
                }
            }
            FxType::StereoEnhancer => {
                // Behringer X32 Stereo Enhancer: 3-band harmonic/dynamic enhancer (Bass, Mid, Hi) + M/S Spread + Solo Mode + Out Gain
                let b_freq = 45.0 + (slot.enh_bass_freq.clamp(1.0, 50.0) / 50.0) * 215.0; // 45..260 Hz
                let b_db = (slot.enh_bass_gain.clamp(0.0, 100.0) / 100.0) * 10.0;
                let m_q = 0.6 + (slot.enh_mid_q.clamp(1.0, 50.0) / 50.0) * 3.8;
                let m_db = (slot.enh_mid_gain.clamp(0.0, 100.0) / 100.0) * 9.0;
                let h_freq = 1800.0 + (slot.enh_hi_freq.clamp(1.0, 50.0) / 50.0) * 9200.0; // 1.8..11 kHz
                let h_db = (slot.enh_hi_gain.clamp(0.0, 100.0) / 100.0) * 10.5;

                self.xtec_lo_b_l.update(EqMode::LShv, b_freq, b_db, 0.75, sample_rate);
                self.xtec_lo_b_r.update(EqMode::LShv, b_freq, b_db, 0.75, sample_rate);
                self.xtec_mid_l.update(EqMode::PEQ, 1200.0, m_db, m_q, sample_rate);
                self.xtec_mid_r.update(EqMode::PEQ, 1200.0, m_db, m_q, sample_rate);
                self.xtec_hi_a_l.update(EqMode::HShv, h_freq, h_db, 0.707, sample_rate);
                self.xtec_hi_a_r.update(EqMode::HShv, h_freq, h_db, 0.707, sample_rate);

                let el = self.xtec_hi_a_l.process(self.xtec_mid_l.process(self.xtec_lo_b_l.process(in_l)));
                let er = self.xtec_hi_a_r.process(self.xtec_mid_r.process(self.xtec_lo_b_r.process(in_r)));

                // Stereo M/S Spread (0..100% -> 1.0..1.85 side expansion)
                let spread = 1.0 + (slot.enh_spread.clamp(0.0, 100.0) / 100.0) * 0.85;
                let mid = (el + er) * 0.5;
                let side = (el - er) * 0.5 * spread;
                let wet_l = mid + side;
                let wet_r = mid - side;

                let out_g = db_to_linear(slot.enh_out_gain_db.clamp(-12.0, 12.0));
                if slot.enh_solo {
                    // Exaggerated difference signal showing what the enhancer is adding
                    ((wet_l - in_l) * 1.8 * out_g, (wet_r - in_r) * 1.8 * out_g)
                } else {
                    (wet_l * out_g, wet_r * out_g)
                }
            }
            FxType::GuitarAmp => {
                // Behringer X32 Guitar Amp: Preamp -> 3-band Buzz/Punch/Crunch breakup -> Power Drive -> Low/High EQ -> Cabinet Sim -> Level
                let pre = 0.6 + slot.amp_preamp.clamp(0.0, 10.0) * 0.65;
                let buzz = (slot.amp_buzz.clamp(0.0, 10.0) - 5.0) * 1.6;    // -8..+8 dB low-end push
                let punch = (slot.amp_punch.clamp(0.0, 10.0) - 5.0) * 1.8;  // -9..+9 dB mid push (Fender scoop vs Marshall)
                let crunch = (slot.amp_crunch.clamp(0.0, 10.0) - 5.0) * 1.6;// -8..+8 dB upper presence
                let drive = 1.0 + slot.amp_drive.clamp(0.0, 10.0) * 0.85;
                let low_db = (slot.amp_low.clamp(0.0, 10.0) - 5.0) * 2.0;
                let high_db = (slot.amp_high.clamp(0.0, 10.0) - 5.0) * 2.0;
                let level = (slot.amp_level.clamp(0.0, 10.0) / 5.0).max(0.05);

                // Pre-distortion tonal shaping (Buzz / Punch / Crunch)
                self.xtec_lo_b_l.update(EqMode::LShv, 180.0, buzz, 0.707, sample_rate);
                self.xtec_lo_b_r.update(EqMode::LShv, 180.0, buzz, 0.707, sample_rate);
                self.xtec_mid_l.update(EqMode::PEQ, 780.0, punch, 0.9, sample_rate);
                self.xtec_mid_r.update(EqMode::PEQ, 780.0, punch, 0.9, sample_rate);
                self.xtec_hi_b_l.update(EqMode::PEQ, 2800.0, crunch, 0.85, sample_rate);
                self.xtec_hi_b_r.update(EqMode::PEQ, 2800.0, crunch, 0.85, sample_rate);

                let sl = self.xtec_hi_b_l.process(self.xtec_mid_l.process(self.xtec_lo_b_l.process(in_l * pre)));
                let sr = self.xtec_hi_b_r.process(self.xtec_mid_r.process(self.xtec_lo_b_r.process(in_r * pre)));

                // Asymmetric tube preamp + power-amp saturation
                let sat_l = (((sl * 1.4 + 0.12).tanh() - 0.12_f32.tanh()) * drive).tanh() * 0.72;
                let sat_r = (((sr * 1.4 + 0.12).tanh() - 0.12_f32.tanh()) * drive).tanh() * 0.72;

                // Post tone-stack Low & High
                self.xtec_lo_a_l.update(EqMode::LShv, 160.0, low_db, 0.707, sample_rate);
                self.xtec_lo_a_r.update(EqMode::LShv, 160.0, low_db, 0.707, sample_rate);
                self.xtec_hi_a_l.update(EqMode::HShv, 3000.0, high_db, 0.707, sample_rate);
                self.xtec_hi_a_r.update(EqMode::HShv, 3000.0, high_db, 0.707, sample_rate);

                let mut yl = self.xtec_hi_a_l.process(self.xtec_lo_a_l.process(sat_l));
                let mut yr = self.xtec_hi_a_r.process(self.xtec_lo_a_r.process(sat_r));

                // Mic'ed 4x12 guitar speaker cabinet emulation (85 Hz HPF + 4.6 kHz speaker roll-off)
                if slot.amp_cabinet {
                    self.hp_l.update(EqMode::LCut, 85.0, 0.0, 0.85, sample_rate);
                    self.hp_r.update(EqMode::LCut, 85.0, 0.0, 0.85, sample_rate);
                    self.lp_l.update(EqMode::HCut, 4600.0, 0.0, 1.15, sample_rate);
                    self.lp_r.update(EqMode::HCut, 4600.0, 0.0, 1.15, sample_rate);
                    yl = self.lp_l.process(self.hp_l.process(yl));
                    yr = self.lp_r.process(self.hp_r.process(yr));
                }

                (yl * level, yr * level)
            }
            FxType::XtecEq5 => {
                // Pultec MEQ-5 passive midrange EQ: Low Boost + Mid Cut + High Boost + optional Transformer warmth + Gain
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

                let mut yl = self.xtec_hi_b_l.process(self.xtec_mid_l.process(self.xtec_lo_b_l.process(in_l)));
                let mut yr = self.xtec_hi_b_r.process(self.xtec_mid_r.process(self.xtec_lo_b_r.process(in_r)));
                if slot.xtec_transformer {
                    yl = (yl * 1.15).tanh() / 1.10;
                    yr = (yr * 1.15).tanh() / 1.10;
                }
                let g = db_to_linear(slot.xtec_gain_db.clamp(-12.0, 12.0));
                (yl * g, yr * g)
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

        if !slot.fx_active && !matches!(slot.fx_type, FxType::SoundMaxer | FxType::SubOctaver | FxType::DeEsser) {
            return (in_l, in_r);
        }

        match slot.fx_type {
            FxType::HallReverb
            | FxType::VintageReverb
            | FxType::PlateReverb
            | FxType::VintageRoom
            | FxType::Ambience
            | FxType::GatedReverb
            | FxType::ReverseReverb => self.reverb.process_stereo(in_l, in_r, slot, sample_rate),

            FxType::StereoDelay | FxType::ThreeTapDelay | FxType::ModulationDelay => {
                self.delay.process_stereo(in_l, in_r, slot, sample_rate)
            }

            FxType::DelayChamber => {
                let (dl, dr) = self.delay.process_stereo(in_l, in_r, slot, sample_rate);
                let (rl, rr) = self.reverb.process_stereo(in_l, in_r, slot, sample_rate);
                let bal = ((slot.combo_balance / 100.0) * 0.5 + 0.5).clamp(0.0, 1.0); // 0=Delay, 1=Chamber
                let wet_l = dl * (1.0 - bal) + rl * bal;
                let wet_r = dr * (1.0 - bal) + rr * bal;
                let mix = slot.fx_mix.clamp(0.0, 1.0);
                (in_l * (1.0 - mix) + wet_l * mix, in_r * (1.0 - mix) + wet_r * mix)
            }

            FxType::ChorusChamber | FxType::FlangerChamber => {
                let (ml, mr) = self.modulation.process_stereo(in_l, in_r, slot, sample_rate);
                let (rl, rr) = self.reverb.process_stereo(in_l, in_r, slot, sample_rate);
                let bal = ((slot.combo_balance / 100.0) * 0.5 + 0.5).clamp(0.0, 1.0); // 0=Mod, 1=Chamber
                let wet_l = ml * (1.0 - bal) + rl * bal;
                let wet_r = mr * (1.0 - bal) + rr * bal;
                let mix = slot.fx_mix.clamp(0.0, 1.0);
                (in_l * (1.0 - mix) + wet_l * mix, in_r * (1.0 - mix) + wet_r * mix)
            }

            FxType::DelayChorus | FxType::DelayFlanger => {
                let (dl, dr) = self.delay.process_stereo(in_l, in_r, slot, sample_rate);
                let (ml, mr) = self.modulation.process_stereo(in_l, in_r, slot, sample_rate);
                let bal = ((slot.combo_balance / 100.0) * 0.5 + 0.5).clamp(0.0, 1.0); // 0=Delay, 1=Mod
                let wet_l = dl * (1.0 - bal) + ml * bal;
                let wet_r = dr * (1.0 - bal) + mr * bal;
                let mix = slot.fx_mix.clamp(0.0, 1.0);
                (in_l * (1.0 - mix) + wet_l * mix, in_r * (1.0 - mix) + wet_r * mix)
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
            | FxType::StereoEnhancer
            | FxType::SoundMaxer
            | FxType::GuitarAmp
            | FxType::TubeStage
            | FxType::SubOctaver
            | FxType::StereoImager => self.enhancer.process_stereo(in_l, in_r, slot, sample_rate),

            FxType::Bypass => (in_l, in_r),
        }
    }

    /// Processes a single mono insert side (`LeftA` or `RightB`) independently for dual-mono FX slots.
    /// Keeps the opposite side's state untouched where supported (GEQ, TruEQ, WaveDesigner, SoundMaxer, SubOctaver, DeEsser).
    pub fn process_mono_side(
        &mut self,
        side: InsertSide,
        x: f32,
        slot: &FxSlot,
        sample_rate: f32,
    ) -> f32 {
        match side {
            InsertSide::Stereo => self.process_stereo(x, x, slot, sample_rate).0,
            InsertSide::LeftA => self.process_stereo(x, 0.0, slot, sample_rate).0,
            InsertSide::RightB => self.process_stereo(0.0, x, slot, sample_rate).1,
        }
    }
}
