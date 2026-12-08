use std::f32::consts::PI;

use crossbeam_channel::{Receiver, Sender};
use x32_core::{
    db_to_linear, fader_to_linear, linear_to_db, AuxInRemap, ConsoleCommand, ConsoleState, EqMode,
    FxSource, InputBlockSource, JackId, KeySource, ListenPoint, MeterSnapshot, MicType,
    OscillatorType, OutputAssignment, OutputSource, OutputTap, PatchbayState, SelectedStrip,
    SendTapPoint, SoloMode, XlrOutBlockSource,
};

use crate::biquad::Biquad;
use crate::dynamics::{CompressorProcessor, GateProcessor};
use crate::fx_dsp::{DelayLine, FxSlotProcessor};
use crate::rta::RtaAnalyzer;

pub const SAMPLE_RATE: f32 = 48_000.0;
pub const BLOCK_SIZE: usize = 128;

/// Trait implemented by the multitrack transport (or synthetic test sources) to supply up to 32 stage stem channels per block.
pub trait MultitrackFrameProvider: Send + 'static {
    fn fill_stage_block(&mut self, stems: &mut [[f32; BLOCK_SIZE]; 32]);
}

/// Empty source returning silence.
pub struct SilentProvider;
impl MultitrackFrameProvider for SilentProvider {
    fn fill_stage_block(&mut self, stems: &mut [[f32; BLOCK_SIZE]; 32]) {
        for ch in stems.iter_mut() {
            ch.fill(0.0);
        }
    }
}

struct InputChannelDsp {
    delay: DelayLine,
    low_cut: Biquad,
    gate: GateProcessor,
    comp: CompressorProcessor,
    eq: [Biquad; 4],
}

impl InputChannelDsp {
    fn new(sample_rate: f32) -> Self {
        Self {
            delay: DelayLine::new((0.55 * sample_rate) as usize + 16),
            low_cut: Biquad::default(),
            gate: GateProcessor::default(),
            comp: CompressorProcessor::default(),
            eq: std::array::from_fn(|_| Biquad::default()),
        }
    }
}

struct AuxChannelDsp {
    eq: [Biquad; 4],
}

impl Default for AuxChannelDsp {
    fn default() -> Self {
        Self {
            eq: std::array::from_fn(|_| Biquad::default()),
        }
    }
}

struct BusDsp {
    eq: [Biquad; 6],
    comp: CompressorProcessor,
}

impl Default for BusDsp {
    fn default() -> Self {
        Self {
            eq: std::array::from_fn(|_| Biquad::default()),
            comp: CompressorProcessor::default(),
        }
    }
}

/// Real-time 48 kHz X32 Compact DSP engine.
pub struct DspEngine {
    sample_rate: f32,
    console: Box<ConsoleState>,
    patchbay: Box<PatchbayState>,
    master_output_gain: f32,

    cmd_rx: Receiver<ConsoleCommand>,
    meter_tx: Sender<MeterSnapshot>,

    ch_dsp: Vec<InputChannelDsp>,
    aux_dsp: Vec<AuxChannelDsp>,
    fx_rtn_dsp: Vec<(AuxChannelDsp, AuxChannelDsp)>,
    bus_dsp: Vec<BusDsp>,
    matrix_dsp: Vec<BusDsp>,
    main_lr_dsp: (BusDsp, BusDsp),
    main_mc_dsp: BusDsp,
    fx_slots: Vec<FxSlotProcessor>,
    out_delays: Vec<DelayLine>,

    rta: RtaAnalyzer,
    osc_phase: f32,
    noise_lfsr: u32,
    pink_b: [f32; 3],
    feedback_phase: f32,
    feedback_env: f32,

    // Pre-allocated scratch buffers (zero heap allocations in audio callback)
    stage_stems: [[f32; BLOCK_SIZE]; 32],
    ch_post_buf: [[f32; BLOCK_SIZE]; 32],
    bus_buf: [[f32; BLOCK_SIZE]; 16],
    bus_pre_buf: [[f32; BLOCK_SIZE]; 16],
    matrix_buf: [[f32; BLOCK_SIZE]; 6],
    main_l_buf: [f32; BLOCK_SIZE],
    main_r_buf: [f32; BLOCK_SIZE],
    main_l_pre_buf: [f32; BLOCK_SIZE],
    main_r_pre_buf: [f32; BLOCK_SIZE],
    main_mc_buf: [f32; BLOCK_SIZE],
    solo_l_buf: [f32; BLOCK_SIZE],
    solo_r_buf: [f32; BLOCK_SIZE],
    fx_rtn_l: [[f32; BLOCK_SIZE]; 4],
    fx_rtn_r: [[f32; BLOCK_SIZE]; 4],
    out16_buf: [[f32; BLOCK_SIZE]; 16],
    p16_buf: [[f32; BLOCK_SIZE]; 16],
    xlr_out_buf: [[f32; BLOCK_SIZE]; 8],

    meters: MeterSnapshot,
    meter_emit_counter: usize,
    fx_block_in_peak: [[f32; 2]; 8],
    fx_block_out_peak: [[f32; 2]; 8],
    fx_block_gr: [f32; 8],
    fx_block_band_gr: [[f32; 5]; 8],
}

impl DspEngine {
    pub fn new(
        console: ConsoleState,
        patchbay: PatchbayState,
        cmd_rx: Receiver<ConsoleCommand>,
        meter_tx: Sender<MeterSnapshot>,
    ) -> Self {
        let sr = SAMPLE_RATE;
        Self {
            sample_rate: sr,
            console: Box::new(console),
            patchbay: Box::new(patchbay),
            master_output_gain: 0.85,
            cmd_rx,
            meter_tx,
            ch_dsp: (0..32).map(|_| InputChannelDsp::new(sr)).collect(),
            aux_dsp: (0..8).map(|_| AuxChannelDsp::default()).collect(),
            fx_rtn_dsp: (0..4)
                .map(|_| (AuxChannelDsp::default(), AuxChannelDsp::default()))
                .collect(),
            bus_dsp: (0..16).map(|_| BusDsp::default()).collect(),
            matrix_dsp: (0..6).map(|_| BusDsp::default()).collect(),
            main_lr_dsp: (BusDsp::default(), BusDsp::default()),
            main_mc_dsp: BusDsp::default(),
            fx_slots: (0..8).map(|_| FxSlotProcessor::new(sr)).collect(),
            out_delays: (0..16)
                .map(|_| DelayLine::new((0.55 * sr) as usize + 16))
                .collect(),
            rta: RtaAnalyzer::new(),
            osc_phase: 0.0,
            noise_lfsr: 0x1234_5678,
            pink_b: [0.0; 3],
            feedback_phase: 0.0,
            feedback_env: 0.0,
            stage_stems: [[0.0; BLOCK_SIZE]; 32],
            ch_post_buf: [[0.0; BLOCK_SIZE]; 32],
            bus_buf: [[0.0; BLOCK_SIZE]; 16],
            bus_pre_buf: [[0.0; BLOCK_SIZE]; 16],
            matrix_buf: [[0.0; BLOCK_SIZE]; 6],
            main_l_buf: [0.0; BLOCK_SIZE],
            main_r_buf: [0.0; BLOCK_SIZE],
            main_l_pre_buf: [0.0; BLOCK_SIZE],
            main_r_pre_buf: [0.0; BLOCK_SIZE],
            main_mc_buf: [0.0; BLOCK_SIZE],
            solo_l_buf: [0.0; BLOCK_SIZE],
            solo_r_buf: [0.0; BLOCK_SIZE],
            fx_rtn_l: [[0.0; BLOCK_SIZE]; 4],
            fx_rtn_r: [[0.0; BLOCK_SIZE]; 4],
            out16_buf: [[0.0; BLOCK_SIZE]; 16],
            p16_buf: [[0.0; BLOCK_SIZE]; 16],
            xlr_out_buf: [[0.0; BLOCK_SIZE]; 8],
            meters: MeterSnapshot::default(),
            meter_emit_counter: 0,
            fx_block_in_peak: [[0.0; 2]; 8],
            fx_block_out_peak: [[0.0; 2]; 8],
            fx_block_gr: [0.0; 8],
            fx_block_band_gr: [[0.0; 5]; 8],
        }
    }

