use serde::{Deserialize, Serialize};

/// Converts a normalized X32 fader position `[0.0, 1.0]` to decibels.
///
/// Authentic X32 piecewise fader taper:
/// - `1.00` => `+10.0 dB`
/// - `0.75` => `0.0 dB` (Unity)
/// - `0.50` => `-10.0 dB`
/// - `0.25` => `-30.0 dB`
/// - `0.0625` => `-60.0 dB`
/// - `0.00` => `-inf` (`f32::NEG_INFINITY`)
pub fn fader_to_db(pos: f32) -> f32 {
    let p = pos.clamp(0.0, 1.0);
    if p <= 0.0 {
        f32::NEG_INFINITY
    } else if p >= 0.5 {
        // 0.5..1.0 maps linearly from -10 dB to +10 dB (0.75 => 0 dB)
        (p - 0.75) * 40.0
    } else if p >= 0.25 {
        // 0.25..0.5 maps linearly from -30 dB to -10 dB
        -30.0 + (p - 0.25) * 80.0
    } else if p >= 0.0625 {
        // 0.0625..0.25 maps linearly from -60 dB to -30 dB
        -60.0 + (p - 0.0625) * (30.0 / 0.1875)
    } else {
        // 0.0..0.0625 maps from -90 dB to -60 dB
        -90.0 + (p / 0.0625) * 30.0
    }
}

/// Converts decibels (`-90.0 ..= +10.0`, or `<= -90.0` for -inf) to X32 fader position `[0.0, 1.0]`.
pub fn db_to_fader(db: f32) -> f32 {
    if !db.is_finite() || db <= -90.0 {
        0.0
    } else if db >= 10.0 {
        1.0
    } else if db >= -10.0 {
        (db / 40.0 + 0.75).clamp(0.5, 1.0)
    } else if db >= -30.0 {
        (0.25 + (db + 30.0) / 80.0).clamp(0.25, 0.5)
    } else if db >= -60.0 {
        (0.0625 + (db + 60.0) * (0.1875 / 30.0)).clamp(0.0625, 0.25)
    } else {
        ((db + 90.0) / 30.0 * 0.0625).clamp(0.0, 0.0625)
    }
}

/// Converts a normalized fader position `[0.0, 1.0]` to linear amplitude gain.
pub fn fader_to_linear(pos: f32) -> f32 {
    let db = fader_to_db(pos);
    if !db.is_finite() || db <= -90.0 {
        0.0
    } else {
        db_to_linear(db)
    }
}

/// Converts dB to linear amplitude (`10^(db / 20)`).
#[inline]
pub fn db_to_linear(db: f32) -> f32 {
    if !db.is_finite() || db <= -120.0 {
        0.0
    } else {
        10.0_f32.powf(db / 20.0)
    }
}

/// Converts linear amplitude to dBFS (clamped at -120 dB).
#[inline]
pub fn linear_to_db(lin: f32) -> f32 {
    if lin <= 1e-6 {
        -120.0
    } else {
        20.0 * lin.log10()
    }
}

/// Authentic X32 scribble strip LCD backlight colors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScribbleColor {
    Off,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
}

impl ScribbleColor {
    pub const ALL: [ScribbleColor; 8] = [
        Self::Off,
        Self::Red,
        Self::Green,
        Self::Yellow,
        Self::Blue,
        Self::Magenta,
        Self::Cyan,
        Self::White,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Red => "Red",
            Self::Green => "Green",
            Self::Yellow => "Yellow",
            Self::Blue => "Blue",
            Self::Magenta => "Magenta",
            Self::Cyan => "Cyan",
            Self::White => "White",
        }
    }

    pub fn rgb(self) -> [u8; 3] {
        match self {
            Self::Off => [34, 38, 44],
            Self::Red => [215, 55, 55],
            Self::Green => [45, 195, 85],
            Self::Yellow => [235, 190, 45],
            Self::Blue => [55, 125, 235],
            Self::Magenta => [210, 65, 200],
            Self::Cyan => [45, 205, 220],
            Self::White => [225, 230, 238],
        }
    }
}

