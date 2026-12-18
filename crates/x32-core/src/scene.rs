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

/// X32 Scene Recall Safes protecting specific console sections from being overwritten on recall.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RecallSafes {
    pub routing: bool,
    pub main_lr: bool,
    pub fx_rack: bool,
    pub monitor: bool,
    pub bus_masters: bool,
    pub dcas: bool,
    pub mute_groups: bool,
}

/// Named console scene snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub name: String,
    pub notes: String,
    pub state: Box<ConsoleState>,
}

impl Scene {
    /// Recalls this scene into `console`, preserving any sections marked safe in `safes`.
    pub fn recall_into(&self, console: &mut ConsoleState, safes: &RecallSafes) {
        let prev_routing = safes.routing.then(|| console.routing.clone());
        let prev_main = safes.main_lr.then(|| console.main_bus.clone());
        let prev_fx = safes.fx_rack.then(|| console.fx_rack.clone());
        let prev_mon = safes.monitor.then(|| console.monitor.clone());
        let prev_buses = safes.bus_masters.then(|| console.mix_buses.clone());
        let prev_dcas = safes.dcas.then(|| console.dcas.clone());
        let prev_mgs = safes.mute_groups.then(|| console.mute_groups.clone());
        let prev_safes = console.recall_safes;

        *console = (*self.state).clone();
        console.recall_safes = prev_safes;

        if let Some(r) = prev_routing {
            console.routing = r;
        }
        if let Some(m) = prev_main {
            console.main_bus = m;
        }
        if let Some(f) = prev_fx {
            console.fx_rack = f;
        }
        if let Some(m) = prev_mon {
            console.monitor = m;
        }
        if let Some(b) = prev_buses {
            console.mix_buses = b;
        }
        if let Some(d) = prev_dcas {
            console.dcas = d;
        }
        if let Some(mg) = prev_mgs {
            console.mute_groups = mg;
        }
    }
}

/// Complete Show file containing console scenes and physical patchbay wiring.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShowFile {
    pub show_name: String,
    pub current_state: Box<ConsoleState>,
    pub patchbay: PatchbayState,
    pub scenes: Vec<Scene>,
}

impl ShowFile {
    pub fn new(show_name: impl Into<String>, state: ConsoleState, patchbay: PatchbayState) -> Self {
        Self {
            show_name: show_name.into(),
            current_state: Box::new(state),
            patchbay,
            scenes: Vec::new(),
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
