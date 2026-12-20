use serde::{Deserialize, Serialize};

use crate::channel::{EqBand, EqMode, InputChannel, ScribbleColor};
use crate::patchbay::PatchbayState;
use crate::ConsoleState;

/// Built-in X32 Channel Library presets for quick learning & setup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelPreset {
    Init,
    Kick,
    Snare,
    Vocals,
    AcousticGuitar,
    BassDi,
}

impl ChannelPreset {
    pub const ALL: [Self; 6] = [
        Self::Init,
        Self::Kick,
        Self::Snare,
        Self::Vocals,
        Self::AcousticGuitar,
        Self::BassDi,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Init => "Init / Flat",
            Self::Kick => "Kick Drum",
            Self::Snare => "Snare Drum",
            Self::Vocals => "Lead Vocals",
            Self::AcousticGuitar => "Acoustic Guitar",
            Self::BassDi => "Bass DI",
        }
    }

    /// Applies this preset to an `InputChannel` (preserving its index and bus sends).
    pub fn apply(self, ch: &mut InputChannel) {
        let idx = ch.index;
        let sends = ch.sends.clone();
        let fader = ch.fader;
        let mut fresh = InputChannel::new(idx);
        fresh.sends = sends;
        fresh.fader = fader;

        match self {
            Self::Init => {}
            Self::Kick => {
                fresh.scribble.name = "Kick".to_string();
                fresh.scribble.color = ScribbleColor::Red;
                fresh.preamp.gain_db = 12.0;
                fresh.preamp.low_cut_on = true;
                fresh.preamp.low_cut_freq = 32.0;
                fresh.gate.on = true;
                fresh.gate.threshold_db = -36.0;
                fresh.gate.range_db = 35.0;
                fresh.gate.attack_ms = 1.0;
                fresh.gate.hold_ms = 35.0;
                fresh.gate.release_ms = 110.0;
                fresh.dynamics.on = true;
                fresh.dynamics.threshold_db = -16.0;
                fresh.dynamics.ratio = 4.0;
                fresh.dynamics.attack_ms = 15.0;
                fresh.dynamics.release_ms = 90.0;
                fresh.dynamics.makeup_db = 3.0;
                fresh.eq.on = true;
                fresh.eq.bands = vec![
                    EqBand { mode: EqMode::PEQ, freq: 60.0, gain_db: 4.0, q: 1.4 },
                    EqBand { mode: EqMode::PEQ, freq: 320.0, gain_db: -5.5, q: 2.2 },
                    EqBand { mode: EqMode::PEQ, freq: 3500.0, gain_db: 4.5, q: 1.6 },
                    EqBand { mode: EqMode::HShv, freq: 8000.0, gain_db: -2.0, q: 0.7 },
                ];
            }
            Self::Snare => {
                fresh.scribble.name = "Snare".to_string();
                fresh.scribble.color = ScribbleColor::Yellow;
                fresh.preamp.gain_db = 14.0;
                fresh.preamp.low_cut_on = true;
                fresh.preamp.low_cut_freq = 100.0;
                fresh.gate.on = true;
                fresh.gate.threshold_db = -34.0;
                fresh.gate.range_db = 28.0;
                fresh.gate.attack_ms = 0.5;
                fresh.gate.hold_ms = 25.0;
                fresh.gate.release_ms = 120.0;
                fresh.dynamics.on = true;
                fresh.dynamics.threshold_db = -14.0;
                fresh.dynamics.ratio = 3.5;
                fresh.dynamics.attack_ms = 12.0;
                fresh.dynamics.release_ms = 80.0;
                fresh.dynamics.makeup_db = 2.5;
                fresh.eq.on = true;
                fresh.eq.bands = vec![
                    EqBand { mode: EqMode::PEQ, freq: 190.0, gain_db: 3.0, q: 1.8 },
                    EqBand { mode: EqMode::PEQ, freq: 520.0, gain_db: -4.0, q: 2.5 },
                    EqBand { mode: EqMode::PEQ, freq: 4500.0, gain_db: 3.5, q: 1.4 },
                    EqBand { mode: EqMode::HShv, freq: 9000.0, gain_db: 2.0, q: 0.7 },
                ];
            }
            Self::Vocals => {
                fresh.scribble.name = "Lead Vox".to_string();
                fresh.scribble.color = ScribbleColor::Magenta;
                fresh.preamp.gain_db = 24.0;
                fresh.preamp.low_cut_on = true;
                fresh.preamp.low_cut_freq = 110.0;
                fresh.dynamics.on = true;
                fresh.dynamics.threshold_db = -18.0;
                fresh.dynamics.ratio = 3.5;
                fresh.dynamics.knee = 3.0;
                fresh.dynamics.attack_ms = 8.0;
                fresh.dynamics.release_ms = 120.0;
                fresh.dynamics.makeup_db = 3.5;
                fresh.eq.on = true;
                fresh.eq.bands = vec![
                    EqBand { mode: EqMode::LShv, freq: 140.0, gain_db: -2.5, q: 0.7 },
                    EqBand { mode: EqMode::PEQ, freq: 380.0, gain_db: -3.0, q: 1.8 },
                    EqBand { mode: EqMode::PEQ, freq: 3200.0, gain_db: 3.0, q: 1.3 },
                    EqBand { mode: EqMode::HShv, freq: 10000.0, gain_db: 2.5, q: 0.7 },
                ];
            }
            Self::AcousticGuitar => {
                fresh.scribble.name = "Ac Gtr".to_string();
                fresh.scribble.color = ScribbleColor::Cyan;
                fresh.preamp.gain_db = 18.0;
                fresh.preamp.phantom_48v = true;
                fresh.preamp.low_cut_on = true;
                fresh.preamp.low_cut_freq = 95.0;
                fresh.dynamics.on = true;
                fresh.dynamics.threshold_db = -20.0;
                fresh.dynamics.ratio = 2.5;
                fresh.dynamics.attack_ms = 14.0;
                fresh.dynamics.release_ms = 140.0;
                fresh.eq.on = true;
                fresh.eq.bands = vec![
                    EqBand { mode: EqMode::PEQ, freq: 180.0, gain_db: -3.0, q: 1.5 },
                    EqBand { mode: EqMode::PEQ, freq: 650.0, gain_db: -2.0, q: 1.6 },
                    EqBand { mode: EqMode::PEQ, freq: 3800.0, gain_db: 2.0, q: 1.2 },
                    EqBand { mode: EqMode::HShv, freq: 9500.0, gain_db: 3.0, q: 0.7 },
                ];
            }
            Self::BassDi => {
                fresh.scribble.name = "Bass DI".to_string();
                fresh.scribble.color = ScribbleColor::Blue;
                fresh.preamp.gain_db = 10.0;
                fresh.preamp.low_cut_on = true;
                fresh.preamp.low_cut_freq = 35.0;
                fresh.dynamics.on = true;
                fresh.dynamics.threshold_db = -18.0;
                fresh.dynamics.ratio = 4.5;
                fresh.dynamics.attack_ms = 10.0;
                fresh.dynamics.release_ms = 100.0;
                fresh.dynamics.makeup_db = 3.0;
                fresh.eq.on = true;
                fresh.eq.bands = vec![
                    EqBand { mode: EqMode::PEQ, freq: 85.0, gain_db: 3.0, q: 1.2 },
                    EqBand { mode: EqMode::PEQ, freq: 260.0, gain_db: -3.5, q: 1.8 },
                    EqBand { mode: EqMode::PEQ, freq: 900.0, gain_db: 2.5, q: 1.5 },
                    EqBand { mode: EqMode::HShv, freq: 4500.0, gain_db: -2.0, q: 0.7 },
                ];
            }
        }
        *ch = fresh;
    }
}