    pub fn console_state(&self) -> &ConsoleState {
        &self.console
    }

    pub fn patchbay_state(&self) -> &PatchbayState {
        &self.patchbay
    }

    pub fn last_meters(&self) -> &MeterSnapshot {
        &self.meters
    }

    fn drain_commands(&mut self) {
        while let Ok(cmd) = self.cmd_rx.try_recv() {
            match cmd {
                ConsoleCommand::UpdateConsole(c) => self.console = c,
                ConsoleCommand::UpdatePatchbay(p) => self.patchbay = p,
                ConsoleCommand::SetMasterOutputGain(g) => {
                    self.master_output_gain = g.clamp(0.0, 2.0);
                }
            }
        }
    }

    fn next_osc_sample(&mut self) -> f32 {
        if !self.console.monitor.osc_on {
            return 0.0;
        }
        let amp = db_to_linear(self.console.monitor.osc_level_db.clamp(-60.0, -3.0));
        match self.console.monitor.osc_type {
            OscillatorType::Sine => {
                let freq = self.console.monitor.osc_freq_hz.clamp(20.0, 20000.0);
                self.osc_phase += 2.0 * PI * freq / self.sample_rate;
                if self.osc_phase > 2.0 * PI {
                    self.osc_phase -= 2.0 * PI;
                }
                self.osc_phase.sin() * amp
            }
            OscillatorType::WhiteNoise => self.next_white_noise() * amp,
            OscillatorType::PinkNoise => {
                let white = self.next_white_noise();
                self.pink_b[0] = 0.99765 * self.pink_b[0] + white * 0.0990460;
                self.pink_b[1] = 0.96300 * self.pink_b[1] + white * 0.2965164;
                self.pink_b[2] = 0.57000 * self.pink_b[2] + white * 1.0526913;
                (self.pink_b[0] + self.pink_b[1] + self.pink_b[2] + white * 0.1848) * 0.2 * amp
            }
        }
    }

    fn next_white_noise(&mut self) -> f32 {
        let mut x = self.noise_lfsr;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.noise_lfsr = x;
        ((x as i32) as f32) / (i32::MAX as f32)
    }

    /// Resolves raw physical sample for input channel `ch_idx` at sample `s` according to Patchbay + X32 Routing.
    fn resolve_channel_input(&self, ch_idx: usize, s: usize) -> f32 {
        let block_idx = ch_idx / 8;
        let offset = ch_idx % 8;
        let src = self.console.routing.input_blocks[block_idx];
        let phantom_on = self.console.channels[ch_idx].preamp.phantom_48v;

        let local_sample = |local_idx: usize| -> f32 {
            if let Some(stem_idx) = self.patchbay.stage_stem_for_local_in(local_idx) {
                if self.patchbay.stage_mic_types[stem_idx] == MicType::Condenser48V && !phantom_on {
                    return 0.0;
                }
                self.stage_stems[stem_idx][s]
            } else {
                0.0
            }
        };

        let card_sample = |card_idx: usize| -> f32 {
            if self.patchbay.is_usb_connected() && card_idx < 32 {
                self.stage_stems[card_idx][s]
            } else {
                0.0
            }
        };

        match src {
            InputBlockSource::Local1_8 => local_sample(offset),
            InputBlockSource::Local9_16 => local_sample(8 + offset),
            InputBlockSource::Local17_24 | InputBlockSource::Local25_32 => 0.0, // X32 Compact has 16 local preamps
            InputBlockSource::Card1_8 => card_sample(offset),
            InputBlockSource::Card9_16 => card_sample(8 + offset),
            InputBlockSource::Card17_24 => card_sample(16 + offset),
            InputBlockSource::Card25_32 => card_sample(24 + offset),
            // AES50 reserved for future S16 Stagebox milestone
            InputBlockSource::Aes50A1_8
            | InputBlockSource::Aes50A9_16
            | InputBlockSource::Aes50A17_24
            | InputBlockSource::Aes50A25_32
            | InputBlockSource::Aes50B1_8
            | InputBlockSource::Aes50B9_16
            | InputBlockSource::Aes50B17_24
            | InputBlockSource::Aes50B25_32 => 0.0,
        }
    }

    fn resolve_aux_input(&self, aux_idx: usize, s: usize) -> f32 {
        match self.console.routing.aux_in_remap {
            AuxInRemap::AuxIns => {
                if aux_idx < 6 {
                    if let Some(stem_idx) = self.patchbay.stage_stem_for_aux_in(aux_idx) {
                        return self.stage_stems[stem_idx][s];
                    }
                } else if self.patchbay.is_usb_connected() {
                    // USB L/R playback falls back to stems 0/1 when USB connected
                    return self.stage_stems[aux_idx - 6][s];
                }
                0.0
            }
            AuxInRemap::Local1_2 | AuxInRemap::Local1_4 | AuxInRemap::Local1_6 => {
                let limit = match self.console.routing.aux_in_remap {
                    AuxInRemap::Local1_2 => 2,
                    AuxInRemap::Local1_4 => 4,
                    _ => 6,
                };
                if aux_idx < limit {
                    if let Some(stem_idx) = self.patchbay.stage_stem_for_local_in(aux_idx) {
                        return self.stage_stems[stem_idx][s];
                    }
                }
                0.0
            }
            AuxInRemap::Card1_2 | AuxInRemap::Card1_4 | AuxInRemap::Card1_6 => {
                let limit = match self.console.routing.aux_in_remap {
                    AuxInRemap::Card1_2 => 2,
                    AuxInRemap::Card1_4 => 4,
                    _ => 6,
                };
                if aux_idx < limit && self.patchbay.is_usb_connected() {
                    return self.stage_stems[aux_idx][s];
                }
                0.0
            }
        }
    }

