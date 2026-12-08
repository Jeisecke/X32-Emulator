pub mod missions;

pub use missions::{all_missions, HighlightArea, Mission, MissionStep};

/// Runtime tracker for the currently selected learning mission.
pub struct LearningSession {
    pub missions: Vec<Mission>,
    pub active_mission_idx: usize,
    pub show_hint: bool,
}

impl Default for LearningSession {
    fn default() -> Self {
        Self {
            missions: all_missions(),
            active_mission_idx: 0,
            show_hint: false,
        }
    }
}

impl LearningSession {
    pub fn active_mission(&self) -> &Mission {
        &self.missions[self.active_mission_idx]
    }

    pub fn evaluate_steps(
        &self,
        console: &x32_core::ConsoleState,
        patchbay: &x32_core::PatchbayState,
        meters: &x32_core::MeterSnapshot,
    ) -> Vec<bool> {
        self.active_mission()
            .steps
            .iter()
            .map(|step| (step.check)(console, patchbay, meters))
            .collect()
    }

    pub fn mission_progress(
        &self,
        mission_idx: usize,
        console: &x32_core::ConsoleState,
        patchbay: &x32_core::PatchbayState,
        meters: &x32_core::MeterSnapshot,
    ) -> (usize, usize) {
        let m = &self.missions[mission_idx];
        let done = m
            .steps
            .iter()
            .filter(|s| (s.check)(console, patchbay, meters))
            .count();
        (done, m.steps.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use x32_core::{
        CableColor, ConsoleState, InputBlockSource, JackId, ListenPoint, MeterSnapshot, MicType,
        OutputSource, PatchbayState, SendTapPoint,
    };

    #[test]
    fn all_6_missions_validate_false_then_true() {
        let missions = all_missions();
        assert_eq!(missions.len(), 6);

        // Mission 1: Cables & Signal
        {
            let mut c = ConsoleState::default();
            let mut pb = PatchbayState::default();
            pb.disconnect_all();
            let mut m = MeterSnapshot::default();
            assert!(!(missions[0].steps[0].check)(&c, &pb, &m));
            pb.connect(JackId::StageStemOut(0), JackId::X32LocalIn(0), CableColor::Black)
                .unwrap();
            assert!((missions[0].steps[0].check)(&c, &pb, &m));

            assert!(!(missions[0].steps[1].check)(&c, &pb, &m));
            pb.connect(JackId::X32XlrOut(6), JackId::MainPaIn(0), CableColor::Red)
                .unwrap();
            pb.connect(JackId::X32XlrOut(7), JackId::MainPaIn(1), CableColor::Red)
                .unwrap();
            assert!((missions[0].steps[1].check)(&c, &pb, &m));

            assert!(!(missions[0].steps[2].check)(&c, &pb, &m));
            c.channels[0].fader = 0.75;
            c.main_bus.lr_fader = 0.75;
            assert!((missions[0].steps[2].check)(&c, &pb, &m));

            assert!(!(missions[0].steps[3].check)(&c, &pb, &m));
            m.main_pa_db[0] = -18.0;
            assert!((missions[0].steps[3].check)(&c, &pb, &m));
        }

        // Mission 2: Gain Staging & +48V
        {
            let mut c = ConsoleState::default();
            let mut pb = PatchbayState::default();
            let mut m = MeterSnapshot::default();
            assert!(!(missions[1].steps[0].check)(&c, &pb, &m));
            pb.stage_mic_types[0] = MicType::Condenser48V;
            assert!((missions[1].steps[0].check)(&c, &pb, &m));

            assert!(!(missions[1].steps[1].check)(&c, &pb, &m));
            c.channels[0].preamp.phantom_48v = true;
            assert!((missions[1].steps[1].check)(&c, &pb, &m));

            assert!(!(missions[1].steps[2].check)(&c, &pb, &m));
            c.channels[0].preamp.gain_db = 12.0;
            m.ch_pre_db[0] = -14.0;
            assert!((missions[1].steps[2].check)(&c, &pb, &m));

            assert!(!(missions[1].steps[3].check)(&c, &pb, &m));
            c.channels[0].preamp.low_cut_on = true;
            c.channels[0].preamp.low_cut_freq = 80.0;
            assert!((missions[1].steps[3].check)(&c, &pb, &m));
        }

        // Mission 3: Gate, EQ, Comp
        {
            let mut c = ConsoleState::default();
            let pb = PatchbayState::default();
            let mut m = MeterSnapshot::default();
            assert!(!(missions[2].steps[0].check)(&c, &pb, &m));
            c.channels[0].gate.on = true;
            c.channels[0].gate.threshold_db = -40.0;
            assert!((missions[2].steps[0].check)(&c, &pb, &m));

            assert!(!(missions[2].steps[1].check)(&c, &pb, &m));
            c.channels[0].eq.on = true;
            c.channels[0].eq.bands[1].gain_db = -3.0;
            assert!((missions[2].steps[1].check)(&c, &pb, &m));

            assert!(!(missions[2].steps[2].check)(&c, &pb, &m));
            c.channels[0].dynamics.on = true;
            c.channels[0].dynamics.ratio = 4.0;
            m.ch_comp_gr_db[0] = 3.5;
            assert!((missions[2].steps[2].check)(&c, &pb, &m));
        }

        // Mission 4: Monitor Sends on Fader
        {
            let mut c = ConsoleState::default();
            let mut pb = PatchbayState::default();
            let mut m = MeterSnapshot::default();
            c.routing.outputs[0].source = OutputSource::MixBus(0);
            assert!((missions[3].steps[0].check)(&c, &pb, &m));

            assert!(!(missions[3].steps[1].check)(&c, &pb, &m));
            pb.listen_point = ListenPoint::StageWedge(0);
            assert!((missions[3].steps[1].check)(&c, &pb, &m));

            assert!(!(missions[3].steps[2].check)(&c, &pb, &m));
            c.sends_on_fader = true;
            c.active_bus_for_sends = 0;
            assert!((missions[3].steps[2].check)(&c, &pb, &m));

            assert!(!(missions[3].steps[3].check)(&c, &pb, &m));
            c.channels[0].sends[0].on = true;
            c.channels[0].sends[0].tap = SendTapPoint::PreFader;
            c.channels[0].sends[0].level = 0.75;
            m.wedge_db[0] = -18.0;
            assert!((missions[3].steps[3].check)(&c, &pb, &m));
        }

        // Mission 5: FX Routing
        {
            let mut c = ConsoleState::default();
            let pb = PatchbayState::default();
            let mut m = MeterSnapshot::default();
            assert!(!(missions[4].steps[0].check)(&c, &pb, &m));
            c.channels[0].sends[12].on = true;
            c.channels[0].sends[12].level = 0.65;
            c.channels[0].sends[12].tap = SendTapPoint::PostFader;
            assert!((missions[4].steps[0].check)(&c, &pb, &m));

            assert!(!(missions[4].steps[1].check)(&c, &pb, &m));
            c.fx_returns[0].fader = 0.75;
            m.fx_rtn_db[0][0] = -20.0;
            assert!((missions[4].steps[1].check)(&c, &pb, &m));

            assert!(!(missions[4].steps[2].check)(&c, &pb, &m));
            c.fx_rack.slots[0].rev_decay_s = 2.4;
            assert!((missions[4].steps[2].check)(&c, &pb, &m));
        }

        // Mission 6: Virtual Soundcheck & DCA
        {
            let mut c = ConsoleState::default();
            let mut pb = PatchbayState::default();
            pb.disconnect_all();
            let m = MeterSnapshot::default();
            assert!(!(missions[5].steps[0].check)(&c, &pb, &m));
            pb.connect(JackId::MultitrackUsbOut, JackId::X32UsbCard, CableColor::Blue)
                .unwrap();
            assert!((missions[5].steps[0].check)(&c, &pb, &m));

            assert!(!(missions[5].steps[1].check)(&c, &pb, &m));
            c.routing.input_blocks[0] = InputBlockSource::Card1_8;
            assert!((missions[5].steps[1].check)(&c, &pb, &m));

            assert!(!(missions[5].steps[2].check)(&c, &pb, &m));
            c.channels[0].dca_mask |= 1;
            c.channels[1].dca_mask |= 1;
            assert!((missions[5].steps[2].check)(&c, &pb, &m));
        }
    }
}
