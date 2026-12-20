use serde::{Deserialize, Serialize};

use crate::SelectedStrip;

/// Encoder target for the X32 Compact Assign A/B/C sets (Manual p. 29-30, 62).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AssignEncoderTarget {
    #[default]
    None,
    ChannelFader(usize),
    ChannelGain(usize),
    ChannelPan(usize),
    ChannelSend(usize, usize),
    BusMasterFader(usize),
    MatrixFader(usize),
    DcaFader(usize),
    MainLrFader,
    MainMcFader,
    FxParam { slot: usize, param_idx: usize },
    MonitorLevel,
    OscLevel,
}

impl AssignEncoderTarget {
    pub fn label(self) -> String {
        match self {
            Self::None => "Unassigned".to_string(),
            Self::ChannelFader(c) => format!("Ch {:02} Fdr", c + 1),
            Self::ChannelGain(c) => format!("Ch {:02} Gain", c + 1),
            Self::ChannelPan(c) => format!("Ch {:02} Pan", c + 1),
            Self::ChannelSend(c, b) => format!("Ch{:02}->B{:02}", c + 1, b + 1),
            Self::BusMasterFader(b) => format!("Bus {:02} Fdr", b + 1),
            Self::MatrixFader(m) => format!("Mtx {} Fdr", m + 1),
            Self::DcaFader(d) => format!("DCA {} Fdr", d + 1),
            Self::MainLrFader => "Main LR Fdr".to_string(),
            Self::MainMcFader => "Main M/C Fdr".to_string(),
            Self::FxParam { slot, param_idx } => {
                let p_name = match param_idx {
                    0 => "Decay/Time",
                    1 => "Mix",
                    2 => "Size/FB",
                    _ => "Out/Level",
                };
                format!("FX{} P{} ({p_name})", slot + 1, param_idx + 1)
            }
            Self::MonitorLevel => "Mon Level".to_string(),
            Self::OscLevel => "Osc Level".to_string(),
        }
    }

    pub fn short_label(self) -> String {
        match self {
            Self::None => "---".to_string(),
            Self::ChannelFader(c) => format!("C{:02}", c + 1),
            Self::ChannelGain(c) => format!("G{:02}", c + 1),
            Self::ChannelPan(c) => format!("P{:02}", c + 1),
            Self::ChannelSend(c, b) => format!("C{}B{}", c + 1, b + 1),
            Self::BusMasterFader(b) => format!("B{:02}", b + 1),
            Self::MatrixFader(m) => format!("MX{}", m + 1),
            Self::DcaFader(d) => format!("D{}", d + 1),
            Self::MainLrFader => "LR".to_string(),
            Self::MainMcFader => "M/C".to_string(),
            Self::FxParam { slot, param_idx } => format!("F{}P{}", slot + 1, param_idx + 1),
            Self::MonitorLevel => "MON".to_string(),
            Self::OscLevel => "OSC".to_string(),
        }
    }
}

fn format_strip_short(s: SelectedStrip) -> String {
    match s {
        SelectedStrip::Input(i) => format!("C{:02}", i + 1),
        SelectedStrip::Aux(i) => format!("A{}", i + 1),
        SelectedStrip::FxReturn(i) => format!("FX{}", i + 1),
        SelectedStrip::MixBus(i) => format!("B{:02}", i + 1),
        SelectedStrip::Matrix(i) => format!("X{}", i + 1),
        SelectedStrip::Dca(i) => format!("D{}", i + 1),
        SelectedStrip::MainLr => "LR".to_string(),
        SelectedStrip::MainMc => "MC".to_string(),
    }
}

fn format_strip_long(s: SelectedStrip) -> String {
    match s {
        SelectedStrip::Input(i) => format!("Ch {:02}", i + 1),
        SelectedStrip::Aux(i) => format!("Aux {}", i + 1),
        SelectedStrip::FxReturn(i) => format!("FX{} Rtn", i + 1),
        SelectedStrip::MixBus(i) => format!("Bus {:02}", i + 1),
        SelectedStrip::Matrix(i) => format!("Matrix {}", i + 1),
        SelectedStrip::Dca(i) => format!("DCA {}", i + 1),
        SelectedStrip::MainLr => "Main LR".to_string(),
        SelectedStrip::MainMc => "Main M/C".to_string(),
    }
}