    /// Processes a full stereo output block (`out_l`, `out_r` of length `BLOCK_SIZE`).
    pub fn process_block(
        &mut self,
        provider: &mut dyn MultitrackFrameProvider,
        out_l: &mut [f32; BLOCK_SIZE],
        out_r: &mut [f32; BLOCK_SIZE],
    ) {
        self.drain_commands();
        provider.fill_stage_block(&mut self.stage_stems);

        // Clear accumulators
        for b in &mut self.bus_buf {
            b.fill(0.0);
        }
        for b in &mut self.bus_pre_buf {
            b.fill(0.0);
        }
        for m in &mut self.matrix_buf {
            m.fill(0.0);
        }
        self.main_l_buf.fill(0.0);
        self.main_r_buf.fill(0.0);
        self.main_mc_buf.fill(0.0);
        self.solo_l_buf.fill(0.0);
        self.solo_r_buf.fill(0.0);

        let any_solo = self.console.any_solo_active();

        // Meter peak accumulators for this block
        let mut stem_peak = [0.0_f32; 32];
        let mut ch_pre_peak = [0.0_f32; 32];
        let mut ch_post_peak = [0.0_f32; 32];
        let mut ch_gate_gr = [0.0_f32; 32];
        let mut ch_comp_gr = [0.0_f32; 32];
        self.fx_block_in_peak = [[0.0; 2]; 8];
        self.fx_block_out_peak = [[0.0; 2]; 8];
        self.fx_block_gr = [0.0; 8];
        self.fx_block_band_gr = [[0.0; 5]; 8];

        for s in 0..BLOCK_SIZE {
            let osc_sample = self.next_osc_sample();

            for i in 0..32 {
                stem_peak[i] = stem_peak[i].max(self.stage_stems[i][s].abs());
            }

            // 1) Process 32 Input Channels
            for ch_idx in 0..32 {
                let raw = self.resolve_channel_input(ch_idx, s);
                let ch = &self.console.channels[ch_idx];
                let dsp = &mut self.ch_dsp[ch_idx];

                // Preamp Gain + Phase
                let gain_lin = db_to_linear(ch.preamp.gain_db);
                let mut x = raw * gain_lin;
                if ch.preamp.phase_invert {
                    x = -x;
                }

                // Channel Delay
                dsp.delay.push(x);
                if ch.preamp.delay_on && ch.preamp.delay_ms > 0.05 {
                    let d_samples = (ch.preamp.delay_ms * 0.001) * self.sample_rate;
                    x = dsp.delay.read_frac(d_samples);
                }

                // Low Cut
                if ch.preamp.low_cut_on {
                    dsp.low_cut
                        .update(EqMode::LCut, ch.preamp.low_cut_freq, 0.0, 0.707, self.sample_rate);
                    x = dsp.low_cut.process(x);
                }
                let tap_in_lc = x;
                ch_pre_peak[ch_idx] = ch_pre_peak[ch_idx].max(x.abs());

                // Gate (with KeySource sidechain)
                let gate_key = match ch.gate.key_source {
                    KeySource::SelfCh => x,
                    KeySource::Input(k) if k < 32 => self.ch_post_buf[k][s],
                    KeySource::MixBus(b) if b < 16 => self.bus_buf[b][s],
                    _ => x,
                };
                let (gated, gate_gr) = dsp.gate.process(x, gate_key, &ch.gate, self.sample_rate);
                x = gated;
                ch_gate_gr[ch_idx] = ch_gate_gr[ch_idx].max(gate_gr);
                let tap_pre_eq = x;

                let comp_key_base = match ch.dynamics.key_source {
                    KeySource::SelfCh => None,
                    KeySource::Input(k) if k < 32 => Some(self.ch_post_buf[k][s]),
                    KeySource::MixBus(b) if b < 16 => Some(self.bus_buf[b][s]),
                    _ => None,
                };

                // Optional Pre-EQ Dynamics placement
                if !ch.dynamics.post_eq {
                    let key = comp_key_base.unwrap_or(x);
                    let (comped, comp_gr) =
                        dsp.comp.process(x, key, &ch.dynamics, self.sample_rate);
                    x = comped;
                    ch_comp_gr[ch_idx] = ch_comp_gr[ch_idx].max(comp_gr);
                }

                // 4-Band EQ
                if ch.eq.on {
                    for b in 0..4 {
                        dsp.eq[b].update_from_band(&ch.eq.bands[b], self.sample_rate);
                        x = dsp.eq[b].process(x);
                    }
                }
                let tap_post_eq = x;

                // Insert
                if ch.insert.on && ch.insert.fx_slot < 8 {
                    let fx_idx = ch.insert.fx_slot;
                    let slot = &self.console.fx_rack.slots[fx_idx];
                    if slot.insert_mode {
                        let proc_fx = &mut self.fx_slots[fx_idx];
                        let (il, _) = proc_fx.process_stereo(x, x, slot, self.sample_rate);
                        record_fx_peak(
                            fx_idx,
                            x,
                            x,
                            il,
                            il,
                            proc_fx,
                            &mut self.fx_block_in_peak,
                            &mut self.fx_block_out_peak,
                            &mut self.fx_block_gr,
                            &mut self.fx_block_band_gr,
                        );
                        x = il;
                    }
                }

                // Default Post-EQ Dynamics placement
                if ch.dynamics.post_eq {
                    let key = comp_key_base.unwrap_or(x);
                    let (comped, comp_gr) =
                        dsp.comp.process(x, key, &ch.dynamics, self.sample_rate);
                    x = comped;
                    ch_comp_gr[ch_idx] = ch_comp_gr[ch_idx].max(comp_gr);
                }
                let tap_pre_fader = x;

                // Fader + DCA + Mute
                let muted = self.console.is_channel_muted(ch_idx);
                let fader_lin = if muted {
                    0.0
                } else {
                    fader_to_linear(ch.fader) * self.console.dca_gain_linear(ch.dca_mask)
                };
                let post_fader = tap_pre_fader * fader_lin;
                self.ch_post_buf[ch_idx][s] = post_fader;
                ch_post_peak[ch_idx] = ch_post_peak[ch_idx].max(post_fader.abs());

                // RTA feed if selected
                if self.console.rta_follow_selected
                    && self.console.selected == SelectedStrip::Input(ch_idx)
                {
                    self.rta.push_sample(tap_post_eq, self.sample_rate);
                }

                // Solo bus feed (PFL / AFL)
                if ch.solo {
                    let (sl, sr) = match self.console.monitor.channel_solo_mode {
                        SoloMode::Pfl => (tap_pre_fader, tap_pre_fader),
                        SoloMode::Afl => {
                            let pan_l = ((1.0 - ch.pan) * 0.5).clamp(0.0, 1.0).sqrt();
                            let pan_r = ((1.0 + ch.pan) * 0.5).clamp(0.0, 1.0).sqrt();
                            (post_fader * pan_l, post_fader * pan_r)
                        }
                    };
                    self.solo_l_buf[s] += sl;
                    self.solo_r_buf[s] += sr;
                }

                // Route to Main L/R & M/C
                if ch.main_st {
                    let pan_l = ((1.0 - ch.pan) * 0.5).clamp(0.0, 1.0).sqrt();
                    let pan_r = ((1.0 + ch.pan) * 0.5).clamp(0.0, 1.0).sqrt();
                    self.main_l_buf[s] += post_fader * pan_l;
                    self.main_r_buf[s] += post_fader * pan_r;
                }
                if ch.main_mono {
                    self.main_mc_buf[s] += post_fader * fader_to_linear(ch.mono_level);
                }

                // Bus Sends 0..16 (supports Subgroup unity, Pre/Post tap points, and Stereo-Linked Bus Pairs)
                let mut b_idx = 0usize;
                while b_idx < 16 {
                    let send = &ch.sends[b_idx];
                    let is_pair_leader =
                        b_idx % 2 == 0 && self.console.mix_buses[b_idx].stereo_link;
                    if !muted && send.on {
                        let src = match send.tap {
                            SendTapPoint::InLc => tap_in_lc,
                            SendTapPoint::PreEq => tap_pre_eq,
                            SendTapPoint::PostEq => tap_post_eq,
                            SendTapPoint::PreFader => tap_pre_fader,
                            SendTapPoint::PostFader | SendTapPoint::SubGroup => post_fader,
                        };
                        let send_gain = if send.tap == SendTapPoint::SubGroup {
                            1.0
                        } else if send.level <= 0.001 {
                            0.0
                        } else {
                            fader_to_linear(send.level)
                        };
                        if send_gain > 0.0 {
                            if is_pair_leader {
                                let pan_l = ((1.0 - send.pan) * 0.5).clamp(0.0, 1.0).sqrt();
                                let pan_r = ((1.0 + send.pan) * 0.5).clamp(0.0, 1.0).sqrt();
                                self.bus_buf[b_idx][s] += src * send_gain * pan_l;
                                self.bus_buf[b_idx + 1][s] += src * send_gain * pan_r;
                            } else {
                                self.bus_buf[b_idx][s] += src * send_gain;
                            }
                        }
                    }
                    b_idx += if is_pair_leader { 2 } else { 1 };
                }
            }

            // 2) Process Aux Channels 0..8
            for aux_idx in 0..8 {
                let raw = self.resolve_aux_input(aux_idx, s);
                let aux = &self.console.aux_channels[aux_idx];
                let dsp = &mut self.aux_dsp[aux_idx];
                let mut pre_fader_x = raw * db_to_linear(aux.trim_db);
                if aux.eq.on {
                    for b in 0..4 {
                        dsp.eq[b].update_from_band(&aux.eq.bands[b], self.sample_rate);
                        pre_fader_x = dsp.eq[b].process(pre_fader_x);
                    }
                }
                let muted = aux.mute || self.console.is_mute_group_active(aux.mute_group_mask);
                let post = if muted {
                    0.0
                } else {
                    pre_fader_x
                        * fader_to_linear(aux.fader)
                        * self.console.dca_gain_linear(aux.dca_mask)
                };
                self.meters.aux_db[aux_idx] = linear_to_db(post.abs());
                if aux.main_st {
                    let pan_l = ((1.0 - aux.pan) * 0.5).clamp(0.0, 1.0).sqrt();
                    let pan_r = ((1.0 + aux.pan) * 0.5).clamp(0.0, 1.0).sqrt();
                    self.main_l_buf[s] += post * pan_l;
                    self.main_r_buf[s] += post * pan_r;
                }
                if aux.solo {
                    self.solo_l_buf[s] += post;
                    self.solo_r_buf[s] += post;
                }

                // Aux Bus Sends 0..16
                let mut b_idx = 0usize;
                while b_idx < 16 {
                    let send = &aux.sends[b_idx];
                    let is_pair_leader =
                        b_idx % 2 == 0 && self.console.mix_buses[b_idx].stereo_link;
                    if !muted && send.on {
                        let src = match send.tap {
                            SendTapPoint::InLc
                            | SendTapPoint::PreEq
                            | SendTapPoint::PostEq
                            | SendTapPoint::PreFader => pre_fader_x,
                            SendTapPoint::PostFader | SendTapPoint::SubGroup => post,
                        };
                        let send_gain = if send.tap == SendTapPoint::SubGroup {
                            1.0
                        } else if send.level <= 0.001 {
                            0.0
                        } else {
                            fader_to_linear(send.level)
                        };
                        if send_gain > 0.0 {
                            if is_pair_leader {
                                let pan_l = ((1.0 - send.pan) * 0.5).clamp(0.0, 1.0).sqrt();
                                let pan_r = ((1.0 + send.pan) * 0.5).clamp(0.0, 1.0).sqrt();
                                self.bus_buf[b_idx][s] += src * send_gain * pan_l;
                                self.bus_buf[b_idx + 1][s] += src * send_gain * pan_r;
                            } else {
                                self.bus_buf[b_idx][s] += src * send_gain;
                            }
                        }
                    }
                    b_idx += if is_pair_leader { 2 } else { 1 };
                }
            }

            // Optional oscillator injection into Main / Bus
            if self.console.monitor.osc_on {
                match self.console.monitor.osc_dest {
                    OutputSource::MainL => self.main_l_buf[s] += osc_sample,
                    OutputSource::MainR => self.main_r_buf[s] += osc_sample,
                    OutputSource::MainMC => self.main_mc_buf[s] += osc_sample,
                    OutputSource::MixBus(b) if b < 16 => self.bus_buf[b][s] += osc_sample,
                    _ => {
                        self.main_l_buf[s] += osc_sample;
                        self.main_r_buf[s] += osc_sample;
                    }
                }
            }
        }

        // 3) Process FX-Send Mix Buses 13..16 FIRST so Bus Master Fader/Mute control FX 1..4 input
        let mut bus_peak = [0.0_f32; 16];
        let mut bus_comp_gr = [0.0_f32; 16];
        for b_idx in 12..16 {
            self.process_mix_bus_block(b_idx, &mut bus_peak[b_idx], &mut bus_comp_gr[b_idx]);
        }

        // 4) Process Send/Return FX Slots 1..4 -> FX Returns (Main LR + Monitor/Subgroup Bus Sends 1..12)
        let mut fx_rtn_peak = [[0.0_f32; 2]; 4];
        for s in 0..BLOCK_SIZE {
            for fx_idx in 0..4 {
                let slot = &self.console.fx_rack.slots[fx_idx];
                if slot.insert_mode {
                    self.fx_rtn_l[fx_idx][s] = 0.0;
                    self.fx_rtn_r[fx_idx][s] = 0.0;
                    continue;
                }
                let in_l = match slot.source_left {
                    FxSource::MixBus(b) if b < 16 => self.bus_buf[b][s],
                    _ => 0.0,
                };
                let in_r = match slot.source_right {
                    FxSource::MixBus(b) if b < 16 => self.bus_buf[b][s],
                    _ => 0.0,
                };
                let proc_fx = &mut self.fx_slots[fx_idx];
                let (mut wl, mut wr) = proc_fx.process_stereo(in_l, in_r, slot, self.sample_rate);
                record_fx_peak(
                    fx_idx,
                    in_l,
                    in_r,
                    wl,
                    wr,
                    proc_fx,
                    &mut self.fx_block_in_peak,
                    &mut self.fx_block_out_peak,
                    &mut self.fx_block_gr,
                    &mut self.fx_block_band_gr,
                );

                let rtn = &self.console.fx_returns[fx_idx];
                let rtn_dsp = &mut self.fx_rtn_dsp[fx_idx];
                if rtn.eq.on {
                    for b in 0..4 {
                        rtn_dsp.0.eq[b].update_from_band(&rtn.eq.bands[b], self.sample_rate);
                        rtn_dsp.1.eq[b].update_from_band(&rtn.eq.bands[b], self.sample_rate);
                        wl = rtn_dsp.0.eq[b].process(wl);
                        wr = rtn_dsp.1.eq[b].process(wr);
                    }
                }

                let muted = rtn.mute || self.console.is_mute_group_active(rtn.mute_group_mask);
                let gain = if muted {
                    0.0
                } else {
                    fader_to_linear(rtn.fader) * self.console.dca_gain_linear(rtn.dca_mask)
                };
                let out_fx_l = wl * gain;
                let out_fx_r = wr * gain;
                self.fx_rtn_l[fx_idx][s] = out_fx_l;
                self.fx_rtn_r[fx_idx][s] = out_fx_r;
                fx_rtn_peak[fx_idx][0] = fx_rtn_peak[fx_idx][0].max(out_fx_l.abs());
                fx_rtn_peak[fx_idx][1] = fx_rtn_peak[fx_idx][1].max(out_fx_r.abs());

                if rtn.main_st {
                    self.main_l_buf[s] += out_fx_l;
                    self.main_r_buf[s] += out_fx_r;
                }
                if rtn.solo {
                    self.solo_l_buf[s] += out_fx_l;
                    self.solo_r_buf[s] += out_fx_r;
                }

                // Allow FX Return to feed Monitor / Subgroup buses 1..12
                let mut b_idx = 0usize;
                while b_idx < 12 {
                    let send = &rtn.sends[b_idx];
                    let is_pair_leader =
                        b_idx % 2 == 0 && self.console.mix_buses[b_idx].stereo_link;
                    if !muted && send.on {
                        let (sl, sr) = match send.tap {
                            SendTapPoint::InLc
                            | SendTapPoint::PreEq
                            | SendTapPoint::PostEq
                            | SendTapPoint::PreFader => (wl, wr),
                            SendTapPoint::PostFader | SendTapPoint::SubGroup => (out_fx_l, out_fx_r),
                        };
                        let send_gain = if send.tap == SendTapPoint::SubGroup {
                            1.0
                        } else if send.level <= 0.001 {
                            0.0
                        } else {
                            fader_to_linear(send.level)
                        };
                        if send_gain > 0.0 {
                            if is_pair_leader {
                                self.bus_buf[b_idx][s] += sl * send_gain;
                                self.bus_buf[b_idx + 1][s] += sr * send_gain;
                            } else {
                                self.bus_buf[b_idx][s] += (sl + sr) * 0.5 * send_gain;
                            }
                        }
                    }
                    b_idx += if is_pair_leader { 2 } else { 1 };
                }
            }
        }

        // 4b) Process Mix Buses 1..12 (Monitors & Subgroups) after FX Returns so FX-in-Monitors works cleanly
        for b_idx in 0..12 {
            self.process_mix_bus_block(b_idx, &mut bus_peak[b_idx], &mut bus_comp_gr[b_idx]);
        }

        // 5) Process Main LR & Main M/C
        let mut main_l_peak = 0.0_f32;
        let mut main_r_peak = 0.0_f32;
        let mut main_mc_peak = 0.0_f32;
        let mut main_comp_gr = 0.0_f32;

        for s in 0..BLOCK_SIZE {
            let main = &self.console.main_bus;
            let mut l = self.main_l_buf[s];
            let mut r = self.main_r_buf[s];
            let mut mc = self.main_mc_buf[s];

            if main.lr_eq.on {
                for band in 0..6 {
                    self.main_lr_dsp.0.eq[band]
                        .update_from_band(&main.lr_eq.bands[band], self.sample_rate);
                    self.main_lr_dsp.1.eq[band]
                        .update_from_band(&main.lr_eq.bands[band], self.sample_rate);
                    l = self.main_lr_dsp.0.eq[band].process(l);
                    r = self.main_lr_dsp.1.eq[band].process(r);
                }
            }
            if main.lr_insert.on && main.lr_insert.fx_slot < 8 {
                let fx_idx = main.lr_insert.fx_slot;
                let slot = &self.console.fx_rack.slots[fx_idx];
                if slot.insert_mode {
                    let proc_fx = &mut self.fx_slots[fx_idx];
                    let (il, ir) = proc_fx.process_stereo(l, r, slot, self.sample_rate);
                    record_fx_peak(
                        fx_idx,
                        l,
                        r,
                        il,
                        ir,
                        proc_fx,
                        &mut self.fx_block_in_peak,
                        &mut self.fx_block_out_peak,
                        &mut self.fx_block_gr,
                        &mut self.fx_block_band_gr,
                    );
                    l = il;
                    r = ir;
                }
            }
            let (cl, gr_l) = self.main_lr_dsp.0.comp.process(l, l, &main.lr_dynamics, self.sample_rate);
            let (cr, gr_r) = self.main_lr_dsp.1.comp.process(r, r, &main.lr_dynamics, self.sample_rate);
            main_comp_gr = main_comp_gr.max(gr_l).max(gr_r);
            self.main_l_pre_buf[s] = cl;
            self.main_r_pre_buf[s] = cr;

            let lr_gain = if main.lr_mute {
                0.0
            } else {
                fader_to_linear(main.lr_fader)
            };
            let pan_l = ((1.0 - main.lr_pan).min(1.0)).clamp(0.0, 1.0);
            let pan_r = ((1.0 + main.lr_pan).min(1.0)).clamp(0.0, 1.0);
            let post_l = cl * lr_gain * pan_l;
            let post_r = cr * lr_gain * pan_r;
            self.main_l_buf[s] = post_l;
            self.main_r_buf[s] = post_r;
            main_l_peak = main_l_peak.max(post_l.abs());
            main_r_peak = main_r_peak.max(post_r.abs());

            if main.mc_eq.on {
                for band in 0..6 {
                    self.main_mc_dsp.eq[band]
                        .update_from_band(&main.mc_eq.bands[band], self.sample_rate);
                    mc = self.main_mc_dsp.eq[band].process(mc);
                }
            }
            let (cmc, _) = self.main_mc_dsp.comp.process(mc, mc, &main.mc_dynamics, self.sample_rate);
            let post_mc = if main.mc_mute {
                0.0
            } else {
                cmc * fader_to_linear(main.mc_fader)
            };
            self.main_mc_buf[s] = post_mc;
            main_mc_peak = main_mc_peak.max(post_mc.abs());

            if self.console.rta_follow_selected
                && matches!(self.console.selected, SelectedStrip::MainLr | SelectedStrip::MainMc)
            {
                self.rta.push_sample((post_l + post_r) * 0.5, self.sample_rate);
            }

            if main.lr_solo {
                self.solo_l_buf[s] += post_l;
                self.solo_r_buf[s] += post_r;
            }

            // Matrix sends from Main LR & M/C
            for m_idx in 0..6 {
                let ms_lr = &main.lr_matrix_sends[m_idx];
                if ms_lr.on && ms_lr.level > 0.001 {
                    let sig = if ms_lr.pre_fader {
                        (cl + cr) * 0.5
                    } else {
                        (post_l + post_r) * 0.5
                    };
                    self.matrix_buf[m_idx][s] += sig * fader_to_linear(ms_lr.level);
                }
                let ms_mc = &main.mc_matrix_sends[m_idx];
                if ms_mc.on && ms_mc.level > 0.001 {
                    let sig = if ms_mc.pre_fader { cmc } else { post_mc };
                    self.matrix_buf[m_idx][s] += sig * fader_to_linear(ms_mc.level);
                }
            }
        }

        // 6) Process 6 Matrices
        let mut matrix_peak = [0.0_f32; 6];
        for m_idx in 0..6 {
            for s in 0..BLOCK_SIZE {
                let mtx = &self.console.matrices[m_idx];
                let dsp = &mut self.matrix_dsp[m_idx];
                let mut x = self.matrix_buf[m_idx][s];
                if mtx.eq.on {
                    for band in 0..6 {
                        dsp.eq[band].update_from_band(&mtx.eq.bands[band], self.sample_rate);
                        x = dsp.eq[band].process(x);
                    }
                }
                if mtx.insert.on && mtx.insert.fx_slot < 8 {
                    let fx_idx = mtx.insert.fx_slot;
                    let slot = &self.console.fx_rack.slots[fx_idx];
                    if slot.insert_mode {
                        let proc_fx = &mut self.fx_slots[fx_idx];
                        let (il, _) = proc_fx.process_stereo(x, x, slot, self.sample_rate);
                        record_fx_peak(
                            fx_idx,
                            x,
                            x,
                            il,
                            il,
                            proc_fx,
                            &mut self.fx_block_in_peak,
                            &mut self.fx_block_out_peak,
                            &mut self.fx_block_gr,
                            &mut self.fx_block_band_gr,
                        );
                        x = il;
                    }
                }
                let (cx, _) = dsp.comp.process(x, x, &mtx.dynamics, self.sample_rate);
                let post = if mtx.mute { 0.0 } else { cx * fader_to_linear(mtx.fader) };
                self.matrix_buf[m_idx][s] = post;
                matrix_peak[m_idx] = matrix_peak[m_idx].max(post.abs());
                if mtx.solo {
                    self.solo_l_buf[s] += post;
                    self.solo_r_buf[s] += post;
                }
            }
        }

        // 7) Evaluate Monitor / Solo Bus (Dim & Mono)
        let mut solo_l_peak = 0.0_f32;
        let mut solo_r_peak = 0.0_f32;
        let mon_gain = fader_to_linear(self.console.monitor.monitor_level);
        let dim_gain = if self.console.monitor.dim_on {
            db_to_linear(-self.console.monitor.dim_att_db)
        } else {
            1.0
        };
        for s in 0..BLOCK_SIZE {
            let (mut ml, mut mr) = if any_solo {
                (self.solo_l_buf[s], self.solo_r_buf[s])
            } else {
                (self.main_l_buf[s], self.main_r_buf[s])
            };
            if self.console.monitor.mono_on {
                let m = (ml + mr) * 0.5;
                ml = m;
                mr = m;
            }
            ml *= mon_gain * dim_gain;
            mr *= mon_gain * dim_gain;
            self.solo_l_buf[s] = ml;
            self.solo_r_buf[s] = mr;
            solo_l_peak = solo_l_peak.max(ml.abs());
            solo_r_peak = solo_r_peak.max(mr.abs());
        }

        // 8) Evaluate Out 1..16, P16 Out 1..16, and map XLR Out 1-4 / 5-8 blocks to Physical XLR Out 1..8
        for out_idx in 0..16 {
            let assign = &self.console.routing.outputs[out_idx];
            for s in 0..BLOCK_SIZE {
                let mut sig = self.eval_output_sample(assign, s);
                if assign.phase_invert {
                    sig = -sig;
                }
                self.out_delays[out_idx].push(sig);
                self.out16_buf[out_idx][s] = if assign.delay_on && assign.delay_ms > 0.05 {
                    self.out_delays[out_idx].read_frac((assign.delay_ms * 0.001) * self.sample_rate)
                } else {
                    sig
                };
            }
        }
        for p_idx in 0..16 {
            let assign = &self.console.routing.p16_outputs[p_idx];
            for s in 0..BLOCK_SIZE {
                let mut sig = self.eval_output_sample(assign, s);
                if assign.phase_invert {
                    sig = -sig;
                }
                self.p16_buf[p_idx][s] = sig;
            }
        }
        for blk in 0..2 {
            let src_blk = self.console.routing.xlr_out_blocks[blk];
            for offset in 0..4 {
                let xlr_idx = blk * 4 + offset;
                for s in 0..BLOCK_SIZE {
                    self.xlr_out_buf[xlr_idx][s] = self.resolve_xlr_block_sample(src_blk, offset, s);
                }
            }
        }

        // 9) Evaluate Physical Patchbay to Main PA, Sub, and Stage Wedges 1..4
        let pa_l_src = self.patchbay.source_for_input(JackId::MainPaIn(0));
        let pa_r_src = self.patchbay.source_for_input(JackId::MainPaIn(1));
        let sub_src = self.patchbay.source_for_input(JackId::SubwooferIn);
        let wedge_srcs: [Option<JackId>; 4] =
            std::array::from_fn(|w| self.patchbay.source_for_input(JackId::StageWedgeIn(w)));

        let mut pa_l_peak = 0.0_f32;
        let mut pa_r_peak = 0.0_f32;
        let mut sub_peak = 0.0_f32;
        let mut wedge_peak = [0.0_f32; 4];

        for s in 0..BLOCK_SIZE {
            let read_jack = |jack_opt: Option<JackId>| -> f32 {
                match jack_opt {
                    Some(JackId::X32XlrOut(idx)) if idx < 8 => self.xlr_out_buf[idx][s],
                    Some(JackId::X32MonitorOut(0)) => self.solo_l_buf[s],
                    Some(JackId::X32MonitorOut(1)) => self.solo_r_buf[s],
                    _ => 0.0,
                }
            };

            let pa_l = read_jack(pa_l_src);
            let pa_r = read_jack(pa_r_src);
            let sub = read_jack(sub_src);

            pa_l_peak = pa_l_peak.max(pa_l.abs());
            pa_r_peak = pa_r_peak.max(pa_r.abs());
            sub_peak = sub_peak.max(sub.abs());

            let mut wedges = [0.0_f32; 4];
            for w in 0..4 {
                wedges[w] = read_jack(wedge_srcs[w]);
                // Optional feedback simulator on Wedge 1 for GEQ ringing practice
                if w == 0 && self.patchbay.feedback_sim_on {
                    self.feedback_phase +=
                        2.0 * PI * self.patchbay.feedback_sim_freq_hz.clamp(100.0, 12000.0)
                            / self.sample_rate;
                    if self.feedback_phase > 2.0 * PI {
                        self.feedback_phase -= 2.0 * PI;
                    }
                    let target = if wedges[0].abs() > 0.02 { 0.35 } else { 0.12 };
                    self.feedback_env = self.feedback_env * 0.9995 + target * 0.0005;
                    wedges[0] += self.feedback_phase.sin() * self.feedback_env;
                }
                wedge_peak[w] = wedge_peak[w].max(wedges[w].abs());
            }

            // Select what goes to user's speakers/headphones based on ListenPoint
            let (raw_out_l, raw_out_r) = match self.patchbay.listen_point {
                ListenPoint::MainPa => (pa_l, pa_r),
                ListenPoint::HeadphonesSolo => (self.solo_l_buf[s], self.solo_r_buf[s]),
                ListenPoint::StageWedge(w) if w < 4 => (wedges[w], wedges[w]),
                _ => (pa_l, pa_r),
            };

            // Apply user's master speaker volume + protective tanh soft-limiter
            out_l[s] = (raw_out_l * self.master_output_gain).tanh();
            out_r[s] = (raw_out_r * self.master_output_gain).tanh();
        }

        // 10) Update MeterSnapshot with smooth ballistics
        let update_db = |cur: &mut f32, peak: f32| {
            let db = linear_to_db(peak);
            if db > *cur {
                *cur = db;
            } else {
                *cur = (*cur * 0.85 + db * 0.15).max(-120.0);
            }
        };

        for i in 0..32 {
            update_db(&mut self.meters.stage_stem_db[i], stem_peak[i]);
            update_db(&mut self.meters.ch_pre_db[i], ch_pre_peak[i]);
            update_db(&mut self.meters.ch_post_db[i], ch_post_peak[i]);
            self.meters.ch_gate_gr_db[i] = ch_gate_gr[i];
            self.meters.ch_comp_gr_db[i] = ch_comp_gr[i];
        }
        for i in 0..4 {
            update_db(&mut self.meters.fx_rtn_db[i][0], fx_rtn_peak[i][0]);
            update_db(&mut self.meters.fx_rtn_db[i][1], fx_rtn_peak[i][1]);
            update_db(&mut self.meters.wedge_db[i], wedge_peak[i]);
        }
        for i in 0..16 {
            update_db(&mut self.meters.bus_db[i], bus_peak[i]);
            self.meters.bus_comp_gr_db[i] = bus_comp_gr[i];
        }
        for i in 0..6 {
            update_db(&mut self.meters.matrix_db[i], matrix_peak[i]);
        }
        update_db(&mut self.meters.main_lr_db[0], main_l_peak);
        update_db(&mut self.meters.main_lr_db[1], main_r_peak);
        update_db(&mut self.meters.main_mc_db, main_mc_peak);
        self.meters.main_comp_gr_db = main_comp_gr;
        update_db(&mut self.meters.solo_lr_db[0], solo_l_peak);
        update_db(&mut self.meters.solo_lr_db[1], solo_r_peak);
        update_db(&mut self.meters.main_pa_db[0], pa_l_peak);
        update_db(&mut self.meters.main_pa_db[1], pa_r_peak);
        update_db(&mut self.meters.sub_db, sub_peak);
        for i in 0..8 {
            update_db(&mut self.meters.fx_in_db[i][0], self.fx_block_in_peak[i][0]);
            update_db(&mut self.meters.fx_in_db[i][1], self.fx_block_in_peak[i][1]);
            update_db(&mut self.meters.fx_out_db[i][0], self.fx_block_out_peak[i][0]);
            update_db(&mut self.meters.fx_out_db[i][1], self.fx_block_out_peak[i][1]);
            self.meters.fx_gr_db[i] = self.fx_block_gr[i];
            self.meters.fx_band_gr_db[i] = self.fx_block_band_gr[i];
        }
        self.meters.rta_bins_db = self.rta.bins_db;

        // Emit meters at ~45 Hz (every 8 blocks of 128 samples @ 48 kHz)
        self.meter_emit_counter += 1;
        if self.meter_emit_counter >= 8 {
            self.meter_emit_counter = 0;
            let _ = self.meter_tx.try_send(self.meters.clone());
        }
    }

