use serde::{Deserialize, Serialize};

/// 8-channel input block source in X32 Routing -> Home.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InputBlockSource {
    Local1_8,
    Local9_16,
    Local17_24,
    Local25_32,
    Aes50A1_8,
    Aes50A9_16,
    Aes50A17_24,
    Aes50A25_32,
    Aes50B1_8,
    Aes50B9_16,
    Aes50B17_24,
    Aes50B25_32,
    Card1_8,
    Card9_16,
    Card17_24,
    Card25_32,
}

impl InputBlockSource {
    pub const ALL: [Self; 16] = [
        Self::Local1_8,
        Self::Local9_16,
        Self::Local17_24,
        Self::Local25_32,
        Self::Aes50A1_8,
        Self::Aes50A9_16,
        Self::Aes50A17_24,
        Self::Aes50A25_32,
        Self::Aes50B1_8,
        Self::Aes50B9_16,
        Self::Aes50B17_24,
        Self::Aes50B25_32,
        Self::Card1_8,
        Self::Card9_16,
        Self::Card17_24,
        Self::Card25_32,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Local1_8 => "Local 1-8",
            Self::Local9_16 => "Local 9-16",
            Self::Local17_24 => "Local 17-24",
            Self::Local25_32 => "Local 25-32",
            Self::Aes50A1_8 => "AES50 A1-8",
            Self::Aes50A9_16 => "AES50 A9-16",
            Self::Aes50A17_24 => "AES50 A17-24",
            Self::Aes50A25_32 => "AES50 A25-32",
            Self::Aes50B1_8 => "AES50 B1-8",
            Self::Aes50B9_16 => "AES50 B9-16",
            Self::Aes50B17_24 => "AES50 B17-24",
            Self::Aes50B25_32 => "AES50 B25-32",
            Self::Card1_8 => "Card 1-8",
            Self::Card9_16 => "Card 9-16",
            Self::Card17_24 => "Card 17-24",
            Self::Card25_32 => "Card 25-32",
        }
    }
}

/// Aux In Remap source in X32 Routing -> Home.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuxInRemap {
    AuxIns,
    Local1_2,
    Local1_4,
    Local1_6,
    Card1_2,
    Card1_4,
    Card1_6,
}

impl AuxInRemap {
    pub const ALL: [Self; 7] = [
        Self::AuxIns,
        Self::Local1_2,
        Self::Local1_4,
        Self::Local1_6,
        Self::Card1_2,
        Self::Card1_4,
        Self::Card1_6,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::AuxIns => "Aux Ins",
            Self::Local1_2 => "Local 1-2",
            Self::Local1_4 => "Local 1-4",
            Self::Local1_6 => "Local 1-6",
            Self::Card1_2 => "Card 1-2",
            Self::Card1_4 => "Card 1-4",
            Self::Card1_6 => "Card 1-6",
        }
    }
}

/// Tap point for physical Outputs 1..16.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OutputTap {
    PostFader,
    PreFader,
    PostEq,
    PreEq,
    InLc,
}

impl OutputTap {
    pub const ALL: [Self; 5] = [
        Self::PostFader,
        Self::PreFader,
        Self::PostEq,
        Self::PreEq,
        Self::InLc,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::PostFader => "Post Fdr",
            Self::PreFader => "Pre Fdr",
            Self::PostEq => "Post EQ",
            Self::PreEq => "Pre EQ",
            Self::InLc => "IN/LC",
        }
    }
}

/// Source signal assigned to an X32 Output (Out 1..16 / Aux Out 1..6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OutputSource {
    Off,
    MainL,
    MainR,
    MainLR,
    MainMC,
    MixBus(usize),
    Matrix(usize),
    DirectOut(usize),
    MonitorL,
    MonitorR,
}

impl OutputSource {
    pub fn label(self) -> String {
        match self {
            Self::Off => "Off".to_string(),
            Self::MainL => "Main L".to_string(),
            Self::MainR => "Main R".to_string(),
            Self::MainLR => "Main L+R".to_string(),
            Self::MainMC => "Main M/C".to_string(),
            Self::MixBus(i) => format!("MixBus {:02}", i + 1),
            Self::Matrix(i) => format!("Matrix {}", i + 1),
            Self::DirectOut(i) => format!("DirOut Ch {:02}", i + 1),
            Self::MonitorL => "Monitor L".to_string(),
            Self::MonitorR => "Monitor R".to_string(),
        }
    }