/// Push-button target for the X32 Compact Assign A/B/C sets (Manual p. 29-30, 62).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AssignButtonTarget {
    #[default]
    None,
    JumpToPage(u8),
    MuteStrip(SelectedStrip),
    SoloStrip(SelectedStrip),
    SelectStrip(SelectedStrip),
    MuteGroup(usize),
    TapTempo,
    FxBypass(usize),
    MonitorDim,
    MonitorMono,
    ToggleOsc,
    TalkbackA,
    TalkbackB,
    ToggleSof,
    ToggleGeqOnFaders,
    ClearSolo,
    CycleRta,
    ScenePrev,
    SceneNext,
    SceneGo,
}

impl AssignButtonTarget {
    pub fn short_label(self) -> String {
        match self {
            Self::None => "---".to_string(),
            Self::JumpToPage(0) => "HOME".to_string(),
            Self::JumpToPage(1) => "MTR".to_string(),
            Self::JumpToPage(2) => "RTG".to_string(),
            Self::JumpToPage(3) => "SET".to_string(),
            Self::JumpToPage(4) => "LIB".to_string(),
            Self::JumpToPage(5) => "FX".to_string(),
            Self::JumpToPage(6) => "MGRP".to_string(),
            Self::JumpToPage(7) => "SCN".to_string(),
            Self::JumpToPage(8) => "MON".to_string(),
            Self::JumpToPage(9) => "ASGN".to_string(),
            Self::JumpToPage(10) => "USB".to_string(),
            Self::JumpToPage(_) => "PAGE".to_string(),
            Self::MuteStrip(s) => format!("M {}", format_strip_short(s)),
            Self::SoloStrip(s) => format!("S {}", format_strip_short(s)),
            Self::SelectStrip(s) => format!("SL{}", format_strip_short(s)),
            Self::MuteGroup(0) => "MG1".to_string(),
            Self::MuteGroup(1) => "MG2".to_string(),
            Self::MuteGroup(2) => "MG3".to_string(),
            Self::MuteGroup(3) => "MG4".to_string(),
            Self::MuteGroup(4) => "MG5".to_string(),
            Self::MuteGroup(_) => "MG6".to_string(),
            Self::TapTempo => "TAP".to_string(),
            Self::FxBypass(0) => "FX1".to_string(),
            Self::FxBypass(1) => "FX2".to_string(),
            Self::FxBypass(2) => "FX3".to_string(),
            Self::FxBypass(3) => "FX4".to_string(),
            Self::FxBypass(4) => "FX5".to_string(),
            Self::FxBypass(5) => "FX6".to_string(),
            Self::FxBypass(6) => "FX7".to_string(),
            Self::FxBypass(_) => "FX8".to_string(),
            Self::MonitorDim => "DIM".to_string(),
            Self::MonitorMono => "MONO".to_string(),
            Self::ToggleOsc => "OSC".to_string(),
            Self::TalkbackA => "TB A".to_string(),
            Self::TalkbackB => "TB B".to_string(),
            Self::ToggleSof => "SOF".to_string(),
            Self::ToggleGeqOnFaders => "GEQ".to_string(),
            Self::ClearSolo => "CLR".to_string(),
            Self::CycleRta => "RTA".to_string(),
            Self::ScenePrev => "PREV".to_string(),
            Self::SceneNext => "NEXT".to_string(),
            Self::SceneGo => "GO".to_string(),
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::None => "Unassigned".to_string(),
            Self::JumpToPage(_p) => format!("Jump Page: {}", Self::short_label(self)),
            Self::MuteStrip(s) => format!("Mute {}", format_strip_long(s)),
            Self::SoloStrip(s) => format!("Solo {}", format_strip_long(s)),
            Self::SelectStrip(s) => format!("Select {}", format_strip_long(s)),
            Self::MuteGroup(g) => format!("Mute Group {}", g + 1),
            Self::TapTempo => "Tap Tempo".to_string(),
            Self::FxBypass(s) => format!("FX {} Active/Bypass", s + 1),
            Self::MonitorDim => "Monitor Dim".to_string(),
            Self::MonitorMono => "Monitor Mono".to_string(),
            Self::ToggleOsc => "Oscillator On/Off".to_string(),
            Self::TalkbackA => "Talkback A".to_string(),
            Self::TalkbackB => "Talkback B".to_string(),
            Self::ToggleSof => "Sends on Fader".to_string(),
            Self::ToggleGeqOnFaders => "GEQ on Faders (FX5)".to_string(),
            Self::ClearSolo => "Clear All Solos".to_string(),
            Self::CycleRta => "Cycle RTA Mode".to_string(),
            Self::ScenePrev => "Scene Prev".to_string(),
            Self::SceneNext => "Scene Next".to_string(),
            Self::SceneGo => "Scene Go".to_string(),
        }
    }
}