    fn process_mix_bus_block(
        &mut self,
        b_idx: usize,
        peak_out: &mut f32,
        comp_gr_out: &mut f32,
    ) {
        for s in 0..BLOCK_SIZE {
            let bus = &self.console.mix_buses[b_idx];
            let dsp = &mut self.bus_dsp[b_idx];
            let mut x = self.bus_buf[b_idx][s];

            if bus.eq.on {
                for band in 0..6 {
                    dsp.eq[band].update_from_band(&bus.eq.bands[band], self.sample_rate);
                    x = dsp.eq[band].process(x);
                }
            }
            if bus.insert.on && bus.insert.fx_slot < 8 {
                let fx_idx = bus.insert.fx_slot;
                let slot = &self.console.fx_rack.slots[fx_idx];
                if slot.insert_mode {
                    let proc_fx = &mut self.fx_slots[fx_idx];
                    let (il, _) = proc_fx.process_stereo(x, x, slot, self.sample_rate);
                    record_fx_peak(
                        fx_idx,
                        x,
                        x,
                        il,
                        il,
                        proc_fx,
                        &mut self.fx_block_in_peak,
                        &mut self.fx_block_out_peak,
                        &mut self.fx_block_gr,
                        &mut self.fx_block_band_gr,
                    );
                    x = il;
                }
            }
            let (cx, gr) = dsp.comp.process(x, x, &bus.dynamics, self.sample_rate);
            *comp_gr_out = (*comp_gr_out).max(gr);
            self.bus_pre_buf[b_idx][s] = cx;

            let muted = bus.mute || self.console.is_mute_group_active(bus.mute_group_mask);
            let post = if muted {
                0.0
            } else {
                cx * fader_to_linear(bus.fader) * self.console.dca_gain_linear(bus.dca_mask)
            };
            self.bus_buf[b_idx][s] = post;
            *peak_out = (*peak_out).max(post.abs());

            if self.console.rta_follow_selected
                && self.console.selected == SelectedStrip::MixBus(b_idx)
            {
                self.rta.push_sample(post, self.sample_rate);
            }

            if bus.main_st {
                let pan_l = ((1.0 - bus.pan) * 0.5).clamp(0.0, 1.0).sqrt();
                let pan_r = ((1.0 + bus.pan) * 0.5).clamp(0.0, 1.0).sqrt();
                self.main_l_buf[s] += post * pan_l;
                self.main_r_buf[s] += post * pan_r;
            }
            if bus.main_mono {
                self.main_mc_buf[s] += post;
            }
            if bus.solo {
                let solo_sig = match self.console.monitor.bus_solo_mode {
                    SoloMode::Pfl => cx,
                    SoloMode::Afl => post,
                };
                self.solo_l_buf[s] += solo_sig;
                self.solo_r_buf[s] += solo_sig;
            }

            for m_idx in 0..6 {
                let ms = &bus.matrix_sends[m_idx];
                if ms.on && ms.level > 0.001 {
                    let sig = if ms.pre_fader { cx } else { post };
                    self.matrix_buf[m_idx][s] += sig * fader_to_linear(ms.level);
                }
            }
        }
    }

