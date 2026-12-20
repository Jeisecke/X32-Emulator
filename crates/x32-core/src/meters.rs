use serde::{Deserialize, Serialize};

fn default_db_16() -> [f32; 16] {
    [-120.0; 16]
}
fn default_db_6() -> [f32; 6] {
    [-120.0; 6]
}
fn default_gr_6() -> [f32; 6] {
    [0.0; 6]
}

/// Real-time metering snapshot emitted by the DSP thread for the 60 FPS UI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MeterSnapshot {
    /// Pre-fader input channel peak/RMS levels in dBFS (-120..+6)
    pub ch_pre_db: [f32; 32],
    /// Post-fader input channel levels in dBFS
    pub ch_post_db: [f32; 32],
    /// Gate gain reduction in dB (0..60)
    pub ch_gate_gr_db: [f32; 32],
    /// Compressor gain reduction in dB (0..40)
    pub ch_comp_gr_db: [f32; 32],

    /// Aux In 1-8 levels in dBFS
    pub aux_db: [f32; 8],
    /// FX Return 1-4 stereo levels in dBFS
    pub fx_rtn_db: [[f32; 2]; 4],

    /// Mix Bus 1-16 levels in dBFS
    pub bus_db: [f32; 16],
    /// Mix Bus 1-16 compressor GR in dB
    pub bus_comp_gr_db: [f32; 16],

    /// Matrix 1-6 levels in dBFS
    pub matrix_db: [f32; 6],

    /// Main L, Main R, Main M/C levels in dBFS
    pub main_lr_db: [f32; 2],
    pub main_mc_db: f32,
    pub main_comp_gr_db: f32,

    /// Solo / Monitor bus L/R levels in dBFS
    pub solo_lr_db: [f32; 2],

    /// Physical stage / PA output levels in dBFS (measured after Patchbay!)
    pub main_pa_db: [f32; 2],
    pub sub_db: f32,
    pub wedge_db: [f32; 4],

    /// Stage stem raw input levels in dBFS
    pub stage_stem_db: [f32; 32],
    /// Live audio interface / microphone L/R input levels in dBFS
    pub live_in_db: [f32; 2],

    /// 31-band ISO Real-Time Analyzer spectrum in dBFS (-90..0)
    pub rta_bins_db: [f32; 31],

    /// Live FX Rack Slot 1-8 stereo input levels in dBFS
    pub fx_in_db: [[f32; 2]; 8],
    /// Live FX Rack Slot 1-8 stereo output levels in dBFS
    pub fx_out_db: [[f32; 2]; 8],
    /// Live FX Rack Slot 1-8 gain reduction in dB
    pub fx_gr_db: [f32; 8],
    /// Live Combinator 5-band gain reduction per FX slot in dB
    pub fx_band_gr_db: [[f32; 5]; 8],

    /// Output 1-16 levels in dBFS
    #[serde(default = "default_db_16")]
    pub out16_db: [f32; 16],
    /// Aux Out 1-6 levels in dBFS
    #[serde(default = "default_db_6")]
    pub aux_out_db: [f32; 6],
    /// Ultranet P16 Out 1-16 levels in dBFS
    #[serde(default = "default_db_16")]
    pub p16_db: [f32; 16],
    /// Matrix 1-6 compressor GR in dB
    #[serde(default = "default_gr_6")]
    pub matrix_comp_gr_db: [f32; 6],
}

impl Default for MeterSnapshot {
    fn default() -> Self {
        Self {
            ch_pre_db: [-120.0; 32],
            ch_post_db: [-120.0; 32],
            ch_gate_gr_db: [0.0; 32],
            ch_comp_gr_db: [0.0; 32],
            aux_db: [-120.0; 8],
            fx_rtn_db: [[-120.0; 2]; 4],
            bus_db: [-120.0; 16],
            bus_comp_gr_db: [0.0; 16],
            matrix_db: [-120.0; 6],
            main_lr_db: [-120.0; 2],
            main_mc_db: -120.0,
            main_comp_gr_db: 0.0,
            solo_lr_db: [-120.0; 2],
            main_pa_db: [-120.0; 2],
            sub_db: -120.0,
            wedge_db: [-120.0; 4],
            stage_stem_db: [-120.0; 32],
            live_in_db: [-120.0; 2],
            rta_bins_db: [-90.0; 31],
            fx_in_db: [[-120.0; 2]; 8],
            fx_out_db: [[-120.0; 2]; 8],
            fx_gr_db: [0.0; 8],
            fx_band_gr_db: [[0.0; 5]; 8],
            out16_db: [-120.0; 16],
            aux_out_db: [-120.0; 6],
            p16_db: [-120.0; 16],
            matrix_comp_gr_db: [0.0; 6],
        }
    }
}
