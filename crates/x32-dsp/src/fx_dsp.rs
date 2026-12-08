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
        self.buf[self.write_idx] = sample;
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

/// Stereo Schroeder/Moorer Reverb processor.
#[derive(Debug, Clone)]
pub struct ReverbProcessor {
    pre_delay_l: DelayLine,
    pre_delay_r: DelayLine,
    combs_l: [DelayLine; 4],
    combs_r: [DelayLine; 4],
    comb_damp_l: [f32; 4],
    comb_damp_r: [f32; 4],
    allpass_l: [DelayLine; 2],
    allpass_r: [DelayLine; 2],
    low_cut_l: Biquad,
    low_cut_r: Biquad,
}

impl ReverbProcessor {
    const COMB_L_LEN: [usize; 4] = [1557, 1617, 1491, 1422];
    const COMB_R_LEN: [usize; 4] = [1580, 1640, 1514, 1445];
    const ALLPASS_L_LEN: [usize; 2] = [225, 556];
    const ALLPASS_R_LEN: [usize; 2] = [248, 579];

    pub fn new(sample_rate: f32) -> Self {
        let max_pre = (0.25 * sample_rate) as usize + 16;
        Self {
            pre_delay_l: DelayLine::new(max_pre),
            pre_delay_r: DelayLine::new(max_pre),
            combs_l: Self::COMB_L_LEN.map(DelayLine::new),
            combs_r: Self::COMB_R_LEN.map(DelayLine::new),
            comb_damp_l: [0.0; 4],
            comb_damp_r: [0.0; 4],
            allpass_l: Self::ALLPASS_L_LEN.map(DelayLine::new),
            allpass_r: Self::ALLPASS_R_LEN.map(DelayLine::new),
            low_cut_l: Biquad::default(),
            low_cut_r: Biquad::default(),
        }
    }

    pub fn process_stereo(
        &mut self,
        in_l: f32,
        in_r: f32,
        slot: &FxSlot,
        sample_rate: f32,
    ) -> (f32, f32) {
        self.low_cut_l
            .update(EqMode::LCut, slot.rev_low_cut_hz, 0.0, 0.707, sample_rate);
        self.low_cut_r
            .update(EqMode::LCut, slot.rev_low_cut_hz, 0.0, 0.707, sample_rate);

        let x_l = self.low_cut_l.process(in_l);
        let x_r = self.low_cut_r.process(in_r);

        let pre_samples = ((slot.rev_pre_delay_ms * 0.001) * sample_rate) as usize;
        self.pre_delay_l.push(x_l);
        self.pre_delay_r.push(x_r);
        let pd_l = self.pre_delay_l.read_int(pre_samples.max(1));
        let pd_r = self.pre_delay_r.read_int(pre_samples.max(1));

        // Cross-feed slightly for rich stereo spread
        let feed_l = pd_l * 0.75 + pd_r * 0.25;
        let feed_r = pd_r * 0.75 + pd_l * 0.25;

        let decay = slot.rev_decay_s.clamp(0.3, 6.0);
        let damp_coeff = (-2.0 * PI * slot.rev_damp_hz.clamp(1000.0, 18000.0) / sample_rate).exp();

        let mut sum_l = 0.0_f32;
        let mut sum_r = 0.0_f32;
        for i in 0..4 {
            let rt_l = Self::COMB_L_LEN[i] as f32 / sample_rate;
            let fb_l = 10.0_f32.powf(-3.0 * rt_l / decay).clamp(0.2, 0.94);
            let tap_l = self.combs_l[i].read_int(Self::COMB_L_LEN[i] - 1);
            self.comb_damp_l[i] = tap_l * (1.0 - damp_coeff) + self.comb_damp_l[i] * damp_coeff;
            self.combs_l[i].push(feed_l + self.comb_damp_l[i] * fb_l);
            sum_l += tap_l;

            let rt_r = Self::COMB_R_LEN[i] as f32 / sample_rate;
            let fb_r = 10.0_f32.powf(-3.0 * rt_r / decay).clamp(0.2, 0.94);
            let tap_r = self.combs_r[i].read_int(Self::COMB_R_LEN[i] - 1);
            self.comb_damp_r[i] = tap_r * (1.0 - damp_coeff) + self.comb_damp_r[i] * damp_coeff;
            self.combs_r[i].push(feed_r + self.comb_damp_r[i] * fb_r);
            sum_r += tap_r;
        }

        let mut ap_l = sum_l * 0.25;
        let mut ap_r = sum_r * 0.25;
        for i in 0..2 {
            let buf_l = self.allpass_l[i].read_int(Self::ALLPASS_L_LEN[i] - 1);
            let v_l = ap_l + buf_l * 0.5;
            self.allpass_l[i].push(v_l);
            ap_l = buf_l - v_l * 0.5;

            let buf_r = self.allpass_r[i].read_int(Self::ALLPASS_R_LEN[i] - 1);
            let v_r = ap_r + buf_r * 0.5;
            self.allpass_r[i].push(v_r);
            ap_r = buf_r - v_r * 0.5;
        }

        (ap_l * 0.7, ap_r * 0.7)
    }
}