/// Scribble strip hardware icon glyph (X32 Manual p. 51).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ScribbleIcon {
    #[default]
    None,
    Mic,
    Kick,
    Snare,
    HiHat,
    Tom,
    Overhead,
    Bass,
    Guitar,
    Keys,
    Vocal,
    Wedge,
    Fx,
    Bus,
    Matrix,
    Main,
    Dca,
}

impl ScribbleIcon {
    pub const ALL: [Self; 17] = [
        Self::None,
        Self::Mic,
        Self::Kick,
        Self::Snare,
        Self::HiHat,
        Self::Tom,
        Self::Overhead,
        Self::Bass,
        Self::Guitar,
        Self::Keys,
        Self::Vocal,
        Self::Wedge,
        Self::Fx,
        Self::Bus,
        Self::Matrix,
        Self::Main,
        Self::Dca,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Auto / None",
            Self::Mic => "Mic",
            Self::Kick => "Kick",
            Self::Snare => "Snare",
            Self::HiHat => "Hi-Hat",
            Self::Tom => "Tom",
            Self::Overhead => "Overhead",
            Self::Bass => "Bass",
            Self::Guitar => "Guitar",
            Self::Keys => "Keys",
            Self::Vocal => "Vocal",
            Self::Wedge => "Wedge",
            Self::Fx => "FX",
            Self::Bus => "Bus",
            Self::Matrix => "Matrix",
            Self::Main => "Main LR",
            Self::Dca => "DCA",
        }
    }

    pub fn badge(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::Mic => Some("MIC"),
            Self::Kick => Some("BD"),
            Self::Snare => Some("SN"),
            Self::HiHat => Some("HH"),
            Self::Tom => Some("TOM"),
            Self::Overhead => Some("OH"),
            Self::Bass => Some("BS"),
            Self::Guitar => Some("GT"),
            Self::Keys => Some("KY"),
            Self::Vocal => Some("VOX"),
            Self::Wedge => Some("MON"),
            Self::Fx => Some("FX"),
            Self::Bus => Some("BUS"),
            Self::Matrix => Some("MTX"),
            Self::Main => Some("LR"),
            Self::Dca => Some("DCA"),
        }
    }
}

/// Per-channel/bus LCD scribble strip configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScribbleStrip {
    pub name: String,
    pub color: ScribbleColor,
    pub inverted: bool,
    pub icon_tag: String,
    #[serde(default)]
    pub icon: ScribbleIcon,
}

impl ScribbleStrip {
    pub fn new(name: impl Into<String>, color: ScribbleColor) -> Self {
        Self {
            name: name.into(),
            color,
            inverted: false,
            icon_tag: String::new(),
            icon: ScribbleIcon::None,
        }
    }
}

/// Preamp, phantom power, phase invert, low-cut filter and channel delay.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PreampConfig {
    /// Gain in dB (`-12.0 ..= 60.0`)
    pub gain_db: f32,
    /// +48V Phantom Power
    pub phantom_48v: bool,
    /// Phase Invert (Ø)
    pub phase_invert: bool,
    /// High-pass / Low-cut filter enabled
    pub low_cut_on: bool,
    /// Low-cut corner frequency in Hz (`20.0 ..= 400.0`)
    pub low_cut_freq: f32,
    /// Channel input delay enabled
    pub delay_on: bool,
    /// Channel delay in ms (`0.0 ..= 500.0`)
    pub delay_ms: f32,
}

impl Default for PreampConfig {
    fn default() -> Self {
        Self {
            gain_db: 0.0,
            phantom_48v: false,
            phase_invert: false,
            low_cut_on: false,
            low_cut_freq: 80.0,
            delay_on: false,
            delay_ms: 0.0,
        }
    }
}

/// X32 Noise Gate / Expander modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GateMode {
    Exp2,
    Exp3,
    Exp4,
    Gate,
    Ducker,
}

impl GateMode {
    pub const ALL: [Self; 5] = [Self::Exp2, Self::Exp3, Self::Exp4, Self::Gate, Self::Ducker];

    pub fn label(self) -> &'static str {
        match self {
            Self::Exp2 => "EXP2",
            Self::Exp3 => "EXP3",
            Self::Exp4 => "EXP4",
            Self::Gate => "GATE",
            Self::Ducker => "DUCK",
        }
    }
}