    fn eval_output_sample(&self, assign: &OutputAssignment, s: usize) -> f32 {
        match assign.source {
            OutputSource::Off => 0.0,
            OutputSource::MainL => match assign.tap {
                OutputTap::PreFader => self.main_l_pre_buf[s],
                _ => self.main_l_buf[s],
            },
            OutputSource::MainR => match assign.tap {
                OutputTap::PreFader => self.main_r_pre_buf[s],
                _ => self.main_r_buf[s],
            },
            OutputSource::MainMC => self.main_mc_buf[s],
            OutputSource::MixBus(b) if b < 16 => match assign.tap {
                OutputTap::PreFader => self.bus_pre_buf[b][s],
                _ => self.bus_buf[b][s],
            },
            OutputSource::Matrix(m) if m < 6 => self.matrix_buf[m][s],
            OutputSource::DirectOut(c) if c < 32 => self.ch_post_buf[c][s],
            OutputSource::MonitorL => self.solo_l_buf[s],
            OutputSource::MonitorR => self.solo_r_buf[s],
            _ => 0.0,
        }
    }

    fn resolve_xlr_block_sample(&self, src: XlrOutBlockSource, offset: usize, s: usize) -> f32 {
        match src {
            XlrOutBlockSource::Out1_4 => self.out16_buf[offset][s],
            XlrOutBlockSource::Out5_8 => self.out16_buf[4 + offset][s],
            XlrOutBlockSource::Out9_12 => self.out16_buf[8 + offset][s],
            XlrOutBlockSource::Out13_16 => self.out16_buf[12 + offset][s],
            XlrOutBlockSource::Local1_4 => self.direct_local_sample(offset, s),
            XlrOutBlockSource::Local5_8 => self.direct_local_sample(4 + offset, s),
            XlrOutBlockSource::Local9_12 => self.direct_local_sample(8 + offset, s),
            XlrOutBlockSource::Local13_16 => self.direct_local_sample(12 + offset, s),
            XlrOutBlockSource::Card1_4 => self.direct_card_sample(offset, s),
            XlrOutBlockSource::Card5_8 => self.direct_card_sample(4 + offset, s),
            XlrOutBlockSource::Card9_12 => self.direct_card_sample(8 + offset, s),
            XlrOutBlockSource::Card13_16 => self.direct_card_sample(12 + offset, s),
            XlrOutBlockSource::P16_1_4 => self.p16_buf[offset][s],
            XlrOutBlockSource::P16_5_8 => self.p16_buf[4 + offset][s],
            XlrOutBlockSource::P16_9_12 => self.p16_buf[8 + offset][s],
            XlrOutBlockSource::P16_13_16 => self.p16_buf[12 + offset][s],
        }
    }

