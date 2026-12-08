use std::f32::consts::PI;

use x32_core::{EqBand, EqMode, KeyFilterType};

/// Direct Form I Biquad filter with analytical frequency-response calculation.
#[derive(Debug, Clone)]
pub struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
    // Cached parameters to avoid recomputing trig every sample
    last_mode: EqMode,
    last_freq: f32,
    last_gain_db: f32,
    last_q: f32,
    last_sr: f32,
    last_key_type: Option<KeyFilterType>,
}

impl Default for Biquad {
    fn default() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
            last_mode: EqMode::PEQ,
            last_freq: -1.0,
            last_gain_db: 0.0,
            last_q: 1.0,
            last_sr: 48000.0,
            last_key_type: None,
        }
    }
}

impl Biquad {
    pub fn reset(&mut self) {
        self.x1 = 0.0;
        self.x2 = 0.0;
        self.y1 = 0.0;
        self.y2 = 0.0;
    }

    pub fn update_from_band(&mut self, band: &EqBand, sample_rate: f32) {
        self.update(band.mode, band.freq, band.gain_db, band.q, sample_rate);
    }

    /// Recomputes RBJ Audio EQ Cookbook coefficients when parameters change.
    pub fn update(
        &mut self,
        mode: EqMode,
        freq: f32,
        gain_db: f32,
        q: f32,
        sample_rate: f32,
    ) {
        if self.last_key_type.is_none()
            && self.last_mode == mode
            && (self.last_freq - freq).abs() < 1e-3
            && (self.last_gain_db - gain_db).abs() < 1e-3
            && (self.last_q - q).abs() < 1e-4
            && (self.last_sr - sample_rate).abs() < 1e-1
        {
            return;
        }
        self.last_key_type = None;
        self.last_mode = mode;
        self.last_freq = freq;
        self.last_gain_db = gain_db;
        self.last_q = q;
        self.last_sr = sample_rate;

        let coeffs = compute_rbj_coeffs(mode, freq, gain_db, q, sample_rate);
        self.b0 = coeffs[0];
        self.b1 = coeffs[1];
        self.b2 = coeffs[2];
        self.a1 = coeffs[3];
        self.a2 = coeffs[4];
    }

    /// Recomputes authentic X32 sidechain key filter coefficients (6/12 dB/oct cuts or constant-0dB-peak bandpass).
    pub fn update_key_filter(&mut self, filter_type: KeyFilterType, freq: f32, sample_rate: f32) {
        if self.last_key_type == Some(filter_type)
            && (self.last_freq - freq).abs() < 1e-3
            && (self.last_sr - sample_rate).abs() < 1e-1
        {
            return;
        }
        self.last_key_type = Some(filter_type);
        self.last_freq = freq;
        self.last_sr = sample_rate;

        let coeffs = compute_key_filter_coeffs(filter_type, freq, sample_rate);
        self.b0 = coeffs[0];
        self.b1 = coeffs[1];
        self.b2 = coeffs[2];
        self.a1 = coeffs[3];
        self.a2 = coeffs[4];
    }

    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let mut y =
            self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2 - self.a1 * self.y1 - self.a2 * self.y2;
        if y.abs() < 1e-24 {
            y = 0.0;
        }
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }

    /// Computes exact magnitude response in dB at frequency `f_hz` for TFT plotting.
    pub fn magnitude_db_at(band: &EqBand, f_hz: f32, sample_rate: f32) -> f32 {
        let [b0, b1, b2, a1, a2] =
            compute_rbj_coeffs(band.mode, band.freq, band.gain_db, band.q, sample_rate);
        let w = 2.0 * PI * f_hz.clamp(10.0, sample_rate * 0.49) / sample_rate;
        let cos_w = w.cos();
        let cos_2w = (2.0 * w).cos();
        let sin_w = w.sin();
        let sin_2w = (2.0 * w).sin();

        let num_re = b0 + b1 * cos_w + b2 * cos_2w;
        let num_im = -(b1 * sin_w + b2 * sin_2w);
        let den_re = 1.0 + a1 * cos_w + a2 * cos_2w;
        let den_im = -(a1 * sin_w + a2 * sin_2w);

        let num_sq = num_re * num_re + num_im * num_im;
        let den_sq = (den_re * den_re + den_im * den_im).max(1e-18);
        10.0 * (num_sq / den_sq).max(1e-12).log10()
    }
}