/// Dynamics / Gate sidechain filter shape (authentic X32 Key Filter options).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyFilterType {
    Lc6,
    Lc12,
    Hc6,
    Hc12,
    Bp1,
    Bp2,
    Bp3,
    Bp5,
    Bp10,
}

impl KeyFilterType {
    pub const ALL: [Self; 9] = [
        Self::Lc6,
        Self::Lc12,
        Self::Hc6,
        Self::Hc12,
        Self::Bp1,
        Self::Bp2,
        Self::Bp3,
        Self::Bp5,
        Self::Bp10,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Lc6 => "LC6",
            Self::Lc12 => "LC12",
            Self::Hc6 => "HC6",
            Self::Hc12 => "HC12",
            Self::Bp1 => "1.0",
            Self::Bp2 => "2.0",
            Self::Bp3 => "3.0",
            Self::Bp5 => "5.0",
            Self::Bp10 => "10.0",
        }
    }
}

/// Sidechain key source for Gate and Compressor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeySource {
    SelfCh,
    Input(usize),
    MixBus(usize),
}

impl KeySource {
    pub fn label(self) -> String {
        match self {
            Self::SelfCh => "Self".to_string(),
            Self::Input(i) => format!("Ch {:02}", i + 1),
            Self::MixBus(b) => format!("Bus {:02}", b + 1),
        }
    }

    pub fn all_options() -> Vec<Self> {
        let mut v = vec![Self::SelfCh];
        for i in 0..32 {
            v.push(Self::Input(i));
        }
        for b in 0..16 {
            v.push(Self::MixBus(b));
        }
        v
    }
}

/// Dynamics envelope curve mode (X32 LIN / LOG).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnvMode {
    Lin,
    Log,
}

impl EnvMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Lin => "LIN",
            Self::Log => "LOG",
        }
    }
}

fn default_true() -> bool {
    true
}
fn default_key_source() -> KeySource {
    KeySource::SelfCh
}
fn default_key_filter_type() -> KeyFilterType {
    KeyFilterType::Bp3
}
fn default_filter_freq() -> f32 {
    1000.0
}
fn default_env_mode() -> EnvMode {
    EnvMode::Log
}

/// Channel Noise Gate configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GateConfig {
    pub on: bool,
    pub mode: GateMode,
    /// Threshold in dB (`-80.0 ..= 0.0`)
    pub threshold_db: f32,
    /// Attenuation range in dB (`3.0 ..= 60.0`)
    pub range_db: f32,
    /// Attack time in ms (`0.0 ..= 120.0`)
    pub attack_ms: f32,
    /// Hold time in ms (`0.02 ..= 2000.0`)
    pub hold_ms: f32,
    /// Release time in ms (`5.0 ..= 4000.0`)
    pub release_ms: f32,
    /// Sidechain filter enabled
    pub filter_on: bool,
    /// Sidechain filter shape
    #[serde(default = "default_key_filter_type")]
    pub filter_type: KeyFilterType,
    /// Sidechain center frequency (`20.0 ..= 20000.0`)
    pub filter_freq: f32,
    /// Sidechain Key Source
    #[serde(default = "default_key_source")]
    pub key_source: KeySource,
    /// Solo the sidechain key filter
    #[serde(default)]
    pub key_solo: bool,
}

impl Default for GateConfig {
    fn default() -> Self {
        Self {
            on: false,
            mode: GateMode::Gate,
            threshold_db: -50.0,
            range_db: 40.0,
            attack_ms: 2.0,
            hold_ms: 50.0,
            release_ms: 150.0,
            filter_on: false,
            filter_type: KeyFilterType::Bp3,
            filter_freq: 1000.0,
            key_source: KeySource::SelfCh,
            key_solo: false,
        }
    }
}

/// Dynamics processor mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DynMode {
    Comp,
    Exp,
}

/// Dynamics envelope detector mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DetMode {
    Peak,
    Rms,
}