/// One set (A, B, or C) of 4 rotary encoders and 8 push buttons.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssignSet {
    pub encoders: [AssignEncoderTarget; 4],
    pub buttons: [AssignButtonTarget; 8],
}

/// Complete persistent Assign configuration with 3 sets (A/B/C = 36 controls).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssignConfig {
    pub active_set: usize,
    pub sets: [AssignSet; 3],
}

impl Default for AssignConfig {
    fn default() -> Self {
        Self {
            active_set: 0,
            sets: [
                // Set A: Live Show Essentials
                AssignSet {
                    encoders: [
                        AssignEncoderTarget::MonitorLevel,
                        AssignEncoderTarget::BusMasterFader(0),
                        AssignEncoderTarget::FxParam { slot: 0, param_idx: 0 },
                        AssignEncoderTarget::FxParam { slot: 2, param_idx: 0 },
                    ],
                    buttons: [
                        AssignButtonTarget::TapTempo,
                        AssignButtonTarget::MonitorMono,
                        AssignButtonTarget::MonitorDim,
                        AssignButtonTarget::CycleRta,
                        AssignButtonTarget::ToggleOsc,
                        AssignButtonTarget::ToggleSof,
                        AssignButtonTarget::ClearSolo,
                        AssignButtonTarget::TalkbackA,
                    ],
                },
                // Set B: FX & Mute Groups
                AssignSet {
                    encoders: [
                        AssignEncoderTarget::ChannelSend(0, 12),
                        AssignEncoderTarget::ChannelSend(1, 12),
                        AssignEncoderTarget::FxParam { slot: 0, param_idx: 1 },
                        AssignEncoderTarget::OscLevel,
                    ],
                    buttons: [
                        AssignButtonTarget::FxBypass(0),
                        AssignButtonTarget::FxBypass(1),
                        AssignButtonTarget::FxBypass(2),
                        AssignButtonTarget::FxBypass(3),
                        AssignButtonTarget::MuteGroup(0),
                        AssignButtonTarget::MuteGroup(1),
                        AssignButtonTarget::ToggleGeqOnFaders,
                        AssignButtonTarget::TalkbackB,
                    ],
                },
                // Set C: Navigation & Scenes
                AssignSet {
                    encoders: [
                        AssignEncoderTarget::ChannelPan(0),
                        AssignEncoderTarget::ChannelPan(1),
                        AssignEncoderTarget::BusMasterFader(12),
                        AssignEncoderTarget::BusMasterFader(14),
                    ],
                    buttons: [
                        AssignButtonTarget::JumpToPage(0),
                        AssignButtonTarget::JumpToPage(1),
                        AssignButtonTarget::JumpToPage(2),
                        AssignButtonTarget::JumpToPage(5),
                        AssignButtonTarget::JumpToPage(10),
                        AssignButtonTarget::ScenePrev,
                        AssignButtonTarget::SceneNext,
                        AssignButtonTarget::SceneGo,
                    ],
                },
            ],
        }
    }
}
