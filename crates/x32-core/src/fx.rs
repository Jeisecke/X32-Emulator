use serde::{Deserialize, Serialize};

/// Category grouping for X32 Effects Rack algorithms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FxCategory {
    Reverb,
    Delay,
    Modulation,
    Dynamics,
    EqEnhancer,
    Utility,
}

impl FxCategory {
    pub const ALL: [Self; 6] = [
        Self::Reverb,
        Self::Delay,
        Self::Modulation,
        Self::Dynamics,
        Self::EqEnhancer,
        Self::Utility,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Reverb => "Reverb",
            Self::Delay => "Delay",
            Self::Modulation => "Mod / Pitch",
            Self::Dynamics => "Dynamics",
            Self::EqEnhancer => "EQ / Enhancer",
            Self::Utility => "Utility",
        }
    }

    pub fn tag(self) -> &'static str {
        match self {
            Self::Reverb => "REV",
            Self::Delay => "DLY",
            Self::Modulation => "MOD",
            Self::Dynamics => "DYN",
            Self::EqEnhancer => "EQ+",
            Self::Utility => "UTL",
        }
    }
}

/// Supported X32 Effect Rack algorithms (32 active FX + Bypass).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FxType {
    // Reverbs
    HallReverb,
    VintageReverb,
    PlateReverb,
    VintageRoom,
    Ambience,
    GatedReverb,
    // Delays
    StereoDelay,
    ThreeTapDelay,
    ModulationDelay,
    DelayChamber,
    // Modulation & Pitch
    VintageChorus,
    StereoFlanger,
    StereoPhaser,
    TremoloPanner,
    StereoPitch,
    RotarySpeaker,
    MoodFilter,
    // Dynamics / Vintage Compressors
    UltimoComp,
    LeisureComp,
    FairComp,
    Combinator,
    PrecisionLimiter,
    DeEsser,
    // EQ & Enhancers
    DualGeq31,
    TruEq31,
    XtecEq1,
    XtecEq5,
    WaveDesigner,
    StereoExciter,
    TubeStage,
    SubOctaver,
    StereoImager,
    // Utility
    Bypass,
}

impl FxType {
    pub const ALL: [Self; 33] = [
        Self::HallReverb,
        Self::VintageReverb,
        Self::PlateReverb,
        Self::VintageRoom,
        Self::Ambience,
        Self::GatedReverb,
        Self::StereoDelay,
        Self::ThreeTapDelay,
        Self::ModulationDelay,
        Self::DelayChamber,
        Self::VintageChorus,
        Self::StereoFlanger,
        Self::StereoPhaser,
        Self::TremoloPanner,
        Self::StereoPitch,
        Self::RotarySpeaker,
        Self::MoodFilter,
        Self::UltimoComp,
        Self::LeisureComp,
        Self::FairComp,
        Self::Combinator,
        Self::PrecisionLimiter,
        Self::DeEsser,
        Self::DualGeq31,
        Self::TruEq31,
        Self::XtecEq1,
        Self::XtecEq5,
        Self::WaveDesigner,
        Self::StereoExciter,
        Self::TubeStage,
        Self::SubOctaver,
        Self::StereoImager,
        Self::Bypass,
    ];

    pub const SHORT_LABELS: [&'static str; 33] = [
        "Hall",
        "VintRev",
        "Plate",
        "VintRm",
        "Ambience",
        "GatedRv",
        "StDelay",
        "3TapDly",
        "ModDly",
        "DlyChmb",
        "DimCho",
        "Flanger",
        "Phaser",
        "TremPan",
        "Pitch",
        "Rotary",
        "MoodFlt",
        "1176",
        "LA-2A",
        "Fair670",
        "Combin",
        "Limiter",
        "DeEsser",
        "GEQ31",
        "TruEQ31",
        "XTEC1",
        "XTEC5",
        "WaveDes",
        "Exciter",
        "Tube",
        "SubOct",
        "Imager",
        "Bypass",
    ];