/// Channel/Bus Dynamics (Compressor / Expander) configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DynamicsConfig {
    pub on: bool,
    pub mode: DynMode,
    pub det_mode: DetMode,
    #[serde(default = "default_env_mode")]
    pub env_mode: EnvMode,
    /// Threshold in dB (`-60.0 ..= 0.0`)
    pub threshold_db: f32,
    /// Ratio (`1.0 ..= 100.0`, >= 50 acts as Limiter)
    pub ratio: f32,
    /// Soft knee (`0.0 ..= 5.0`, mapped to `0..40 dB` transition width)
    pub knee: f32,
    /// Makeup gain in dB (`0.0 ..= 24.0`)
    pub makeup_db: f32,
    /// Auto makeup gain toggle
    #[serde(default)]
    pub auto_gain: bool,
    /// Attack in ms (`0.0 ..= 120.0`)
    pub attack_ms: f32,
    /// Hold in ms (`0.02 ..= 2000.0`)
    pub hold_ms: f32,
    /// Release in ms (`5.0 ..= 4000.0`)
    pub release_ms: f32,
    /// Parallel wet mix in percent (`0.0 ..= 100.0`)
    pub mix_pct: f32,
    /// Signal chain placement (`false` = Pre-EQ, `true` = Post-EQ)
    #[serde(default = "default_true")]
    pub post_eq: bool,
    /// Sidechain Key Source
    #[serde(default = "default_key_source")]
    pub key_source: KeySource,
    /// Sidechain filter enabled
    #[serde(default)]
    pub filter_on: bool,
    /// Sidechain filter shape
    #[serde(default = "default_key_filter_type")]
    pub filter_type: KeyFilterType,
    /// Sidechain center frequency (`20.0 ..= 20000.0`)
    #[serde(default = "default_filter_freq")]
    pub filter_freq: f32,
    /// Solo the sidechain key filter
    #[serde(default)]
    pub key_solo: bool,
}

impl Default for DynamicsConfig {
    fn default() -> Self {
        Self {
            on: false,
            mode: DynMode::Comp,
            det_mode: DetMode::Peak,
            env_mode: EnvMode::Log,
            threshold_db: -18.0,
            ratio: 3.0,
            knee: 2.0,
            makeup_db: 0.0,
            auto_gain: false,
            attack_ms: 10.0,
            hold_ms: 10.0,
            release_ms: 120.0,
            mix_pct: 100.0,
            post_eq: true,
            key_source: KeySource::SelfCh,
            filter_on: false,
            filter_type: KeyFilterType::Bp3,
            filter_freq: 1000.0,
            key_solo: false,
        }
    }
}

impl DynamicsConfig {
    /// Authentic Behringer X32 discrete compressor ratio options (12 steps; `100.0` = Limiter).
    pub const X32_RATIOS: [f32; 12] = [
        1.1, 1.3, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 7.0, 10.0, 20.0, 100.0,
    ];

    /// Total soft-knee transition width in dB (`0..40 dB` across X32 Knee `0..5`).
    #[inline]
    pub fn knee_width_db(&self) -> f32 {
        self.knee.clamp(0.0, 5.0) * 8.0
    }

    /// Automatic makeup gain in dB when `auto_gain` is enabled in `Comp` mode.
    #[inline]
    pub fn auto_gain_db(&self) -> f32 {
        if self.auto_gain && self.mode == DynMode::Comp {
            let slope = 1.0 - 1.0 / self.ratio.max(1.0);
            ((-self.threshold_db) * slope * 0.4).clamp(0.0, 18.0)
        } else {
            0.0
        }
    }

    /// Static gain-reduction transfer curve in dB (>= 0.0) for both `Comp` and `Exp` modes.
    #[inline]
    pub fn transfer_gr_db(&self, in_db: f32) -> f32 {
        let w = self.knee_width_db();
        let ratio = self.ratio.max(1.0);
        match self.mode {
            DynMode::Comp => {
                let slope = 1.0 - 1.0 / ratio;
                let over = in_db - self.threshold_db;
                if w <= 0.05 {
                    if over > 0.0 {
                        over * slope
                    } else {
                        0.0
                    }
                } else if 2.0 * over <= -w {
                    0.0
                } else if 2.0 * over < w {
                    let x = over + w * 0.5;
                    slope * (x * x) / (2.0 * w)
                } else {
                    over * slope
                }
            }
            DynMode::Exp => {
                let exp_slope = (ratio - 1.0).min(10.0);
                let under = self.threshold_db - in_db;
                let gr = if w <= 0.05 {
                    if under > 0.0 {
                        under * exp_slope
                    } else {
                        0.0
                    }
                } else if 2.0 * under <= -w {
                    0.0
                } else if 2.0 * under < w {
                    let x = under + w * 0.5;
                    exp_slope * (x * x) / (2.0 * w)
                } else {
                    under * exp_slope
                };
                gr.min(40.0)
            }
        }
    }

