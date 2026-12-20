pub mod biquad;
pub mod dynamics;
pub mod engine;
pub mod fx_dsp;
pub mod rta;

pub use biquad::Biquad;
pub use engine::{
    DspEngine, LiveInputHook, MultitrackFrameProvider, SilentProvider, UsbTapeHook, BLOCK_SIZE,
    SAMPLE_RATE,
};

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

    #[test]
    fn subgroup_sends_at_unity_when_on_and_silent_when_off() {
        let mut console = ConsoleState::default();
        console.channels[0].fader = 0.75; // 0 dB
        console.channels[0].main_st = false; // Listen only via Subgroup 9!
        // Bus 9 (index 8) defaults to SubGroup with on=false
        assert!(!console.channels[0].sends[8].on);
        console.channels[0].sends[8].level = 0.0; // Even if level is 0.0, SubGroup uses Unity when on!
        console.mix_buses[8].main_st = true;
        console.mix_buses[8].fader = 0.75;

        let patchbay = PatchbayState::default();
        let (_cmd_tx, cmd_rx) = bounded(16);
        let (m_tx, _m_rx) = bounded(16);
        let mut engine_off = DspEngine::new(console.clone(), patchbay.clone(), cmd_rx, m_tx);
        let mut prov = SineProvider::new(440.0, 0.4, 1);
        let (l_off, _) = run_blocks(&mut engine_off, &mut prov, 8);
        assert!(rms(&l_off) < 1e-5, "Unassigned subgroup must be silent");

        console.channels[0].sends[8].on = true;
        let (_cmd_tx2, cmd_rx2) = bounded(16);
        let (m_tx2, _m_rx2) = bounded(16);
        let mut engine_on = DspEngine::new(console, patchbay, cmd_rx2, m_tx2);
        let (l_on, _) = run_blocks(&mut engine_on, &mut prov, 8);
        assert!(rms(&l_on) > 0.1, "Assigned subgroup must pass at Unity even if send.level == 0.0");
    }

    #[test]
    fn fx_bus_master_fader_and_mute_control_reverb_input() {
        let mut console = ConsoleState::default();
        console.channels[0].fader = 0.75;
        console.channels[0].main_st = false;
        console.channels[0].sends[12].level = 0.75; // Bus 13 (defaults to on=true, PostFader)
        console.fx_returns[0].fader = 0.75;
        // Mute Bus 13 master -> FX 1 Reverb input must be silenced!
        console.mix_buses[12].mute = true;

        let patchbay = PatchbayState::default();
        let (_cmd_tx, cmd_rx) = bounded(16);
        let (m_tx, _m_rx) = bounded(16);
        let mut engine = DspEngine::new(console, patchbay, cmd_rx, m_tx);
        let mut prov = SineProvider::new(1000.0, 0.5, 1);
        let (l, r) = run_blocks(&mut engine, &mut prov, 20);
        assert!(
            rms(&l) < 1e-5 && rms(&r) < 1e-5,
            "Muting MixBus 13 master must silence FX 1 Reverb"
        );
    }

    #[test]
    fn stereo_linked_mix_bus_pans_left_and_right() {
        let mut console = ConsoleState::default();
        console.set_bus_pair_link(0, true); // Link Bus 1 & 2
        console.channels[0].fader = 0.75;
        console.channels[0].sends[0].on = true;
        console.channels[0].sends[0].level = 0.75;
        console.channels[0].sends[0].pan = -1.0; // Hard left into Bus 1/2!
        console.routing.outputs[0].source = OutputSource::MixBus(0);
        console.routing.outputs[1].source = OutputSource::MixBus(1);

        let mut patchbay = PatchbayState::default();
        patchbay.listen_point = ListenPoint::StageWedge(0); // Wedge 1 = Bus 1 (Left)

        let (_cmd_tx, cmd_rx) = bounded(16);
        let (m_tx, _m_rx) = bounded(16);
        let mut engine_l = DspEngine::new(console.clone(), patchbay.clone(), cmd_rx, m_tx);
        let mut prov = SineProvider::new(500.0, 0.4, 1);
        let (w1, _) = run_blocks(&mut engine_l, &mut prov, 8);
        assert!(rms(&w1) > 0.1, "Left bus (Bus 1) must have full signal when pan = -1.0");

        patchbay.listen_point = ListenPoint::StageWedge(1); // Wedge 2 = Bus 2 (Right)
        let (_cmd_tx2, cmd_rx2) = bounded(16);
        let (m_tx2, _m_rx2) = bounded(16);
        let mut engine_r = DspEngine::new(console, patchbay, cmd_rx2, m_tx2);
        let (w2, _) = run_blocks(&mut engine_r, &mut prov, 8);
        assert!(rms(&w2) < 1e-4, "Right bus (Bus 2) must be silent when pan = -1.0");
    }

    #[test]
    fn aux_channel_sends_to_mix_bus() {
        let mut console = ConsoleState::default();
        console.routing.aux_in_remap = x32_core::AuxInRemap::Local1_2;
        console.aux_channels[0].fader = 0.75;
        console.aux_channels[0].main_st = false;
        console.aux_channels[0].sends[0].on = true;
        console.aux_channels[0].sends[0].level = 0.75;

        let mut patchbay = PatchbayState::default();
        patchbay.listen_point = ListenPoint::StageWedge(0);

        let (_cmd_tx, cmd_rx) = bounded(16);
        let (m_tx, _m_rx) = bounded(16);
        let mut engine = DspEngine::new(console, patchbay, cmd_rx, m_tx);
        let mut prov = SineProvider::new(660.0, 0.4, 1);
        let (w1, _) = run_blocks(&mut engine, &mut prov, 8);
        assert!(rms(&w1) > 0.1, "Aux 1 send to MixBus 1 must output on Wedge 1");
    }

    #[test]
    fn all_33_fx_types_process_cleanly_and_meter_gr() {
        use std::f32::consts::PI;

        for fx_type in FxType::ALL {
            let mut slot = x32_core::FxSlot::default_for_slot(0);
            slot.fx_type = fx_type;
            slot.dyn_threshold_db = -18.0;
            slot.dyn_ratio = 8.0;
            slot.dly_time_l_ms = 10.0;
            slot.dly_time_r_ms = 12.0;

            let mut proc_fx = fx_dsp::FxSlotProcessor::new(SAMPLE_RATE);
            let mut max_out = 0.0_f32;
            let mut max_gr = 0.0_f32;
            let mut max_band_gr = 0.0_f32;

            for i in 0..4096 {
                // Multi-frequency test signal (100 Hz + 6 kHz) for sub, deesser, combinator, reverb tails, etc.
                let t = i as f32 / SAMPLE_RATE;
                let sig = if i < 2800 {
                    0.5 * (2.0 * PI * 100.0 * t).sin() + 0.35 * (2.0 * PI * 6000.0 * t).sin()
                } else {
                    0.0
                };
                let (ol, or) = proc_fx.process_stereo(sig, sig * 0.9, &slot, SAMPLE_RATE);
                assert!(
                    ol.is_finite() && or.is_finite(),
                    "Non-finite output for {:?} at sample {i}",
                    fx_type
                );
                max_out = max_out.max(ol.abs()).max(or.abs());
                max_gr = max_gr.max(proc_fx.last_gr_db);
                for b in 0..5 {
                    max_band_gr = max_band_gr.max(proc_fx.last_band_gr_db[b]);
                }
            }

            assert!(
                max_out > 1e-4,
                "FX {:?} produced silent output (max_out={max_out})",
                fx_type
            );
            if matches!(
                fx_type,
                FxType::UltimoComp
                    | FxType::LeisureComp
                    | FxType::FairComp
                    | FxType::Combinator
                    | FxType::PrecisionLimiter
                    | FxType::DeEsser
            ) {
                assert!(
                    max_gr > 0.1,
                    "Dynamics FX {:?} must produce positive gain reduction (got {max_gr})",
                    fx_type
                );
            }
            if fx_type == FxType::Combinator {
                assert!(
                    max_band_gr > 0.1,
                    "Combinator must report per-band gain reduction"
                );
            }
        }
    }

    #[test]
    fn sound_maxer_and_hardware_active_bypass() {
        use crate::fx_dsp::FxSlotProcessor;
        use x32_core::FxSlot;

        // 1) SoundMaxer dual-channel independent A/B active switches & gain
        let mut proc = FxSlotProcessor::new(SAMPLE_RATE);
        let mut slot = FxSlot::default_for_slot(0);
        slot.fx_type = FxType::SoundMaxer;
        slot.fx_active = true;
        slot.fx_active_b = false; // Channel B bypassed
        slot.maxer_lo_a = 6.0;
        slot.maxer_proc_a = 6.0;
        slot.maxer_gain_a = 3.0;
        slot.maxer_gain_b = 12.0; // Should have no effect when B is bypassed

        let mut max_l = 0.0_f32;
        let mut max_r_diff = 0.0_f32;
        for i in 0..512 {
            let s = 0.2 * (2.0 * std::f32::consts::PI * 100.0 * i as f32 / SAMPLE_RATE).sin();
            let (ol, or) = proc.process_stereo(s, s, &slot, SAMPLE_RATE);
            max_l = max_l.max(ol.abs());
            max_r_diff = max_r_diff.max((or - s).abs());
        }
        assert!(max_l > 0.28, "Active Channel A with Lo Contour + Gain must boost signal (got {max_l})");
        assert!(max_r_diff < 1e-6, "Bypassed Channel B must pass signal untouched (diff={max_r_diff})");

        // 2) LeisureComp hardware ON/OFF switch cleanly bypasses compression & GR
        let mut comp = FxSlotProcessor::new(SAMPLE_RATE);
        let mut cslot = FxSlot::default_for_slot(6);
        cslot.fx_type = FxType::LeisureComp;
        cslot.fx_active = false;
        let (ol, or) = comp.process_stereo(0.5, -0.4, &cslot, SAMPLE_RATE);
        assert!((ol - 0.5).abs() < 1e-6 && (or + 0.4).abs() < 1e-6);
        assert!(comp.last_gr_db.abs() < 1e-6);

        // 3) StereoEnhancer Solo Mode & GuitarAmp Cabinet simulation
        let mut enh = FxSlotProcessor::new(SAMPLE_RATE);
        let mut eslot = FxSlot::default_for_slot(0);
        eslot.fx_type = FxType::StereoEnhancer;
        eslot.enh_bass_gain = 80.0;
        eslot.enh_hi_gain = 80.0;
        eslot.enh_solo = true;
        let mut solo_peak = 0.0_f32;
        for i in 0..256 {
            let s = 0.25 * (2.0 * std::f32::consts::PI * 100.0 * i as f32 / SAMPLE_RATE).sin();
            let (ol, or) = enh.process_stereo(s, s * 0.8, &eslot, SAMPLE_RATE);
            assert!(ol.is_finite() && or.is_finite());
            solo_peak = solo_peak.max(ol.abs());
        }
        assert!(solo_peak > 0.05, "StereoEnhancer Solo mode must emit enhanced delta signal");

        let mut amp = FxSlotProcessor::new(SAMPLE_RATE);
        let mut aslot = FxSlot::default_for_slot(0);
        aslot.fx_type = FxType::GuitarAmp;
        aslot.amp_preamp = 9.0;
        aslot.amp_drive = 8.5;
        aslot.amp_cabinet = true;
        let mut amp_peak = 0.0_f32;
        for i in 0..256 {
            let s = 0.3 * (2.0 * std::f32::consts::PI * 330.0 * i as f32 / SAMPLE_RATE).sin();
            let (ol, or) = amp.process_stereo(s, s, &aslot, SAMPLE_RATE);
            assert!(ol.is_finite() && or.is_finite());
            amp_peak = amp_peak.max(ol.abs());
        }
        assert!(amp_peak > 0.1, "GuitarAmp with Cabinet must output healthy guitar signal");
    }

    #[test]
    fn compressor_wide_soft_knee_and_limiter_ratio() {
        use crate::dynamics::CompressorProcessor;
        use x32_core::DynamicsConfig;

        let mut cfg = DynamicsConfig {
            on: true,
            threshold_db: -20.0,
            ratio: 4.0,
            knee: 5.0,
            attack_ms: 0.0,
            hold_ms: 10.0,
            release_ms: 100.0,
            ..Default::default()
        };
        assert!((cfg.knee_width_db() - 40.0).abs() < 1e-4);

        // At threshold - 10 dB (-30 dBFS): Knee=0 gives 0 dB GR, Knee=5 gives smooth soft-knee GR > 0.5 dB
        let test_level = -30.0;
        let gr_soft = cfg.transfer_gr_db(test_level);
        cfg.knee = 0.0;
        let gr_hard = cfg.transfer_gr_db(test_level);
        assert!(gr_hard.abs() < 1e-5, "Hard knee must not compress below threshold, got {gr_hard}");
        assert!(gr_soft > 0.5, "Wide Knee=5 (40 dB) must smoothly compress at thr-10dB, got {gr_soft}");

        // Limiter ratio (100:1) clamps loud signal tightly
        cfg.ratio = 100.0;
        cfg.threshold_db = -24.0;
        let mut comp = CompressorProcessor::default();
        let mut last_gr = 0.0;
        for i in 0..2000 {
            let sig = 0.5 * (2.0 * std::f32::consts::PI * 1000.0 * (i as f32 / SAMPLE_RATE)).sin();
            let (_out, gr) = comp.process(sig, sig, &cfg, SAMPLE_RATE);
            last_gr = gr;
        }
        assert!(last_gr > 15.0, "100:1 Limiter on -6 dBFS peak must attenuate >15 dB, got {last_gr}");
    }

    #[test]
    fn sidechain_key_filter_bandpass_rejects_out_of_band() {
        use crate::dynamics::CompressorProcessor;
        use x32_core::{DynamicsConfig, KeyFilterType};

        let cfg = DynamicsConfig {
            on: true,
            threshold_db: -24.0,
            ratio: 10.0,
            knee: 0.0,
            attack_ms: 0.5,
            release_ms: 50.0,
            filter_on: true,
            filter_type: KeyFilterType::Bp5,
            filter_freq: 5000.0,
            ..Default::default()
        };

        let run_freq = |freq_hz: f32| -> f32 {
            let mut comp = CompressorProcessor::default();
            let mut max_gr = 0.0_f32;
            for i in 0..4000 {
                let sig = 0.5 * (2.0 * std::f32::consts::PI * freq_hz * (i as f32 / SAMPLE_RATE)).sin();
                let (_out, gr) = comp.process(sig, sig, &cfg, SAMPLE_RATE);
                if i > 1000 {
                    max_gr = max_gr.max(gr);
                }
            }
            max_gr
        };

        let gr_5khz = run_freq(5000.0);
        let gr_100hz = run_freq(100.0);
        assert!(gr_5khz > 6.0, "5 kHz in-band key must trigger >6 dB GR, got {gr_5khz}");
        assert!(gr_100hz < 0.5, "100 Hz out-of-band key must be rejected (<0.5 dB GR), got {gr_100hz}");
    }

    #[test]
    fn reverb_mod_knob_audibly_modulates_tail() {
        use std::f32::consts::PI;

        for fx_type in [
            FxType::VintageRoom,
            FxType::HallReverb,
            FxType::VintageReverb,
            FxType::PlateReverb,
        ] {
            let run = |mod_depth: f32| -> Vec<f32> {
                let mut slot = x32_core::FxSlot::default_for_slot(0);
                slot.fx_type = fx_type;
                slot.rev_pre_delay_ms = 8.0;
                slot.rev_decay_s = 1.2;
                slot.rev_size = 0.7;
                slot.rev_mod_depth = mod_depth;
                slot.rev_damp_hz = 6500.0;

                let mut proc_fx = fx_dsp::FxSlotProcessor::new(SAMPLE_RATE);
                let mut out = Vec::with_capacity(16_000);
                for i in 0..16_000 {
                    let sig = if i < 2000 {
                        0.5 * (2.0 * PI * 880.0 * (i as f32 / SAMPLE_RATE)).sin()
                    } else {
                        0.0
                    };
                    let (ol, _) = proc_fx.process_stereo(sig, sig, &slot, SAMPLE_RATE);
                    out.push(ol);
                }
                out
            };

            let dry_mod = run(0.0);
            let wet_mod = run(1.0);
            let tail_rms = rms(&dry_mod[2400..12000]);
            let diff: Vec<f32> = dry_mod[2400..12000]
                .iter()
                .zip(&wet_mod[2400..12000])
                .map(|(a, b)| a - b)
                .collect();
            let diff_rms = rms(&diff);
            assert!(
                tail_rms > 0.01 && diff_rms > tail_rms * 0.5,
                "{:?}: MOD=100% must audibly modulate the tail (tail_rms={tail_rms}, diff_rms={diff_rms})",
                fx_type
            );
        }
    }

    #[test]
    fn vintage_room_has_warm_decorrelated_non_runaway_tail() {
        use x32_core::FxSlot;

        let mut slot = FxSlot::default_for_slot(0);
        slot.fx_type = FxType::VintageRoom;
        slot.rev_pre_delay_ms = 8.0;
        slot.rev_decay_s = 0.8;
        slot.rev_size = 0.55;
        slot.rev_mod_depth = 0.15;
        slot.rev_damp_hz = 6500.0;

        let mut proc_fx = fx_dsp::FxSlotProcessor::new(SAMPLE_RATE);
        let mut out_l = Vec::with_capacity(48_000);
        let mut out_r = Vec::with_capacity(48_000);
        for i in 0..48_000 {
            let imp = if i < 192 {
                0.7 * (2.0 * std::f32::consts::PI * 440.0 * (i as f32 / SAMPLE_RATE)).sin()
            } else {
                0.0
            };
            let (l, r) = proc_fx.process_stereo(imp, imp, &slot, SAMPLE_RATE);
            assert!(l.is_finite() && r.is_finite());
            out_l.push(l);
            out_r.push(r);
        }

        let early_rms = rms(&out_l[400..6000]);
        let late_rms = rms(&out_l[36000..48000]);
        let lr_diff: Vec<f32> = out_l[400..12000]
            .iter()
            .zip(&out_r[400..12000])
            .map(|(a, b)| a - b)
            .collect();
        let lr_diff_rms = rms(&lr_diff);

        assert!(early_rms > 0.005, "VintageRoom must produce audible early/tail energy, got {early_rms}");
        assert!(late_rms < early_rms * 0.25, "VintageRoom tail must decay cleanly (early={early_rms}, late={late_rms})");
        assert!(lr_diff_rms > early_rms * 0.3, "VintageRoom stereo output must be decorrelated (L!=R)");
    }

    #[test]
    fn four_new_hardware_fx_dsp_behaviors() {
        use std::f32::consts::PI;
        use x32_core::FxSlot;

        // 1) Sub Octaver: independent Ch A / Ch B bypass + audible sub-harmonic content
        let mut sub_proc = fx_dsp::FxSlotProcessor::new(SAMPLE_RATE);
        let mut sub_slot = FxSlot::default_for_slot(0);
        sub_slot.fx_type = FxType::SubOctaver;
        sub_slot.fx_active = true;
        sub_slot.fx_active_b = false; // Ch B bypassed
        sub_slot.sub_dry_a = 0.0;
        sub_slot.sub_oct1_a = 100.0;
        sub_slot.sub_oct2_a = 0.0;
        sub_slot.sub_range_a = 1; // MID
        let mut sub_l_energy = 0.0_f32;
        for i in 0..4096 {
            let x = 0.6 * (2.0 * PI * 110.0 * (i as f32 / SAMPLE_RATE)).sin();
            let (ol, or) = sub_proc.process_stereo(x, x, &sub_slot, SAMPLE_RATE);
            assert!(ol.is_finite() && or.is_finite());
            assert!((or - x).abs() < 1e-6, "SubOctaver Ch B must bypass cleanly");
            sub_l_energy += ol * ol;
        }
        assert!(sub_l_energy > 10.0, "SubOctaver Ch A must generate audible sub-octave signal");

        // 2) Vintage Room: Freeze sustains tail energy without NaN or runaway
        let mut vr_proc = fx_dsp::FxSlotProcessor::new(SAMPLE_RATE);
        let mut vr_slot = FxSlot::default_for_slot(0);
        vr_slot.fx_type = FxType::VintageRoom;
        vr_slot.rev_decay_s = 0.6;
        vr_slot.vroom_size = 40.0;
        vr_slot.vroom_density = 24.0;
        vr_slot.vroom_er_level = 50.0;
        vr_slot.vroom_freeze = false;
        for i in 0..4000 {
            let imp = if i < 256 {
                0.7 * (2.0 * PI * 440.0 * (i as f32 / SAMPLE_RATE)).sin()
            } else {
                0.0
            };
            let _ = vr_proc.process_stereo(imp, imp, &vr_slot, SAMPLE_RATE);
        }
        vr_slot.vroom_freeze = true;
        let mut freeze_tail = Vec::with_capacity(12000);
        for _ in 0..12000 {
            let (ol, or) = vr_proc.process_stereo(0.0, 0.0, &vr_slot, SAMPLE_RATE);
            assert!(ol.is_finite() && or.is_finite() && ol.abs() < 4.0);
            freeze_tail.push(ol);
        }
        let early_f = rms(&freeze_tail[0..3000]);
        let late_f = rms(&freeze_tail[9000..12000]);
        assert!(late_f > early_f * 0.6, "VintageRoom FREEZE must sustain tail (early={early_f}, late={late_f})");

        // 3) Dual Tube Stage: harmonics and EQ shelf shape the signal
        let mut ts_proc = fx_dsp::FxSlotProcessor::new(SAMPLE_RATE);
        let mut ts_slot = FxSlot::default_for_slot(0);
        ts_slot.fx_type = FxType::TubeStage;
        ts_slot.tube_drive = 80.0;
        ts_slot.tube_even = 60.0;
        ts_slot.tube_odd = 50.0;
        ts_slot.tube_lo_gain_db = 4.0;
        ts_slot.tube_hi_gain_db = 3.0;
        let mut diff_energy = 0.0_f32;
        for i in 0..4096 {
            let x = 0.4 * (2.0 * PI * 220.0 * (i as f32 / SAMPLE_RATE)).sin();
            let (ol, or) = ts_proc.process_stereo(x, x, &ts_slot, SAMPLE_RATE);
            assert!(ol.is_finite() && or.is_finite());
            diff_energy += (ol - x).powi(2);
        }
        assert!(diff_energy > 1.0, "TubeStage must audibly shape signal");

        // 4) Precision Limiter: strict ceiling + unlinked stereo independence + positive GR
        let mut lim_proc = fx_dsp::FxSlotProcessor::new(SAMPLE_RATE);
        let mut lim_slot = FxSlot::default_for_slot(0);
        lim_slot.fx_type = FxType::PrecisionLimiter;
        lim_slot.lim_input_db = 12.0;
        lim_slot.lim_output_db = -0.5;
        lim_slot.lim_squeeze = 40.0;
        lim_slot.lim_knee_db = 0.0;
        lim_slot.lim_stereo_link = false;
        let ceil = 10.0_f32.powf(-0.5 / 20.0) + 1e-4;
        let mut max_gr = 0.0_f32;
        let mut max_l = 0.0_f32;
        let mut max_r = 0.0_f32;
        for i in 0..4096 {
            let xl = 0.8 * (2.0 * PI * 1000.0 * (i as f32 / SAMPLE_RATE)).sin();
            let xr = 0.02 * (2.0 * PI * 1000.0 * (i as f32 / SAMPLE_RATE)).sin();
            let (ol, or) = lim_proc.process_stereo(xl, xr, &lim_slot, SAMPLE_RATE);
            assert!(ol.is_finite() && or.is_finite());
            assert!(ol.abs() <= ceil && or.abs() <= ceil, "PrecisionLimiter exceeded ceiling");
            max_gr = max_gr.max(lim_proc.last_gr_db);
            max_l = max_l.max(ol.abs());
            max_r = max_r.max(or.abs());
        }
        assert!(max_gr > 3.0, "PrecisionLimiter must apply significant GR (got {max_gr})");
        assert!(max_l > max_r * 0.5, "Unlinked PrecisionLimiter must keep quiet R distinct from loud L");
    }

    #[test]
    fn four_more_hardware_fx_dsp_behaviors() {
        use std::f32::consts::PI;
        use x32_core::FxSlot;

        // 1) VintageReverb (EMT 250): Front vs Rear produces distinct stereo output + decay scaling
        let mut p_front = fx_dsp::FxSlotProcessor::new(SAMPLE_RATE);
        let mut p_rear = fx_dsp::FxSlotProcessor::new(SAMPLE_RATE);
        let mut s_front = FxSlot::default_for_slot(0);
        s_front.fx_type = FxType::VintageReverb;
        s_front.vrev_rear = false;
        s_front.vrev_decay_idx = 7;
        let mut s_rear = s_front.clone();
        s_rear.vrev_rear = true;
        let mut fr_diff = 0.0_f32;
        for i in 0..8000 {
            let imp = if i < 128 { 0.7 } else { 0.0 };
            let (fl, fr) = p_front.process_stereo(imp, imp * 0.8, &s_front, SAMPLE_RATE);
            let (rl, rr) = p_rear.process_stereo(imp, imp * 0.8, &s_rear, SAMPLE_RATE);
            assert!(fl.is_finite() && fr.is_finite() && rl.is_finite() && rr.is_finite());
            fr_diff += (fl - rl).abs() + (fr - rr).abs();
        }
        assert!(fr_diff > 1.0, "VintageReverb Front and Rear must produce distinct quadraphonic outputs");

        // 2) Combinator: Band Lock bypasses GR on locked band; Band Solo isolates selected band
        let mut cb_proc = fx_dsp::FxSlotProcessor::new(SAMPLE_RATE);
        let mut cb_slot = FxSlot::default_for_slot(0);
        cb_slot.fx_type = FxType::Combinator;
        cb_slot.dyn_threshold_db = -24.0;
        cb_slot.comb_ratio_idx = 12; // 10:1
        cb_slot.comb_sbc_on = true;
        cb_slot.comb_band_lock[0] = true;
        cb_slot.comb_band_gain[0] = 0.0;
        for i in 0..4096 {
            let x = 0.6 * (2.0 * PI * 80.0 * (i as f32 / SAMPLE_RATE)).sin()
                + 0.6 * (2.0 * PI * 2000.0 * (i as f32 / SAMPLE_RATE)).sin();
            let (ol, or) = cb_proc.process_stereo(x, x, &cb_slot, SAMPLE_RATE);
            assert!(ol.is_finite() && or.is_finite());
        }
        assert!(cb_proc.last_band_gr_db[0] < 0.01, "Locked band 0 must not compress");
        assert!(cb_proc.last_band_gr_db[2] > 1.0, "Unlocked mid band must compress");

        cb_slot.comb_band_solo = true;
        cb_slot.comb_band_sel = 4; // HIGH band solo
        let mut solo_low_energy = 0.0_f32;
        for i in 0..2048 {
            let x = 0.5 * (2.0 * PI * 60.0 * (i as f32 / SAMPLE_RATE)).sin();
            let (ol, _) = cb_proc.process_stereo(x, x, &cb_slot, SAMPLE_RATE);
            solo_low_energy += ol * ol;
        }
        assert!(solo_low_energy < 1.0, "Soloing HIGH band must strongly attenuate 60 Hz signal (got {solo_low_energy})");

        // 3) XTEC EQ1: discrete boosts and output gain shape output cleanly
        let mut x1_proc = fx_dsp::FxSlotProcessor::new(SAMPLE_RATE);
        let mut x1_slot = FxSlot::default_for_slot(0);
        x1_slot.fx_type = FxType::XtecEq1;
        x1_slot.xtec1_lo_freq_idx = 2; // 60 Hz
        x1_slot.xtec1_lo_boost = 8.0;
        x1_slot.xtec_gain_db = 3.0;
        let mut x1_diff = 0.0_f32;
        for i in 0..4096 {
            let x = 0.25 * (2.0 * PI * 60.0 * (i as f32 / SAMPLE_RATE)).sin();
            let (ol, or) = x1_proc.process_stereo(x, x, &x1_slot, SAMPLE_RATE);
            assert!(ol.is_finite() && or.is_finite());
            x1_diff += (ol - x).abs();
        }
        assert!(x1_diff > 10.0, "XtecEq1 boost + gain must audibly shape signal");

        // 4) WaveDesigner: independent A (L) and B (R) channels
        let mut wd_proc = fx_dsp::FxSlotProcessor::new(SAMPLE_RATE);
        let mut wd_slot = FxSlot::default_for_slot(0);
        wd_slot.fx_type = FxType::WaveDesigner;
        wd_slot.wd_gain_a = 6.0;
        wd_slot.wd_gain_b = 0.0;
        wd_slot.wd_attack_a = 0.0;
        wd_slot.wd_attack_b = 0.0;
        wd_slot.wd_sustain_a = 0.0;
        wd_slot.wd_sustain_b = 0.0;
        let (ol, or) = wd_proc.process_stereo(0.25, 0.25, &wd_slot, SAMPLE_RATE);
        assert!((or - 0.25).abs() < 1e-4, "WaveDesigner Ch B must stay unity when Ch A gain changes");
        assert!(ol > 0.45, "WaveDesigner Ch A +6 dB gain must boost Left channel");
    }

    #[test]
    fn dsp_engine_realtime_budget_1s() {
        let mut console = ConsoleState::default();
        for ch in 0..8 {
            console.channels[ch].fader = 0.75;
            console.channels[ch].eq.on = true;
            console.channels[ch].gate.on = true;
            console.channels[ch].dynamics.on = true;
            console.channels[ch].sends[12].on = true;
            console.channels[ch].sends[12].level = 0.5;
        }
        console.fx_returns[0].fader = 0.75;
        let (_cmd_tx, cmd_rx) = bounded(4);
        let (meter_tx, _meter_rx) = bounded(4);
        let mut engine = DspEngine::new(console, PatchbayState::default(), cmd_rx, meter_tx);

        struct Tone8;
        impl MultitrackFrameProvider for Tone8 {
            fn fill_stage_block(&mut self, stems: &mut [[f32; BLOCK_SIZE]; 32]) {
                for ch in 0..8 {
                    stems[ch].fill(0.15);
                }
                for ch in 8..32 {
                    stems[ch].fill(0.0);
                }
            }
        }

        let mut prov = Tone8;
        let mut out_l = [0.0_f32; BLOCK_SIZE];
        let mut out_r = [0.0_f32; BLOCK_SIZE];
        let start = std::time::Instant::now();
        for _ in 0..375 {
            engine.process_block(&mut prov, &mut out_l, &mut out_r);
        }
        let elapsed = start.elapsed();
        eprintln!("Processed 1.0s (375 blocks) in {:?}", elapsed);
        assert!(out_l.iter().all(|s| s.is_finite()));
        assert!(out_r.iter().all(|s| s.is_finite()));
        assert!(
            elapsed.as_secs_f32() < 0.85,
            "1s of audio processing exceeded budget: {:?}",
            elapsed
        );
    }

    #[test]
    fn phase1_new_fx_and_silence_floor() {
        let new_types = [
            FxType::ReverseReverb,
            FxType::ChorusChamber,
            FxType::FlangerChamber,
            FxType::DelayChorus,
            FxType::DelayFlanger,
        ];
        for fx_type in new_types {
            let mut proc = fx_dsp::FxSlotProcessor::new(SAMPLE_RATE);
            let mut slot = x32_core::FxSlot::default_for_slot(0);
            slot.fx_type = fx_type;
            slot.fx_active = true;
            slot.fx_mix = 0.85;
            slot.rev_decay_s = 0.45;
            slot.dly_time_l_ms = 40.0;
            slot.dly_time_r_ms = 60.0;
            slot.combo_balance = 0.0;

            let mut sil_sq = 0.0_f32;
            for _ in 0..2048 {
                let (ol, or) = proc.process_stereo(0.0, 0.0, &slot, SAMPLE_RATE);
                assert!(ol.is_finite() && or.is_finite());
                sil_sq += ol * ol + or * or;
            }
            let sil_rms = (sil_sq / 4096.0).sqrt();
            assert!(sil_rms < 1e-5, "{fx_type:?} must stay silent when idle (got {sil_rms})");

            let mut energy = 0.0_f32;
            for i in 0..6000 {
                let x = if i < 2000 {
                    0.35 * (2.0 * PI * 440.0 * (i as f32 / SAMPLE_RATE)).sin()
                } else {
                    0.0
                };
                let (ol, or) = proc.process_stereo(x, x, &slot, SAMPLE_RATE);
                assert!(ol.is_finite() && or.is_finite());
                energy += ol * ol + or * or;
            }
            assert!(energy > 1.0, "{fx_type:?} must produce audible output (got {energy})");
        }
    }

    #[test]
    fn phase1_dual_insert_left_right_isolation_and_trueq_comp() {
        let mut wd_proc = fx_dsp::FxSlotProcessor::new(SAMPLE_RATE);
        let mut wd_slot = x32_core::FxSlot::default_for_slot(4);
        wd_slot.fx_type = FxType::WaveDesigner;
        wd_slot.insert_mode = true;
        wd_slot.wd_gain_a = 6.0;
        wd_slot.wd_gain_b = -6.0;
        let out_a = wd_proc.process_mono_side(x32_core::InsertSide::LeftA, 0.25, &wd_slot, SAMPLE_RATE);
        let out_b = wd_proc.process_mono_side(x32_core::InsertSide::RightB, 0.25, &wd_slot, SAMPLE_RATE);
        assert!(out_a > 0.45, "LeftA must apply +6 dB gain (got {out_a})");
        assert!(out_b < 0.15, "RightB must apply -6 dB gain (got {out_b})");

        let mut raw = [0.0_f32; 31];
        raw[16] = 6.0;
        raw[17] = 6.0;
        raw[18] = 6.0;
        let eff = fx_dsp::trueq_compensated_gains(&raw);
        assert!(eff[17] < 4.0 && eff[17] > 1.5, "TruEQ center band must be compensated (got {})", eff[17]);

        let mut geq_proc = fx_dsp::FxSlotProcessor::new(SAMPLE_RATE);
        let mut geq_slot = x32_core::FxSlot::default_for_slot(4);
        geq_slot.fx_type = FxType::DualGeq31;
        geq_slot.geq_stereo_link = false;
        geq_slot.geq_master_gain_a_db = 6.0;
        geq_slot.geq_master_gain_b_db = -6.0;
        let (gl, gr) = geq_proc.process_stereo(0.25, 0.25, &geq_slot, SAMPLE_RATE);
        assert!(gl > 0.45 && gr < 0.15, "GEQ master gain A/B must scale L/R independently ({gl}, {gr})");
    }

    #[test]
    fn channel_source_override_routes_alternate_input() {
        let mut console = ConsoleState::default();
        let pb = PatchbayState::default();
        console.channels[0].fader = 0.0;
        console.channels[1].source_override = x32_core::ChannelSource::LocalIn(0);
        console.channels[1].fader = 0.75;
        console.channels[1].main_st = true;
        console.main_bus.lr_fader = 0.75;

        let (_tx, rx) = bounded(4);
        let (mtx, _mrx) = bounded(4);
        let mut engine = DspEngine::new(console, pb, rx, mtx);
        let mut src = SineProvider::new(1000.0, 0.4, 1 << 0);
        let mut l = [0.0_f32; BLOCK_SIZE];
        let mut r = [0.0_f32; BLOCK_SIZE];
        for _ in 0..4 {
            engine.process_block(&mut src, &mut l, &mut r);
        }
        assert!(rms(&l) > 0.1 && rms(&r) > 0.1, "Override LocalIn(0) on Ch 2 must reach Main LR");
    }

    #[test]
    fn lcr_pan_mode_routes_center_to_mc_and_edges_to_lr() {
        let mut console = ConsoleState::default();
        let pb = PatchbayState::default();
        console.lcr_pan_mode = true;
        console.channels[0].fader = 0.75;
        console.channels[0].main_st = true;
        console.channels[0].pan = 0.0; // Center -> M/C only in LCR mode
        console.main_bus.lr_fader = 0.75;
        console.main_bus.mc_fader = 0.75;

        let (tx, rx) = bounded(4);
        let (mtx, _mrx) = bounded(4);
        let mut engine = DspEngine::new(console.clone(), pb, rx, mtx);
        let mut src = SineProvider::new(440.0, 0.5, 1 << 0);
        let mut l = [0.0_f32; BLOCK_SIZE];
        let mut r = [0.0_f32; BLOCK_SIZE];
        for _ in 0..6 {
            engine.process_block(&mut src, &mut l, &mut r);
        }
        let mc_center = engine.last_meters().main_mc_db;
        let lr_center = engine.last_meters().main_lr_db[0];
        assert!(mc_center > -20.0, "LCR center pan must drive M/C bus (got {mc_center} dB)");
        assert!(lr_center < -60.0, "LCR center pan must silence L/R (got {lr_center} dB)");

        console.channels[0].pan = -1.0; // Hard L
        tx.send(x32_core::ConsoleCommand::UpdateConsole(Box::new(console))).unwrap();
        for _ in 0..12 {
            engine.process_block(&mut src, &mut l, &mut r);
        }
        assert!(engine.last_meters().main_lr_db[0] > -20.0, "LCR hard left must drive Main L");
    }

    #[test]
    fn key_solo_outputs_sidechain_to_monitor() {
        let mut console = ConsoleState::default();
        let mut pb = PatchbayState::default();
        pb.listen_point = ListenPoint::HeadphonesSolo;
        console.channels[0].fader = 0.0; // Main path muted by fader
        console.channels[0].gate.on = false;
        console.channels[0].gate.key_solo = true;
        console.channels[0].gate.filter_on = false;
        console.monitor.monitor_level = 0.75;

        let (_tx, rx) = bounded(4);
        let (mtx, _mrx) = bounded(4);
        let mut engine = DspEngine::new(console, pb, rx, mtx);
        let mut src = SineProvider::new(1000.0, 0.5, 1 << 0);
        let mut l = [0.0_f32; BLOCK_SIZE];
        let mut r = [0.0_f32; BLOCK_SIZE];
        for _ in 0..4 {
            engine.process_block(&mut src, &mut l, &mut r);
        }
        assert!(rms(&l) > 0.2, "Key solo must output sidechain signal to monitor (got {})", rms(&l));
    }

    #[test]
    fn monitor_delay_talkback_auto_dim_and_osc_matrix_dest() {
        let mut console = ConsoleState::default();
        let mut pb = PatchbayState::default();
        pb.listen_point = ListenPoint::HeadphonesSolo;
        console.channels[0].fader = 0.75;
        console.channels[0].main_st = true;
        console.main_bus.lr_fader = 0.75;
        console.monitor.monitor_level = 0.75;
        console.monitor.dim_att_db = 20.0;
        console.monitor.talkback.auto_dim = true;
        console.monitor.talkback.talk_a_on = false;
        console.monitor.talkback.talk_a_dest_mask = 1 << 2; // MixBus 3
        console.monitor.osc_on = true;
        console.monitor.osc_use_alt = true;
        console.monitor.osc_freq_alt_hz = 120.0;
        console.monitor.osc_level_db = -12.0;
        console.monitor.osc_dest = OutputSource::Matrix(1);

        let (tx, rx) = bounded(4);
        let (mtx, _mrx) = bounded(4);
        let mut engine = DspEngine::new(console.clone(), pb, rx, mtx);
        let mut src = SineProvider::new(500.0, 0.4, 1 << 0);
        let mut l = [0.0_f32; BLOCK_SIZE];
        let mut r = [0.0_f32; BLOCK_SIZE];
        for _ in 0..4 {
            engine.process_block(&mut src, &mut l, &mut r);
        }
        let rms_before = rms(&l);
        assert!(engine.last_meters().matrix_db[1] > -30.0, "Oscillator must feed Matrix 2");

        console.monitor.talkback.talk_a_on = true;
        tx.send(x32_core::ConsoleCommand::UpdateConsole(Box::new(console))).unwrap();
        for _ in 0..4 {
            engine.process_block(&mut src, &mut l, &mut r);
        }
        let rms_dimmed = rms(&l);
        assert!(rms_dimmed < rms_before * 0.2, "Talkback auto-dim must attenuate monitor ({rms_dimmed} vs {rms_before})");
        assert!(engine.last_meters().bus_db[2] > -40.0, "Talkback A must inject into MixBus 3");
    }

    #[test]
    fn s16_stagebox_aes50_routes_ch17_32_and_s16_outputs() {
        let mut console = ConsoleState::default();
        let mut pb = PatchbayState::default();
        pb.quick_patch_with_s16();
        // Route Ch 17-24 from AES50-A 1-8 (S16 In 1-8) and S16 Out 1-8 from Out 1-8
        console.routing.input_blocks[2] = x32_core::InputBlockSource::Aes50A1_8;
        console.routing.aes50a_out_blocks[0] = x32_core::OutputBlockSource::Out1_8;
        console.routing.outputs[6].source = OutputSource::MainL;
        console.routing.outputs[7].source = OutputSource::MainR;
        console.channels[16].fader = 0.75; // Ch 17 fed by S16 In 1 (Stage Stem 17)
        console.channels[16].main_st = true;
        console.main_bus.lr_fader = 0.75;
        let _ = pb.connect(JackId::S16Out(6), JackId::MainPaIn(0), CableColor::Red);
        let _ = pb.connect(JackId::S16Out(7), JackId::MainPaIn(1), CableColor::Red);

        let (_tx, rx) = bounded(4);
        let (mtx, _mrx) = bounded(4);
        let mut engine = DspEngine::new(console, pb, rx, mtx);
        let mut src = SineProvider::new(440.0, 0.4, 1 << 16); // Stage Stem 17 (index 16)
        let mut l = [0.0_f32; BLOCK_SIZE];
        let mut r = [0.0_f32; BLOCK_SIZE];
        for _ in 0..4 {
            engine.process_block(&mut src, &mut l, &mut r);
        }
        assert!(rms(&l) > 0.1 && rms(&r) > 0.1, "S16 AES50-A Ch 17 -> S16 Out 7/8 -> PA must be audible");
    }

    #[test]
    fn live_audio_input_patches_into_channel_strip() {
        struct ConstLiveHook(f32);
        impl LiveInputHook for ConstLiveHook {
            fn fill_live_input(&mut self, l: &mut [f32; BLOCK_SIZE], r: &mut [f32; BLOCK_SIZE]) -> bool {
                l.fill(self.0);
                r.fill(0.0);
                true
            }
        }
        let mut console = ConsoleState::default();
        let mut pb = PatchbayState::default();
        let _ = pb.connect(JackId::LiveAudioIn(0), JackId::X32LocalIn(0), CableColor::Red);
        console.channels[0].fader = 0.75;
        console.channels[0].main_st = true;
        console.main_bus.lr_fader = 0.75;

        let (_tx, rx) = bounded(4);
        let (mtx, _mrx) = bounded(4);
        let mut engine = DspEngine::new(console, pb, rx, mtx);
        engine.set_live_input_hook(Box::new(ConstLiveHook(0.3)));
        let mut l = [0.0_f32; BLOCK_SIZE];
        let mut r = [0.0_f32; BLOCK_SIZE];
        for _ in 0..4 {
            engine.process_block(&mut SilentProvider, &mut l, &mut r);
        }
        assert!(rms(&l) > 0.1, "Patched LiveAudioIn(0) must feed Ch 1 -> Main PA");
    }

    #[test]
    fn rta_follows_selected_channel_and_resets_on_switch() {
        use x32_core::SelectedStrip;
        struct DualToneProvider {
            phase_lo: f32,
            phase_hi: f32,
        }
        impl MultitrackFrameProvider for DualToneProvider {
            fn fill_stage_block(&mut self, stems: &mut [[f32; BLOCK_SIZE]; 32]) {
                for s in 0..BLOCK_SIZE {
                    self.phase_lo += 2.0 * PI * 100.0 / SAMPLE_RATE;
                    self.phase_hi += 2.0 * PI * 4000.0 / SAMPLE_RATE;
                    if self.phase_lo > 2.0 * PI {
                        self.phase_lo -= 2.0 * PI;
                    }
                    if self.phase_hi > 2.0 * PI {
                        self.phase_hi -= 2.0 * PI;
                    }
                    stems[0][s] = self.phase_lo.sin() * 0.5;
                    stems[1][s] = self.phase_hi.sin() * 0.5;
                }
            }
        }

        let peak_hz = |bins: &[f32; 31]| -> (f32, f32) {
            let (idx, &db) = bins
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(b.1))
                .unwrap();
            (x32_core::ISO_31_BANDS_HZ[idx], db)
        };

        let mut console = ConsoleState::default();
        let pb = PatchbayState::default();
        console.rta_follow_selected = true;
        console.selected = SelectedStrip::Input(0);
        console.channels[0].fader = 0.75;
        console.channels[0].main_st = true;
        console.channels[0].main_mono = false;
        console.channels[1].fader = 0.75;
        console.channels[1].main_st = false;
        console.channels[1].main_mono = false;
        console.main_bus.lr_fader = 0.75;
        console.main_bus.mc_fader = 0.75;

        let (tx, rx) = bounded(8);
        let (mtx, _mrx) = bounded(8);
        let mut engine = DspEngine::new(console.clone(), pb, rx, mtx);
        let mut src = DualToneProvider {
            phase_lo: 0.0,
            phase_hi: 0.0,
        };
        let mut l = [0.0_f32; BLOCK_SIZE];
        let mut r = [0.0_f32; BLOCK_SIZE];

        // 24 blocks = 3072 samples > 2048 FFT window
        for _ in 0..24 {
            engine.process_block(&mut src, &mut l, &mut r);
        }
        let (hz0, db0) = peak_hz(&engine.last_meters().rta_bins_db);
        assert!(hz0 <= 160.0 && db0 > -40.0, "CH 1 RTA peak should be bass (got {hz0} Hz @ {db0} dB)");

        // Switch to CH 2 (4 kHz) — old bass energy must reset cleanly
        console.selected = SelectedStrip::Input(1);
        tx.send(x32_core::ConsoleCommand::UpdateConsole(Box::new(console.clone()))).unwrap();
        for _ in 0..24 {
            engine.process_block(&mut src, &mut l, &mut r);
        }
        let (hz1, db1) = peak_hz(&engine.last_meters().rta_bins_db);
        assert!(
            (3000.0..=5000.0).contains(&hz1) && db1 > -40.0,
            "CH 2 RTA peak should be ~4 kHz (got {hz1} Hz @ {db1} dB)"
        );
        let bass_after_switch = engine.last_meters().rta_bins_db[7]; // 100 Hz band
        assert!(
            bass_after_switch < -60.0,
            "Old CH 1 bass bin must clear on channel switch (got {bass_after_switch} dB)"
        );

        // Switch to silent Main M/C while Main LR carries 100 Hz: M/C must NOT show Main LR
        console.selected = SelectedStrip::MainMc;
        tx.send(x32_core::ConsoleCommand::UpdateConsole(Box::new(console.clone()))).unwrap();
        for _ in 0..24 {
            engine.process_block(&mut src, &mut l, &mut r);
        }
        let (_, db_mc) = peak_hz(&engine.last_meters().rta_bins_db);
        assert!(db_mc < -70.0, "Silent Main M/C RTA must not show Main LR (got {db_mc} dB)");

        // Switch to DCA: must reset instead of holding stale bins
        console.selected = SelectedStrip::Input(0);
        tx.send(x32_core::ConsoleCommand::UpdateConsole(Box::new(console.clone()))).unwrap();
        for _ in 0..24 {
            engine.process_block(&mut src, &mut l, &mut r);
        }
        console.selected = SelectedStrip::Dca(0);
        tx.send(x32_core::ConsoleCommand::UpdateConsole(Box::new(console))).unwrap();
        engine.process_block(&mut src, &mut l, &mut r);
        let (_, db_dca) = peak_hz(&engine.last_meters().rta_bins_db);
        assert!(db_dca < -80.0, "DCA RTA must reset to floor (got {db_dca} dB)");
    }
}