    /// Returns a curated list of selectable output sources for UI dropdowns.
    pub fn common_sources() -> Vec<Self> {
        let mut v = vec![
            Self::Off,
            Self::MainL,
            Self::MainR,
            Self::MainLR,
            Self::MainMC,
            Self::MonitorL,
            Self::MonitorR,
        ];
        for i in 0..16 {
            v.push(Self::MixBus(i));
        }
        for i in 0..6 {
            v.push(Self::Matrix(i));
        }
        v
    }
}

/// 8-channel output block source for X32 Card Out & AES50 A/B routing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OutputBlockSource {
    Local1_8,
    Local9_16,
    Local17_24,
    Local25_32,
    Aes50A1_8,
    Aes50A9_16,
    Aes50A17_24,
    Aes50A25_32,
    Aes50A33_40,
    Aes50A41_48,
    Aes50B1_8,
    Aes50B9_16,
    Aes50B17_24,
    Aes50B25_32,
    Aes50B33_40,
    Aes50B41_48,
    Card1_8,
    Card9_16,
    Card17_24,
    Card25_32,
    Out1_8,
    Out9_16,
    P16_1_8,
    P16_9_16,
    Aux1_6Mon,
}

impl OutputBlockSource {
    pub const ALL: [Self; 25] = [
        Self::Local1_8,
        Self::Local9_16,
        Self::Local17_24,
        Self::Local25_32,
        Self::Aes50A1_8,
        Self::Aes50A9_16,
        Self::Aes50A17_24,
        Self::Aes50A25_32,
        Self::Aes50A33_40,
        Self::Aes50A41_48,
        Self::Aes50B1_8,
        Self::Aes50B9_16,
        Self::Aes50B17_24,
        Self::Aes50B25_32,
        Self::Aes50B33_40,
        Self::Aes50B41_48,
        Self::Card1_8,
        Self::Card9_16,
        Self::Card17_24,
        Self::Card25_32,
        Self::Out1_8,
        Self::Out9_16,
        Self::P16_1_8,
        Self::P16_9_16,
        Self::Aux1_6Mon,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Local1_8 => "Local 1-8",
            Self::Local9_16 => "Local 9-16",
            Self::Local17_24 => "Local 17-24",
            Self::Local25_32 => "Local 25-32",
            Self::Aes50A1_8 => "AES50 A1-8",
            Self::Aes50A9_16 => "AES50 A9-16",
            Self::Aes50A17_24 => "AES50 A17-24",
            Self::Aes50A25_32 => "AES50 A25-32",
            Self::Aes50A33_40 => "AES50 A33-40",
            Self::Aes50A41_48 => "AES50 A41-48",
            Self::Aes50B1_8 => "AES50 B1-8",
            Self::Aes50B9_16 => "AES50 B9-16",
            Self::Aes50B17_24 => "AES50 B17-24",
            Self::Aes50B25_32 => "AES50 B25-32",
            Self::Aes50B33_40 => "AES50 B33-40",
            Self::Aes50B41_48 => "AES50 B41-48",
            Self::Card1_8 => "Card 1-8",
            Self::Card9_16 => "Card 9-16",
            Self::Card17_24 => "Card 17-24",
            Self::Card25_32 => "Card 25-32",
            Self::Out1_8 => "Out 1-8",
            Self::Out9_16 => "Out 9-16",
            Self::P16_1_8 => "P16 1-8",
            Self::P16_9_16 => "P16 9-16",
            Self::Aux1_6Mon => "Aux 1-6/Mon",
        }
    }
}

/// 4-channel block source for X32 Compact physical XLR Out 1-4 & XLR Out 5-8.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum XlrOutBlockSource {
    Out1_4,
    Out5_8,
    Out9_12,
    Out13_16,
    Local1_4,
    Local5_8,
    Local9_12,
    Local13_16,
    Card1_4,
    Card5_8,
    Card9_12,
    Card13_16,
    P16_1_4,
    P16_5_8,
    P16_9_12,
    P16_13_16,
}

