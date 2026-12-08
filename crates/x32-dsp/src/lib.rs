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
        use x32_core::FxSlot;

        for fx_type in FxType::ALL {
            let mut slot = FxSlot::default_for_slot(0);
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
        use x32_core::FxSlot;

        for fx_type in [
            FxType::VintageRoom,
            FxType::HallReverb,
            FxType::VintageReverb,
            FxType::PlateReverb,
        ] {
            let run = |mod_depth: f32| -> Vec<f32> {
                let mut slot = FxSlot::default_for_slot(0);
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
}
