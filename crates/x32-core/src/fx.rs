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

/// Supported X32 Effect Rack algorithms (40 active FX + Bypass).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FxType {
    // Reverbs
    HallReverb,
    VintageReverb,
    PlateReverb,
    VintageRoom,
    Ambience,
    GatedReverb,
    ReverseReverb,
    // Delays & Combo FX
    StereoDelay,
    ThreeTapDelay,
    ModulationDelay,
    DelayChamber,
    ChorusChamber,
    FlangerChamber,
    DelayChorus,
    DelayFlanger,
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
    StereoEnhancer,
    SoundMaxer,
    GuitarAmp,
    TubeStage,
    SubOctaver,
    StereoImager,
    // Utility
    Bypass,
}

impl FxType {
    pub const ALL: [Self; 41] = [
        Self::HallReverb,
        Self::VintageReverb,
        Self::PlateReverb,
        Self::VintageRoom,
        Self::Ambience,
        Self::GatedReverb,
        Self::ReverseReverb,
        Self::StereoDelay,
        Self::ThreeTapDelay,
        Self::ModulationDelay,
        Self::DelayChamber,
        Self::ChorusChamber,
        Self::FlangerChamber,
        Self::DelayChorus,
        Self::DelayFlanger,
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
        Self::StereoEnhancer,
        Self::SoundMaxer,
        Self::GuitarAmp,
        Self::TubeStage,
        Self::SubOctaver,
        Self::StereoImager,
        Self::Bypass,
    ];

