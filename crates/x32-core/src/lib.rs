pub mod assign;
pub mod bus;
pub mod channel;
pub mod fx;
pub mod meters;
pub mod midi;
pub mod osc;
pub mod patchbay;
pub mod routing;
pub mod scene;

use serde::{Deserialize, Serialize};

pub use assign::{AssignButtonTarget, AssignConfig, AssignEncoderTarget, AssignSet};
pub use bus::{DcaGroup, MainBus, MatrixBus, MatrixSend, MixBus, MuteGroup};
pub use channel::{
    db_to_fader, db_to_linear, fader_to_db, fader_to_linear, linear_to_db, AuxChannel, BusSend,
    ChannelSource, DetMode, DynMode, DynamicsConfig, EnvMode, EqBand, EqMode, FxReturnChannel,
    GateConfig, GateMode, InputChannel, InsertConfig, InsertSide, KeyFilterType, KeySource,
    ParametricEq, PreampConfig, ScribbleColor, ScribbleIcon, ScribbleStrip, SendTapPoint,
};
pub use fx::{
    FxCategory, FxRack, FxSlot, FxSource, FxType, DLY_FACTOR_LABELS, DLY_FACTOR_MULTS,
    ISO_31_BANDS_HZ,
};
pub use meters::MeterSnapshot;
pub use midi::{apply_x32_midi, MidiMessage};
pub use osc::{apply_x32_osc, decode_osc, encode_osc, OscApplyResult, OscArg, OscMessage};
pub use patchbay::{
    Cable, CableColor, CableKind, JackId, ListenPoint, MicType, PatchInputSource, PatchbayState,
    StageboxUnit,
};
pub use routing::{
    AuxInRemap, InputBlockSource, MonitorConfig, MonitorSource, OscillatorType, OutputAssignment,
    OutputBlockSource, OutputSource, OutputTap, RoutingConfig, SoloMode, TalkbackConfig,
    UsbRecConfig, UsbRecSource, XlrOutBlockSource,
};
pub use scene::{
    initialize_console, ChannelPreset, ChannelSafes, ParameterSafes, RecallSafes, Scene,
    ShowAudioManifest, ShowAudioStemEntry, ShowFile,
};

/// Global preferences controlling which parameter groups synchronize across stereo-linked channels (X32 Manual p. 51).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct StereoLinkPrefs {
    pub preamp_ha: bool,
    pub delay: bool,
    pub eq: bool,
    pub dynamics: bool,
    pub fader_mute: bool,
}

impl Default for StereoLinkPrefs {
    fn default() -> Self {
        Self {
            preamp_ha: true,
            delay: true,
            eq: true,
            dynamics: true,
            fader_mute: true,
        }
    }
}

/// Global Mix Bus pre-configuration presets (X32 Manual p. 52).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BusPreConfigPreset {
    Pre8Post8,
    Pre8Post4Sub4,
    Pre6Post4Sub6,
    Pre4Post4Sub8,
    Pre10Post6,
}

