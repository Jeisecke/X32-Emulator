use x32_core::{
    db_to_linear, linear_to_db, DetMode, DynamicsConfig, EnvMode, GateConfig, GateMode,
    KeyFilterType,
};

use crate::biquad::Biquad;

fn apply_key_filter(
    biquad: &mut Biquad,
    key_input: f32,
    filter_on: bool,
    filter_type: KeyFilterType,
    filter_freq: f32,
    sample_rate: f32,
) -> f32 {
    if !filter_on {
        return key_input;
    }
    biquad.update_key_filter(filter_type, filter_freq, sample_rate);
    biquad.process(key_input)
}

/// Real-time Noise Gate / Expander / Ducker processor with Sidechain Key Filter.
#[derive(Debug, Clone)]
pub struct GateProcessor {
    sidechain_filter: Biquad,
    env_lin: f32,
    gain_db: f32,
    hold_counter: u32,
    pub last_key_sample: f32,
    // Cached exponential coefficients
    last_sr: f32,
    last_att_ms: f32,
    last_rel_ms: f32,
    fast_att_coeff: f32,
    fast_rel_coeff: f32,
    att_coeff: f32,
    rel_coeff: f32,
}

impl Default for GateProcessor {
    fn default() -> Self {
        Self {
            sidechain_filter: Biquad::default(),
            env_lin: 0.0,
            gain_db: 0.0,
            hold_counter: 0,
            last_key_sample: 0.0,
            last_sr: -1.0,
            last_att_ms: -1.0,
            last_rel_ms: -1.0,
            fast_att_coeff: 0.0,
            fast_rel_coeff: 0.0,
            att_coeff: 0.0,
            rel_coeff: 0.0,
        }
    }
}

impl GateProcessor {
    #[inline]
    fn ensure_coeffs(&mut self, cfg: &GateConfig, sample_rate: f32) {
        if (self.last_sr - sample_rate).abs() < 0.1
            && (self.last_att_ms - cfg.attack_ms).abs() < 1e-4
            && (self.last_rel_ms - cfg.release_ms).abs() < 1e-4
        {
            return;
        }
        if (self.last_sr - sample_rate).abs() >= 0.1 {
            self.fast_att_coeff = (-1.0 / (0.0005 * sample_rate)).exp();
            self.fast_rel_coeff = (-1.0 / (0.025 * sample_rate)).exp();
            self.last_sr = sample_rate;
        }
        self.att_coeff = if cfg.attack_ms <= 0.05 {
            0.0
        } else {
            let att_samples = (cfg.attack_ms * 0.001 * sample_rate).max(1.0);
            (-1.0 / att_samples).exp()
        };
        let rel_samples = (cfg.release_ms.max(1.0) * 0.001 * sample_rate).max(1.0);
        self.rel_coeff = (-1.0 / rel_samples).exp();
        self.last_att_ms = cfg.attack_ms;
        self.last_rel_ms = cfg.release_ms;
    }

    /// Processes one sample using `key_input` for detection, returning `(output_sample, gain_reduction_db)`.
    pub fn process(
        &mut self,
        input: f32,
        key_input: f32,
        cfg: &GateConfig,
        sample_rate: f32,
    ) -> (f32, f32) {
        if !cfg.on && !cfg.key_solo {
            self.gain_db = 0.0;
            self.last_key_sample = 0.0;
            return (input, 0.0);
        }

        let sc = apply_key_filter(
            &mut self.sidechain_filter,
            key_input,
            cfg.filter_on,
            cfg.filter_type,
            cfg.filter_freq,
            sample_rate,
        );
        self.last_key_sample = sc;

        if !cfg.on {
            self.gain_db = 0.0;
            return (input, 0.0);
        }

        self.ensure_coeffs(cfg, sample_rate);

        let abs_sc = sc.abs();
        if abs_sc > self.env_lin {
            self.env_lin = self.fast_att_coeff * self.env_lin + (1.0 - self.fast_att_coeff) * abs_sc;
        } else {
            self.env_lin = self.fast_rel_coeff * self.env_lin + (1.0 - self.fast_rel_coeff) * abs_sc;
        }
        if self.env_lin < 1e-24 {
            self.env_lin = 0.0;
        }

        let level_db = linear_to_db(self.env_lin);
        let target_att_db = match cfg.mode {
            GateMode::Gate => {
                if level_db >= cfg.threshold_db {
                    self.hold_counter = ((cfg.hold_ms * 0.001) * sample_rate) as u32;
                    0.0
                } else if self.hold_counter > 0 {
                    self.hold_counter -= 1;
                    0.0
                } else {
                    -cfg.range_db
                }
            }
            GateMode::Exp2 | GateMode::Exp3 | GateMode::Exp4 => {
                if level_db >= cfg.threshold_db {
                    0.0
                } else {
                    let ratio = match cfg.mode {
                        GateMode::Exp2 => 2.0,
                        GateMode::Exp3 => 3.0,
                        _ => 4.0,
                    };
                    let under = cfg.threshold_db - level_db;
                    -(under * (ratio - 1.0)).min(cfg.range_db)
                }
            }
            GateMode::Ducker => {
                if level_db > cfg.threshold_db {
                    self.hold_counter = ((cfg.hold_ms * 0.001) * sample_rate) as u32;
                    -cfg.range_db
                } else if self.hold_counter > 0 {
                    self.hold_counter -= 1;
                    -cfg.range_db
                } else {
                    0.0
                }
            }
        };

        let coeff = if target_att_db > self.gain_db {
            self.att_coeff
        } else {
            self.rel_coeff
        };
        self.gain_db = coeff * self.gain_db + (1.0 - coeff) * target_att_db;
        if self.gain_db.abs() < 1e-20 {
            self.gain_db = 0.0;
        }

        let out = input * db_to_linear(self.gain_db);
        (out, (-self.gain_db).max(0.0))
    }
}