/// Stereo Delay processor with cross-feedback and high-cut damping.
#[derive(Debug, Clone)]
pub struct StereoDelayProcessor {
    line_l: DelayLine,
    line_r: DelayLine,
    hi_cut_l: Biquad,
    hi_cut_r: Biquad,
}

impl StereoDelayProcessor {
    pub fn new(sample_rate: f32) -> Self {
        let max_samples = (2.1 * sample_rate) as usize;
        Self {
            line_l: DelayLine::new(max_samples),
            line_r: DelayLine::new(max_samples),
            hi_cut_l: Biquad::default(),
            hi_cut_r: Biquad::default(),
        }
    }

    pub fn process_stereo(
        &mut self,
        in_l: f32,
        in_r: f32,
        slot: &FxSlot,
        sample_rate: f32,
    ) -> (f32, f32) {
        self.hi_cut_l
            .update(EqMode::HCut, slot.dly_hi_cut_hz, 0.0, 0.707, sample_rate);
        self.hi_cut_r
            .update(EqMode::HCut, slot.dly_hi_cut_hz, 0.0, 0.707, sample_rate);

        let dl = (slot.dly_time_l_ms.clamp(5.0, 2000.0) * 0.001) * sample_rate;
        let dr = (slot.dly_time_r_ms.clamp(5.0, 2000.0) * 0.001) * sample_rate;

        let tap_l = self.hi_cut_l.process(self.line_l.read_frac(dl));
        let tap_r = self.hi_cut_r.process(self.line_r.read_frac(dr));

        let fb = slot.dly_feedback.clamp(0.0, 0.9);
        let xfb = slot.dly_cross_fb.clamp(0.0, 0.6);

        self.line_l.push(in_l + tap_l * fb + tap_r * xfb);
        self.line_r.push(in_r + tap_r * fb + tap_l * xfb);

        (tap_l, tap_r)
    }
}

/// Stereo Vintage Chorus processor.
#[derive(Debug, Clone)]
pub struct ChorusProcessor {
    line_l: DelayLine,
    line_r: DelayLine,
    phase: f32,
}

impl ChorusProcessor {
    pub fn new(sample_rate: f32) -> Self {
        let max_samples = (0.08 * sample_rate) as usize + 16;
        Self {
            line_l: DelayLine::new(max_samples),
            line_r: DelayLine::new(max_samples),
            phase: 0.0,
        }
    }

    pub fn process_stereo(
        &mut self,
        in_l: f32,
        in_r: f32,
        slot: &FxSlot,
        sample_rate: f32,
    ) -> (f32, f32) {
        self.line_l.push(in_l);
        self.line_r.push(in_r);

        let rate = slot.cho_rate_hz.clamp(0.1, 6.0);
        self.phase += (2.0 * PI * rate) / sample_rate;
        if self.phase > 2.0 * PI {
            self.phase -= 2.0 * PI;
        }

        let depth_ms = slot.cho_depth.clamp(0.0, 1.0) * 8.0;
        let base_ms = 12.0;
        let mod_l = base_ms + depth_ms * self.phase.sin();
        let mod_r = base_ms + depth_ms * (self.phase + PI * 0.5).sin();

        let wet_l = self.line_l.read_frac(mod_l * 0.001 * sample_rate);
        let wet_r = self.line_r.read_frac(mod_r * 0.001 * sample_rate);
        let mix = slot.cho_mix.clamp(0.0, 1.0);

        (in_l * (1.0 - mix) + wet_l * mix, in_r * (1.0 - mix) + wet_r * mix)
    }
}