impl XlrOutBlockSource {
    pub const ALL: [Self; 16] = [
        Self::Out1_4,
        Self::Out5_8,
        Self::Out9_12,
        Self::Out13_16,
        Self::Local1_4,
        Self::Local5_8,
        Self::Local9_12,
        Self::Local13_16,
        Self::Card1_4,
        Self::Card5_8,
        Self::Card9_12,
        Self::Card13_16,
        Self::P16_1_4,
        Self::P16_5_8,
        Self::P16_9_12,
        Self::P16_13_16,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Out1_4 => "Out 1-4",
            Self::Out5_8 => "Out 5-8",
            Self::Out9_12 => "Out 9-12",
            Self::Out13_16 => "Out 13-16",
            Self::Local1_4 => "Local 1-4",
            Self::Local5_8 => "Local 5-8",
            Self::Local9_12 => "Local 9-12",
            Self::Local13_16 => "Local 13-16",
            Self::Card1_4 => "Card 1-4",
            Self::Card5_8 => "Card 5-8",
            Self::Card9_12 => "Card 9-12",
            Self::Card13_16 => "Card 13-16",
            Self::P16_1_4 => "P16 1-4",
            Self::P16_5_8 => "P16 5-8",
            Self::P16_9_12 => "P16 9-12",
            Self::P16_13_16 => "P16 13-16",
        }
    }
}

/// Assignment for one of the 16 X32 Output slots (Out 1..16 / Aux Out 1..6 / P16 1..16).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutputAssignment {
    pub source: OutputSource,
    pub tap: OutputTap,
    pub delay_on: bool,
    pub delay_ms: f32,
    #[serde(default)]
    pub phase_invert: bool,
}

impl OutputAssignment {
    pub fn default_for_output(index: usize) -> Self {
        let source = match index {
            0..=5 => OutputSource::MixBus(index),
            6 => OutputSource::MainL,
            7 => OutputSource::MainR,
            8..=13 => OutputSource::MixBus(index),
            14 => OutputSource::MainL,
            15 => OutputSource::MainR,
            _ => OutputSource::Off,
        };
        Self {
            source,
            tap: OutputTap::PostFader,
            delay_on: false,
            delay_ms: 0.0,
            phase_invert: false,
        }
    }
}

fn default_p16_outputs() -> [OutputAssignment; 16] {
    std::array::from_fn(|i| OutputAssignment {
        source: OutputSource::DirectOut(i),
        tap: OutputTap::PostEq,
        delay_on: false,
        delay_ms: 0.0,
        phase_invert: false,
    })
}

fn default_aes50a_blocks() -> [OutputBlockSource; 6] {
    [
        OutputBlockSource::Local1_8,
        OutputBlockSource::Local9_16,
        OutputBlockSource::Out1_8,
        OutputBlockSource::Out9_16,
        OutputBlockSource::P16_1_8,
        OutputBlockSource::P16_9_16,
    ]
}

fn default_aes50b_blocks() -> [OutputBlockSource; 6] {
    [
        OutputBlockSource::Local1_8,
        OutputBlockSource::Local9_16,
        OutputBlockSource::Card1_8,
        OutputBlockSource::Card9_16,
        OutputBlockSource::Out1_8,
        OutputBlockSource::Out9_16,
    ]
}

fn default_xlr_out_blocks() -> [XlrOutBlockSource; 2] {
    [XlrOutBlockSource::Out1_4, XlrOutBlockSource::Out5_8]
}

/// Complete X32 Routing matrix.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoutingConfig {
    /// Four 8-channel blocks: Ch 1-8, 9-16, 17-24, 25-32
    pub input_blocks: [InputBlockSource; 4],
    pub aux_in_remap: AuxInRemap,
    /// Out 1..16
    pub outputs: [OutputAssignment; 16],
    /// Aux Out 1..6
    pub aux_outputs: [OutputAssignment; 6],
    /// Ultranet P16 Out 1..16
    #[serde(default = "default_p16_outputs")]
    pub p16_outputs: [OutputAssignment; 16],
    /// Card Out 1..32 block routing
    pub card_out_blocks: [OutputBlockSource; 4],
    /// AES50-A Out 1..48 block routing (6 blocks of 8)
    #[serde(default = "default_aes50a_blocks")]
    pub aes50a_out_blocks: [OutputBlockSource; 6],
    /// AES50-B Out 1..48 block routing (6 blocks of 8)
    #[serde(default = "default_aes50b_blocks")]
    pub aes50b_out_blocks: [OutputBlockSource; 6],
    /// Physical XLR Out 1-4 & 5-8 block routing on X32 Compact
    #[serde(default = "default_xlr_out_blocks")]
    pub xlr_out_blocks: [XlrOutBlockSource; 2],
}