    /// Static output level in dB including makeup gain, auto-gain, and parallel wet/dry mix.
    #[inline]
    pub fn transfer_out_db(&self, in_db: f32) -> f32 {
        let wet_db = in_db - self.transfer_gr_db(in_db) + self.makeup_db + self.auto_gain_db();
        let mix = (self.mix_pct * 0.01).clamp(0.0, 1.0);
        if mix >= 0.999 {
            wet_db
        } else if mix <= 0.001 {
            in_db
        } else {
            linear_to_db((1.0 - mix) * db_to_linear(in_db) + mix * db_to_linear(wet_db))
        }
    }
}

/// X32 EQ band filter shapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EqMode {
    LCut,
    LShv,
    PEQ,
    VEQ,
    HShv,
    HCut,
}

impl EqMode {
    pub const ALL: [Self; 6] = [
        Self::LCut,
        Self::LShv,
        Self::PEQ,
        Self::VEQ,
        Self::HShv,
        Self::HCut,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::LCut => "LCut",
            Self::LShv => "LShv",
            Self::PEQ => "PEQ",
            Self::VEQ => "VEQ",
            Self::HShv => "HShv",
            Self::HCut => "HCut",
        }
    }
}

/// Single parametric EQ band.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EqBand {
    pub mode: EqMode,
    /// Center/corner frequency in Hz (`20.0 ..= 20000.0`)
    pub freq: f32,
    /// Gain in dB (`-15.0 ..= 15.0`)
    pub gain_db: f32,
    /// Quality factor (`0.3 ..= 10.0`)
    pub q: f32,
}

/// N-band parametric equalizer (4 bands for Input Channels, 6 bands for Mix Buses/Main/Matrix).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParametricEq<const N: usize> {
    pub on: bool,
    pub bands: Vec<EqBand>,
}

impl ParametricEq<4> {
    pub fn default_4band() -> Self {
        Self {
            on: false,
            bands: vec![
                EqBand {
                    mode: EqMode::LShv,
                    freq: 100.0,
                    gain_db: 0.0,
                    q: 0.7,
                },
                EqBand {
                    mode: EqMode::PEQ,
                    freq: 400.0,
                    gain_db: 0.0,
                    q: 1.5,
                },
                EqBand {
                    mode: EqMode::PEQ,
                    freq: 2000.0,
                    gain_db: 0.0,
                    q: 1.5,
                },
                EqBand {
                    mode: EqMode::HShv,
                    freq: 8000.0,
                    gain_db: 0.0,
                    q: 0.7,
                },
            ],
        }
    }
}

impl ParametricEq<6> {
    pub fn default_6band() -> Self {
        Self {
            on: false,
            bands: vec![
                EqBand {
                    mode: EqMode::LShv,
                    freq: 80.0,
                    gain_db: 0.0,
                    q: 0.7,
                },
                EqBand {
                    mode: EqMode::PEQ,
                    freq: 250.0,
                    gain_db: 0.0,
                    q: 1.5,
                },
                EqBand {
                    mode: EqMode::PEQ,
                    freq: 800.0,
                    gain_db: 0.0,
                    q: 1.5,
                },
                EqBand {
                    mode: EqMode::PEQ,
                    freq: 2500.0,
                    gain_db: 0.0,
                    q: 1.5,
                },
                EqBand {
                    mode: EqMode::PEQ,
                    freq: 6000.0,
                    gain_db: 0.0,
                    q: 1.5,
                },
                EqBand {
                    mode: EqMode::HShv,
                    freq: 10000.0,
                    gain_db: 0.0,
                    q: 0.7,
                },
            ],
        }
    }
}

/// Side selection for dual-mono / stereo FX inserts (X32 Manual p. 10 & p. 27).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum InsertSide {
    #[default]
    Stereo,
    LeftA,
    RightB,
}

impl InsertSide {
    pub const ALL: [Self; 3] = [Self::Stereo, Self::LeftA, Self::RightB];

