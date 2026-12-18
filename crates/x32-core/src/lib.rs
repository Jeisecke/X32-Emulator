pub mod bus;
pub mod channel;
pub mod fx;
pub mod meters;
pub mod patchbay;
pub mod routing;
pub mod scene;

use serde::{Deserialize, Serialize};

pub use bus::{DcaGroup, MainBus, MatrixBus, MatrixSend, MixBus, MuteGroup};
pub use channel::{
    db_to_fader, db_to_linear, fader_to_db, fader_to_linear, linear_to_db, AuxChannel, BusSend,
    DetMode, DynMode, DynamicsConfig, EnvMode, EqBand, EqMode, FxReturnChannel, GateConfig,
    GateMode, InputChannel, InsertConfig, KeyFilterType, KeySource, ParametricEq, PreampConfig,
    ScribbleColor, ScribbleStrip, SendTapPoint,
};
pub use fx::{FxCategory, FxRack, FxSlot, FxSource, FxType, ISO_31_BANDS_HZ};
pub use meters::MeterSnapshot;
pub use patchbay::{
    Cable, CableColor, CableKind, JackId, ListenPoint, MicType, PatchbayState,
};
pub use routing::{
    AuxInRemap, InputBlockSource, MonitorConfig, OscillatorType, OutputAssignment,
    OutputBlockSource, OutputSource, OutputTap, RoutingConfig, SoloMode, XlrOutBlockSource,
};
pub use scene::{initialize_console, ChannelPreset, RecallSafes, Scene, ShowFile};

/// Currently selected strip on the X32 Compact surface (drives Channel Strip & TFT Home/EQ/Dyn).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SelectedStrip {
    Input(usize),    // 0..32
    Aux(usize),      // 0..8
    FxReturn(usize), // 0..4
    MixBus(usize),   // 0..16
    Matrix(usize),   // 0..6
    MainLr,
    MainMc,
    Dca(usize), // 0..8
}

/// Complete serializable state of the Behringer X32 Compact software/console.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConsoleState {
    pub channels: [InputChannel; 32],
    pub aux_channels: [AuxChannel; 8],
    pub fx_returns: [FxReturnChannel; 4],
    pub mix_buses: [MixBus; 16],
    pub matrices: [MatrixBus; 6],
    pub main_bus: MainBus,
    pub dcas: [DcaGroup; 8],
    pub mute_groups: [MuteGroup; 6],
    pub fx_rack: FxRack,
    pub routing: RoutingConfig,
    pub monitor: MonitorConfig,

    // Surface workflow state (persisted with show/scenes)
    pub selected: SelectedStrip,
    pub sends_on_fader: bool,
    pub active_bus_for_sends: usize,
    pub rta_follow_selected: bool,
    pub rta_source_bus: Option<usize>,
    #[serde(default)]
    pub recall_safes: RecallSafes,
}

impl Default for ConsoleState {
    fn default() -> Self {
        Self {
            channels: std::array::from_fn(InputChannel::new),
            aux_channels: std::array::from_fn(AuxChannel::new),
            fx_returns: std::array::from_fn(FxReturnChannel::new),
            mix_buses: std::array::from_fn(MixBus::new),
            matrices: std::array::from_fn(MatrixBus::new),
            main_bus: MainBus::default(),
            dcas: std::array::from_fn(DcaGroup::new),
            mute_groups: std::array::from_fn(MuteGroup::new),
            fx_rack: FxRack::default(),
            routing: RoutingConfig::default(),
            monitor: MonitorConfig::default(),
            selected: SelectedStrip::Input(0),
            sends_on_fader: false,
            active_bus_for_sends: 0,
            rta_follow_selected: true,
            rta_source_bus: None,
            recall_safes: RecallSafes::default(),
        }
    }
}

impl ConsoleState {
    /// Returns effective mute state for an input channel taking Mute Groups into account.
    pub fn is_channel_muted(&self, ch_idx: usize) -> bool {
        let ch = &self.channels[ch_idx];
        if ch.mute {
            return true;
        }
        if self.is_mute_group_active(ch.mute_group_mask) {
            return true;
        }
        // Check if any assigned DCA is muted
        for dca_idx in 0..8 {
            if (ch.dca_mask & (1 << dca_idx)) != 0 && self.dcas[dca_idx].mute {
                return true;
            }
        }
        false
    }

    /// Computes combined linear DCA trim multiplier for a given `dca_mask`.
    pub fn dca_gain_linear(&self, dca_mask: u8) -> f32 {
        let mut gain = 1.0_f32;
        for dca_idx in 0..8 {
            if (dca_mask & (1 << dca_idx)) != 0 {
                gain *= fader_to_linear(self.dcas[dca_idx].fader);
            }
        }
        gain
    }