/// Granular per-parameter Recall Safes (X32 Manual p. 64).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ParameterSafes {
    // Input channels
    pub in_ha_preamp: bool,
    pub in_config: bool,
    pub in_eq: bool,
    pub in_gate_dyn: bool,
    pub in_insert: bool,
    pub in_groups: bool,
    pub in_fader_pan_mute: bool,
    pub in_sends: bool,
    // Mix buses / Matrices / Main
    pub bus_config: bool,
    pub bus_eq: bool,
    pub bus_dyn: bool,
    pub bus_insert: bool,
    pub bus_groups: bool,
    pub bus_fader_pan_mute: bool,
    // Console global
    pub con_config: bool,
    pub con_solo_mon: bool,
    pub con_routing: bool,
    pub con_out_patch: bool,
}

/// Granular per-channel/strip Recall Safes (X32 Manual p. 64).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ChannelSafes {
    pub ch_safe: [bool; 32],
    pub aux_safe: [bool; 8],
    pub fx_rtn_safe: [bool; 4],
    pub bus_safe: [bool; 16],
    pub mtx_safe: [bool; 6],
    pub fx_slot_safe: [bool; 8],
    pub dca_safe: [bool; 8],
}

/// X32 Scene Recall Safes protecting specific console sections, parameters, or channels from recall.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RecallSafes {
    pub routing: bool,
    pub main_lr: bool,
    pub fx_rack: bool,
    pub monitor: bool,
    pub bus_masters: bool,
    pub dcas: bool,
    pub mute_groups: bool,
    #[serde(default)]
    pub params: ParameterSafes,
    #[serde(default)]
    pub channels: ChannelSafes,
}

