pub mod biquad;
pub mod dynamics;
pub mod engine;
pub mod fx_dsp;
pub mod rta;

pub use biquad::Biquad;
pub use engine::{DspEngine, MultitrackFrameProvider, SilentProvider, BLOCK_SIZE, SAMPLE_RATE};

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;

    use crossbeam_channel::bounded;
    use x32_core::{
        db_to_fader, linear_to_db, CableColor, ConsoleState, EqMode, FxType, InputBlockSource,
        JackId, ListenPoint, MicType, OutputSource, PatchbayState, SendTapPoint,
    };

    use super::*;

    struct SineProvider {
        freq: f32,
        amp: f32,
        phase: f32,
        channel_mask: u32,
    }

    impl SineProvider {
        fn new(freq: f32, amp: f32, channel_mask: u32) -> Self {
            Self {
                freq,
                amp,
                phase: 0.0,
                channel_mask,
            }
        }
    }

    impl MultitrackFrameProvider for SineProvider {
        fn fill_stage_block(&mut self, stems: &mut [[f32; BLOCK_SIZE]; 32]) {
            for ch in stems.iter_mut() {
                ch.fill(0.0);
            }
            for s in 0..BLOCK_SIZE {
                let val = self.phase.sin() * self.amp;
                self.phase += 2.0 * PI * self.freq / SAMPLE_RATE;
                if self.phase > 2.0 * PI {
                    self.phase -= 2.0 * PI;
                }
                for ch_idx in 0..32 {
                    if (self.channel_mask & (1 << ch_idx)) != 0 {
                        stems[ch_idx][s] = val;
                    }
                }
            }
        }
    }

    struct ImpulseProvider {
        fired: bool,
    }

    impl MultitrackFrameProvider for ImpulseProvider {
        fn fill_stage_block(&mut self, stems: &mut [[f32; BLOCK_SIZE]; 32]) {
            for ch in stems.iter_mut() {
                ch.fill(0.0);
            }
            if !self.fired {
                self.fired = true;
                stems[0][0] = 0.8;
                stems[0][1] = 0.5;
            }
        }
    }

    fn rms(buf: &[f32]) -> f32 {
        let sum: f32 = buf.iter().map(|x| x * x).sum();
        (sum / buf.len() as f32).sqrt()
    }

    fn run_blocks(
        engine: &mut DspEngine,
        provider: &mut dyn MultitrackFrameProvider,
        blocks: usize,
    ) -> (Vec<f32>, Vec<f32>) {
        let mut all_l = Vec::with_capacity(blocks * BLOCK_SIZE);
        let mut all_r = Vec::with_capacity(blocks * BLOCK_SIZE);
        let mut ol = [0.0; BLOCK_SIZE];
        let mut or = [0.0; BLOCK_SIZE];
        for _ in 0..blocks {
            engine.process_block(provider, &mut ol, &mut or);
            all_l.extend_from_slice(&ol);
            all_r.extend_from_slice(&or);
        }
        (all_l, all_r)
    }

    #[test]
    fn phantom_48v_required_for_condenser_mic() {
        let mut console = ConsoleState::default();
        console.channels[0].fader = 0.75;
        console.channels[0].preamp.phantom_48v = false;

        let mut patchbay = PatchbayState::default();
        patchbay.stage_mic_types[0] = MicType::Condenser48V;

        let (_cmd_tx, cmd_rx) = bounded(16);
        let (m_tx, _m_rx) = bounded(16);
        let mut engine = DspEngine::new(console.clone(), patchbay.clone(), cmd_rx, m_tx);
        let mut prov = SineProvider::new(1000.0, 0.5, 1);

        let (l_off, _) = run_blocks(&mut engine, &mut prov, 10);
        assert!(rms(&l_off) < 1e-5, "Condenser without +48V must be silent");

        // Now turn +48V on
        let (cmd_tx, cmd_rx) = bounded(16);
        let (m_tx, _m_rx) = bounded(16);
        console.channels[0].preamp.phantom_48v = true;
        let mut engine = DspEngine::new(console, patchbay, cmd_rx, m_tx);
        let _ = cmd_tx;
        let (l_on, _) = run_blocks(&mut engine, &mut prov, 10);
        assert!(rms(&l_on) > 0.1, "Condenser with +48V must pass signal");
    }

    #[test]
    fn phase_invert_null_test() {
        let mut console = ConsoleState::default();
        console.channels[0].fader = 0.75;
        console.channels[1].fader = 0.75;
        console.channels[1].preamp.phase_invert = true;

        let patchbay = PatchbayState::default();
        let (_cmd_tx, cmd_rx) = bounded(16);
        let (m_tx, _m_rx) = bounded(16);
        let mut engine = DspEngine::new(console, patchbay, cmd_rx, m_tx);
        let mut prov = SineProvider::new(440.0, 0.4, 0b11); // Same sine on Ch1 and Ch2

        let (l, r) = run_blocks(&mut engine, &mut prov, 8);
        assert!(rms(&l) < 1e-5 && rms(&r) < 1e-5, "Inverted phase should cancel identically");
    }

    #[test]
    fn low_cut_and_peq_magnitude_response() {
        let mut console = ConsoleState::default();
        console.channels[0].fader = 0.75;
        console.channels[0].preamp.low_cut_on = true;
        console.channels[0].preamp.low_cut_freq = 200.0;
        console.channels[0].eq.on = true;
        console.channels[0].eq.bands[2].mode = EqMode::PEQ;
        console.channels[0].eq.bands[2].freq = 1000.0;
        console.channels[0].eq.bands[2].gain_db = 6.0;
        console.channels[0].eq.bands[2].q = 1.5;

        let patchbay = PatchbayState::default();
        let (_cmd_tx, cmd_rx) = bounded(16);
        let (m_tx, _m_rx) = bounded(16);
        let mut engine = DspEngine::new(console, patchbay, cmd_rx, m_tx);

        // 40 Hz should be heavily attenuated by 200 Hz low-cut
        let mut prov_low = SineProvider::new(40.0, 0.3, 1);
        let (low_out, _) = run_blocks(&mut engine, &mut prov_low, 30);
        let low_db = linear_to_db(rms(&low_out[2000..]));

        // 1000 Hz should be boosted ~+6 dB by PEQ
        let mut prov_1k = SineProvider::new(1000.0, 0.3, 1);
        let (mid_out, _) = run_blocks(&mut engine, &mut prov_1k, 30);
        let mid_db = linear_to_db(rms(&mid_out[2000..]));

        assert!(mid_db - low_db > 20.0, "low_db={low_db}, mid_db={mid_db}");
    }

    #[test]
    fn gate_and_compressor_behavior() {
        let mut console = ConsoleState::default();
        console.channels[0].fader = 0.75;
        console.channels[0].gate.on = true;
        console.channels[0].gate.threshold_db = -20.0;
        console.channels[0].gate.range_db = 40.0;
        console.channels[0].gate.attack_ms = 1.0;
        console.channels[0].gate.release_ms = 10.0;

        let patchbay = PatchbayState::default();
        let (_cmd_tx, cmd_rx) = bounded(16);
        let (m_tx, _m_rx) = bounded(16);
        let mut engine = DspEngine::new(console.clone(), patchbay.clone(), cmd_rx, m_tx);

        // Very quiet signal (-40 dBFS) should be attenuated by Gate
        let mut quiet = SineProvider::new(1000.0, 0.01, 1);
        let (gated_out, _) = run_blocks(&mut engine, &mut quiet, 30);
        assert!(rms(&gated_out[2000..]) < 0.002);

        // Compressor test on loud signal
        let mut console2 = ConsoleState::default();
        console2.channels[0].fader = 0.75;
        console2.channels[0].dynamics.on = true;
        console2.channels[0].dynamics.threshold_db = -24.0;
        console2.channels[0].dynamics.ratio = 4.0;
        console2.channels[0].dynamics.attack_ms = 1.0;
        let (_cmd_tx2, cmd_rx2) = bounded(16);
        let (m_tx2, _m_rx2) = bounded(16);
        let mut engine2 = DspEngine::new(console2, patchbay, cmd_rx2, m_tx2);
        let mut loud = SineProvider::new(1000.0, 0.5, 1);
        let _ = run_blocks(&mut engine2, &mut loud, 25);
        assert!(
            engine2.last_meters().ch_comp_gr_db[0] > 3.0,
            "Expected compressor gain reduction > 3 dB, got {}",
            engine2.last_meters().ch_comp_gr_db[0]
        );
    }

    #[test]
    fn sends_pre_vs_post_fader_and_wedge_listen_point() {
        let mut console = ConsoleState::default();
        console.channels[0].fader = 0.0; // Main fader all the way down!
        console.channels[0].sends[0].on = true;
        console.channels[0].sends[0].level = 0.75; // 0 dB send to MixBus 1 (Pre-Fader)
        console.channels[0].sends[0].tap = SendTapPoint::PreFader;

        let mut patchbay = PatchbayState::default();
        // Default patchbay routes XLR Out 1 -> Stage Wedge 1, and Out 1 defaults to MixBus 1
        patchbay.listen_point = ListenPoint::StageWedge(0);

        let (_cmd_tx, cmd_rx) = bounded(16);
        let (m_tx, _m_rx) = bounded(16);
        let mut engine = DspEngine::new(console.clone(), patchbay.clone(), cmd_rx, m_tx);
        let mut prov = SineProvider::new(500.0, 0.4, 1);

        let (wedge_pre, _) = run_blocks(&mut engine, &mut prov, 10);
        assert!(rms(&wedge_pre) > 0.1, "Pre-fader monitor send must work with channel fader at -inf");

        // Switch send to Post-Fader -> should now be silent since channel fader is 0.0
        console.channels[0].sends[0].tap = SendTapPoint::PostFader;
        let (_cmd_tx, cmd_rx) = bounded(16);
        let (m_tx, _m_rx) = bounded(16);
        let mut engine2 = DspEngine::new(console, patchbay, cmd_rx, m_tx);
        let (wedge_post, _) = run_blocks(&mut engine2, &mut prov, 10);
        assert!(rms(&wedge_post) < 1e-5, "Post-fader send must be silent when channel fader is down");
    }

    #[test]
    fn fx_reverb_generates_tail_and_usb_card_routing_works() {
        let mut console = ConsoleState::default();
        // Route Ch 1-8 from Card 1-8 (Virtual Soundcheck!)
        console.routing.input_blocks[0] = InputBlockSource::Card1_8;
        console.channels[0].fader = 0.75;
        console.channels[0].main_st = false; // Listen only to reverb return!
        console.channels[0].sends[12].on = true;
        console.channels[0].sends[12].level = 0.75; // Bus 13 -> FX 1 Reverb
        console.fx_returns[0].fader = 0.75;
        console.fx_rack.slots[0].fx_type = FxType::VintageReverb;
        console.routing.outputs[6].source = OutputSource::MainL;
        console.routing.outputs[7].source = OutputSource::MainR;

        let mut patchbay = PatchbayState::default();
        patchbay.disconnect_all();
        // Only connect Multitrack USB + PA L/R
        patchbay
            .connect(JackId::MultitrackUsbOut, JackId::X32UsbCard, CableColor::Blue)
            .unwrap();
        patchbay
            .connect(JackId::X32XlrOut(6), JackId::MainPaIn(0), CableColor::Red)
            .unwrap();
        patchbay
            .connect(JackId::X32XlrOut(7), JackId::MainPaIn(1), CableColor::Red)
            .unwrap();

        let (_cmd_tx, cmd_rx) = bounded(16);
        let (m_tx, _m_rx) = bounded(16);
        let mut engine = DspEngine::new(console, patchbay, cmd_rx, m_tx);
        let mut prov = ImpulseProvider { fired: false };

        let (l, r) = run_blocks(&mut engine, &mut prov, 40);
        // Check tail well after impulse (e.g. samples 2000..4000)
        assert!(rms(&l[2000..4000]) > 1e-4 && rms(&r[2000..4000]) > 1e-4);
        let _ = db_to_fader(0.0);
    }
}