impl BusPreConfigPreset {
    pub const ALL: [Self; 5] = [
        Self::Pre8Post8,
        Self::Pre8Post4Sub4,
        Self::Pre6Post4Sub6,
        Self::Pre4Post4Sub8,
        Self::Pre10Post6,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Pre8Post8 => "8 Pre / 8 Post",
            Self::Pre8Post4Sub4 => "8 Pre / 4 Sub / 4 Post",
            Self::Pre6Post4Sub6 => "6 Pre / 6 Sub / 4 Post",
            Self::Pre4Post4Sub8 => "4 Pre / 8 Sub / 4 Post",
            Self::Pre10Post6 => "10 Pre / 6 Post",
        }
    }
}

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
    #[serde(default)]
    pub stereo_link_prefs: StereoLinkPrefs,
    #[serde(default)]
    pub lcr_pan_mode: bool,
    #[serde(default)]
    pub assign: AssignConfig,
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
            stereo_link_prefs: StereoLinkPrefs::default(),
            lcr_pan_mode: false,
            assign: AssignConfig::default(),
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

    /// Returns true if any channel, aux, fx return, bus, matrix, main, or DCA has Solo engaged.
    pub fn any_solo_active(&self) -> bool {
        self.channels.iter().any(|c| c.solo)
            || self.aux_channels.iter().any(|a| a.solo)
            || self.fx_returns.iter().any(|f| f.solo)
            || self.mix_buses.iter().any(|b| b.solo)
            || self.matrices.iter().any(|m| m.solo)
            || self.dcas.iter().any(|d| d.solo)
            || self.main_bus.lr_solo
            || self.main_bus.mc_solo
    }

    /// Clears all solo buttons and key solos (X32 "Clear Solo").
    pub fn clear_all_solos(&mut self) {
        for c in &mut self.channels {
            c.solo = false;
            c.gate.key_solo = false;
            c.dynamics.key_solo = false;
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
        for d in &mut self.dcas {
            d.solo = false;
        }
        self.main_bus.lr_solo = false;
        self.main_bus.mc_solo = false;
    }

    /// Engages solo on any strip, honoring `exclusive_solo` and `select_follows_solo`.
    pub fn set_solo(&mut self, strip: SelectedStrip, active: bool) {
        if active && self.monitor.exclusive_solo {
            self.clear_all_solos();
        }
        match strip {
            SelectedStrip::Input(i) if i < 32 => self.channels[i].solo = active,
            SelectedStrip::Aux(i) if i < 8 => self.aux_channels[i].solo = active,
            SelectedStrip::FxReturn(i) if i < 4 => self.fx_returns[i].solo = active,
            SelectedStrip::MixBus(i) if i < 16 => self.mix_buses[i].solo = active,
            SelectedStrip::Matrix(i) if i < 6 => self.matrices[i].solo = active,
            SelectedStrip::MainLr => self.main_bus.lr_solo = active,
            SelectedStrip::MainMc => self.main_bus.mc_solo = active,
            SelectedStrip::Dca(i) if i < 8 => self.dcas[i].solo = active,
            _ => {}
        }
        if active && self.monitor.select_follows_solo {
            self.selected = strip;
        }
    }

    /// Selects a strip, honoring `solo_follows_select`.
    pub fn select_strip(&mut self, strip: SelectedStrip) {
        self.selected = strip;
        if self.monitor.solo_follows_select {
            self.set_solo(strip, true);
        }
    }

    /// Engages solo on an input strip, respecting `monitor.exclusive_solo`.
    pub fn set_solo_input(&mut self, ch_idx: usize, on: bool) {
        self.set_solo(SelectedStrip::Input(ch_idx), on);
    }

    /// Stereo-links or unlinks an odd/even Input Channel pair (`pair_idx` in `0..16`, channels `2*p` & `2*p+1`).
    pub fn set_channel_pair_link(&mut self, pair_idx: usize, linked: bool) {
        if pair_idx >= 16 {
            return;
        }
        let c0 = pair_idx * 2;
        let c1 = c0 + 1;
        self.channels[c0].stereo_link = linked;
        self.channels[c1].stereo_link = linked;
        if linked {
            self.channels[c0].pan = -1.0;
            self.channels[c1].pan = 1.0;
            self.sync_stereo_links_from(SelectedStrip::Input(c0));
        } else {
            self.channels[c0].pan = 0.0;
            self.channels[c1].pan = 0.0;
        }
    }

    /// Synchronizes stereo-linked partner parameters from the edited `strip` per `stereo_link_prefs`.
    pub fn sync_stereo_links_from(&mut self, strip: SelectedStrip) {
        let prefs = self.stereo_link_prefs;
        match strip {
            SelectedStrip::Input(i) if i < 32 && self.channels[i].stereo_link => {
                let partner = if i % 2 == 0 { i + 1 } else { i - 1 };
                if partner >= 32 || !self.channels[partner].stereo_link {
                    return;
                }
                let src = self.channels[i].clone();
                let dst = &mut self.channels[partner];
                if prefs.preamp_ha {
                    dst.preamp.gain_db = src.preamp.gain_db;
                    dst.preamp.phantom_48v = src.preamp.phantom_48v;
                    dst.preamp.phase_invert = src.preamp.phase_invert;
                    dst.preamp.low_cut_on = src.preamp.low_cut_on;
                    dst.preamp.low_cut_freq = src.preamp.low_cut_freq;
                }
                if prefs.delay {
                    dst.preamp.delay_on = src.preamp.delay_on;
                    dst.preamp.delay_ms = src.preamp.delay_ms;
                }
                if prefs.eq {
                    dst.eq = src.eq;
                }
                if prefs.dynamics {
                    dst.gate = src.gate;
                    dst.dynamics = src.dynamics;
                }
                if prefs.fader_mute {
                    dst.fader = src.fader;
                    dst.mute = src.mute;
                    dst.main_st = src.main_st;
                    dst.main_mono = src.main_mono;
                    dst.mono_level = src.mono_level;
                    dst.dca_mask = src.dca_mask;
                    dst.mute_group_mask = src.mute_group_mask;
                }
            }
            SelectedStrip::MixBus(b) if b < 16 && self.mix_buses[b].stereo_link => {
                let partner = if b % 2 == 0 { b + 1 } else { b - 1 };
                if partner >= 16 || !self.mix_buses[partner].stereo_link {
                    return;
                }
                let src = self.mix_buses[b].clone();
                let dst = &mut self.mix_buses[partner];
                if prefs.eq {
                    dst.eq = src.eq;
                }
                if prefs.dynamics {
                    dst.dynamics = src.dynamics;
                }
                if prefs.fader_mute {
                    dst.fader = src.fader;
                    dst.mute = src.mute;
                    dst.main_st = src.main_st;
                    dst.main_mono = src.main_mono;
                    dst.dca_mask = src.dca_mask;
                    dst.mute_group_mask = src.mute_group_mask;
                }
            }
            _ => {}
        }
    }

    /// Applies one of the 5 global X32 Mix Bus Pre-Configuration presets (Manual p. 52).
    pub fn apply_bus_pre_config(&mut self, preset: BusPreConfigPreset) {
        let pair_taps: [SendTapPoint; 8] = match preset {
            BusPreConfigPreset::Pre8Post8 => [
                SendTapPoint::PreFader,
                SendTapPoint::PreFader,
                SendTapPoint::PreFader,
                SendTapPoint::PreFader,
                SendTapPoint::PostFader,
                SendTapPoint::PostFader,
                SendTapPoint::PostFader,
                SendTapPoint::PostFader,
            ],
            BusPreConfigPreset::Pre8Post4Sub4 => [
                SendTapPoint::PreFader,
                SendTapPoint::PreFader,
                SendTapPoint::PreFader,
                SendTapPoint::PreFader,
                SendTapPoint::SubGroup,
                SendTapPoint::SubGroup,
                SendTapPoint::PostFader,
                SendTapPoint::PostFader,
            ],
            BusPreConfigPreset::Pre6Post4Sub6 => [
                SendTapPoint::PreFader,
                SendTapPoint::PreFader,
                SendTapPoint::PreFader,
                SendTapPoint::SubGroup,
                SendTapPoint::SubGroup,
                SendTapPoint::SubGroup,
                SendTapPoint::PostFader,
                SendTapPoint::PostFader,
            ],
            BusPreConfigPreset::Pre4Post4Sub8 => [
                SendTapPoint::PreFader,
                SendTapPoint::PreFader,
                SendTapPoint::SubGroup,
                SendTapPoint::SubGroup,
                SendTapPoint::SubGroup,
                SendTapPoint::SubGroup,
                SendTapPoint::PostFader,
                SendTapPoint::PostFader,
            ],
            BusPreConfigPreset::Pre10Post6 => [
                SendTapPoint::PreFader,
                SendTapPoint::PreFader,
                SendTapPoint::PreFader,
                SendTapPoint::PreFader,
                SendTapPoint::PreFader,
                SendTapPoint::PostFader,
                SendTapPoint::PostFader,
                SendTapPoint::PostFader,
            ],
        };
        for (p, tap) in pair_taps.iter().enumerate() {
            self.set_bus_pair_tap(p, *tap);
            for offset in 0..2 {
                let b = p * 2 + offset;
                match tap {
                    SendTapPoint::PreFader => {
                        self.mix_buses[b].main_st = false;
                        self.mix_buses[b].scribble.color = ScribbleColor::Yellow;
                    }
                    SendTapPoint::SubGroup => {
                        self.mix_buses[b].main_st = true;
                        self.mix_buses[b].scribble.color = ScribbleColor::Blue;
                    }
                    _ => {
                        self.mix_buses[b].main_st = false;
                        self.mix_buses[b].scribble.color = ScribbleColor::Magenta;
                    }
                }
            }
        }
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

    fn sides_overlap(a: InsertSide, b: InsertSide) -> bool {
        a == InsertSide::Stereo || b == InsertSide::Stereo || a == b
    }

    /// Returns a human-readable label of the strip currently patched to `(fx_slot, side)`, if any.
    pub fn insert_patch_label(&self, fx_slot: usize, side: InsertSide) -> Option<String> {
        for (i, ch) in self.channels.iter().enumerate() {
            if ch.insert.on && ch.insert.fx_slot == fx_slot && Self::sides_overlap(ch.insert.side, side) {
                return Some(format!("Ch {:02}", i + 1));
            }
        }
        for (i, bus) in self.mix_buses.iter().enumerate() {
            if bus.insert.on && bus.insert.fx_slot == fx_slot && Self::sides_overlap(bus.insert.side, side) {
                return Some(format!("Bus {:02}", i + 1));
            }
        }
        for (i, mtx) in self.matrices.iter().enumerate() {
            if mtx.insert.on && mtx.insert.fx_slot == fx_slot && Self::sides_overlap(mtx.insert.side, side) {
                return Some(format!("Mtx {}", i + 1));
            }
        }
        if self.main_bus.lr_insert.on
            && self.main_bus.lr_insert.fx_slot == fx_slot
            && Self::sides_overlap(self.main_bus.lr_insert.side, side)
        {
            return Some("Main LR".to_string());
        }
        if self.main_bus.mc_insert.on
            && self.main_bus.mc_insert.fx_slot == fx_slot
            && Self::sides_overlap(self.main_bus.mc_insert.side, side)
        {
            return Some("Main M/C".to_string());
        }
        None
    }

    /// Checks whether inserting `(fx_slot, side)` on a strip other than `ignore` conflicts with an active insert.
    pub fn insert_conflicts(
        &self,
        fx_slot: usize,
        side: InsertSide,
        ignore: SelectedStrip,
    ) -> Option<String> {
        for (i, ch) in self.channels.iter().enumerate() {
            if ignore != SelectedStrip::Input(i)
                && ch.insert.on
                && ch.insert.fx_slot == fx_slot
                && Self::sides_overlap(ch.insert.side, side)
            {
                return Some(format!("Ch {:02} ({})", i + 1, ch.insert.side.label()));
            }
        }
        for (i, bus) in self.mix_buses.iter().enumerate() {
            if ignore != SelectedStrip::MixBus(i)
                && bus.insert.on
                && bus.insert.fx_slot == fx_slot
                && Self::sides_overlap(bus.insert.side, side)
            {
                return Some(format!("Bus {:02} ({})", i + 1, bus.insert.side.label()));
            }
        }
        for (i, mtx) in self.matrices.iter().enumerate() {
            if ignore != SelectedStrip::Matrix(i)
                && mtx.insert.on
                && mtx.insert.fx_slot == fx_slot
                && Self::sides_overlap(mtx.insert.side, side)
            {
                return Some(format!("Mtx {} ({})", i + 1, mtx.insert.side.label()));
            }
        }
        if ignore != SelectedStrip::MainLr
            && self.main_bus.lr_insert.on
            && self.main_bus.lr_insert.fx_slot == fx_slot
            && Self::sides_overlap(self.main_bus.lr_insert.side, side)
        {
            return Some(format!("Main LR ({})", self.main_bus.lr_insert.side.label()));
        }
        if ignore != SelectedStrip::MainMc
            && self.main_bus.mc_insert.on
            && self.main_bus.mc_insert.fx_slot == fx_slot
            && Self::sides_overlap(self.main_bus.mc_insert.side, side)
        {
            return Some(format!("Main M/C ({})", self.main_bus.mc_insert.side.label()));
        }
        None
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
            skip: false,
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

    #[test]
    fn stereo_link_syncs_according_to_link_prefs() {
        let mut state = ConsoleState::default();
        state.stereo_link_prefs = StereoLinkPrefs {
            preamp_ha: true,
            delay: false,
            eq: true,
            dynamics: false,
            fader_mute: true,
        };
        state.channels[0].preamp.gain_db = 24.0;
        state.channels[0].preamp.delay_on = true;
        state.channels[0].preamp.delay_ms = 12.5;
        state.channels[0].eq.on = true;
        state.channels[0].eq.bands[0].gain_db = 4.5;
        state.channels[0].dynamics.on = true;
        state.channels[0].fader = 0.80;
        state.channels[1].preamp.delay_ms = 3.0;
        state.channels[1].dynamics.on = false;

        state.set_channel_pair_link(0, true);
        assert!(state.channels[0].stereo_link && state.channels[1].stereo_link);
        assert_eq!(state.channels[0].pan, -1.0);
        assert_eq!(state.channels[1].pan, 1.0);
        // Synced fields
        assert!((state.channels[1].preamp.gain_db - 24.0).abs() < 1e-5);
        assert!((state.channels[1].eq.bands[0].gain_db - 4.5).abs() < 1e-5);
        assert!((state.channels[1].fader - 0.80).abs() < 1e-5);
        // Unsynced fields per prefs
        assert!((state.channels[1].preamp.delay_ms - 3.0).abs() < 1e-5);
        assert!(!state.channels[1].dynamics.on);

        // Partner edit propagates back when synced
        state.channels[1].fader = 0.65;
        state.sync_stereo_links_from(SelectedStrip::Input(1));
        assert!((state.channels[0].fader - 0.65).abs() < 1e-5);
    }

    #[test]
    fn bus_pre_config_presets_configure_all_16_buses() {
        let mut state = ConsoleState::default();
        state.apply_bus_pre_config(BusPreConfigPreset::Pre6Post4Sub6);
        assert_eq!(state.channels[0].sends[0].tap, SendTapPoint::PreFader);
        assert_eq!(state.channels[0].sends[5].tap, SendTapPoint::PreFader);
        assert_eq!(state.channels[0].sends[6].tap, SendTapPoint::SubGroup);
        assert_eq!(state.channels[0].sends[11].tap, SendTapPoint::SubGroup);
        assert_eq!(state.channels[0].sends[12].tap, SendTapPoint::PostFader);
        assert_eq!(state.channels[0].sends[15].tap, SendTapPoint::PostFader);
        assert_eq!(state.mix_buses[6].main_st, true);
        assert_eq!(state.mix_buses[0].main_st, false);
    }

    #[test]
    fn scene_granular_parameter_and_channel_safes() {
        let mut live = ConsoleState::default();
        live.channels[0].fader = 0.25;
        live.channels[1].fader = 0.30;
        live.channels[1].eq.on = true;
        live.channels[1].eq.bands[0].gain_db = 3.0;
        live.mix_buses[0].fader = 0.40;
        live.fx_rack.slots[2].fx_type = FxType::HallReverb;

        let scene = Scene {
            name: "Chorus".to_string(),
            notes: String::new(),
            skip: true,
            state: Box::new(live.clone()),
        };

        // Mutate live
        live.channels[0].fader = 0.85;
        live.channels[1].fader = 0.70;
        live.channels[1].eq.bands[0].gain_db = -5.0;
        live.mix_buses[0].fader = 0.90;
        live.fx_rack.slots[2].fx_type = FxType::VintageRoom;

        let mut safes = RecallSafes::default();
        safes.channels.ch_safe[0] = true; // protect all of Ch 1
        safes.channels.bus_safe[0] = true; // protect Bus 1
        safes.channels.fx_slot_safe[2] = true; // protect FX 3
        safes.params.in_eq = true; // protect EQ on all inputs

        scene.recall_into(&mut live, &safes);

        assert!((live.channels[0].fader - 0.85).abs() < 1e-6); // Ch 1 safe
        assert!((live.channels[1].fader - 0.30).abs() < 1e-6); // Ch 2 fader recalled
        assert!((live.channels[1].eq.bands[0].gain_db - (-5.0)).abs() < 1e-6); // Ch 2 EQ safe
        assert!((live.mix_buses[0].fader - 0.90).abs() < 1e-6); // Bus 1 safe
        assert_eq!(live.fx_rack.slots[2].fx_type, FxType::VintageRoom); // FX 3 safe
        assert!(scene.skip);
    }

    #[test]
    fn s16_patchbay_aes50_and_live_in_validation() {
        let mut pb = PatchbayState::default();
        pb.quick_patch_with_s16();
        assert_eq!(pb.s16_connected_port(), Some(0));
        assert_eq!(
            pb.input_source_for_s16_in(0),
            Some(PatchInputSource::StageStem(16))
        );
        assert_eq!(
            pb.input_source_for_s16_in(15),
            Some(PatchInputSource::StageStem(31))
        );
        // Live audio interface input patches cleanly via XLR into Local In or S16 In
        assert!(pb
            .connect(JackId::LiveAudioIn(0), JackId::X32LocalIn(0), CableColor::Red)
            .is_ok());
        assert_eq!(pb.input_source_for_local_in(0), Some(PatchInputSource::LiveIn(0)));
        assert_eq!(pb.stage_stem_for_local_in(0), None);
        // AES50 cannot connect into XLR
        assert!(pb
            .connect(JackId::S16Aes50A, JackId::X32LocalIn(1), CableColor::Blue)
            .is_err());
    }

    #[test]
    fn multi_stagebox_add_daisy_chain_and_remove() {
        let mut pb = PatchbayState::default();
        let id0 = pb.add_stagebox().expect("stagebox 0");
        let id1 = pb.add_stagebox().expect("stagebox 1");
        assert_eq!(id0, 0);
        assert_eq!(id1, 1);
        assert_eq!(pb.stagebox_connected_port(id0), Some(0));
        // Second S16 daisy-chains on AES50-A slot 1 without disconnecting S16 #1
        assert_eq!(pb.stagebox_connected_port(id1), Some(0));
        pb.quick_patch_stagebox_stems(id0, 0);
        pb.quick_patch_stagebox_stems(id1, 16);
        assert_eq!(
            pb.input_source_for_stagebox_in(id1, 0),
            Some(PatchInputSource::StageStem(16))
        );
        // Move second S16 to AES50-B
        pb.set_stagebox_aes50(id1, 1, 0);
        assert_eq!(pb.stagebox_connected_port(id1), Some(1));
        assert_eq!(pb.stagebox_connected_port(id0), Some(0));
        // Remove first S16; second remains intact
        pb.remove_stagebox(id0);
        assert_eq!(pb.stageboxes.len(), 1);
        assert_eq!(pb.stagebox_connected_port(id0), None);
        assert_eq!(pb.stagebox_connected_port(id1), Some(1));
        assert!(!pb.cables.iter().any(|c| c.from.belongs_to_stagebox(id0) || c.to.belongs_to_stagebox(id0)));
    }

    #[test]
    fn osc_roundtrip_and_x32_address_mapping() {
        let mut state = ConsoleState::default();
        let scenes = Vec::new();

        // Codec roundtrip
        let msg = OscMessage::new("/ch/01/mix/fader", vec![OscArg::Float(0.75)]);
        let bytes = encode_osc(&msg);
        let decoded = decode_osc(&bytes).expect("OSC decode must succeed");
        assert_eq!(decoded, msg);

        // /xinfo discovery
        let r = apply_x32_osc(&mut state, &scenes, &OscMessage::new("/xinfo", vec![]));
        assert!(!r.console_changed);
        assert_eq!(r.reply.as_ref().unwrap().address, "/xinfo");

        // Set & query fader / mute / bus / dca / mute group
        let r = apply_x32_osc(&mut state, &scenes, &msg);
        assert!(r.console_changed);
        assert!((state.channels[0].fader - 0.75).abs() < 1e-5);
        let q = apply_x32_osc(&mut state, &scenes, &OscMessage::new("/ch/01/mix/fader", vec![]));
        assert_eq!(q.reply.unwrap().first_float(), Some(0.75));

        apply_x32_osc(&mut state, &scenes, &OscMessage::new("/ch/01/mix/on", vec![OscArg::Int(0)]));
        assert!(state.channels[0].mute);

        apply_x32_osc(&mut state, &scenes, &OscMessage::new("/bus/01/mix/fader", vec![OscArg::Float(0.5)]));
        assert!((state.mix_buses[0].fader - 0.5).abs() < 1e-5);

        apply_x32_osc(&mut state, &scenes, &OscMessage::new("/dca/1/fader", vec![OscArg::Float(0.6)]));
        assert!((state.dcas[0].fader - 0.6).abs() < 1e-5);

        apply_x32_osc(&mut state, &scenes, &OscMessage::new("/config/mute/1", vec![OscArg::Int(1)]));
        assert!(state.mute_groups[0].active);
    }

    #[test]
    fn midi_cc_and_program_change_control_console() {
        let mut state = ConsoleState::default();
        let mut saved = state.clone();
        saved.channels[2].fader = 0.88;
        let scenes = vec![Scene {
            name: "Scene 1".to_string(),
            notes: String::new(),
            skip: false,
            state: Box::new(saved),
        }];

        assert!(apply_x32_midi(&mut state, &scenes, MidiMessage::cc(1, 0, 127)));
        assert!((state.channels[0].fader - 1.0).abs() < 1e-4);

        assert!(apply_x32_midi(&mut state, &scenes, MidiMessage::cc(2, 0, 127)));
        assert!(state.channels[0].mute);

        assert!(apply_x32_midi(&mut state, &scenes, MidiMessage::cc(3, 0, 127)));
        assert!((state.channels[0].pan - 1.0).abs() < 1e-4);

        assert!(apply_x32_midi(&mut state, &scenes, MidiMessage::cc(1, 70, 64)));
        assert!((state.main_bus.lr_fader - (64.0 / 127.0)).abs() < 1e-4);

        assert!(apply_x32_midi(&mut state, &scenes, MidiMessage::cc(1, 72, 0)));
        assert!(state.dcas[0].fader < 1e-4);

        assert!(apply_x32_midi(&mut state, &scenes, MidiMessage::program_change(1, 0)));
        assert!((state.channels[2].fader - 0.88).abs() < 1e-4);
    }
}