/// Named console scene snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub name: String,
    pub notes: String,
    #[serde(default)]
    pub skip: bool,
    pub state: Box<ConsoleState>,
}

impl Scene {
    /// Recalls this scene into `console`, preserving any sections, parameters, or channels marked safe.
    pub fn recall_into(&self, console: &mut ConsoleState, safes: &RecallSafes) {
        let prev = Box::new(console.clone());
        let p = &safes.params;
        let c = &safes.channels;

        *console = (*self.state).clone();
        console.recall_safes = prev.recall_safes;

        // Legacy coarse console safes + granular console parameter safes
        if safes.routing || p.con_routing {
            console.routing.input_blocks = prev.routing.input_blocks;
            console.routing.aux_in_remap = prev.routing.aux_in_remap;
        }
        if safes.routing || p.con_out_patch {
            console.routing.outputs = prev.routing.outputs;
            console.routing.aux_outputs = prev.routing.aux_outputs;
            console.routing.p16_outputs = prev.routing.p16_outputs;
            console.routing.card_out_blocks = prev.routing.card_out_blocks;
            console.routing.aes50a_out_blocks = prev.routing.aes50a_out_blocks;
            console.routing.aes50b_out_blocks = prev.routing.aes50b_out_blocks;
            console.routing.xlr_out_blocks = prev.routing.xlr_out_blocks;
        }
        if p.con_config {
            console.lcr_pan_mode = prev.lcr_pan_mode;
            console.stereo_link_prefs = prev.stereo_link_prefs;
            console.assign = prev.assign;
        }
        if safes.monitor || p.con_solo_mon {
            console.monitor = prev.monitor;
        }
        if safes.mute_groups {
            console.mute_groups = prev.mute_groups;
        }

        // Main LR / M/C
        if safes.main_lr {
            console.main_bus = prev.main_bus;
        } else {
            if p.bus_config {
                console.main_bus.lr_scribble = prev.main_bus.lr_scribble;
                console.main_bus.mc_scribble = prev.main_bus.mc_scribble;
            }
            if p.bus_eq {
                console.main_bus.lr_eq = prev.main_bus.lr_eq;
                console.main_bus.mc_eq = prev.main_bus.mc_eq;
            }
            if p.bus_dyn {
                console.main_bus.lr_dynamics = prev.main_bus.lr_dynamics;
                console.main_bus.mc_dynamics = prev.main_bus.mc_dynamics;
            }
            if p.bus_insert {
                console.main_bus.lr_insert = prev.main_bus.lr_insert;
                console.main_bus.mc_insert = prev.main_bus.mc_insert;
            }
            if p.bus_fader_pan_mute {
                console.main_bus.lr_fader = prev.main_bus.lr_fader;
                console.main_bus.lr_mute = prev.main_bus.lr_mute;
                console.main_bus.lr_pan = prev.main_bus.lr_pan;
                console.main_bus.mc_fader = prev.main_bus.mc_fader;
                console.main_bus.mc_mute = prev.main_bus.mc_mute;
            }
        }

        // FX Rack (slot-by-slot or full)
        if safes.fx_rack {
            console.fx_rack = prev.fx_rack;
        } else {
            for s in 0..8 {
                if c.fx_slot_safe[s] {
                    console.fx_rack.slots[s] = prev.fx_rack.slots[s].clone();
                }
            }
        }

        // DCAs (per-DCA or full)
        if safes.dcas {
            console.dcas = prev.dcas;
        } else {
            for d in 0..8 {
                if c.dca_safe[d] {
                    console.dcas[d] = prev.dcas[d].clone();
                }
            }
        }

        // Input Channels 1..32
        for i in 0..32 {
            if c.ch_safe[i] {
                console.channels[i] = prev.channels[i].clone();
                continue;
            }
            if p.in_ha_preamp {
                console.channels[i].preamp = prev.channels[i].preamp.clone();
            }
            if p.in_config {
                console.channels[i].scribble = prev.channels[i].scribble.clone();
                console.channels[i].source_override = prev.channels[i].source_override;
                console.channels[i].stereo_link = prev.channels[i].stereo_link;
            }
            if p.in_eq {
                console.channels[i].eq = prev.channels[i].eq.clone();
            }
            if p.in_gate_dyn {
                console.channels[i].gate = prev.channels[i].gate.clone();
                console.channels[i].dynamics = prev.channels[i].dynamics.clone();
            }
            if p.in_insert {
                console.channels[i].insert = prev.channels[i].insert.clone();
            }
            if p.in_groups {
                console.channels[i].dca_mask = prev.channels[i].dca_mask;
                console.channels[i].mute_group_mask = prev.channels[i].mute_group_mask;
            }
            if p.in_fader_pan_mute {
                console.channels[i].fader = prev.channels[i].fader;
                console.channels[i].pan = prev.channels[i].pan;
                console.channels[i].mute = prev.channels[i].mute;
                console.channels[i].main_st = prev.channels[i].main_st;
                console.channels[i].main_mono = prev.channels[i].main_mono;
                console.channels[i].mono_level = prev.channels[i].mono_level;
            }
            if p.in_sends {
                console.channels[i].sends = prev.channels[i].sends.clone();
            }
        }

        // Aux Channels 1..8
        for i in 0..8 {
            if c.aux_safe[i] {
                console.aux_channels[i] = prev.aux_channels[i].clone();
                continue;
            }
            if p.in_eq {
                console.aux_channels[i].eq = prev.aux_channels[i].eq.clone();
            }
            if p.in_config {
                console.aux_channels[i].scribble = prev.aux_channels[i].scribble.clone();
                console.aux_channels[i].source_override = prev.aux_channels[i].source_override;
            }
            if p.in_groups {
                console.aux_channels[i].dca_mask = prev.aux_channels[i].dca_mask;
                console.aux_channels[i].mute_group_mask = prev.aux_channels[i].mute_group_mask;
            }
            if p.in_fader_pan_mute {
                console.aux_channels[i].fader = prev.aux_channels[i].fader;
                console.aux_channels[i].pan = prev.aux_channels[i].pan;
                console.aux_channels[i].mute = prev.aux_channels[i].mute;
            }
            if p.in_sends {
                console.aux_channels[i].sends = prev.aux_channels[i].sends.clone();
            }
        }

        // FX Returns 1..4
        for i in 0..4 {
            if c.fx_rtn_safe[i] {
                console.fx_returns[i] = prev.fx_returns[i].clone();
                continue;
            }
            if p.in_eq {
                console.fx_returns[i].eq = prev.fx_returns[i].eq.clone();
            }
            if p.in_fader_pan_mute {
                console.fx_returns[i].fader = prev.fx_returns[i].fader;
                console.fx_returns[i].pan = prev.fx_returns[i].pan;
                console.fx_returns[i].mute = prev.fx_returns[i].mute;
            }
            if p.in_sends {
                console.fx_returns[i].sends = prev.fx_returns[i].sends.clone();
            }
        }

        // Mix Buses 1..16
        if safes.bus_masters {
            console.mix_buses = prev.mix_buses;
        } else {
            for b in 0..16 {
                if c.bus_safe[b] {
                    console.mix_buses[b] = prev.mix_buses[b].clone();
                    continue;
                }
                if p.bus_config {
                    console.mix_buses[b].scribble = prev.mix_buses[b].scribble.clone();
                    console.mix_buses[b].stereo_link = prev.mix_buses[b].stereo_link;
                }
                if p.bus_eq {
                    console.mix_buses[b].eq = prev.mix_buses[b].eq.clone();
                }
                if p.bus_dyn {
                    console.mix_buses[b].dynamics = prev.mix_buses[b].dynamics.clone();
                }
                if p.bus_insert {
                    console.mix_buses[b].insert = prev.mix_buses[b].insert.clone();
                }
                if p.bus_groups {
                    console.mix_buses[b].dca_mask = prev.mix_buses[b].dca_mask;
                    console.mix_buses[b].mute_group_mask = prev.mix_buses[b].mute_group_mask;
                }
                if p.bus_fader_pan_mute {
                    console.mix_buses[b].fader = prev.mix_buses[b].fader;
                    console.mix_buses[b].pan = prev.mix_buses[b].pan;
                    console.mix_buses[b].mute = prev.mix_buses[b].mute;
                    console.mix_buses[b].main_st = prev.mix_buses[b].main_st;
                    console.mix_buses[b].main_mono = prev.mix_buses[b].main_mono;
                }
            }
        }

        // Matrices 1..6
        for m in 0..6 {
            if c.mtx_safe[m] {
                console.matrices[m] = prev.matrices[m].clone();
                continue;
            }
            if p.bus_eq {
                console.matrices[m].eq = prev.matrices[m].eq.clone();
            }
            if p.bus_dyn {
                console.matrices[m].dynamics = prev.matrices[m].dynamics.clone();
            }
            if p.bus_insert {
                console.matrices[m].insert = prev.matrices[m].insert.clone();
            }
            if p.bus_fader_pan_mute {
                console.matrices[m].fader = prev.matrices[m].fader;
                console.matrices[m].mute = prev.matrices[m].mute;
            }
        }
    }
}