    pub fn category(self) -> FxCategory {
        match self {
            Self::HallReverb
            | Self::VintageReverb
            | Self::PlateReverb
            | Self::VintageRoom
            | Self::Ambience
            | Self::GatedReverb => FxCategory::Reverb,
            Self::StereoDelay
            | Self::ThreeTapDelay
            | Self::ModulationDelay
            | Self::DelayChamber => FxCategory::Delay,
            Self::VintageChorus
            | Self::StereoFlanger
            | Self::StereoPhaser
            | Self::TremoloPanner
            | Self::StereoPitch
            | Self::RotarySpeaker
            | Self::MoodFilter => FxCategory::Modulation,
            Self::UltimoComp
            | Self::LeisureComp
            | Self::FairComp
            | Self::Combinator
            | Self::PrecisionLimiter
            | Self::DeEsser => FxCategory::Dynamics,
            Self::DualGeq31
            | Self::TruEq31
            | Self::XtecEq1
            | Self::XtecEq5
            | Self::WaveDesigner
            | Self::StereoExciter
            | Self::TubeStage
            | Self::SubOctaver
            | Self::StereoImager => FxCategory::EqEnhancer,
            Self::Bypass => FxCategory::Utility,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::HallReverb => "Hall Reverb",
            Self::VintageReverb => "Vintage Reverb (EMT250)",
            Self::PlateReverb => "Plate Reverb",
            Self::VintageRoom => "Vintage Room (Quantec)",
            Self::Ambience => "Ambience",
            Self::GatedReverb => "Gated Reverb",
            Self::StereoDelay => "Stereo Delay",
            Self::ThreeTapDelay => "3-Tap Delay",
            Self::ModulationDelay => "Modulation Delay",
            Self::DelayChamber => "Delay + Chamber",
            Self::VintageChorus => "Dimensional Chorus",
            Self::StereoFlanger => "Stereo Flanger",
            Self::StereoPhaser => "Stereo Phaser",
            Self::TremoloPanner => "Tremolo / Panner",
            Self::StereoPitch => "Stereo Pitch Shifter",
            Self::RotarySpeaker => "Rotary Speaker (Leslie)",
            Self::MoodFilter => "Mood Filter (Moog VCF)",
            Self::UltimoComp => "Ultimo Comp (1176)",
            Self::LeisureComp => "Leisure Comp (LA-2A)",
            Self::FairComp => "Fair Comp (670)",
            Self::Combinator => "Combinator (5-Band)",
            Self::PrecisionLimiter => "Precision Limiter",
            Self::DeEsser => "Dual DeEsser",
            Self::DualGeq31 => "Dual GEQ 31",
            Self::TruEq31 => "TruEQ 31 (Prop-Q)",
            Self::XtecEq1 => "XTEC-EQ1 (Pultec EQP-1A)",
            Self::XtecEq5 => "XTEC-EQ5 (Pultec MEQ-5)",
            Self::WaveDesigner => "Wave Designer",
            Self::StereoExciter => "Stereo Exciter",
            Self::TubeStage => "Tube / Tape Stage",
            Self::SubOctaver => "Sub Octaver",
            Self::StereoImager => "Stereo Imager",
            Self::Bypass => "Bypass",
        }
    }

    pub fn short_label(self) -> &'static str {
        let idx = Self::ALL.iter().position(|&t| t == self).unwrap_or(32);
        Self::SHORT_LABELS[idx]
    }

    pub fn is_send_effect(self) -> bool {
        matches!(
            self,
            Self::HallReverb
                | Self::VintageReverb
                | Self::PlateReverb
                | Self::VintageRoom
                | Self::Ambience
                | Self::GatedReverb
                | Self::StereoDelay
                | Self::ThreeTapDelay
                | Self::ModulationDelay
                | Self::DelayChamber
                | Self::VintageChorus
                | Self::StereoPitch
        )
    }
}

/// Effect source selection (used for Slots 1..4 in Send/Return mode).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FxSource {
    Insert,
    MixBus(usize),
}

