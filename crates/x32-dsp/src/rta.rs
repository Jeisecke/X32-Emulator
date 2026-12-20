use std::f32::consts::PI;
use std::sync::Arc;

use rustfft::{num_complex::Complex, Fft, FftPlanner};
use x32_core::{linear_to_db, ISO_31_BANDS_HZ};

const FFT_SIZE: usize = 2048;

/// 31-band ISO 1/3-octave Real-Time Analyzer using a 2048-point Hann-windowed FFT.
pub struct RtaAnalyzer {
    fft: Arc<dyn Fft<f32>>,
    window: Vec<f32>,
    ring: Vec<f32>,
    write_idx: usize,
    samples_since_hop: usize,
    scratch: Vec<Complex<f32>>,
    pub bins_db: [f32; 31],
}

impl RtaAnalyzer {
    pub fn new() -> Self {
        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(FFT_SIZE);
        let window: Vec<f32> = (0..FFT_SIZE)
            .map(|i| 0.5 * (1.0 - (2.0 * PI * i as f32 / (FFT_SIZE - 1) as f32).cos()))
            .collect();
        Self {
            fft,
            window,
            ring: vec![0.0; FFT_SIZE],
            write_idx: 0,
            samples_since_hop: 0,
            scratch: vec![Complex::new(0.0, 0.0); FFT_SIZE],
            bins_db: [-90.0; 31],
        }
    }

    pub fn reset(&mut self) {
        self.ring.fill(0.0);
        self.write_idx = 0;
        self.samples_since_hop = 0;
        self.bins_db = [-90.0; 31];
    }

    pub fn push_sample(&mut self, sample: f32, sample_rate: f32) {
        self.ring[self.write_idx] = sample;
        self.write_idx = (self.write_idx + 1) % FFT_SIZE;
        self.samples_since_hop += 1;

        if self.samples_since_hop >= 512 {
            self.samples_since_hop = 0;
            self.compute_bins(sample_rate);
        }
    }

    fn compute_bins(&mut self, sample_rate: f32) {
        for i in 0..FFT_SIZE {
            let idx = (self.write_idx + i) % FFT_SIZE;
            self.scratch[i] = Complex::new(self.ring[idx] * self.window[i], 0.0);
        }
        self.fft.process(&mut self.scratch);

        let bin_hz = sample_rate / FFT_SIZE as f32;
        let norm = 2.0 / (FFT_SIZE as f32 * 0.5); // Hann window coherent gain compensation
        let half_step = 2.0_f32.powf(1.0 / 6.0);

        for (b_idx, &center_hz) in ISO_31_BANDS_HZ.iter().enumerate() {
            let f_lo = center_hz / half_step;
            let f_hi = center_hz * half_step;
            let k_lo = (f_lo / bin_hz).floor().max(1.0) as usize;
            let k_hi = (f_hi / bin_hz).ceil().min((FFT_SIZE / 2 - 1) as f32) as usize;

            let mut power_sum = 0.0_f32;
            let mut count = 0usize;
            for k in k_lo..=k_hi {
                let mag = self.scratch[k].norm() * norm;
                power_sum += mag * mag;
                count += 1;
            }
            let rms = if count > 0 {
                (power_sum / count as f32).sqrt()
            } else {
                0.0
            };
            let db = linear_to_db(rms).clamp(-90.0, 0.0);
            // Fast attack, smooth decay
            if db > self.bins_db[b_idx] {
                self.bins_db[b_idx] = self.bins_db[b_idx] * 0.35 + db * 0.65;
            } else {
                self.bins_db[b_idx] = self.bins_db[b_idx] * 0.82 + db * 0.18;
            }
        }
    }
}

impl Default for RtaAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}