fn default_48k() -> u32 {
    48_000
}

fn default_one() -> usize {
    1
}

/// Metadata for a single multitrack audio stem embedded in a `.x32show` archive.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShowAudioStemEntry {
    pub slot: usize,
    pub name: String,
    pub archive_path: String,
    #[serde(default)]
    pub original_path: Option<String>,
    #[serde(default = "default_48k")]
    pub original_sample_rate: u32,
    #[serde(default = "default_one")]
    pub original_channels: usize,
}

/// Embedded audio manifest stored inside `ShowFile` (backward-compatible via `#[serde(default)]`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ShowAudioManifest {
    #[serde(default)]
    pub stems: Vec<ShowAudioStemEntry>,
    #[serde(default)]
    pub loop_enabled: bool,
    #[serde(default)]
    pub loop_start_secs: f32,
    #[serde(default)]
    pub loop_end_secs: f32,
    #[serde(default)]
    pub usb_playback_archive_path: Option<String>,
    #[serde(default)]
    pub usb_playback_name: Option<String>,
}

/// Complete Show file containing console scenes, physical patchbay wiring, and optional audio manifest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShowFile {
    pub show_name: String,
    pub current_state: Box<ConsoleState>,
    pub patchbay: PatchbayState,
    pub scenes: Vec<Scene>,
    #[serde(default)]
    pub audio: ShowAudioManifest,
}

impl ShowFile {
    pub fn new(show_name: impl Into<String>, state: ConsoleState, patchbay: PatchbayState) -> Self {
        Self {
            show_name: show_name.into(),
            current_state: Box::new(state),
            patchbay,
            scenes: Vec::new(),
            audio: ShowAudioManifest::default(),
        }
    }

    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}

/// Resets the console to factory-default X32 Compact settings.
pub fn initialize_console() -> ConsoleState {
    ConsoleState::default()
}