    pub fn is_mute_group_active(&self, mask: u8) -> bool {
        for mg_idx in 0..6 {
            if (mask & (1 << mg_idx)) != 0 && self.mute_groups[mg_idx].active {
                return true;
            }
        }
        false
    }

    /// Returns true if any channel, aux, fx return, bus, matrix, or main has Solo engaged.
    pub fn any_solo_active(&self) -> bool {
        self.channels.iter().any(|c| c.solo)
            || self.aux_channels.iter().any(|a| a.solo)
            || self.fx_returns.iter().any(|f| f.solo)
            || self.mix_buses.iter().any(|b| b.solo)
            || self.matrices.iter().any(|m| m.solo)
            || self.main_bus.lr_solo
            || self.main_bus.mc_solo
    }

    /// Clears all solo buttons (X32 "Clear Solo").
    pub fn clear_all_solos(&mut self) {
        for c in &mut self.channels {
            c.solo = false;
        }
        for a in &mut self.aux_channels {
            a.solo = false;
        }
        for f in &mut self.fx_returns {
            f.solo = false;
        }
        for b in &mut self.mix_buses {
            b.solo = false;
        }
        for m in &mut self.matrices {
            m.solo = false;
        }
        self.main_bus.lr_solo = false;
        self.main_bus.mc_solo = false;
    }

    /// Engages solo on a strip, respecting `monitor.exclusive_solo`.
    pub fn set_solo_input(&mut self, ch_idx: usize, on: bool) {
        if on && self.monitor.exclusive_solo {
            self.clear_all_solos();
        }
        self.channels[ch_idx].solo = on;
    }

    /// Configures global tap point for an odd/even Mix Bus pair `pair_idx` (`0..8`, covering buses `2*p` & `2*p+1`).
    pub fn set_bus_pair_tap(&mut self, pair_idx: usize, tap: SendTapPoint) {
        if pair_idx >= 8 {
            return;
        }
        let b0 = pair_idx * 2;
        let b1 = b0 + 1;
        let is_sub = tap == SendTapPoint::SubGroup;
        for ch in &mut self.channels {
            for b in [b0, b1] {
                ch.sends[b].tap = tap;
                ch.sends[b].on = !is_sub;
                if is_sub {
                    ch.sends[b].level = 0.75;
                }
            }
        }
        for aux in &mut self.aux_channels {
            for b in [b0, b1] {
                aux.sends[b].tap = tap;
                aux.sends[b].on = !is_sub;
                if is_sub {
                    aux.sends[b].level = 0.75;
                }
            }
        }
        for fx in &mut self.fx_returns {
            for b in [b0, b1] {
                fx.sends[b].tap = tap;
                fx.sends[b].on = !is_sub;
                if is_sub {
                    fx.sends[b].level = 0.75;
                }
            }
        }
    }

    /// Stereo-links or unlinks an odd/even Mix Bus pair (`0..8`).
    pub fn set_bus_pair_link(&mut self, pair_idx: usize, linked: bool) {
        if pair_idx >= 8 {
            return;
        }
        let b0 = pair_idx * 2;
        let b1 = b0 + 1;
        self.mix_buses[b0].stereo_link = linked;
        self.mix_buses[b1].stereo_link = linked;
        if linked {
            self.mix_buses[b1].fader = self.mix_buses[b0].fader;
            self.mix_buses[b1].mute = self.mix_buses[b0].mute;
            self.mix_buses[b1].main_st = self.mix_buses[b0].main_st;
            self.mix_buses[b0].pan = -1.0;
            self.mix_buses[b1].pan = 1.0;
            // Synchronize tap point across the linked pair (X32 requires matching tap points)
            let tap = self.channels[0].sends[b0].tap;
            self.set_bus_pair_tap(pair_idx, tap);
        } else {
            self.mix_buses[b0].pan = 0.0;
            self.mix_buses[b1].pan = 0.0;
        }
    }
}