impl Default for RoutingConfig {
    fn default() -> Self {
        Self {
            // On X32 Compact: 16 local preamps feed Ch 1-16; Ch 17-32 default to Card 17-32
            input_blocks: [
                InputBlockSource::Local1_8,
                InputBlockSource::Local9_16,
                InputBlockSource::Card17_24,
                InputBlockSource::Card25_32,
            ],
            aux_in_remap: AuxInRemap::AuxIns,
            outputs: std::array::from_fn(OutputAssignment::default_for_output),
            aux_outputs: std::array::from_fn(|i| OutputAssignment {
                source: OutputSource::MixBus(i),
                tap: OutputTap::PostFader,
                delay_on: false,
                delay_ms: 0.0,
                phase_invert: false,
            }),
            p16_outputs: default_p16_outputs(),
            card_out_blocks: [
                OutputBlockSource::Local1_8,
                OutputBlockSource::Local9_16,
                OutputBlockSource::Out1_8,
                OutputBlockSource::Out9_16,
            ],
            aes50a_out_blocks: default_aes50a_blocks(),
            aes50b_out_blocks: default_aes50b_blocks(),
            xlr_out_blocks: default_xlr_out_blocks(),
        }
    }
}

/// Solo bus monitoring mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SoloMode {
    Pfl,
    Afl,
}

/// Built-in test signal generator waveform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OscillatorType {
    Sine,
    PinkNoise,
    WhiteNoise,
}

impl OscillatorType {
    pub const ALL: [Self; 3] = [Self::Sine, Self::PinkNoise, Self::WhiteNoise];

    pub fn label(self) -> &'static str {
        match self {
            Self::Sine => "Sine Wave",
            Self::PinkNoise => "Pink Noise",
            Self::WhiteNoise => "White Noise",
        }
    }
}

/// Monitor bus source selector when no Solo is active (X32 Manual p. 58).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum MonitorSource {
    Off,
    #[default]
    LrBus,
    LrPlusMc,
    LrPfl,
    LrAfl,
    Aux56,
    Aux78,
}

impl MonitorSource {
    pub const ALL: [Self; 7] = [
        Self::Off,
        Self::LrBus,
        Self::LrPlusMc,
        Self::LrPfl,
        Self::LrAfl,
        Self::Aux56,
        Self::Aux78,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::LrBus => "LR Bus",
            Self::LrPlusMc => "LR + M/C",
            Self::LrPfl => "LR PFL",
            Self::LrAfl => "LR AFL",
            Self::Aux56 => "Aux 5/6",
            Self::Aux78 => "Aux 7/8 (USB)",
        }
    }
}

/// Stereo source pair for the X32 USB 2-Track Recorder (Manual p. 60-61).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum UsbRecSource {
    #[default]
    MainLrPost,
    MainLrPre,
    MixBusPair(usize),
    MatrixPair(usize),
}

impl UsbRecSource {
    pub fn label(self) -> String {
        match self {
            Self::MainLrPost => "Main L/R (Post)".to_string(),
            Self::MainLrPre => "Main L/R (Pre)".to_string(),
            Self::MixBusPair(p) => format!("Bus {}/{}", p * 2 + 1, p * 2 + 2),
            Self::MatrixPair(p) => format!("Matrix {}/{}", p * 2 + 1, p * 2 + 2),
        }
    }

    pub fn all_options() -> Vec<Self> {
        let mut v = vec![Self::MainLrPost, Self::MainLrPre];
        for p in 0..8 {
            v.push(Self::MixBusPair(p));
        }
        for p in 0..3 {
            v.push(Self::MatrixPair(p));
        }
        v
    }
}