    pub fn label(self) -> &'static str {
        match self {
            Self::Stereo => "ST",
            Self::LeftA => "L (A)",
            Self::RightB => "R (B)",
        }
    }
}

/// Insert configuration pointing into FX slots 1..8 (indices 0..7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InsertConfig {
    pub on: bool,
    /// FX slot index `0..8`
    pub fx_slot: usize,
    /// `false` = Pre-EQ, `true` = Post-EQ
    pub post_eq: bool,
    /// Stereo or independent dual-mono side (`LeftA` / `RightB`)
    #[serde(default)]
    pub side: InsertSide,
}

impl Default for InsertConfig {
    fn default() -> Self {
        Self {
            on: false,
            fx_slot: 4, // FX5 (Dual GEQ) by default
            post_eq: true,
            side: InsertSide::Stereo,
        }
    }
}

/// Signal tap point for Mix Bus sends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SendTapPoint {
    InLc,
    PreEq,
    PostEq,
    PreFader,
    PostFader,
    SubGroup,
}

impl SendTapPoint {
    pub const ALL: [Self; 6] = [
        Self::InLc,
        Self::PreEq,
        Self::PostEq,
        Self::PreFader,
        Self::PostFader,
        Self::SubGroup,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::InLc => "IN/LC",
            Self::PreEq => "PreEQ",
            Self::PostEq => "PostEQ",
            Self::PreFader => "PreFdr",
            Self::PostFader => "PostFdr",
            Self::SubGroup => "SubGrp",
        }
    }
}

/// Per-channel send to one of the 16 Mix Buses.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BusSend {
    pub on: bool,
    /// Normalized fader taper `[0.0, 1.0]` (`0.75` = 0 dB)
    pub level: f32,
    /// Pan `[-1.0, 1.0]` (used for odd/even stereo bus pairs)
    pub pan: f32,
    pub tap: SendTapPoint,
}

impl BusSend {
    pub fn default_for_bus(bus_idx: usize) -> Self {
        if bus_idx < 8 {
            // Monitor sends 1-8: Pre-Fader, enabled at -inf dB
            Self {
                on: true,
                level: 0.0,
                pan: 0.0,
                tap: SendTapPoint::PreFader,
            }
        } else if bus_idx < 12 {
            // Subgroups 9-12: unassigned by default, Unity 0 dB when assigned
            Self {
                on: false,
                level: 0.75,
                pan: 0.0,
                tap: SendTapPoint::SubGroup,
            }
        } else {
            // FX sends 13-16: Post-Fader, enabled at -inf dB
            Self {
                on: true,
                level: 0.0,
                pan: 0.0,
                tap: SendTapPoint::PostFader,
            }
        }
    }
}

/// Per-channel source override (X32 Manual p. 10 & p. 43).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ChannelSource {
    #[default]
    BlockDefault,
    Off,
    LocalIn(usize),
    CardIn(usize),
    AuxIn(usize),
    MixBus(usize),
    FxReturn(usize, bool),
}

impl ChannelSource {
    pub fn label(self) -> String {
        match self {
            Self::BlockDefault => "Block Default".to_string(),
            Self::Off => "Off".to_string(),
            Self::LocalIn(i) => format!("Local {:02}", i + 1),
            Self::CardIn(i) => format!("Card {:02}", i + 1),
            Self::AuxIn(i) => format!("Aux {}", i + 1),
            Self::MixBus(b) => format!("Bus {:02}", b + 1),
            Self::FxReturn(fx, false) => format!("FX {} L", fx + 1),
            Self::FxReturn(fx, true) => format!("FX {} R", fx + 1),
        }
    }

    pub fn common_options() -> Vec<Self> {
        let mut v = vec![Self::BlockDefault, Self::Off];
        for i in 0..16 {
            v.push(Self::LocalIn(i));
        }
        for i in 0..32 {
            v.push(Self::CardIn(i));
        }
        for i in 0..6 {
            v.push(Self::AuxIn(i));
        }
        for b in 0..16 {
            v.push(Self::MixBus(b));
        }
        for fx in 0..4 {
            v.push(Self::FxReturn(fx, false));
            v.push(Self::FxReturn(fx, true));
        }
        v
    }
}