/// Messages sent from UI / Learn thread to the real-time DSP engine.
#[derive(Debug, Clone)]
pub enum ConsoleCommand {
    UpdateConsole(Box<ConsoleState>),
    UpdatePatchbay(Box<PatchbayState>),
    SetMasterOutputGain(f32),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fader_taper_roundtrip_and_unity() {
        assert!((fader_to_db(0.75) - 0.0).abs() < 1e-4);
        assert!((fader_to_db(1.0) - 10.0).abs() < 1e-4);
        assert!((fader_to_db(0.5) - (-10.0)).abs() < 1e-4);
        assert!((fader_to_db(0.25) - (-30.0)).abs() < 1e-4);
        assert!((fader_to_db(0.0625) - (-60.0)).abs() < 1e-4);
        assert!(fader_to_db(0.0).is_infinite() && fader_to_db(0.0).is_sign_negative());

        for db in [-80.0_f32, -60.0, -45.0, -30.0, -18.0, -10.0, -3.5, 0.0, 5.0, 10.0] {
            let pos = db_to_fader(db);
            let round = fader_to_db(pos);
            assert!((round - db).abs() < 1e-3, "db={db} pos={pos} round={round}");
        }
    }

    #[test]
    fn patchbay_validation_rules() {
        let mut pb = PatchbayState::default();
        pb.disconnect_all();

        // Output -> Output is rejected
        assert!(pb
            .connect(JackId::StageStemOut(0), JackId::X32XlrOut(0), CableColor::Red)
            .is_err());

        // Incompatible cable kinds (XLR -> TRS) rejected
        assert!(pb
            .connect(JackId::StageStemOut(0), JackId::X32AuxIn(0), CableColor::Red)
            .is_err());

        // Valid XLR Stage -> X32 Local In
        assert!(pb
            .connect(JackId::StageStemOut(0), JackId::X32LocalIn(0), CableColor::Blue)
            .is_ok());
        assert_eq!(pb.stage_stem_for_local_in(0), Some(0));

        // Plugging a different source into same input replaces the old cable
        assert!(pb
            .connect(JackId::StageStemOut(3), JackId::X32LocalIn(0), CableColor::Green)
            .is_ok());
        assert_eq!(pb.stage_stem_for_local_in(0), Some(3));
        assert_eq!(pb.cables.len(), 1);
    }

    #[test]
    fn routing_and_show_serialization_roundtrip() {
        let mut state = ConsoleState::default();
        state.channels[0].preamp.gain_db = 18.5;
        state.channels[0].scribble.name = "Kick".to_string();
        state.routing.input_blocks[0] = InputBlockSource::Card1_8;
        state.routing.outputs[6].source = OutputSource::MainL;

        let pb = PatchbayState::default();
        let show = ShowFile::new("Test Show", state.clone(), pb.clone());
        let json = show.to_json_pretty().expect("serialize");
        let parsed = ShowFile::from_json(&json).expect("deserialize");

        assert_eq!(parsed.show_name, "Test Show");
        assert_eq!(*parsed.current_state, state);
        assert_eq!(parsed.patchbay, pb);
    }

    #[test]
    fn dca_and_mute_groups_affect_channel_state() {
        let mut state = ConsoleState::default();
        state.channels[2].dca_mask = 1 << 0; // DCA 1
        state.channels[2].mute_group_mask = 1 << 1; // Mute group 2
        assert!(!state.is_channel_muted(2));

        state.mute_groups[1].active = true;
        assert!(state.is_channel_muted(2));
        state.mute_groups[1].active = false;

        state.dcas[0].mute = true;
        assert!(state.is_channel_muted(2));
        state.dcas[0].mute = false;

        state.dcas[0].fader = db_to_fader(-6.0);
        let gain = state.dca_gain_linear(state.channels[2].dca_mask);
        assert!((linear_to_db(gain) - (-6.0)).abs() < 0.05);
    }

    #[test]
    fn scene_recall_respects_recall_safes() {
        let mut live = ConsoleState::default();
        live.channels[0].fader = 0.25;
        live.main_bus.lr_fader = 0.75;
        live.routing.input_blocks[0] = InputBlockSource::Card1_8;

        let scene = Scene {
            name: "Verse".to_string(),
            notes: String::new(),
            state: Box::new(live.clone()),
        };

        // Mutate live console after saving scene
        live.channels[0].fader = 0.90;
        live.main_bus.lr_fader = 0.50;
        live.routing.input_blocks[0] = InputBlockSource::Local1_8;
        live.recall_safes = RecallSafes {
            routing: true,
            main_lr: true,
            ..Default::default()
        };

        let safes = live.recall_safes;
        scene.recall_into(&mut live, &safes);

        // Non-safe channel fader is recalled, while Main LR & Routing remain protected
        assert!((live.channels[0].fader - 0.25).abs() < 1e-6);
        assert!((live.main_bus.lr_fader - 0.50).abs() < 1e-6);
        assert_eq!(live.routing.input_blocks[0], InputBlockSource::Local1_8);
    }
}