/// Computes normalized `[b0, b1, b2, a1, a2]` using RBJ Audio EQ Cookbook.
pub fn compute_rbj_coeffs(
    mode: EqMode,
    freq: f32,
    gain_db: f32,
    q: f32,
    sample_rate: f32,
) -> [f32; 5] {
    let f = freq.clamp(15.0, sample_rate * 0.46);
    let q_val = q.clamp(0.25, 16.0);
    let w0 = 2.0 * PI * f / sample_rate;
    let cos_w0 = w0.cos();
    let sin_w0 = w0.sin();
    let a = 10.0_f32.powf(gain_db / 40.0);

    let (b0, b1, b2, a0, a1, a2) = match mode {
        EqMode::LCut => {
            let alpha = sin_w0 / (2.0 * 0.70710677);
            let b0 = (1.0 + cos_w0) * 0.5;
            let b1 = -(1.0 + cos_w0);
            let b2 = (1.0 + cos_w0) * 0.5;
            let a0 = 1.0 + alpha;
            let a1 = -2.0 * cos_w0;
            let a2 = 1.0 - alpha;
            (b0, b1, b2, a0, a1, a2)
        }
        EqMode::HCut => {
            let alpha = sin_w0 / (2.0 * 0.70710677);
            let b0 = (1.0 - cos_w0) * 0.5;
            let b1 = 1.0 - cos_w0;
            let b2 = (1.0 - cos_w0) * 0.5;
            let a0 = 1.0 + alpha;
            let a1 = -2.0 * cos_w0;
            let a2 = 1.0 - alpha;
            (b0, b1, b2, a0, a1, a2)
        }
        EqMode::PEQ | EqMode::VEQ => {
            // VEQ models a slightly wider vintage proportional-Q curve
            let eff_q = if mode == EqMode::VEQ {
                (q_val * 0.78).max(0.25)
            } else {
                q_val
            };
            let alpha = sin_w0 / (2.0 * eff_q);
            let b0 = 1.0 + alpha * a;
            let b1 = -2.0 * cos_w0;
            let b2 = 1.0 - alpha * a;
            let a0 = 1.0 + alpha / a;
            let a1 = -2.0 * cos_w0;
            let a2 = 1.0 - alpha / a;
            (b0, b1, b2, a0, a1, a2)
        }
        EqMode::LShv => {
            let s = q_val.clamp(0.3, 2.0);
            let alpha = sin_w0 * 0.5 * ((a + 1.0 / a) * (1.0 / s - 1.0) + 2.0).max(0.01).sqrt();
            let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
            let b0 = a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
            let b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0);
            let b2 = a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
            let a0 = (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
            let a1 = -2.0 * ((a - 1.0) + (a + 1.0) * cos_w0);
            let a2 = (a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha;
            (b0, b1, b2, a0, a1, a2)
        }
        EqMode::HShv => {
            let s = q_val.clamp(0.3, 2.0);
            let alpha = sin_w0 * 0.5 * ((a + 1.0 / a) * (1.0 / s - 1.0) + 2.0).max(0.01).sqrt();
            let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
            let b0 = a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
            let b1 = -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0);
            let b2 = a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
            let a0 = (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
            let a1 = 2.0 * ((a - 1.0) - (a + 1.0) * cos_w0);
            let a2 = (a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha;
            (b0, b1, b2, a0, a1, a2)
        }
    };

    let inv_a0 = 1.0 / a0;
    [
        b0 * inv_a0,
        b1 * inv_a0,
        b2 * inv_a0,
        a1 * inv_a0,
        a2 * inv_a0,
    ]
}

/// Computes normalized `[b0, b1, b2, a1, a2]` for X32 sidechain key filters.
pub fn compute_key_filter_coeffs(
    filter_type: KeyFilterType,
    freq: f32,
    sample_rate: f32,
) -> [f32; 5] {
    let f = freq.clamp(15.0, sample_rate * 0.46);
    match filter_type {
        KeyFilterType::Lc6 => {
            let k = (PI * f / sample_rate).tan();
            let norm = 1.0 / (1.0 + k);
            [norm, -norm, 0.0, (k - 1.0) * norm, 0.0]
        }
        KeyFilterType::Lc12 => compute_rbj_coeffs(EqMode::LCut, f, 0.0, 0.70710677, sample_rate),
        KeyFilterType::Hc6 => {
            let k = (PI * f / sample_rate).tan();
            let norm = 1.0 / (1.0 + k);
            [k * norm, k * norm, 0.0, (k - 1.0) * norm, 0.0]
        }
        KeyFilterType::Hc12 => compute_rbj_coeffs(EqMode::HCut, f, 0.0, 0.70710677, sample_rate),
        KeyFilterType::Bp1
        | KeyFilterType::Bp2
        | KeyFilterType::Bp3
        | KeyFilterType::Bp5
        | KeyFilterType::Bp10 => {
            let q = match filter_type {
                KeyFilterType::Bp1 => 1.0,
                KeyFilterType::Bp2 => 2.0,
                KeyFilterType::Bp3 => 3.0,
                KeyFilterType::Bp5 => 5.0,
                _ => 10.0,
            };
            let w0 = 2.0 * PI * f / sample_rate;
            let cos_w0 = w0.cos();
            let alpha = w0.sin() / (2.0 * q);
            let a0 = 1.0 + alpha;
            let inv_a0 = 1.0 / a0;
            [
                alpha * inv_a0,
                0.0,
                -alpha * inv_a0,
                (-2.0 * cos_w0) * inv_a0,
                (1.0 - alpha) * inv_a0,
            ]
        }
    }
}