/// One of the 32 Input Channels of the X32 Compact.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputChannel {
    pub index: usize,
    pub scribble: ScribbleStrip,
    #[serde(default)]
    pub source_override: ChannelSource,
    pub preamp: PreampConfig,
    pub gate: GateConfig,
    pub dynamics: DynamicsConfig,
    pub eq: ParametricEq<4>,
    pub insert: InsertConfig,
    pub sends: [BusSend; 16],
    /// Normalized fader position `[0.0, 1.0]` (`0.75` = 0.0 dB)
    pub fader: f32,
    pub mute: bool,
    pub solo: bool,
    /// Pan `[-1.0, 1.0]`
    pub pan: f32,
    /// Assigned to Main L/R stereo bus
    pub main_st: bool,
    /// Assigned to Main M/C mono bus
    pub main_mono: bool,
    pub mono_level: f32,
    /// Bitmask for DCA groups 1..8 (bits 0..7)
    pub dca_mask: u8,
    /// Bitmask for Mute groups 1..6 (bits 0..5)
    pub mute_group_mask: u8,
    /// Stereo link with adjacent even/odd channel
    pub stereo_link: bool,
}

impl InputChannel {
    pub fn new(index: usize) -> Self {
        let sends = std::array::from_fn(BusSend::default_for_bus);
        Self {
            index,
            scribble: ScribbleStrip::new(format!("Ch {:02}", index + 1), ScribbleColor::Green),
            source_override: ChannelSource::BlockDefault,
            preamp: PreampConfig::default(),
            gate: GateConfig::default(),
            dynamics: DynamicsConfig::default(),
            eq: ParametricEq::<4>::default_4band(),
            insert: InsertConfig::default(),
            sends,
            fader: 0.0,
            mute: false,
            solo: false,
            pan: 0.0,
            main_st: true,
            main_mono: false,
            mono_level: 0.75,
            dca_mask: 0,
            mute_group_mask: 0,
            stereo_link: false,
        }
    }
}

/// One of the 8 Aux In channels (Aux 1-6 + USB L/R).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuxChannel {
    pub index: usize,
    pub scribble: ScribbleStrip,
    #[serde(default)]
    pub source_override: ChannelSource,
    pub trim_db: f32,
    pub eq: ParametricEq<4>,
    pub sends: [BusSend; 16],
    pub fader: f32,
    pub mute: bool,
    pub solo: bool,
    pub pan: f32,
    pub main_st: bool,
    pub main_mono: bool,
    pub dca_mask: u8,
    pub mute_group_mask: u8,
}

impl AuxChannel {
    pub fn new(index: usize) -> Self {
        let name = if index < 6 {
            format!("Aux {}", index + 1)
        } else if index == 6 {
            "USB L".to_string()
        } else {
            "USB R".to_string()
        };
        Self {
            index,
            scribble: ScribbleStrip::new(name, ScribbleColor::Cyan),
            source_override: ChannelSource::BlockDefault,
            trim_db: 0.0,
            eq: ParametricEq::<4>::default_4band(),
            sends: std::array::from_fn(BusSend::default_for_bus),
            fader: 0.0,
            mute: false,
            solo: false,
            pan: 0.0,
            main_st: true,
            main_mono: false,
            dca_mask: 0,
            mute_group_mask: 0,
        }
    }
}

/// One of the 4 Stereo FX Return channels (FX 1..4).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FxReturnChannel {
    pub index: usize,
    pub scribble: ScribbleStrip,
    pub eq: ParametricEq<4>,
    pub sends: [BusSend; 16],
    pub fader: f32,
    pub mute: bool,
    pub solo: bool,
    pub pan: f32,
    pub main_st: bool,
    pub dca_mask: u8,
    pub mute_group_mask: u8,
}

impl FxReturnChannel {
    pub fn new(index: usize) -> Self {
        Self {
            index,
            scribble: ScribbleStrip::new(format!("FX {} Rtn", index + 1), ScribbleColor::Magenta),
            eq: ParametricEq::<4>::default_4band(),
            sends: std::array::from_fn(BusSend::default_for_bus),
            fader: 0.0,
            mute: false,
            solo: false,
            pan: 0.0,
            main_st: true,
            dca_mask: 0,
            mute_group_mask: 0,
        }
    }
}
