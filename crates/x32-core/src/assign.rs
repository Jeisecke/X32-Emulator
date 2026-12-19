use serde::{Deserialize, Serialize};

use crate::SelectedStrip;

/// Encoder target for the X32 Compact Assign A/B/C sets (Manual p. 29-30, 62).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AssignEncoderTarget {
    #[default]
    None,
    ChannelPan(usize),
    ChannelSend(usize, usize),
    BusMasterFader(usize),
    FxParam { slot: usize, param_idx: usize },
    MonitorLevel,
    OscLevel,
}

impl AssignEncoderTarget {
    pub fn label(self) -> String {
        match self {
            Self::None => "Unassigned".to_string(),
            Self::ChannelPan(c) => format!("Ch {:02} Pan", c + 1),
            Self::ChannelSend(c, b) => format!("Ch{:02}->B{:02}", c + 1, b + 1),
            Self::BusMasterFader(b) => format!("Bus {:02} Fdr", b + 1),
            Self::FxParam { slot, param_idx } => format!("FX{} P{}", slot + 1, param_idx + 1),
            Self::MonitorLevel => "Mon Level".to_string(),
            Self::OscLevel => "Osc Level".to_string(),
        }
    }

    pub fn short_label(self) -> String {
        match self {
            Self::None => "---".to_string(),
            Self::ChannelPan(c) => format!("P C{:02}", c + 1),
            Self::ChannelSend(c, b) => format!("C{}B{}", c + 1, b + 1),
            Self::BusMasterFader(b) => format!("B{:02}", b + 1),
            Self::FxParam { slot, param_idx } => format!("F{}P{}", slot + 1, param_idx + 1),
            Self::MonitorLevel => "MON".to_string(),
            Self::OscLevel => "OSC".to_string(),
        }
    }

    pub fn common_options() -> Vec<Self> {
        let mut v = vec![Self::None, Self::MonitorLevel, Self::OscLevel];
        for b in 0..8 {
            v.push(Self::BusMasterFader(b));
        }
        for c in 0..8 {
            v.push(Self::ChannelPan(c));
        }
        for c in 0..4 {
            v.push(Self::ChannelSend(c, 12)); // Send to FX1
        }
        for slot in 0..4 {
            v.push(Self::FxParam { slot, param_idx: 0 });
            v.push(Self::FxParam { slot, param_idx: 1 });
        }
        v
    }
}

/// Push-button target for the X32 Compact Assign A/B/C sets (Manual p. 29-30, 62).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AssignButtonTarget {
    #[default]
    None,
    JumpToPage(u8),
    MuteStrip(SelectedStrip),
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
    pub fn short_label(self) -> &'static str {
        match self {
            Self::None => "---",
            Self::JumpToPage(0) => "HOME",
            Self::JumpToPage(1) => "MTR",
            Self::JumpToPage(2) => "RTG",
            Self::JumpToPage(3) => "SET",
            Self::JumpToPage(4) => "LIB",
            Self::JumpToPage(5) => "FX",
            Self::JumpToPage(6) => "MGRP",
            Self::JumpToPage(7) => "SCN",
            Self::JumpToPage(8) => "MON",
            Self::JumpToPage(9) => "ASGN",
            Self::JumpToPage(10) => "USB",
            Self::JumpToPage(_) => "PAGE",
            Self::MuteStrip(_) => "MUTE",
            Self::MuteGroup(0) => "MG1",
            Self::MuteGroup(1) => "MG2",
            Self::MuteGroup(2) => "MG3",
            Self::MuteGroup(3) => "MG4",
            Self::MuteGroup(4) => "MG5",
            Self::MuteGroup(_) => "MG6",
            Self::TapTempo => "TAP",
            Self::FxBypass(0) => "FX1",
            Self::FxBypass(1) => "FX2",
            Self::FxBypass(2) => "FX3",
            Self::FxBypass(3) => "FX4",
            Self::FxBypass(4) => "FX5",
            Self::FxBypass(5) => "FX6",
            Self::FxBypass(6) => "FX7",
            Self::FxBypass(_) => "FX8",
            Self::MonitorDim => "DIM",
            Self::MonitorMono => "MONO",
            Self::ToggleOsc => "OSC",
            Self::TalkbackA => "TB A",
            Self::TalkbackB => "TB B",
            Self::ToggleSof => "SOF",
            Self::ToggleGeqOnFaders => "GEQ",
            Self::ClearSolo => "CLR",
            Self::CycleRta => "RTA",
            Self::ScenePrev => "PREV",
            Self::SceneNext => "NEXT",
            Self::SceneGo => "GO",
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::None => "Unassigned".to_string(),
            Self::JumpToPage(_p) => format!("Jump Page: {}", Self::short_label(self)),
            Self::MuteStrip(s) => format!("Mute {s:?}"),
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

    pub fn common_options() -> Vec<Self> {
        vec![
            Self::None,
            Self::TapTempo,
            Self::MonitorMono,
            Self::MonitorDim,
            Self::CycleRta,
            Self::ToggleOsc,
            Self::TalkbackA,
            Self::TalkbackB,
            Self::ToggleSof,
            Self::ToggleGeqOnFaders,
            Self::ClearSolo,
            Self::ScenePrev,
            Self::SceneNext,
            Self::SceneGo,
            Self::JumpToPage(0),
            Self::JumpToPage(1),
            Self::JumpToPage(2),
            Self::JumpToPage(5),
            Self::JumpToPage(8),
            Self::JumpToPage(10),
            Self::FxBypass(0),
            Self::FxBypass(1),
            Self::FxBypass(2),
            Self::FxBypass(3),
            Self::MuteGroup(0),
            Self::MuteGroup(1),
            Self::MuteGroup(2),
            Self::MuteGroup(3),
            Self::MuteGroup(4),
            Self::MuteGroup(5),
            Self::MuteStrip(SelectedStrip::MainLr),
        ]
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