    pub const SHORT_LABELS: [&'static str; 41] = [
        "Hall",
        "VintRev",
        "Plate",
        "VintRm",
        "Ambience",
        "GatedRv",
        "RevRev",
        "StDelay",
        "3TapDly",
        "ModDly",
        "DlyChmb",
        "ChoChmb",
        "FlgChmb",
        "DlyCho",
        "DlyFlg",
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
        "Enhancr",
        "SndMax",
        "GtrAmp",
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
            | Self::GatedReverb
            | Self::ReverseReverb => FxCategory::Reverb,
            Self::StereoDelay
            | Self::ThreeTapDelay
            | Self::ModulationDelay
            | Self::DelayChamber
            | Self::ChorusChamber
            | Self::FlangerChamber
            | Self::DelayChorus
            | Self::DelayFlanger => FxCategory::Delay,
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
            | Self::StereoEnhancer
            | Self::SoundMaxer
            | Self::GuitarAmp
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
            Self::ReverseReverb => "Reverse Reverb (480L)",
            Self::StereoDelay => "Stereo Delay",
            Self::ThreeTapDelay => "3-Tap Delay",
            Self::ModulationDelay => "Modulation Delay",
            Self::DelayChamber => "Delay + Chamber",
            Self::ChorusChamber => "Chorus + Chamber",
            Self::FlangerChamber => "Flanger + Chamber",
            Self::DelayChorus => "Delay + Chorus",
            Self::DelayFlanger => "Delay + Flanger",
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
            Self::StereoEnhancer => "Stereo Enhancer",
            Self::SoundMaxer => "Sound Maxer (BBE Sonic)",
            Self::GuitarAmp => "Guitar Amp (Tube Sim)",
            Self::TubeStage => "Tube / Tape Stage",
            Self::SubOctaver => "Sub Octaver",
            Self::StereoImager => "Stereo Imager",
            Self::Bypass => "Bypass",
        }
    }

    pub fn short_label(self) -> &'static str {
        let idx = Self::ALL
            .iter()
            .position(|&t| t == self)
            .unwrap_or(Self::SHORT_LABELS.len() - 1);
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
                | Self::ReverseReverb
                | Self::StereoDelay
                | Self::ThreeTapDelay
                | Self::ModulationDelay
                | Self::DelayChamber
                | Self::ChorusChamber
                | Self::FlangerChamber
                | Self::DelayChorus
                | Self::DelayFlanger
                | Self::VintageChorus
                | Self::StereoPitch
        )
    }

    /// Returns true if this effect supports independent Dual Mono (Side A / Side B) insertion on two channels.
    pub fn is_dual_capable(self) -> bool {
        matches!(
            self,
            Self::DualGeq31
                | Self::TruEq31
                | Self::SubOctaver
                | Self::WaveDesigner
                | Self::SoundMaxer
                | Self::TubeStage
                | Self::DeEsser
                | Self::XtecEq1
                | Self::XtecEq5
                | Self::LeisureComp
                | Self::UltimoComp
                | Self::FairComp
                | Self::GuitarAmp
                | Self::StereoEnhancer
                | Self::StereoExciter
                | Self::StereoImager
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
fn default_maxer_lo() -> f32 {
    2.5
}
fn default_maxer_proc() -> f32 {
    3.5
}
fn default_five() -> f32 {
    5.0
}
fn default_enh_freq() -> f32 {
    25.0
}
fn default_enh_gain() -> f32 {
    30.0
}
fn default_fifty() -> f32 {
    50.0
}
fn default_hundred() -> f32 {
    100.0
}
fn default_thirty() -> f32 {
    30.0
}
fn default_ten() -> f32 {
    10.0
}
fn default_twenty() -> f32 {
    20.0
}
fn default_twenty_four() -> f32 {
    24.0
}
fn default_twenty_eight() -> f32 {
    28.0
}
fn default_thirty_four() -> f32 {
    34.0
}
fn default_forty() -> f32 {
    40.0
}
fn default_thirty_five() -> f32 {
    35.0
}
fn default_twenty_five() -> f32 {
    25.0
}
fn default_four() -> f32 {
    4.0
}
fn default_one_u8() -> u8 {
    1
}
fn default_two_u8() -> u8 {
    2
}
fn default_vroom_hi_cut() -> f32 {
    14000.0
}
fn default_tube_lo_cut() -> f32 {
    20.0
}
fn default_tube_hi_cut() -> f32 {
    20000.0
}
fn default_tube_lo_freq() -> f32 {
    120.0
}
fn default_tube_hi_freq() -> f32 {
    4000.0
}
fn default_lim_output() -> f32 {
    -0.5
}
fn default_lim_attack() -> f32 {
    0.20
}
fn default_lim_release() -> f32 {
    120.0
}
fn default_seven_u8() -> u8 {
    7
}
fn default_six_u8() -> u8 {
    6
}
fn default_four_u8() -> u8 {
    4
}
fn default_vrev_hi_cut() -> f32 {
    13000.0
}
fn default_six() -> f32 {
    6.0
}
fn default_comb_release() -> f32 {
    250.0
}
fn default_zero_f32_5() -> [f32; 5] {
    [0.0; 5]
}
fn default_false_5() -> [bool; 5] {
    [false; 5]
}
fn default_sixty() -> f32 {
    60.0
}
fn default_seventy() -> f32 {
    70.0
}
fn default_eighty() -> f32 {
    80.0
}
fn default_fifteen() -> f32 {
    15.0
}
fn default_two_hundred() -> f32 {
    200.0
}
fn default_one_eighty() -> f32 {
    180.0
}
fn default_twelve_k() -> f32 {
    12000.0
}
fn default_six_k() -> f32 {
    6000.0
}
fn default_five_u8() -> u8 {
    5
}
fn default_six_mod_u8() -> u8 {
    6
}
fn default_zero_three_two() -> f32 {
    0.32
}
fn default_zero_seven() -> f32 {
    0.7
}
fn default_zero_seven_five() -> f32 {
    0.75
}
fn default_neg_zero_seven() -> f32 {
    -0.7
}
fn default_eight() -> f32 {
    8.0
}
fn default_ninety() -> f32 {
    90.0
}
fn default_sixteen_k() -> f32 {
    16000.0
}
fn default_rotary_lo() -> f32 {
    0.7
}
fn default_rotary_hi() -> f32 {
    6.2
}
fn default_exc_tune() -> f32 {
    3500.0
}
fn default_exc_harmonics() -> f32 {
    45.0
}
fn default_one_k() -> f32 {
    1000.0
}
fn default_one_fifty() -> f32 {
    150.0
}
fn default_dly_tap_gain() -> f32 {
    0.7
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

    // Hardware active / bypass toggles (A = main/left, B = right for dual units)
    #[serde(default = "default_true")]
    pub fx_active: bool,
    #[serde(default = "default_true")]
    pub fx_active_b: bool,

    // Sound Maxer (Dual BBE Sonic Maximizer) Channel A & B parameters
    #[serde(default = "default_maxer_lo")]
    pub maxer_lo_a: f32,
    #[serde(default = "default_maxer_proc")]
    pub maxer_proc_a: f32,
    #[serde(default)]
    pub maxer_gain_a: f32,
    #[serde(default = "default_maxer_lo")]
    pub maxer_lo_b: f32,
    #[serde(default = "default_maxer_proc")]
    pub maxer_proc_b: f32,
    #[serde(default)]
    pub maxer_gain_b: f32,

    // Stereo Enhancer parameters (Out Gain -12..+12, Spread 0..100, Bass/Mid/Hi Gain 0..100, Freq/Q 1..50, Solo)
    #[serde(default)]
    pub enh_out_gain_db: f32,
    #[serde(default)]
    pub enh_solo: bool,
    #[serde(default = "default_fifty")]
    pub enh_spread: f32,
    #[serde(default = "default_enh_gain")]
    pub enh_bass_gain: f32,
    #[serde(default = "default_enh_freq")]
    pub enh_bass_freq: f32,
    #[serde(default = "default_enh_gain")]
    pub enh_mid_gain: f32,
    #[serde(default = "default_enh_freq")]
    pub enh_mid_q: f32,
    #[serde(default = "default_enh_gain")]
    pub enh_hi_gain: f32,
    #[serde(default = "default_enh_freq")]
    pub enh_hi_freq: f32,

    // XTEC-EQ5 extra hardware controls (Transformer ON/OFF, output Gain -12..+12 dB)
    #[serde(default = "default_true")]
    pub xtec_transformer: bool,
    #[serde(default)]
    pub xtec_gain_db: f32,

    // Fair Compressor extra controls (Bias 0..100%, Balance 0..100%, M/S mode)
    #[serde(default = "default_fifty")]
    pub fair_bias_pct: f32,
    #[serde(default = "default_fifty")]
    pub fair_balance_pct: f32,
    #[serde(default)]
    pub fair_ms_mode: bool,

    // Guitar Amp (Tube Amp Simulator) parameters (0.0..10.0 + Cabinet emulation)
    #[serde(default = "default_five")]
    pub amp_preamp: f32,
    #[serde(default = "default_five")]
    pub amp_buzz: f32,
    #[serde(default = "default_five")]
    pub amp_punch: f32,
    #[serde(default = "default_five")]
    pub amp_crunch: f32,
    #[serde(default = "default_five")]
    pub amp_drive: f32,
    #[serde(default = "default_five")]
    pub amp_level: f32,
    #[serde(default = "default_five")]
    pub amp_low: f32,
    #[serde(default = "default_five")]
    pub amp_high: f32,
    #[serde(default = "default_true")]
    pub amp_cabinet: bool,

    // Sub Octaver (Dual Channel A & B) parameters
    #[serde(default = "default_hundred")]
    pub sub_dry_a: f32,
    #[serde(default)]
    pub sub_range_a: u8,
    #[serde(default = "default_thirty")]
    pub sub_oct1_a: f32,
    #[serde(default = "default_ten")]
    pub sub_oct2_a: f32,
    #[serde(default = "default_hundred")]
    pub sub_dry_b: f32,
    #[serde(default)]
    pub sub_range_b: u8,
    #[serde(default = "default_thirty")]
    pub sub_oct1_b: f32,
    #[serde(default = "default_ten")]
    pub sub_oct2_b: f32,

    // Vintage Room (Quantec QRS Layer 1 & Layer 2) parameters
    #[serde(default)]
    pub vroom_freeze: bool,
    #[serde(default = "default_twenty_four")]
    pub vroom_size: f32,
    #[serde(default = "default_twenty")]
    pub vroom_density: f32,
    #[serde(default = "default_forty")]
    pub vroom_er_level: f32,
    #[serde(default)]
    pub vroom_level_db: f32,
    #[serde(default = "default_one_u8")]
    pub vroom_lo_mult_idx: u8,
    #[serde(default = "default_two_u8")]
    pub vroom_hi_mult_idx: u8,
    #[serde(default = "default_vroom_hi_cut")]
    pub vroom_hi_cut_hz: f32,
    #[serde(default = "default_twenty_eight")]
    pub vroom_er_l_ms: f32,
    #[serde(default = "default_thirty_four")]
    pub vroom_er_r_ms: f32,

    // Dual Tube Stage / Overdrive (Layer 1 & Layer 2) parameters
    #[serde(default = "default_thirty_five")]
    pub tube_drive: f32,
    #[serde(default = "default_thirty")]
    pub tube_even: f32,
    #[serde(default = "default_twenty_five")]
    pub tube_odd: f32,
    #[serde(default)]
    pub tube_gain_db: f32,
    #[serde(default = "default_tube_lo_cut")]
    pub tube_lo_cut_hz: f32,
    #[serde(default = "default_tube_hi_cut")]
    pub tube_hi_cut_hz: f32,
    #[serde(default)]
    pub tube_lo_gain_db: f32,
    #[serde(default = "default_tube_lo_freq")]
    pub tube_lo_freq_hz: f32,
    #[serde(default)]
    pub tube_hi_gain_db: f32,
    #[serde(default = "default_tube_hi_freq")]
    pub tube_hi_freq_hz: f32,

    // Precision Limiter parameters
    #[serde(default = "default_five")]
    pub lim_input_db: f32,
    #[serde(default = "default_lim_output")]
    pub lim_output_db: f32,
    #[serde(default = "default_true")]
    pub lim_stereo_link: bool,
    #[serde(default)]
    pub lim_auto_gain: bool,
    #[serde(default = "default_twenty")]
    pub lim_squeeze: f32,
    #[serde(default = "default_four")]
    pub lim_knee_db: f32,
    #[serde(default = "default_lim_attack")]
    pub lim_attack_ms: f32,
    #[serde(default = "default_lim_release")]
    pub lim_release_ms: f32,

    // Vintage Reverb / EMT 250 (Layer 1 & Layer 2) parameters
    #[serde(default)]
    pub vrev_rear: bool,
    #[serde(default = "default_true")]
    pub vrev_vintage: bool,
    #[serde(default = "default_seven_u8")]
    pub vrev_decay_idx: u8,
    #[serde(default = "default_one_u8")]
    pub vrev_lo_mult_idx: u8,
    #[serde(default = "default_two_u8")]
    pub vrev_hi_mult_idx: u8,
    #[serde(default = "default_vrev_hi_cut")]
    pub vrev_hi_cut_hz: f32,
    #[serde(default)]
    pub vrev_level_db: f32,

    // Stereo Combinator (5-Band Multiband + SBC) parameters
    #[serde(default = "default_six")]
    pub comb_attack: f32,
    #[serde(default = "default_comb_release")]
    pub comb_release_ms: f32,
    #[serde(default)]
    pub comb_auto_rel: bool,
    #[serde(default = "default_five")]
    pub comb_sbc_speed: f32,
    #[serde(default = "default_true")]
    pub comb_sbc_on: bool,
    #[serde(default)]
    pub comb_xover: f32,
    #[serde(default = "default_true")]
    pub comb_slope_48db: bool,
    #[serde(default = "default_six_u8")]
    pub comb_ratio_idx: u8,
    #[serde(default)]
    pub comb_band_sel: u8,
    #[serde(default)]
    pub comb_band_solo: bool,
    #[serde(default = "default_zero_f32_5")]
    pub comb_band_thr: [f32; 5],
    #[serde(default = "default_zero_f32_5")]
    pub comb_band_gain: [f32; 5],
    #[serde(default = "default_false_5")]
    pub comb_band_lock: [bool; 5],

    // XTEC EQ1 (Pultec EQP-1A) parameters
    #[serde(default)]
    pub xtec1_lo_boost: f32,
    #[serde(default)]
    pub xtec1_lo_att: f32,
    #[serde(default = "default_two_u8")]
    pub xtec1_lo_freq_idx: u8,
    #[serde(default = "default_five")]
    pub xtec1_hi_bw: f32,
    #[serde(default)]
    pub xtec1_hi_boost: f32,
    #[serde(default = "default_four_u8")]
    pub xtec1_hi_freq_idx: u8,
    #[serde(default)]
    pub xtec1_hi_att: f32,
    #[serde(default = "default_one_u8")]
    pub xtec1_att_sel_idx: u8,

    // Wave Designer (Dual Channel A & B) parameters
    #[serde(default)]
    pub wd_attack_a: f32,
    #[serde(default)]
    pub wd_sustain_a: f32,
    #[serde(default)]
    pub wd_gain_a: f32,
    #[serde(default)]
    pub wd_attack_b: f32,
    #[serde(default)]
    pub wd_sustain_b: f32,
    #[serde(default)]
    pub wd_gain_b: f32,

    // Manual-exact Reverb parameters (Hall, Plate, Ambience, Gated, Reverse)
    #[serde(default = "default_sixty")]
    pub rev_diff: f32,
    #[serde(default = "default_hundred")]
    pub rev_shape: f32,
    #[serde(default = "default_one")]
    pub rev_bass_mult: f32,
    #[serde(default = "default_two_hundred")]
    pub rev_xover_hz: f32,
    #[serde(default = "default_thirty_five")]
    pub rev_mod_speed: f32,
    #[serde(default = "default_twelve_k")]
    pub rev_hi_cut_hz: f32,
    #[serde(default)]
    pub rev_level_db: f32,
    #[serde(default = "default_fifty")]
    pub rev_tail_gain: f32,
    #[serde(default = "default_fifteen")]
    pub rev_attack_ms: f32,
    #[serde(default = "default_seventy")]
    pub rev_density: f32,
    #[serde(default = "default_twenty_five")]
    pub rev_spread: f32,
    #[serde(default = "default_one_eighty")]
    pub rev_rise_ms: f32,
    #[serde(default = "default_six_k")]
    pub rev_hi_shelf_hz: f32,
    #[serde(default)]
    pub rev_hi_shelf_db: f32,

    // Manual-exact Delay & Combo FX parameters
    #[serde(default)]
    pub dly_mode: u8, // 0=ST, 1=X, 2=M
    #[serde(default = "default_five_u8")]
    pub dly_factor_l_idx: u8,
    #[serde(default = "default_five_u8")]
    pub dly_factor_r_idx: u8,
    #[serde(default)]
    pub dly_offset_lr_ms: f32,
    #[serde(default = "default_eighty")]
    pub dly_lo_cut_hz: f32,
    #[serde(default = "default_hundred")]
    pub dly_feed_lo_cut_hz: f32,
    #[serde(default = "default_six_k")]
    pub dly_feed_hi_cut_hz: f32,
    #[serde(default = "default_zero_three_two")]
    pub dly_feed_r: f32,
    #[serde(default)]
    pub dly_pattern_idx: u8,
    #[serde(default = "default_half")]
    pub dly_tap_a_factor: f32,
    #[serde(default = "default_dly_tap_gain")]
    pub dly_tap_a_gain: f32,
    #[serde(default = "default_neg_zero_seven")]
    pub dly_tap_a_pan: f32,
    #[serde(default = "default_zero_seven_five")]
    pub dly_tap_b_factor: f32,
    #[serde(default = "default_zero_seven")]
    pub dly_tap_b_gain: f32,
    #[serde(default = "default_zero_seven")]
    pub dly_tap_b_pan: f32,
    #[serde(default = "default_one")]
    pub dly_base_gain: f32,
    #[serde(default)]
    pub dly_base_pan: f32,
    #[serde(default)]
    pub dly_mono: bool,
    #[serde(default)]
    pub dly_dry: f32,
    #[serde(default)]
    pub combo_balance: f32,

    // Manual-exact Modulation / Pitch / MoodFilter / Rotary / Exciter / Imager / DeEsser parameters
    #[serde(default = "default_fifty")]
    pub mod_width_l: f32,
    #[serde(default = "default_fifty")]
    pub mod_width_r: f32,
    #[serde(default = "default_eight")]
    pub mod_delay_l: f32,
    #[serde(default = "default_eight")]
    pub mod_delay_r: f32,
    #[serde(default = "default_ninety")]
    pub mod_phase_deg: f32,
    #[serde(default)]
    pub mod_wave_idx: u8,
    #[serde(default = "default_sixty")]
    pub mod_spread: f32,
    #[serde(default = "default_forty")]
    pub mod_lo_cut_hz: f32,
    #[serde(default = "default_sixteen_k")]
    pub mod_hi_cut_hz: f32,
    #[serde(default = "default_six_mod_u8")]
    pub mod_stages: u8,
    #[serde(default)]
    pub mod_env_mod: f32,
    #[serde(default)]
    pub mod_env_spd: f32,
    #[serde(default = "default_twenty_five")]
    pub mod_attack_ms: f32,
    #[serde(default = "default_twenty")]
    pub mod_hold_ms: f32,
    #[serde(default = "default_one_fifty")]
    pub mod_release_ms: f32,
    #[serde(default = "default_true")]
    pub mod_4pole: bool,
    #[serde(default)]
    pub mod_filter_mode: u8, // 0=LP, 1=HP, 2=BP, 3=Notch
    #[serde(default = "default_rotary_lo")]
    pub rotary_lo_speed: f32,
    #[serde(default = "default_rotary_hi")]
    pub rotary_hi_speed: f32,
    #[serde(default = "default_fifty")]
    pub rotary_accel: f32,
    #[serde(default = "default_forty")]
    pub rotary_distance: f32,
    #[serde(default)]
    pub rotary_balance: f32,
    #[serde(default)]
    pub rotary_stop: bool,
    #[serde(default)]
    pub rotary_fast: bool,
    #[serde(default)]
    pub pitch_delay_ms: f32,
    #[serde(default = "default_exc_tune")]
    pub exc_tune_hz: f32,
    #[serde(default = "default_forty")]
    pub exc_peak: f32,
    #[serde(default = "default_thirty")]
    pub exc_zero_fill: f32,
    #[serde(default)]
    pub exc_timbre: f32,
    #[serde(default = "default_exc_harmonics")]
    pub exc_harmonics: f32,
    #[serde(default)]
    pub exc_solo: bool,
    #[serde(default)]
    pub img_mono_pan: f32,
    #[serde(default)]
    pub img_stereo_pan: f32,
    #[serde(default)]
    pub img_shv_gain: f32,
    #[serde(default = "default_one_k")]
    pub img_shv_freq: f32,
    #[serde(default = "default_one")]
    pub img_shv_q: f32,
    #[serde(default)]
    pub deess_male_a: bool,
    #[serde(default)]
    pub deess_male_b: bool,
    #[serde(default = "default_thirty_five")]
    pub deess_lo_a: f32,
    #[serde(default = "default_thirty_five")]
    pub deess_hi_a: f32,
    #[serde(default = "default_thirty_five")]
    pub deess_lo_b: f32,
    #[serde(default = "default_thirty_five")]
    pub deess_hi_b: f32,

    // GEQ / TruEQ Master Gain (Manual p. 25)
    #[serde(default)]
    pub geq_master_gain_a_db: f32,
    #[serde(default)]
    pub geq_master_gain_b_db: f32,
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
            fx_active: true,
            fx_active_b: true,
            maxer_lo_a: 2.5,
            maxer_proc_a: 3.5,
            maxer_gain_a: 0.0,
            maxer_lo_b: 2.5,
            maxer_proc_b: 3.5,
            maxer_gain_b: 0.0,
            enh_out_gain_db: 0.0,
            enh_solo: false,
            enh_spread: 50.0,
            enh_bass_gain: 30.0,
            enh_bass_freq: 25.0,
            enh_mid_gain: 20.0,
            enh_mid_q: 25.0,
            enh_hi_gain: 30.0,
            enh_hi_freq: 25.0,
            xtec_transformer: true,
            xtec_gain_db: 0.0,
            fair_bias_pct: 50.0,
            fair_balance_pct: 50.0,
            fair_ms_mode: false,
            amp_preamp: 6.5,
            amp_buzz: 4.5,
            amp_punch: 5.5,
            amp_crunch: 5.5,
            amp_drive: 5.0,
            amp_level: 5.0,
            amp_low: 5.0,
            amp_high: 5.0,
            amp_cabinet: true,
            sub_dry_a: 100.0,
            sub_range_a: 0,
            sub_oct1_a: 30.0,
            sub_oct2_a: 10.0,
            sub_dry_b: 100.0,
            sub_range_b: 0,
            sub_oct1_b: 30.0,
            sub_oct2_b: 10.0,
            vroom_freeze: false,
            vroom_size: 24.0,
            vroom_density: 20.0,
            vroom_er_level: 40.0,
            vroom_level_db: 0.0,
            vroom_lo_mult_idx: 1,
            vroom_hi_mult_idx: 2,
            vroom_hi_cut_hz: 14000.0,
            vroom_er_l_ms: 28.0,
            vroom_er_r_ms: 34.0,
            tube_drive: 35.0,
            tube_even: 30.0,
            tube_odd: 25.0,
            tube_gain_db: 0.0,
            tube_lo_cut_hz: 20.0,
            tube_hi_cut_hz: 20000.0,
            tube_lo_gain_db: 0.0,
            tube_lo_freq_hz: 120.0,
            tube_hi_gain_db: 0.0,
            tube_hi_freq_hz: 4000.0,
            lim_input_db: 5.0,
            lim_output_db: -0.5,
            lim_stereo_link: true,
            lim_auto_gain: false,
            lim_squeeze: 20.0,
            lim_knee_db: 4.0,
            lim_attack_ms: 0.20,
            lim_release_ms: 120.0,
            vrev_rear: false,
            vrev_vintage: true,
            vrev_decay_idx: 7,
            vrev_lo_mult_idx: 1,
            vrev_hi_mult_idx: 2,
            vrev_hi_cut_hz: 13000.0,
            vrev_level_db: 0.0,
            comb_attack: 6.0,
            comb_release_ms: 250.0,
            comb_auto_rel: false,
            comb_sbc_speed: 5.0,
            comb_sbc_on: true,
            comb_xover: 0.0,
            comb_slope_48db: true,
            comb_ratio_idx: 6,
            comb_band_sel: 0,
            comb_band_solo: false,
            comb_band_thr: [0.0; 5],
            comb_band_gain: [0.0; 5],
            comb_band_lock: [false; 5],
            xtec1_lo_boost: 0.0,
            xtec1_lo_att: 0.0,
            xtec1_lo_freq_idx: 2,
            xtec1_hi_bw: 5.0,
            xtec1_hi_boost: 0.0,
            xtec1_hi_freq_idx: 4,
            xtec1_hi_att: 0.0,
            xtec1_att_sel_idx: 1,
            wd_attack_a: 0.0,
            wd_sustain_a: 0.0,
            wd_gain_a: 0.0,
            wd_attack_b: 0.0,
            wd_sustain_b: 0.0,
            wd_gain_b: 0.0,
            rev_diff: 60.0,
            rev_shape: 100.0,
            rev_bass_mult: 1.0,
            rev_xover_hz: 200.0,
            rev_mod_speed: 35.0,
            rev_hi_cut_hz: 12000.0,
            rev_level_db: 0.0,
            rev_tail_gain: 50.0,
            rev_attack_ms: 15.0,
            rev_density: 70.0,
            rev_spread: 25.0,
            rev_rise_ms: 180.0,
            rev_hi_shelf_hz: 6000.0,
            rev_hi_shelf_db: 0.0,
            dly_mode: 0,
            dly_factor_l_idx: 5,
            dly_factor_r_idx: 5,
            dly_offset_lr_ms: 0.0,
            dly_lo_cut_hz: 80.0,
            dly_feed_lo_cut_hz: 100.0,
            dly_feed_hi_cut_hz: 6000.0,
            dly_feed_r: 0.32,
            dly_pattern_idx: 0,
            dly_tap_a_factor: 0.5,
            dly_tap_a_gain: 0.7,
            dly_tap_a_pan: -0.7,
            dly_tap_b_factor: 0.75,
            dly_tap_b_gain: 0.7,
            dly_tap_b_pan: 0.7,
            dly_base_gain: 1.0,
            dly_base_pan: 0.0,
            dly_mono: false,
            dly_dry: 0.0,
            combo_balance: 0.0,
            mod_width_l: 50.0,
            mod_width_r: 50.0,
            mod_delay_l: 8.0,
            mod_delay_r: 8.0,
            mod_phase_deg: 90.0,
            mod_wave_idx: 0,
            mod_spread: 60.0,
            mod_lo_cut_hz: 40.0,
            mod_hi_cut_hz: 16000.0,
            mod_stages: 6,
            mod_env_mod: 0.0,
            mod_env_spd: 0.0,
            mod_attack_ms: 25.0,
            mod_hold_ms: 20.0,
            mod_release_ms: 150.0,
            mod_4pole: true,
            mod_filter_mode: 0,
            rotary_lo_speed: 0.7,
            rotary_hi_speed: 6.2,
            rotary_accel: 50.0,
            rotary_distance: 40.0,
            rotary_balance: 0.0,
            rotary_stop: false,
            rotary_fast: false,
            pitch_delay_ms: 0.0,
            exc_tune_hz: 3500.0,
            exc_peak: 40.0,
            exc_zero_fill: 30.0,
            exc_timbre: 0.0,
            exc_harmonics: 45.0,
            exc_solo: false,
            img_mono_pan: 0.0,
            img_stereo_pan: 0.0,
            img_shv_gain: 0.0,
            img_shv_freq: 1000.0,
            img_shv_q: 1.0,
            deess_male_a: false,
            deess_male_b: false,
            deess_lo_a: 35.0,
            deess_hi_a: 35.0,
            deess_lo_b: 35.0,
            deess_hi_b: 35.0,
            geq_master_gain_a_db: 0.0,
            geq_master_gain_b_db: 0.0,
        }
    }
}

/// Rhythmic delay factor multipliers used by X32 Stereo Delay (`FACTOR L/R`).
pub const DLY_FACTOR_MULTS: [f32; 10] = [
    0.25, 0.375, 0.5, 0.667, 0.75, 1.0, 1.333, 1.5, 2.0, 3.0,
];
pub const DLY_FACTOR_LABELS: [&str; 10] = [
    "1/4", "3/8", "1/2", "2/3", "3/4", "1", "4/3", "3/2", "2", "3",
];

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
