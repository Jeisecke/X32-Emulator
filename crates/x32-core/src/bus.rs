use serde::{Deserialize, Serialize};

use crate::channel::{
    DynamicsConfig, InsertConfig, ParametricEq, ScribbleColor, ScribbleStrip,
};

/// Mix Bus send to one of the 6 Matrix buses.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatrixSend {
    pub on: bool,
    pub level: f32,
    pub pre_fader: bool,
}

impl Default for MatrixSend {
    fn default() -> Self {
        Self {
            on: false,
            level: 0.0,
            pre_fader: false,
        }
    }
}

/// One of the 16 X32 Mix Buses.
///
/// Default X32 configuration:
/// - `0..8` (Bus 1-8): Pre-Fader Monitor sends
/// - `8..12` (Bus 9-12): Subgroups
/// - `12..16` (Bus 13-16): Post-Fader FX 1-4 sends
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MixBus {
    pub index: usize,
    pub scribble: ScribbleStrip,
    pub eq: ParametricEq<6>,
    pub dynamics: DynamicsConfig,
    pub insert: InsertConfig,
    pub matrix_sends: [MatrixSend; 6],
    pub main_st: bool,
    pub main_mono: bool,
    pub fader: f32,
    pub mute: bool,
    pub solo: bool,
    pub pan: f32,
    pub dca_mask: u8,
    pub mute_group_mask: u8,
    #[serde(default)]
    pub stereo_link: bool,
}

impl MixBus {
    pub fn new(index: usize) -> Self {
        let (name, color, main_st) = if index < 8 {
            (format!("Mon {}", index + 1), ScribbleColor::Yellow, false)
        } else if index < 12 {
            (format!("Grp {}", index + 1), ScribbleColor::Blue, true)
        } else {
            (format!("FX {}", index - 11), ScribbleColor::Magenta, false)
        };
        Self {
            index,
            scribble: ScribbleStrip::new(name, color),
            eq: ParametricEq::<6>::default_6band(),
            dynamics: DynamicsConfig::default(),
            insert: InsertConfig::default(),
            matrix_sends: std::array::from_fn(|_| MatrixSend::default()),
            main_st,
            main_mono: false,
            fader: 0.75, // Unity 0 dB by default on X32 Mix Buses
            mute: false,
            solo: false,
            pan: 0.0,
            dca_mask: 0,
            mute_group_mask: 0,
            stereo_link: false,
        }
    }
}

/// One of the 6 Matrix Buses.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatrixBus {
    pub index: usize,
    pub scribble: ScribbleStrip,
    pub eq: ParametricEq<6>,
    pub dynamics: DynamicsConfig,
    pub insert: InsertConfig,
    pub fader: f32,
    pub mute: bool,
    pub solo: bool,
}

impl MatrixBus {
    pub fn new(index: usize) -> Self {
        Self {
            index,
            scribble: ScribbleStrip::new(format!("Mtx {}", index + 1), ScribbleColor::White),
            eq: ParametricEq::<6>::default_6band(),
            dynamics: DynamicsConfig::default(),
            insert: InsertConfig::default(),
            fader: 0.75,
            mute: false,
            solo: false,
        }
    }
}

/// Main Stereo (L/R) and Mono/Center (M/C) master buses.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MainBus {
    pub lr_scribble: ScribbleStrip,
    pub lr_eq: ParametricEq<6>,
    pub lr_dynamics: DynamicsConfig,
    pub lr_insert: InsertConfig,
    pub lr_fader: f32,
    pub lr_mute: bool,
    pub lr_solo: bool,
    pub lr_pan: f32,
    pub lr_matrix_sends: [MatrixSend; 6],

    pub mc_scribble: ScribbleStrip,
    pub mc_eq: ParametricEq<6>,
    pub mc_dynamics: DynamicsConfig,
    #[serde(default)]
    pub mc_insert: InsertConfig,
    pub mc_fader: f32,
    pub mc_mute: bool,
    pub mc_solo: bool,
    pub mc_matrix_sends: [MatrixSend; 6],
}

impl Default for MainBus {
    fn default() -> Self {
        Self {
            lr_scribble: ScribbleStrip::new("Main LR", ScribbleColor::White),
            lr_eq: ParametricEq::<6>::default_6band(),
            lr_dynamics: DynamicsConfig::default(),
            lr_insert: InsertConfig::default(),
            lr_fader: 0.75, // Unity 0.0 dB
            lr_mute: false,
            lr_solo: false,
            lr_pan: 0.0,
            lr_matrix_sends: std::array::from_fn(|_| MatrixSend::default()),

            mc_scribble: ScribbleStrip::new("Main M/C", ScribbleColor::White),
            mc_eq: ParametricEq::<6>::default_6band(),
            mc_dynamics: DynamicsConfig::default(),
            mc_insert: InsertConfig::default(),
            mc_fader: 0.0,
            mc_mute: false,
            mc_solo: false,
            mc_matrix_sends: std::array::from_fn(|_| MatrixSend::default()),
        }
    }
}

/// One of the 8 Digitally Controlled Amplifier (DCA) groups.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DcaGroup {
    pub index: usize,
    pub scribble: ScribbleStrip,
    pub fader: f32,
    pub mute: bool,
    pub solo: bool,
}

impl DcaGroup {
    pub fn new(index: usize) -> Self {
        Self {
            index,
            scribble: ScribbleStrip::new(format!("DCA {}", index + 1), ScribbleColor::Blue),
            fader: 0.75, // Unity 0 dB
            mute: false,
            solo: false,
        }
    }
}

/// One of the 6 Mute Groups.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MuteGroup {
    pub index: usize,
    pub name: String,
    pub active: bool,
}

impl MuteGroup {
    pub fn new(index: usize) -> Self {
        Self {
            index,
            name: format!("Mute {}", index + 1),
            active: false,
        }
    }
}
