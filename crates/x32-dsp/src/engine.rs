use std::f32::consts::PI;

use crossbeam_channel::{Receiver, Sender};
use x32_core::{
    db_to_linear, fader_to_linear, linear_to_db, AuxInRemap, ConsoleCommand, ConsoleState, EqMode,
    FxSource, InputBlockSource, JackId, ListenPoint, MeterSnapshot, MicType, OscillatorType,
    OutputSource, OutputTap, PatchbayState, SelectedStrip, SendTapPoint, SoloMode,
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
    xlr_out_buf: [[f32; BLOCK_SIZE]; 8],

    meters: MeterSnapshot,
    meter_emit_counter: usize,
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
            xlr_out_buf: [[0.0; BLOCK_SIZE]; 8],
            meters: MeterSnapshot::default(),
            meter_emit_counter: 0,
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

                // Gate
                let (gated, gate_gr) = dsp.gate.process(x, &ch.gate, self.sample_rate);
                x = gated;
                ch_gate_gr[ch_idx] = ch_gate_gr[ch_idx].max(gate_gr);
                let tap_pre_eq = x;

                // 4-Band EQ
                if ch.eq.on {
                    for b in 0..4 {
                        dsp.eq[b].update_from_band(&ch.eq.bands[b], self.sample_rate);
                        x = dsp.eq[b].process(x);
                    }
                }
                let tap_post_eq = x;

                // Insert (Pre-Comp when post_eq=true in simplified insert model)
                if ch.insert.on && ch.insert.fx_slot < 8 {
                    let slot = &self.console.fx_rack.slots[ch.insert.fx_slot];
                    if slot.insert_mode {
                        let (il, _) =
                            self.fx_slots[ch.insert.fx_slot].process_stereo(x, x, slot, self.sample_rate);
                        x = il;
                    }
                }

                // Dynamics (Compressor / Expander)
                let (comped, comp_gr) = dsp.comp.process(x, &ch.dynamics, self.sample_rate);
                x = comped;
                ch_comp_gr[ch_idx] = ch_comp_gr[ch_idx].max(comp_gr);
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

                // Bus Sends 0..16
                for b_idx in 0..16 {
                    let send = &ch.sends[b_idx];
                    if !send.on || send.level <= 0.001 {
                        continue;
                    }
                    let src = match send.tap {
                        SendTapPoint::InLc => tap_in_lc,
                        SendTapPoint::PreEq => tap_pre_eq,
                        SendTapPoint::PostEq => tap_post_eq,
                        SendTapPoint::PreFader => tap_pre_fader,
                        SendTapPoint::PostFader | SendTapPoint::SubGroup => post_fader,
                    };
                    // Pre-fader sends still respect channel mute on X32 when muted
                    if !muted {
                        let send_gain = fader_to_linear(send.level);
                        self.bus_buf[b_idx][s] += src * send_gain;
                    }
                }
            }

            // 2) Process Aux Channels 0..8
            for aux_idx in 0..8 {
                let raw = self.resolve_aux_input(aux_idx, s);
                let aux = &self.console.aux_channels[aux_idx];
                let dsp = &mut self.aux_dsp[aux_idx];
                let mut x = raw * db_to_linear(aux.trim_db);
                if aux.eq.on {
                    for b in 0..4 {
                        dsp.eq[b].update_from_band(&aux.eq.bands[b], self.sample_rate);
                        x = dsp.eq[b].process(x);
                    }
                }
                let muted = aux.mute || self.console.is_mute_group_active(aux.mute_group_mask);
                let post = if muted {
                    0.0
                } else {
                    x * fader_to_linear(aux.fader) * self.console.dca_gain_linear(aux.dca_mask)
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

        // 3) Process Send/Return FX Slots 1..4 (fed by Mix Buses 13..16 by default)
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
                let (mut wl, mut wr) =
                    self.fx_slots[fx_idx].process_stereo(in_l, in_r, slot, self.sample_rate);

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
            }
        }

        // 4) Process 16 Mix Buses (6-band EQ, Insert, Comp, Fader, Matrix Sends, Main LR)
        let mut bus_peak = [0.0_f32; 16];
        let mut bus_comp_gr = [0.0_f32; 16];
        for b_idx in 0..16 {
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
                    let slot = &self.console.fx_rack.slots[bus.insert.fx_slot];
                    if slot.insert_mode {
                        let (il, _) =
                            self.fx_slots[bus.insert.fx_slot].process_stereo(x, x, slot, self.sample_rate);
                        x = il;
                    }
                }
                let (cx, gr) = dsp.comp.process(x, &bus.dynamics, self.sample_rate);
                bus_comp_gr[b_idx] = bus_comp_gr[b_idx].max(gr);
                self.bus_pre_buf[b_idx][s] = cx;

                let muted = bus.mute || self.console.is_mute_group_active(bus.mute_group_mask);
                let post = if muted {
                    0.0
                } else {
                    cx * fader_to_linear(bus.fader) * self.console.dca_gain_linear(bus.dca_mask)
                };
                self.bus_buf[b_idx][s] = post;
                bus_peak[b_idx] = bus_peak[b_idx].max(post.abs());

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

                // Matrix sends from MixBus
                for m_idx in 0..6 {
                    let ms = &bus.matrix_sends[m_idx];
                    if ms.on && ms.level > 0.001 {
                        let sig = if ms.pre_fader { cx } else { post };
                        self.matrix_buf[m_idx][s] += sig * fader_to_linear(ms.level);
                    }
                }
            }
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
                let slot = &self.console.fx_rack.slots[main.lr_insert.fx_slot];
                if slot.insert_mode {
                    let (il, ir) = self.fx_slots[main.lr_insert.fx_slot].process_stereo(
                        l,
                        r,
                        slot,
                        self.sample_rate,
                    );
                    l = il;
                    r = ir;
                }
            }
            let (cl, gr_l) = self.main_lr_dsp.0.comp.process(l, &main.lr_dynamics, self.sample_rate);
            let (cr, gr_r) = self.main_lr_dsp.1.comp.process(r, &main.lr_dynamics, self.sample_rate);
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
            let (cmc, _) = self.main_mc_dsp.comp.process(mc, &main.mc_dynamics, self.sample_rate);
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
                    let slot = &self.console.fx_rack.slots[mtx.insert.fx_slot];
                    if slot.insert_mode {
                        let (il, _) =
                            self.fx_slots[mtx.insert.fx_slot].process_stereo(x, x, slot, self.sample_rate);
                        x = il;
                    }
                }
                let (cx, _) = dsp.comp.process(x, &mtx.dynamics, self.sample_rate);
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

        // 8) Route X32 Out 1..8 -> Physical XLR Out 1..8
        for out_idx in 0..8 {
            let assign = &self.console.routing.outputs[out_idx];
            for s in 0..BLOCK_SIZE {
                let sig = match assign.source {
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
                };
                self.out_delays[out_idx].push(sig);
                self.xlr_out_buf[out_idx][s] = if assign.delay_on && assign.delay_ms > 0.05 {
                    self.out_delays[out_idx].read_frac((assign.delay_ms * 0.001) * self.sample_rate)
                } else {
                    sig
                };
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
        self.meters.rta_bins_db = self.rta.bins_db;

        // Emit meters at ~45 Hz (every 8 blocks of 128 samples @ 48 kHz)
        self.meter_emit_counter += 1;
        if self.meter_emit_counter >= 8 {
            self.meter_emit_counter = 0;
            let _ = self.meter_tx.try_send(self.meters.clone());
        }
    }
}