/// Dual 31-band ISO Graphic Equalizer.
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
    ) -> (f32, f32) {
        for i in 0..31 {
            let gl = slot.geq_left[i];
            if gl.abs() > 0.05 {
                self.bands_l[i].update(EqMode::PEQ, ISO_31_BANDS_HZ[i], gl, 4.3, sample_rate);
                l = self.bands_l[i].process(l);
            }
            let gr = slot.geq_right[i];
            if gr.abs() > 0.05 {
                self.bands_r[i].update(EqMode::PEQ, ISO_31_BANDS_HZ[i], gr, 4.3, sample_rate);
                r = self.bands_r[i].process(r);
            }
        }
        (l, r)
    }
}

/// Insert Limiter / Ultimo FET Compressor processor.
#[derive(Debug, Clone, Default)]
pub struct LimiterCompProcessor {
    gr_db: f32,
}

impl LimiterCompProcessor {
    pub fn process_stereo(
        &mut self,
        in_l: f32,
        in_r: f32,
        slot: &FxSlot,
        sample_rate: f32,
    ) -> (f32, f32) {
        let in_gain = db_to_linear(slot.dyn_input_db);
        let xl = in_l * in_gain;
        let xr = in_r * in_gain;

        let peak_db = linear_to_db(xl.abs().max(xr.abs()));
        let is_limiter = slot.fx_type == FxType::PrecisionLimiter;
        let ratio = if is_limiter { 50.0 } else { slot.dyn_ratio.max(1.5) };
        let over = peak_db - slot.dyn_threshold_db;
        let target_gr = if over > 0.0 {
            over * (1.0 - 1.0 / ratio)
        } else {
            0.0
        };

        let att_ms = if is_limiter { 0.3 } else { (slot.dyn_attack * 10.0).max(0.2) };
        let rel_ms = if is_limiter { 50.0 } else { (slot.dyn_release * 250.0).max(15.0) };
        let coeff = if target_gr > self.gr_db {
            (-1.0 / (att_ms * 0.001 * sample_rate)).exp()
        } else {
            (-1.0 / (rel_ms * 0.001 * sample_rate)).exp()
        };
        self.gr_db = coeff * self.gr_db + (1.0 - coeff) * target_gr;

        let gain = db_to_linear(-self.gr_db + slot.dyn_output_db);
        (xl * gain, xr * gain)
    }
}

/// Per-slot FX processor instance.
#[derive(Debug, Clone)]
pub struct FxSlotProcessor {
    reverb: ReverbProcessor,
    delay: StereoDelayProcessor,
    chorus: ChorusProcessor,
    geq: DualGeq31Processor,
    limiter: LimiterCompProcessor,
}

impl FxSlotProcessor {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            reverb: ReverbProcessor::new(sample_rate),
            delay: StereoDelayProcessor::new(sample_rate),
            chorus: ChorusProcessor::new(sample_rate),
            geq: DualGeq31Processor::default(),
            limiter: LimiterCompProcessor::default(),
        }
    }

    pub fn process_stereo(
        &mut self,
        in_l: f32,
        in_r: f32,
        slot: &FxSlot,
        sample_rate: f32,
    ) -> (f32, f32) {
        match slot.fx_type {
            FxType::VintageReverb | FxType::HallReverb => {
                self.reverb.process_stereo(in_l, in_r, slot, sample_rate)
            }
            FxType::StereoDelay => self.delay.process_stereo(in_l, in_r, slot, sample_rate),
            FxType::VintageChorus => self.chorus.process_stereo(in_l, in_r, slot, sample_rate),
            FxType::DualGeq31 => self.geq.process_stereo(in_l, in_r, slot, sample_rate),
            FxType::PrecisionLimiter | FxType::UltimoComp => {
                self.limiter.process_stereo(in_l, in_r, slot, sample_rate)
            }
            FxType::Bypass => (in_l, in_r),
        }
    }
}