    fn direct_local_sample(&self, local_idx: usize, s: usize) -> f32 {
        if let Some(stem_idx) = self.patchbay.stage_stem_for_local_in(local_idx) {
            self.stage_stems[stem_idx][s]
        } else {
            0.0
        }
    }

    fn direct_card_sample(&self, card_idx: usize, s: usize) -> f32 {
        if self.patchbay.is_usb_connected() && card_idx < 32 {
            self.stage_stems[card_idx][s]
        } else {
            0.0
        }
    }
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn record_fx_peak(
    fx_idx: usize,
    in_l: f32,
    in_r: f32,
    out_l: f32,
    out_r: f32,
    proc_fx: &FxSlotProcessor,
    in_peak: &mut [[f32; 2]; 8],
    out_peak: &mut [[f32; 2]; 8],
    gr: &mut [f32; 8],
    band_gr: &mut [[f32; 5]; 8],
) {
    in_peak[fx_idx][0] = in_peak[fx_idx][0].max(in_l.abs());
    in_peak[fx_idx][1] = in_peak[fx_idx][1].max(in_r.abs());
    out_peak[fx_idx][0] = out_peak[fx_idx][0].max(out_l.abs());
    out_peak[fx_idx][1] = out_peak[fx_idx][1].max(out_r.abs());
    gr[fx_idx] = gr[fx_idx].max(proc_fx.last_gr_db);
    for b in 0..5 {
        band_gr[fx_idx][b] = band_gr[fx_idx][b].max(proc_fx.last_band_gr_db[b]);
    }
}