/// USB 2-Track Recorder configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsbRecConfig {
    pub source: UsbRecSource,
    pub trim_db: f32,
    pub pre_fader: bool,
}

impl Default for UsbRecConfig {
    fn default() -> Self {
        Self {
            source: UsbRecSource::MainLrPost,
            trim_db: 0.0,
            pre_fader: false,
        }
    }
}

/// Talkback A/B routing and behavior configuration (Manual p. 59).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TalkbackConfig {
    pub internal_mic: bool,
    pub gain_db: f32,
    pub auto_dim: bool,
    pub talk_a_on: bool,
    pub talk_a_latch: bool,
    /// Bits 0..15 = MixBus 1..16, Bit 16 = Main LR, Bit 17 = Main M/C
    pub talk_a_dest_mask: u32,
    pub talk_b_on: bool,
    pub talk_b_latch: bool,
    /// Bits 0..15 = MixBus 1..16, Bit 16 = Main LR, Bit 17 = Main M/C
    pub talk_b_dest_mask: u32,
}

impl Default for TalkbackConfig {
    fn default() -> Self {
        Self {
            internal_mic: true,
            gain_db: 18.0,
            auto_dim: true,
            talk_a_on: false,
            talk_a_latch: false,
            talk_a_dest_mask: 0x00FF,
            talk_b_on: false,
            talk_b_latch: false,
            talk_b_dest_mask: 1 << 16,
        }
    }
}

fn default_mon_delay_ms() -> f32 {
    0.3
}
fn default_aux_solo_mode() -> SoloMode {
    SoloMode::Pfl
}
fn default_true_routing() -> bool {
    true
}
fn default_osc_alt_hz() -> f32 {
    100.0
}

/// Monitor / Solo & Oscillator section configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MonitorConfig {
    pub channel_solo_mode: SoloMode,
    pub bus_solo_mode: SoloMode,
    pub exclusive_solo: bool,
    pub dim_on: bool,
    pub dim_att_db: f32,
    pub mono_on: bool,
    pub monitor_level: f32,
    pub osc_on: bool,
    pub osc_type: OscillatorType,
    pub osc_freq_hz: f32,
    pub osc_level_db: f32,
    pub osc_dest: OutputSource,
    #[serde(default)]
    pub monitor_source: MonitorSource,
    #[serde(default)]
    pub source_trim_db: f32,
    #[serde(default)]
    pub monitor_delay_on: bool,
    #[serde(default = "default_mon_delay_ms")]
    pub monitor_delay_ms: f32,
    #[serde(default = "default_aux_solo_mode")]
    pub aux_solo_mode: SoloMode,
    #[serde(default)]
    pub solo_follows_select: bool,
    #[serde(default)]
    pub select_follows_solo: bool,
    #[serde(default = "default_true_routing")]
    pub dca_group_afl: bool,
    #[serde(default)]
    pub use_master_fader: bool,
    #[serde(default)]
    pub talkback: TalkbackConfig,
    #[serde(default = "default_osc_alt_hz")]
    pub osc_freq_alt_hz: f32,
    #[serde(default)]
    pub osc_use_alt: bool,
    #[serde(default)]
    pub usb_rec: UsbRecConfig,
}

impl Default for MonitorConfig {
    fn default() -> Self {
        Self {
            channel_solo_mode: SoloMode::Pfl,
            bus_solo_mode: SoloMode::Afl,
            exclusive_solo: false,
            dim_on: false,
            dim_att_db: 20.0,
            mono_on: false,
            monitor_level: 0.75,
            osc_on: false,
            osc_type: OscillatorType::Sine,
            osc_freq_hz: 1000.0,
            osc_level_db: -20.0,
            osc_dest: OutputSource::MainL,
            monitor_source: MonitorSource::LrBus,
            source_trim_db: 0.0,
            monitor_delay_on: false,
            monitor_delay_ms: 0.3,
            aux_solo_mode: SoloMode::Pfl,
            solo_follows_select: false,
            select_follows_solo: false,
            dca_group_afl: true,
            use_master_fader: false,
            talkback: TalkbackConfig::default(),
            osc_freq_alt_hz: 100.0,
            osc_use_alt: false,
            usb_rec: UsbRecConfig::default(),
        }
    }
}