fn default_rev_size() -> f32 {
    0.7
}
fn default_rev_mod_depth() -> f32 {
    0.25
}
fn default_dly_tap3_factor() -> f32 {
    0.5
}
fn default_mod_feedback() -> f32 {
    0.35
}
fn default_mod_tone_hz() -> f32 {
    4500.0
}
fn default_pitch_cents() -> f32 {
    12.0
}
fn default_half() -> f32 {
    0.5
}
fn default_one() -> f32 {
    1.0
}
fn default_true() -> bool {
    true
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
    #[serde(default = "default_rev_size")]
    pub rev_size: f32,
    #[serde(default = "default_rev_mod_depth")]
    pub rev_mod_depth: f32,

    // Delay parameters
    pub dly_time_l_ms: f32,
    pub dly_time_r_ms: f32,
    pub dly_feedback: f32,
    pub dly_cross_fb: f32,
    pub dly_hi_cut_hz: f32,
    #[serde(default = "default_dly_tap3_factor")]
    pub dly_tap3_factor: f32,

    // Modulation & Pitch parameters
    pub cho_rate_hz: f32,
    pub cho_depth: f32,
    pub cho_mix: f32,
    #[serde(default = "default_mod_feedback")]
    pub mod_feedback: f32,
    #[serde(default = "default_mod_tone_hz")]
    pub mod_tone_hz: f32,
    #[serde(default)]
    pub pitch_semitones: f32,
    #[serde(default = "default_pitch_cents")]
    pub pitch_cents: f32,

    // Dual 31-band GEQ gains (-15.0 .. +15.0 dB) for Channel A & B
    pub geq_left: [f32; 31],
    pub geq_right: [f32; 31],
    #[serde(default = "default_true")]
    pub geq_stereo_link: bool,

    // Dynamics & Enhancer parameters
    pub dyn_input_db: f32,
    pub dyn_threshold_db: f32,
    pub dyn_output_db: f32,
    pub dyn_attack: f32,
    pub dyn_release: f32,
    pub dyn_ratio: f32,
    #[serde(default = "default_half")]
    pub dyn_knee_or_bias: f32,
    #[serde(default = "default_half")]
    pub dyn_extra: f32,
    #[serde(default = "default_one")]
    pub fx_mix: f32,
}

impl FxSlot {
    pub fn default_for_slot(index: usize) -> Self {
        let (fx_type, insert_mode, source) = match index {
            0 => (FxType::VintageReverb, false, FxSource::MixBus(12)), // Bus 13
            1 => (FxType::StereoDelay, false, FxSource::MixBus(13)),   // Bus 14
            2 => (FxType::PlateReverb, false, FxSource::MixBus(14)),   // Bus 15
            3 => (FxType::VintageChorus, false, FxSource::MixBus(15)), // Bus 16
            4 => (FxType::DualGeq31, true, FxSource::Insert),
            5 => (FxType::UltimoComp, true, FxSource::Insert),
            6 => (FxType::LeisureComp, true, FxSource::Insert),
            _ => (FxType::Combinator, true, FxSource::Insert),
        };
        Self {
            index,
            fx_type,
            insert_mode,
            source_left: source,
            source_right: source,
            rev_pre_delay_ms: 22.0,
            rev_decay_s: if index == 2 { 2.2 } else { 1.6 },
            rev_damp_hz: 6500.0,
            rev_low_cut_hz: 120.0,
            rev_size: 0.7,
            rev_mod_depth: 0.25,
            dly_time_l_ms: 360.0,
            dly_time_r_ms: 480.0,
            dly_feedback: 0.32,
            dly_cross_fb: 0.15,
            dly_hi_cut_hz: 5500.0,
            dly_tap3_factor: 0.5,
            cho_rate_hz: 0.65,
            cho_depth: 0.55,
            cho_mix: 0.85,
            mod_feedback: 0.35,
            mod_tone_hz: 4500.0,
            pitch_semitones: 0.0,
            pitch_cents: 12.0,
            geq_left: [0.0; 31],
            geq_right: [0.0; 31],
            geq_stereo_link: true,
            dyn_input_db: 0.0,
            dyn_threshold_db: -6.0,
            dyn_output_db: 0.0,
            dyn_attack: 0.5,
            dyn_release: 0.4,
            dyn_ratio: 8.0,
            dyn_knee_or_bias: 0.5,
            dyn_extra: 0.5,
            fx_mix: 1.0,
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