/// Real-time Compressor / Expander processor with Peak/RMS detector, Lin/Log Env, Sidechain Filter, Auto-Gain & Mix.
#[derive(Debug, Clone)]
pub struct CompressorProcessor {
    sidechain_filter: Biquad,
    rms_sq_env: f32,
    gr_db: f32,
    hold_counter: u32,
    pub last_key_sample: f32,
    // Cached exponential coefficients
    last_sr: f32,
    last_att_ms: f32,
    last_rel_ms: f32,
    rms_coeff: f32,
    att_coeff: f32,
    rel_coeff: f32,
    lin_step: f32,
}

impl Default for CompressorProcessor {
    fn default() -> Self {
        Self {
            sidechain_filter: Biquad::default(),
            rms_sq_env: 0.0,
            gr_db: 0.0,
            hold_counter: 0,
            last_key_sample: 0.0,
            last_sr: -1.0,
            last_att_ms: -1.0,
            last_rel_ms: -1.0,
            rms_coeff: 0.0,
            att_coeff: 0.0,
            rel_coeff: 0.0,
            lin_step: 0.0,
        }
    }
}

impl CompressorProcessor {
    #[inline]
    fn ensure_coeffs(&mut self, cfg: &DynamicsConfig, sample_rate: f32) {
        if (self.last_sr - sample_rate).abs() < 0.1
            && (self.last_att_ms - cfg.attack_ms).abs() < 1e-4
            && (self.last_rel_ms - cfg.release_ms).abs() < 1e-4
        {
            return;
        }
        if (self.last_sr - sample_rate).abs() >= 0.1 {
            self.rms_coeff = (-1.0 / (0.010 * sample_rate)).exp();
            self.last_sr = sample_rate;
        }
        self.att_coeff = if cfg.attack_ms <= 0.05 {
            0.0
        } else {
            let att_samples = (cfg.attack_ms * 0.001 * sample_rate).max(1.0);
            (-1.0 / att_samples).exp()
        };
        let rel_samples = (cfg.release_ms.max(1.0) * 0.001 * sample_rate).max(1.0);
        self.rel_coeff = (-1.0 / rel_samples).exp();
        self.lin_step = (20.0 / rel_samples).max(1e-5);
        self.last_att_ms = cfg.attack_ms;
        self.last_rel_ms = cfg.release_ms;
    }

    /// Processes one mono sample using `key_input` for detection, returning `(output_sample, gain_reduction_db)`.
    pub fn process(
        &mut self,
        input: f32,
        key_input: f32,
        cfg: &DynamicsConfig,
        sample_rate: f32,
    ) -> (f32, f32) {
        if !cfg.on && !cfg.key_solo {
            self.gr_db = 0.0;
            self.last_key_sample = 0.0;
            return (input, 0.0);
        }

        let sc = apply_key_filter(
            &mut self.sidechain_filter,
            key_input,
            cfg.filter_on,
            cfg.filter_type,
            cfg.filter_freq,
            sample_rate,
        );
        self.last_key_sample = sc;

        if !cfg.on {
            self.gr_db = 0.0;
            return (input, 0.0);
        }

        self.ensure_coeffs(cfg, sample_rate);

        let det_db = match cfg.det_mode {
            DetMode::Peak => linear_to_db(sc.abs()),
            DetMode::Rms => {
                self.rms_sq_env = self.rms_coeff * self.rms_sq_env + (1.0 - self.rms_coeff) * (sc * sc);
                if self.rms_sq_env < 1e-24 {
                    self.rms_sq_env = 0.0;
                }
                linear_to_db(self.rms_sq_env.sqrt())
            }
        };

        let target_gr_db = cfg.transfer_gr_db(det_db);

        if target_gr_db > self.gr_db {
            if cfg.attack_ms <= 0.05 {
                self.gr_db = target_gr_db;
            } else {
                self.gr_db = self.att_coeff * self.gr_db + (1.0 - self.att_coeff) * target_gr_db;
            }
            self.hold_counter = ((cfg.hold_ms * 0.001) * sample_rate) as u32;
        } else if self.hold_counter > 0 {
            self.hold_counter -= 1;
        } else {
            match cfg.env_mode {
                EnvMode::Log => {
                    self.gr_db = self.rel_coeff * self.gr_db + (1.0 - self.rel_coeff) * target_gr_db;
                }
                EnvMode::Lin => {
                    self.gr_db = (self.gr_db - self.lin_step).max(target_gr_db);
                }
            }
        }
        if self.gr_db < 1e-20 {
            self.gr_db = 0.0;
        }

        let auto_db = cfg.auto_gain_db();
        let gain_lin = db_to_linear(-self.gr_db + cfg.makeup_db + auto_db);
        let wet = input * gain_lin;
        let mix = (cfg.mix_pct * 0.01).clamp(0.0, 1.0);
        let out = input * (1.0 - mix) + wet * mix;
        (out, self.gr_db.max(0.0))
    }
}
