use serde::{Deserialize, Serialize};

/// Supported X32 Effect Rack algorithms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FxType {
    VintageReverb,
    HallReverb,
    StereoDelay,
    VintageChorus,
    DualGeq31,
    PrecisionLimiter,
    UltimoComp,
    Bypass,
}

impl FxType {
    pub const ALL: [Self; 8] = [
        Self::VintageReverb,
        Self::HallReverb,
        Self::StereoDelay,
        Self::VintageChorus,
        Self::DualGeq31,
        Self::PrecisionLimiter,
        Self::UltimoComp,
        Self::Bypass,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::VintageReverb => "Vintage Reverb",
            Self::HallReverb => "Hall Reverb",
            Self::StereoDelay => "Stereo Delay",
            Self::VintageChorus => "Vintage Chorus",
            Self::DualGeq31 => "Dual GEQ 31",
            Self::PrecisionLimiter => "Precision Limiter",
            Self::UltimoComp => "Ultimo Comp",
            Self::Bypass => "Bypass",
        }
    }

    pub fn is_send_effect(self) -> bool {
        matches!(
            self,
            Self::VintageReverb | Self::HallReverb | Self::StereoDelay | Self::VintageChorus
        )
    }
}

/// Effect source selection (used for Slots 1..4 in Send/Return mode).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FxSource {
    Insert,
    MixBus(usize),
}

/// Parameters for one of the 8 stereo FX slots.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FxSlot {
    pub index: usize,
    pub fx_type: FxType,
    pub insert_mode: bool,
    pub source_left: FxSource,
    pub source_right: FxSource,

    // Reverb parameters
    pub rev_pre_delay_ms: f32,
    pub rev_decay_s: f32,
    pub rev_damp_hz: f32,
    pub rev_low_cut_hz: f32,

    // Delay parameters
    pub dly_time_l_ms: f32,
    pub dly_time_r_ms: f32,
    pub dly_feedback: f32,
    pub dly_cross_fb: f32,
    pub dly_hi_cut_hz: f32,

    // Chorus parameters
    pub cho_rate_hz: f32,
    pub cho_depth: f32,
    pub cho_mix: f32,

    // Dual 31-band GEQ gains (-15.0 .. +15.0 dB) for Channel A & B
    pub geq_left: [f32; 31],
    pub geq_right: [f32; 31],

    // Limiter / Ultimo Comp parameters
    pub dyn_input_db: f32,
    pub dyn_threshold_db: f32,
    pub dyn_output_db: f32,
    pub dyn_attack: f32,
    pub dyn_release: f32,
    pub dyn_ratio: f32,
}

impl FxSlot {
    pub fn default_for_slot(index: usize) -> Self {
        let (fx_type, insert_mode, source) = match index {
            0 => (FxType::VintageReverb, false, FxSource::MixBus(12)), // Bus 13
            1 => (FxType::StereoDelay, false, FxSource::MixBus(13)),   // Bus 14
            2 => (FxType::HallReverb, false, FxSource::MixBus(14)),    // Bus 15
            3 => (FxType::VintageChorus, false, FxSource::MixBus(15)), // Bus 16
            4 => (FxType::DualGeq31, true, FxSource::Insert),
            5 => (FxType::PrecisionLimiter, true, FxSource::Insert),
            6 => (FxType::UltimoComp, true, FxSource::Insert),
            _ => (FxType::Bypass, true, FxSource::Insert),
        };
        Self {
            index,
            fx_type,
            insert_mode,
            source_left: source,
            source_right: source,
            rev_pre_delay_ms: 22.0,
            rev_decay_s: if index == 2 { 2.4 } else { 1.6 },
            rev_damp_hz: 6500.0,
            rev_low_cut_hz: 120.0,
            dly_time_l_ms: 360.0,
            dly_time_r_ms: 480.0,
            dly_feedback: 0.32,
            dly_cross_fb: 0.15,
            dly_hi_cut_hz: 5500.0,
            cho_rate_hz: 0.65,
            cho_depth: 0.55,
            cho_mix: 0.85,
            geq_left: [0.0; 31],
            geq_right: [0.0; 31],
            dyn_input_db: 0.0,
            dyn_threshold_db: -6.0,
            dyn_output_db: 0.0,
            dyn_attack: 0.5,
            dyn_release: 0.4,
            dyn_ratio: 8.0,
        }
    }
}

/// Complete 8-slot X32 FX Rack.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FxRack {
    pub slots: [FxSlot; 8],
}

impl Default for FxRack {
    fn default() -> Self {
        Self {
            slots: std::array::from_fn(FxSlot::default_for_slot),
        }
    }
}

/// 31 ISO 1/3-octave center frequencies used in X32 GEQ & RTA.
pub const ISO_31_BANDS_HZ: [f32; 31] = [
    20.0, 25.0, 31.5, 40.0, 50.0, 63.0, 80.0, 100.0, 125.0, 160.0, 200.0, 250.0, 315.0, 400.0,
    500.0, 630.0, 800.0, 1000.0, 1250.0, 1600.0, 2000.0, 2500.0, 3150.0, 4000.0, 5000.0, 6300.0,
    8000.0, 10000.0, 12500.0, 16000.0, 20000.0,
];
