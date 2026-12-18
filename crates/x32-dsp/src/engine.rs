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

#[inline]
fn equal_power_pan(pan: f32) -> (f32, f32) {
    let l = ((1.0 - pan) * 0.5).clamp(0.0, 1.0).sqrt();
    let r = ((1.0 + pan) * 0.5).clamp(0.0, 1.0).sqrt();
    (l, r)
}

#[inline]
fn buf_has_signal(buf: &[f32; BLOCK_SIZE]) -> bool {
    buf.iter().any(|&x| x.abs() > 1e-7)
}

#[inline]
fn update_meter_db(cur: &mut f32, peak: f32) {
    let db = linear_to_db(peak);
    if db > *cur {
        *cur = db;
    } else {
        *cur = (*cur * 0.85 + db * 0.15).max(-120.0);
    }
}

#[derive(Clone, Copy)]
struct ActiveBusSend {
    bus_idx: usize,
    tap: SendTapPoint,
    gain: f32,
    is_pair_leader: bool,
    pan_l: f32,
    pan_r: f32,
}

#[derive(Clone, Copy)]
struct ActiveMatrixSend {
    mtx_idx: usize,
    gain: f32,
    pre_fader: bool,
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

    // Pre-resolved patchbay & routing cache (rebuilt only on routing/patchbay changes)
    routing_dirty: bool,
    usb_connected: bool,
    local_in_stem: [Option<usize>; 16],
    aux_in_stem: [Option<usize>; 6],
    ch_input_stem: [Option<usize>; 32],
    aux_input_stem: [Option<usize>; 8],
    pa_l_src: Option<JackId>,
    pa_r_src: Option<JackId>,
    sub_src: Option<JackId>,
    wedge_srcs: [Option<JackId>; 4],

    // Idle sleep counters (avoid running DSP on permanently silent strips/tails)
    ch_silent_blocks: [u16; 32],
    aux_silent_blocks: [u16; 8],
    bus_silent_blocks: [u16; 16],
    matrix_silent_blocks: [u16; 6],
    fx_silent_blocks: [u16; 4],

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
            routing_dirty: true,
            usb_connected: false,
            local_in_stem: [None; 16],
            aux_in_stem: [None; 6],
            ch_input_stem: [None; 32],
            aux_input_stem: [None; 8],
            pa_l_src: None,
            pa_r_src: None,
            sub_src: None,
            wedge_srcs: [None; 4],
            ch_silent_blocks: [0; 32],
            aux_silent_blocks: [0; 8],
            bus_silent_blocks: [0; 16],
            matrix_silent_blocks: [0; 6],
            fx_silent_blocks: [0; 4],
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
                ConsoleCommand::UpdateConsole(c) => {
                    self.console = c;
                    self.routing_dirty = true;
                    self.ch_silent_blocks.fill(0);
                    self.aux_silent_blocks.fill(0);
                    self.bus_silent_blocks.fill(0);
                    self.matrix_silent_blocks.fill(0);
                    self.fx_silent_blocks.fill(0);
                }
                ConsoleCommand::UpdatePatchbay(p) => {
                    self.patchbay = p;
                    self.routing_dirty = true;
                    self.ch_silent_blocks.fill(0);
                    self.aux_silent_blocks.fill(0);
                }
                ConsoleCommand::SetMasterOutputGain(g) => {
                    self.master_output_gain = g.clamp(0.0, 2.0);
                }
            }
        }
    }

    fn rebuild_routing_cache(&mut self) {
        self.usb_connected = self.patchbay.is_usb_connected();
        for i in 0..16 {
            self.local_in_stem[i] = self.patchbay.stage_stem_for_local_in(i);
        }
        for i in 0..6 {
            self.aux_in_stem[i] = self.patchbay.stage_stem_for_aux_in(i);
        }
        for ch_idx in 0..32 {
            let block_idx = ch_idx / 8;
            let offset = ch_idx % 8;
            let src = self.console.routing.input_blocks[block_idx];
            let phantom_on = self.console.channels[ch_idx].preamp.phantom_48v;

            let local_resolved = |local_idx: usize| -> Option<usize> {
                let stem_idx = self.local_in_stem[local_idx]?;
                if self.patchbay.stage_mic_types[stem_idx] == MicType::Condenser48V && !phantom_on {
                    return None;
                }
                Some(stem_idx)
            };
            let card_resolved = |card_idx: usize| -> Option<usize> {
                if self.usb_connected && card_idx < 32 {
                    Some(card_idx)
                } else {
                    None
                }
            };

            self.ch_input_stem[ch_idx] = match src {
                InputBlockSource::Local1_8 => local_resolved(offset),
                InputBlockSource::Local9_16 => local_resolved(8 + offset),
                InputBlockSource::Local17_24 | InputBlockSource::Local25_32 => None,
                InputBlockSource::Card1_8 => card_resolved(offset),
                InputBlockSource::Card9_16 => card_resolved(8 + offset),
                InputBlockSource::Card17_24 => card_resolved(16 + offset),
                InputBlockSource::Card25_32 => card_resolved(24 + offset),
                InputBlockSource::Aes50A1_8
                | InputBlockSource::Aes50A9_16
                | InputBlockSource::Aes50A17_24
                | InputBlockSource::Aes50A25_32
                | InputBlockSource::Aes50B1_8
                | InputBlockSource::Aes50B9_16
                | InputBlockSource::Aes50B17_24
                | InputBlockSource::Aes50B25_32 => None,
            };
        }

        for aux_idx in 0..8 {
            self.aux_input_stem[aux_idx] = match self.console.routing.aux_in_remap {
                AuxInRemap::AuxIns => {
                    if aux_idx < 6 {
                        self.aux_in_stem[aux_idx]
                    } else if self.usb_connected {
                        Some(aux_idx - 6)
                    } else {
                        None
                    }
                }
                AuxInRemap::Local1_2 | AuxInRemap::Local1_4 | AuxInRemap::Local1_6 => {
                    let limit = match self.console.routing.aux_in_remap {
                        AuxInRemap::Local1_2 => 2,
                        AuxInRemap::Local1_4 => 4,
                        _ => 6,
                    };
                    if aux_idx < limit {
                        self.local_in_stem[aux_idx]
                    } else {
                        None
                    }
                }
                AuxInRemap::Card1_2 | AuxInRemap::Card1_4 | AuxInRemap::Card1_6 => {
                    let limit = match self.console.routing.aux_in_remap {
                        AuxInRemap::Card1_2 => 2,
                        AuxInRemap::Card1_4 => 4,
                        _ => 6,
                    };
                    if aux_idx < limit && self.usb_connected {
                        Some(aux_idx)
                    } else {
                        None
                    }
                }
            };
        }

        self.pa_l_src = self.patchbay.source_for_input(JackId::MainPaIn(0));
        self.pa_r_src = self.patchbay.source_for_input(JackId::MainPaIn(1));
        self.sub_src = self.patchbay.source_for_input(JackId::SubwooferIn);
        for w in 0..4 {
            self.wedge_srcs[w] = self.patchbay.source_for_input(JackId::StageWedgeIn(w));
        }

        self.routing_dirty = false;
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

    /// Processes a full stereo output block (`out_l`, `out_r` of length `BLOCK_SIZE`).
    pub fn process_block(
        &mut self,
        provider: &mut dyn MultitrackFrameProvider,
        out_l: &mut [f32; BLOCK_SIZE],
        out_r: &mut [f32; BLOCK_SIZE],
    ) {
        self.drain_commands();
        if self.routing_dirty {
            self.rebuild_routing_cache();
        }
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

        // Compute per-stem peaks once per block (also drives fast-path silence skip)
        let mut stem_peak = [0.0_f32; 32];
        let mut stem_active = [false; 32];
        for i in 0..32 {
            let mut pk = 0.0_f32;
            for &v in &self.stage_stems[i] {
                pk = pk.max(v.abs());
            }
            stem_peak[i] = pk;
            stem_active[i] = pk > 1e-7;
        }

        let mut ch_pre_peak = [0.0_f32; 32];
        let mut ch_post_peak = [0.0_f32; 32];
        let mut ch_gate_gr = [0.0_f32; 32];
        let mut ch_comp_gr = [0.0_f32; 32];
        self.fx_block_in_peak = [[0.0; 2]; 8];
        self.fx_block_out_peak = [[0.0; 2]; 8];
        self.fx_block_gr = [0.0; 8];
        self.fx_block_band_gr = [[0.0; 5]; 8];

        // 1) Process 32 Input Channels (channel-major for L1 cache locality & block-level hoisting)
        for ch_idx in 0..32 {
            let stem_opt = self.ch_input_stem[ch_idx];
            let has_input = stem_opt.is_some_and(|st| stem_active[st]);
            let ch = &self.console.channels[ch_idx];

            let is_rta_selected = self.console.rta_follow_selected
                && self.console.selected == SelectedStrip::Input(ch_idx);
            let ext_gate_key = ch.gate.on && ch.gate.key_source != KeySource::SelfCh;
            let ext_comp_key = ch.dynamics.on && ch.dynamics.key_source != KeySource::SelfCh;

            if has_input || ch.preamp.delay_on || ch.insert.on || ext_gate_key || ext_comp_key || is_rta_selected {
                self.ch_silent_blocks[ch_idx] = 0;
            } else if self.ch_silent_blocks[ch_idx] >= 8 {
                self.ch_post_buf[ch_idx].fill(0.0);
                continue;
            }

            // Hoist block-constant parameters
            let mut gain_lin = db_to_linear(ch.preamp.gain_db);
            if ch.preamp.phase_invert {
                gain_lin = -gain_lin;
            }
            let delay_active = ch.preamp.delay_on && ch.preamp.delay_ms > 0.05;
            let delay_samples = (ch.preamp.delay_ms * 0.001) * self.sample_rate;
            let low_cut_on = ch.preamp.low_cut_on;
            if low_cut_on {
                self.ch_dsp[ch_idx].low_cut.update(
                    EqMode::LCut,
                    ch.preamp.low_cut_freq,
                    0.0,
                    0.707,
                    self.sample_rate,
                );
            }
            let eq_on = ch.eq.on;
            if eq_on {
                for b in 0..4 {
                    self.ch_dsp[ch_idx].eq[b]
                        .update_from_band(&ch.eq.bands[b], self.sample_rate);
                }
            }

            let muted = self.console.is_channel_muted(ch_idx);
            let fader_lin = if muted {
                0.0
            } else {
                fader_to_linear(ch.fader) * self.console.dca_gain_linear(ch.dca_mask)
            };
            let (pan_l, pan_r) = equal_power_pan(ch.pan);
            let main_st = ch.main_st;
            let main_mono = ch.main_mono;
            let mono_lin = fader_to_linear(ch.mono_level);
            let solo = ch.solo;
            let solo_afl = self.console.monitor.channel_solo_mode == SoloMode::Afl;
            let post_eq_dyn = ch.dynamics.post_eq;
            let insert_fx_idx = if ch.insert.on && ch.insert.fx_slot < 8 {
                let fx_i = ch.insert.fx_slot;
                if self.console.fx_rack.slots[fx_i].insert_mode {
                    Some(fx_i)
                } else {
                    None
                }
            } else {
                None
            };

            // Pre-collect active bus sends for this channel
            let mut active_sends = [ActiveBusSend {
                bus_idx: 0,
                tap: SendTapPoint::PreFader,
                gain: 0.0,
                is_pair_leader: false,
                pan_l: 0.0,
                pan_r: 0.0,
            }; 16];
            let mut num_sends = 0usize;
            if !muted {
                let mut b_idx = 0usize;
                while b_idx < 16 {
                    let send = &ch.sends[b_idx];
                    let is_pair_leader =
                        b_idx % 2 == 0 && self.console.mix_buses[b_idx].stereo_link;
                    if send.on {
                        let send_gain = if send.tap == SendTapPoint::SubGroup {
                            1.0
                        } else if send.level <= 0.001 {
                            0.0
                        } else {
                            fader_to_linear(send.level)
                        };
                        if send_gain > 0.0 {
                            let (spl, spr) = if is_pair_leader {
                                equal_power_pan(send.pan)
                            } else {
                                (0.0, 0.0)
                            };
                            active_sends[num_sends] = ActiveBusSend {
                                bus_idx: b_idx,
                                tap: send.tap,
                                gain: send_gain,
                                is_pair_leader,
                                pan_l: spl,
                                pan_r: spr,
                            };
                            num_sends += 1;
                        }
                    }
                    b_idx += if is_pair_leader { 2 } else { 1 };
                }
            }

            let gate_cfg = ch.gate.clone();
            let dyn_cfg = ch.dynamics.clone();
            let gate_key_src = gate_cfg.key_source;
            let dyn_key_src = dyn_cfg.key_source;

            let mut pre_pk = 0.0_f32;
            let mut post_pk = 0.0_f32;
            let mut g_gr_pk = 0.0_f32;
            let mut c_gr_pk = 0.0_f32;

            for s in 0..BLOCK_SIZE {
                let raw = match stem_opt {
                    Some(st) => self.stage_stems[st][s],
                    None => 0.0,
                };
                let mut x = raw * gain_lin;

                let dsp = &mut self.ch_dsp[ch_idx];
                dsp.delay.push(x);
                if delay_active {
                    x = dsp.delay.read_frac(delay_samples);
                }
                if low_cut_on {
                    x = dsp.low_cut.process(x);
                }
                let tap_in_lc = x;
                pre_pk = pre_pk.max(x.abs());

                let gate_key = match gate_key_src {
                    KeySource::SelfCh => x,
                    KeySource::Input(k) if k < 32 => self.ch_post_buf[k][s],
                    KeySource::MixBus(b) if b < 16 => self.bus_buf[b][s],
                    _ => x,
                };
                let (gated, gate_gr) = self.ch_dsp[ch_idx].gate.process(
                    x,
                    gate_key,
                    &gate_cfg,
                    self.sample_rate,
                );
                x = gated;
                g_gr_pk = g_gr_pk.max(gate_gr);
                let tap_pre_eq = x;

                let comp_key_ext = match dyn_key_src {
                    KeySource::SelfCh => None,
                    KeySource::Input(k) if k < 32 => Some(self.ch_post_buf[k][s]),
                    KeySource::MixBus(b) if b < 16 => Some(self.bus_buf[b][s]),
                    _ => None,
                };

                if !post_eq_dyn {
                    let key = comp_key_ext.unwrap_or(x);
                    let (comped, comp_gr) = self.ch_dsp[ch_idx].comp.process(
                        x,
                        key,
                        &dyn_cfg,
                        self.sample_rate,
                    );
                    x = comped;
                    c_gr_pk = c_gr_pk.max(comp_gr);
                }

                if eq_on {
                    let eq_arr = &mut self.ch_dsp[ch_idx].eq;
                    for b in 0..4 {
                        x = eq_arr[b].process(x);
                    }
                }
                let tap_post_eq = x;

                if let Some(fx_idx) = insert_fx_idx {
                    let slot = &self.console.fx_rack.slots[fx_idx];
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

                if post_eq_dyn {
                    let key = comp_key_ext.unwrap_or(x);
                    let (comped, comp_gr) = self.ch_dsp[ch_idx].comp.process(
                        x,
                        key,
                        &dyn_cfg,
                        self.sample_rate,
                    );
                    x = comped;
                    c_gr_pk = c_gr_pk.max(comp_gr);
                }
                let tap_pre_fader = x;

                let post_fader = tap_pre_fader * fader_lin;
                self.ch_post_buf[ch_idx][s] = post_fader;
                post_pk = post_pk.max(post_fader.abs());

                if is_rta_selected {
                    self.rta.push_sample(tap_post_eq, self.sample_rate);
                }

                if solo {
                    if solo_afl {
                        self.solo_l_buf[s] += post_fader * pan_l;
                        self.solo_r_buf[s] += post_fader * pan_r;
                    } else {
                        self.solo_l_buf[s] += tap_pre_fader;
                        self.solo_r_buf[s] += tap_pre_fader;
                    }
                }

                if main_st {
                    self.main_l_buf[s] += post_fader * pan_l;
                    self.main_r_buf[s] += post_fader * pan_r;
                }
                if main_mono {
                    self.main_mc_buf[s] += post_fader * mono_lin;
                }

                for send in &active_sends[..num_sends] {
                    let src = match send.tap {
                        SendTapPoint::InLc => tap_in_lc,
                        SendTapPoint::PreEq => tap_pre_eq,
                        SendTapPoint::PostEq => tap_post_eq,
                        SendTapPoint::PreFader => tap_pre_fader,
                        SendTapPoint::PostFader | SendTapPoint::SubGroup => post_fader,
                    };
                    if send.is_pair_leader {
                        self.bus_buf[send.bus_idx][s] += src * send.gain * send.pan_l;
                        self.bus_buf[send.bus_idx + 1][s] += src * send.gain * send.pan_r;
                    } else {
                        self.bus_buf[send.bus_idx][s] += src * send.gain;
                    }
                }
            }

            ch_pre_peak[ch_idx] = pre_pk;
            ch_post_peak[ch_idx] = post_pk;
            ch_gate_gr[ch_idx] = g_gr_pk;
            ch_comp_gr[ch_idx] = c_gr_pk;

            if pre_pk <= 1e-7 && post_pk <= 1e-7 {
                self.ch_silent_blocks[ch_idx] = self.ch_silent_blocks[ch_idx].saturating_add(1);
            } else {
                self.ch_silent_blocks[ch_idx] = 0;
            }
        }

        // 2) Process Aux Channels 0..8 (channel-major)
        let mut aux_peak = [0.0_f32; 8];
        for aux_idx in 0..8 {
            let stem_opt = self.aux_input_stem[aux_idx];
            let has_input = stem_opt.is_some_and(|st| stem_active[st]);
            if has_input {
                self.aux_silent_blocks[aux_idx] = 0;
            } else if self.aux_silent_blocks[aux_idx] >= 8 {
                continue;
            }

            let aux = &self.console.aux_channels[aux_idx];
            let trim_lin = db_to_linear(aux.trim_db);
            let eq_on = aux.eq.on;
            if eq_on {
                for b in 0..4 {
                    self.aux_dsp[aux_idx].eq[b].update_from_band(&aux.eq.bands[b], self.sample_rate);
                }
            }
            let muted = aux.mute || self.console.is_mute_group_active(aux.mute_group_mask);
            let fader_lin = if muted {
                0.0
            } else {
                fader_to_linear(aux.fader) * self.console.dca_gain_linear(aux.dca_mask)
            };
            let main_st = aux.main_st;
            let (pan_l, pan_r) = equal_power_pan(aux.pan);
            let solo = aux.solo;

            let mut active_sends = [ActiveBusSend {
                bus_idx: 0,
                tap: SendTapPoint::PreFader,
                gain: 0.0,
                is_pair_leader: false,
                pan_l: 0.0,
                pan_r: 0.0,
            }; 16];
            let mut num_sends = 0usize;
            if !muted {
                let mut b_idx = 0usize;
                while b_idx < 16 {
                    let send = &aux.sends[b_idx];
                    let is_pair_leader =
                        b_idx % 2 == 0 && self.console.mix_buses[b_idx].stereo_link;
                    if send.on {
                        let send_gain = if send.tap == SendTapPoint::SubGroup {
                            1.0
                        } else if send.level <= 0.001 {
                            0.0
                        } else {
                            fader_to_linear(send.level)
                        };
                        if send_gain > 0.0 {
                            let (spl, spr) = if is_pair_leader {
                                equal_power_pan(send.pan)
                            } else {
                                (0.0, 0.0)
                            };
                            active_sends[num_sends] = ActiveBusSend {
                                bus_idx: b_idx,
                                tap: send.tap,
                                gain: send_gain,
                                is_pair_leader,
                                pan_l: spl,
                                pan_r: spr,
                            };
                            num_sends += 1;
                        }
                    }
                    b_idx += if is_pair_leader { 2 } else { 1 };
                }
            }

            let mut pk = 0.0_f32;
            for s in 0..BLOCK_SIZE {
                let raw = match stem_opt {
                    Some(st) => self.stage_stems[st][s],
                    None => 0.0,
                };
                let mut pre_fader_x = raw * trim_lin;
                if eq_on {
                    let eq_arr = &mut self.aux_dsp[aux_idx].eq;
                    for b in 0..4 {
                        pre_fader_x = eq_arr[b].process(pre_fader_x);
                    }
                }
                let post = pre_fader_x * fader_lin;
                pk = pk.max(post.abs());
                if main_st {
                    self.main_l_buf[s] += post * pan_l;
                    self.main_r_buf[s] += post * pan_r;
                }
                if solo {
                    self.solo_l_buf[s] += post;
                    self.solo_r_buf[s] += post;
                }
                for send in &active_sends[..num_sends] {
                    let src = match send.tap {
                        SendTapPoint::PostFader | SendTapPoint::SubGroup => post,
                        _ => pre_fader_x,
                    };
                    if send.is_pair_leader {
                        self.bus_buf[send.bus_idx][s] += src * send.gain * send.pan_l;
                        self.bus_buf[send.bus_idx + 1][s] += src * send.gain * send.pan_r;
                    } else {
                        self.bus_buf[send.bus_idx][s] += src * send.gain;
                    }
                }
            }
            aux_peak[aux_idx] = pk;
            if pk <= 1e-7 {
                self.aux_silent_blocks[aux_idx] = self.aux_silent_blocks[aux_idx].saturating_add(1);
            } else {
                self.aux_silent_blocks[aux_idx] = 0;
            }
        }

        // Optional oscillator injection into Main / Bus
        if self.console.monitor.osc_on {
            for s in 0..BLOCK_SIZE {
                let osc_sample = self.next_osc_sample();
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

        // 4) Process Send/Return FX Slots 1..4 -> FX Returns (slot-major + idle FX sleep after tail decays)
        let mut fx_rtn_peak = [[0.0_f32; 2]; 4];
        for fx_idx in 0..4 {
            let slot = &self.console.fx_rack.slots[fx_idx];
            if slot.insert_mode {
                self.fx_rtn_l[fx_idx].fill(0.0);
                self.fx_rtn_r[fx_idx].fill(0.0);
                continue;
            }

            let src_l_bus = match slot.source_left {
                FxSource::MixBus(b) if b < 16 => Some(b),
                _ => None,
            };
            let src_r_bus = match slot.source_right {
                FxSource::MixBus(b) if b < 16 => Some(b),
                _ => None,
            };
            let in_active = src_l_bus.is_some_and(|b| buf_has_signal(&self.bus_buf[b]))
                || src_r_bus.is_some_and(|b| buf_has_signal(&self.bus_buf[b]));

            if in_active {
                self.fx_silent_blocks[fx_idx] = 0;
            } else if self.fx_silent_blocks[fx_idx] >= 64 {
                self.fx_rtn_l[fx_idx].fill(0.0);
                self.fx_rtn_r[fx_idx].fill(0.0);
                continue;
            }

            let rtn = &self.console.fx_returns[fx_idx];
            let eq_on = rtn.eq.on;
            if eq_on {
                for b in 0..4 {
                    self.fx_rtn_dsp[fx_idx].0.eq[b]
                        .update_from_band(&rtn.eq.bands[b], self.sample_rate);
                    self.fx_rtn_dsp[fx_idx].1.eq[b]
                        .update_from_band(&rtn.eq.bands[b], self.sample_rate);
                }
            }
            let muted = rtn.mute || self.console.is_mute_group_active(rtn.mute_group_mask);
            let gain = if muted {
                0.0
            } else {
                fader_to_linear(rtn.fader) * self.console.dca_gain_linear(rtn.dca_mask)
            };
            let main_st = rtn.main_st;
            let solo = rtn.solo;

            let mut active_sends = [ActiveBusSend {
                bus_idx: 0,
                tap: SendTapPoint::PreFader,
                gain: 0.0,
                is_pair_leader: false,
                pan_l: 0.0,
                pan_r: 0.0,
            }; 12];
            let mut num_sends = 0usize;
            if !muted {
                let mut b_idx = 0usize;
                while b_idx < 12 {
                    let send = &rtn.sends[b_idx];
                    let is_pair_leader =
                        b_idx % 2 == 0 && self.console.mix_buses[b_idx].stereo_link;
                    if send.on {
                        let send_gain = if send.tap == SendTapPoint::SubGroup {
                            1.0
                        } else if send.level <= 0.001 {
                            0.0
                        } else {
                            fader_to_linear(send.level)
                        };
                        if send_gain > 0.0 {
                            active_sends[num_sends] = ActiveBusSend {
                                bus_idx: b_idx,
                                tap: send.tap,
                                gain: send_gain,
                                is_pair_leader,
                                pan_l: 0.0,
                                pan_r: 0.0,
                            };
                            num_sends += 1;
                        }
                    }
                    b_idx += if is_pair_leader { 2 } else { 1 };
                }
            }

            let mut pk_l = 0.0_f32;
            let mut pk_r = 0.0_f32;
            let mut wet_pk = 0.0_f32;
            for s in 0..BLOCK_SIZE {
                let in_l = match src_l_bus {
                    Some(b) => self.bus_buf[b][s],
                    None => 0.0,
                };
                let in_r = match src_r_bus {
                    Some(b) => self.bus_buf[b][s],
                    None => 0.0,
                };
                let slot = &self.console.fx_rack.slots[fx_idx];
                let proc_fx = &mut self.fx_slots[fx_idx];
                let (mut wl, mut wr) = proc_fx.process_stereo(in_l, in_r, slot, self.sample_rate);
                wet_pk = wet_pk.max(wl.abs()).max(wr.abs());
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

                if eq_on {
                    let rtn_dsp = &mut self.fx_rtn_dsp[fx_idx];
                    for b in 0..4 {
                        wl = rtn_dsp.0.eq[b].process(wl);
                        wr = rtn_dsp.1.eq[b].process(wr);
                    }
                }

                let out_fx_l = wl * gain;
                let out_fx_r = wr * gain;
                self.fx_rtn_l[fx_idx][s] = out_fx_l;
                self.fx_rtn_r[fx_idx][s] = out_fx_r;
                pk_l = pk_l.max(out_fx_l.abs());
                pk_r = pk_r.max(out_fx_r.abs());

                if main_st {
                    self.main_l_buf[s] += out_fx_l;
                    self.main_r_buf[s] += out_fx_r;
                }
                if solo {
                    self.solo_l_buf[s] += out_fx_l;
                    self.solo_r_buf[s] += out_fx_r;
                }

                for send in &active_sends[..num_sends] {
                    let (sl, sr) = match send.tap {
                        SendTapPoint::PostFader | SendTapPoint::SubGroup => (out_fx_l, out_fx_r),
                        _ => (wl, wr),
                    };
                    if send.is_pair_leader {
                        self.bus_buf[send.bus_idx][s] += sl * send.gain;
                        self.bus_buf[send.bus_idx + 1][s] += sr * send.gain;
                    } else {
                        self.bus_buf[send.bus_idx][s] += (sl + sr) * 0.5 * send.gain;
                    }
                }
            }
            fx_rtn_peak[fx_idx][0] = pk_l;
            fx_rtn_peak[fx_idx][1] = pk_r;

            if !in_active && wet_pk <= 1e-6 {
                self.fx_silent_blocks[fx_idx] = self.fx_silent_blocks[fx_idx].saturating_add(1);
            } else {
                self.fx_silent_blocks[fx_idx] = 0;
            }
        }

        // 4b) Process Mix Buses 1..12 (Monitors & Subgroups) after FX Returns so FX-in-Monitors works cleanly
        for b_idx in 0..12 {
            self.process_mix_bus_block(b_idx, &mut bus_peak[b_idx], &mut bus_comp_gr[b_idx]);
        }

        // 5) Process Main LR & Main M/C (hoist block constants & biquad updates)
        let mut main_l_peak = 0.0_f32;
        let mut main_r_peak = 0.0_f32;
        let mut main_mc_peak = 0.0_f32;
        let mut main_comp_gr = 0.0_f32;

        let main_lr_eq_on = self.console.main_bus.lr_eq.on;
        let main_mc_eq_on = self.console.main_bus.mc_eq.on;
        if main_lr_eq_on {
            for band in 0..6 {
                let b = &self.console.main_bus.lr_eq.bands[band];
                self.main_lr_dsp.0.eq[band].update_from_band(b, self.sample_rate);
                self.main_lr_dsp.1.eq[band].update_from_band(b, self.sample_rate);
            }
        }
        if main_mc_eq_on {
            for band in 0..6 {
                let b = &self.console.main_bus.mc_eq.bands[band];
                self.main_mc_dsp.eq[band].update_from_band(b, self.sample_rate);
            }
        }

        let main = &self.console.main_bus;
        let lr_gain = if main.lr_mute {
            0.0
        } else {
            fader_to_linear(main.lr_fader)
        };
        let lr_pan_l = ((1.0 - main.lr_pan).min(1.0)).clamp(0.0, 1.0);
        let lr_pan_r = ((1.0 + main.lr_pan).min(1.0)).clamp(0.0, 1.0);
        let mc_gain = if main.mc_mute {
            0.0
        } else {
            fader_to_linear(main.mc_fader)
        };
        let lr_solo = main.lr_solo;
        let lr_dyn_cfg = main.lr_dynamics.clone();
        let mc_dyn_cfg = main.mc_dynamics.clone();
        let lr_insert_fx = if main.lr_insert.on && main.lr_insert.fx_slot < 8 {
            let fx_i = main.lr_insert.fx_slot;
            if self.console.fx_rack.slots[fx_i].insert_mode {
                Some(fx_i)
            } else {
                None
            }
        } else {
            None
        };

        let mut lr_mtx_sends = [ActiveMatrixSend {
            mtx_idx: 0,
            gain: 0.0,
            pre_fader: false,
        }; 6];
        let mut num_lr_mtx = 0usize;
        let mut mc_mtx_sends = [ActiveMatrixSend {
            mtx_idx: 0,
            gain: 0.0,
            pre_fader: false,
        }; 6];
        let mut num_mc_mtx = 0usize;
        for m_idx in 0..6 {
            let ms_lr = &main.lr_matrix_sends[m_idx];
            if ms_lr.on && ms_lr.level > 0.001 {
                lr_mtx_sends[num_lr_mtx] = ActiveMatrixSend {
                    mtx_idx: m_idx,
                    gain: fader_to_linear(ms_lr.level),
                    pre_fader: ms_lr.pre_fader,
                };
                num_lr_mtx += 1;
            }
            let ms_mc = &main.mc_matrix_sends[m_idx];
            if ms_mc.on && ms_mc.level > 0.001 {
                mc_mtx_sends[num_mc_mtx] = ActiveMatrixSend {
                    mtx_idx: m_idx,
                    gain: fader_to_linear(ms_mc.level),
                    pre_fader: ms_mc.pre_fader,
                };
                num_mc_mtx += 1;
            }
        }
        let rta_main_selected = self.console.rta_follow_selected
            && matches!(self.console.selected, SelectedStrip::MainLr | SelectedStrip::MainMc);

        for s in 0..BLOCK_SIZE {
            let mut l = self.main_l_buf[s];
            let mut r = self.main_r_buf[s];
            let mut mc = self.main_mc_buf[s];

            if main_lr_eq_on {
                for band in 0..6 {
                    l = self.main_lr_dsp.0.eq[band].process(l);
                    r = self.main_lr_dsp.1.eq[band].process(r);
                }
            }
            if let Some(fx_idx) = lr_insert_fx {
                let slot = &self.console.fx_rack.slots[fx_idx];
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
            let (cl, gr_l) =
                self.main_lr_dsp.0.comp.process(l, l, &lr_dyn_cfg, self.sample_rate);
            let (cr, gr_r) =
                self.main_lr_dsp.1.comp.process(r, r, &lr_dyn_cfg, self.sample_rate);
            main_comp_gr = main_comp_gr.max(gr_l).max(gr_r);
            self.main_l_pre_buf[s] = cl;
            self.main_r_pre_buf[s] = cr;

            let post_l = cl * lr_gain * lr_pan_l;
            let post_r = cr * lr_gain * lr_pan_r;
            self.main_l_buf[s] = post_l;
            self.main_r_buf[s] = post_r;
            main_l_peak = main_l_peak.max(post_l.abs());
            main_r_peak = main_r_peak.max(post_r.abs());

            if main_mc_eq_on {
                for band in 0..6 {
                    mc = self.main_mc_dsp.eq[band].process(mc);
                }
            }
            let (cmc, _) =
                self.main_mc_dsp.comp.process(mc, mc, &mc_dyn_cfg, self.sample_rate);
            let post_mc = cmc * mc_gain;
            self.main_mc_buf[s] = post_mc;
            main_mc_peak = main_mc_peak.max(post_mc.abs());

            if rta_main_selected {
                self.rta.push_sample((post_l + post_r) * 0.5, self.sample_rate);
            }

            if lr_solo {
                self.solo_l_buf[s] += post_l;
                self.solo_r_buf[s] += post_r;
            }

            for ms in &lr_mtx_sends[..num_lr_mtx] {
                let sig = if ms.pre_fader {
                    (cl + cr) * 0.5
                } else {
                    (post_l + post_r) * 0.5
                };
                self.matrix_buf[ms.mtx_idx][s] += sig * ms.gain;
            }
            for ms in &mc_mtx_sends[..num_mc_mtx] {
                let sig = if ms.pre_fader { cmc } else { post_mc };
                self.matrix_buf[ms.mtx_idx][s] += sig * ms.gain;
            }
        }

        // 6) Process 6 Matrices
        let mut matrix_peak = [0.0_f32; 6];
        for m_idx in 0..6 {
            let has_in = buf_has_signal(&self.matrix_buf[m_idx]);
            let mtx = &self.console.matrices[m_idx];
            let insert_fx = if mtx.insert.on && mtx.insert.fx_slot < 8 {
                let fx_i = mtx.insert.fx_slot;
                if self.console.fx_rack.slots[fx_i].insert_mode {
                    Some(fx_i)
                } else {
                    None
                }
            } else {
                None
            };

            if has_in || insert_fx.is_some() {
                self.matrix_silent_blocks[m_idx] = 0;
            } else if self.matrix_silent_blocks[m_idx] >= 8 {
                self.matrix_buf[m_idx].fill(0.0);
                continue;
            }

            let eq_on = mtx.eq.on;
            if eq_on {
                for band in 0..6 {
                    self.matrix_dsp[m_idx].eq[band]
                        .update_from_band(&mtx.eq.bands[band], self.sample_rate);
                }
            }
            let dyn_cfg = mtx.dynamics.clone();
            let gain = if mtx.mute {
                0.0
            } else {
                fader_to_linear(mtx.fader)
            };
            let solo = mtx.solo;

            let mut pk = 0.0_f32;
            for s in 0..BLOCK_SIZE {
                let mut x = self.matrix_buf[m_idx][s];
                if eq_on {
                    let dsp = &mut self.matrix_dsp[m_idx];
                    for band in 0..6 {
                        x = dsp.eq[band].process(x);
                    }
                }
                if let Some(fx_idx) = insert_fx {
                    let slot = &self.console.fx_rack.slots[fx_idx];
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
                let (cx, _) =
                    self.matrix_dsp[m_idx]
                        .comp
                        .process(x, x, &dyn_cfg, self.sample_rate);
                let post = cx * gain;
                self.matrix_buf[m_idx][s] = post;
                pk = pk.max(post.abs());
                if solo {
                    self.solo_l_buf[s] += post;
                    self.solo_r_buf[s] += post;
                }
            }
            matrix_peak[m_idx] = pk;
            if !has_in && pk <= 1e-7 {
                self.matrix_silent_blocks[m_idx] = self.matrix_silent_blocks[m_idx].saturating_add(1);
            } else {
                self.matrix_silent_blocks[m_idx] = 0;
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
        let total_mon_gain = mon_gain * dim_gain;
        let mono_on = self.console.monitor.mono_on;
        for s in 0..BLOCK_SIZE {
            let (mut ml, mut mr) = if any_solo {
                (self.solo_l_buf[s], self.solo_r_buf[s])
            } else {
                (self.main_l_buf[s], self.main_r_buf[s])
            };
            if mono_on {
                let m = (ml + mr) * 0.5;
                ml = m;
                mr = m;
            }
            ml *= total_mon_gain;
            mr *= total_mon_gain;
            self.solo_l_buf[s] = ml;
            self.solo_r_buf[s] = mr;
            solo_l_peak = solo_l_peak.max(ml.abs());
            solo_r_peak = solo_r_peak.max(mr.abs());
        }

        // 8) Evaluate Out 1..16, P16 Out 1..16, and map XLR Out 1-4 / 5-8 blocks to Physical XLR Out 1..8
        for out_idx in 0..16 {
            let assign = &self.console.routing.outputs[out_idx];
            if assign.source == OutputSource::Off && !assign.delay_on {
                self.out16_buf[out_idx].fill(0.0);
                continue;
            }
            let delay_active = assign.delay_on && assign.delay_ms > 0.05;
            let delay_samples = (assign.delay_ms * 0.001) * self.sample_rate;
            for s in 0..BLOCK_SIZE {
                let mut sig = self.eval_output_sample(assign, s);
                if assign.phase_invert {
                    sig = -sig;
                }
                self.out_delays[out_idx].push(sig);
                self.out16_buf[out_idx][s] = if delay_active {
                    self.out_delays[out_idx].read_frac(delay_samples)
                } else {
                    sig
                };
            }
        }
        for p_idx in 0..16 {
            let assign = &self.console.routing.p16_outputs[p_idx];
            if assign.source == OutputSource::Off {
                self.p16_buf[p_idx].fill(0.0);
                continue;
            }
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
        let pa_l_src = self.pa_l_src;
        let pa_r_src = self.pa_r_src;
        let sub_src = self.sub_src;
        let wedge_srcs = self.wedge_srcs;

        let mut pa_l_peak = 0.0_f32;
        let mut pa_r_peak = 0.0_f32;
        let mut sub_peak = 0.0_f32;
        let mut wedge_peak = [0.0_f32; 4];

        let feedback_on = self.patchbay.feedback_sim_on;
        let feedback_inc =
            2.0 * PI * self.patchbay.feedback_sim_freq_hz.clamp(100.0, 12000.0) / self.sample_rate;
        let listen_point = self.patchbay.listen_point;
        let master_gain = self.master_output_gain;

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
                if w == 0 && feedback_on {
                    self.feedback_phase += feedback_inc;
                    if self.feedback_phase > 2.0 * PI {
                        self.feedback_phase -= 2.0 * PI;
                    }
                    let target = if wedges[0].abs() > 0.02 { 0.35 } else { 0.12 };
                    self.feedback_env = self.feedback_env * 0.9995 + target * 0.0005;
                    wedges[0] += self.feedback_phase.sin() * self.feedback_env;
                }
                wedge_peak[w] = wedge_peak[w].max(wedges[w].abs());
            }

            let (raw_out_l, raw_out_r) = match listen_point {
                ListenPoint::MainPa => (pa_l, pa_r),
                ListenPoint::HeadphonesSolo => (self.solo_l_buf[s], self.solo_r_buf[s]),
                ListenPoint::StageWedge(w) if w < 4 => (wedges[w], wedges[w]),
                _ => (pa_l, pa_r),
            };

            out_l[s] = (raw_out_l * master_gain).tanh();
            out_r[s] = (raw_out_r * master_gain).tanh();
        }

        // 10) Update MeterSnapshot with smooth ballistics (once per block, zero inner-loop log10)
        for i in 0..32 {
            update_meter_db(&mut self.meters.stage_stem_db[i], stem_peak[i]);
            update_meter_db(&mut self.meters.ch_pre_db[i], ch_pre_peak[i]);
            update_meter_db(&mut self.meters.ch_post_db[i], ch_post_peak[i]);
            self.meters.ch_gate_gr_db[i] = ch_gate_gr[i];
            self.meters.ch_comp_gr_db[i] = ch_comp_gr[i];
        }
        for i in 0..8 {
            update_meter_db(&mut self.meters.aux_db[i], aux_peak[i]);
        }
        for i in 0..4 {
            update_meter_db(&mut self.meters.fx_rtn_db[i][0], fx_rtn_peak[i][0]);
            update_meter_db(&mut self.meters.fx_rtn_db[i][1], fx_rtn_peak[i][1]);
            update_meter_db(&mut self.meters.wedge_db[i], wedge_peak[i]);
        }
        for i in 0..16 {
            update_meter_db(&mut self.meters.bus_db[i], bus_peak[i]);
            self.meters.bus_comp_gr_db[i] = bus_comp_gr[i];
        }
        for i in 0..6 {
            update_meter_db(&mut self.meters.matrix_db[i], matrix_peak[i]);
        }
        update_meter_db(&mut self.meters.main_lr_db[0], main_l_peak);
        update_meter_db(&mut self.meters.main_lr_db[1], main_r_peak);
        update_meter_db(&mut self.meters.main_mc_db, main_mc_peak);
        self.meters.main_comp_gr_db = main_comp_gr;
        update_meter_db(&mut self.meters.solo_lr_db[0], solo_l_peak);
        update_meter_db(&mut self.meters.solo_lr_db[1], solo_r_peak);
        update_meter_db(&mut self.meters.main_pa_db[0], pa_l_peak);
        update_meter_db(&mut self.meters.main_pa_db[1], pa_r_peak);
        update_meter_db(&mut self.meters.sub_db, sub_peak);
        for i in 0..8 {
            update_meter_db(&mut self.meters.fx_in_db[i][0], self.fx_block_in_peak[i][0]);
            update_meter_db(&mut self.meters.fx_in_db[i][1], self.fx_block_in_peak[i][1]);
            update_meter_db(&mut self.meters.fx_out_db[i][0], self.fx_block_out_peak[i][0]);
            update_meter_db(&mut self.meters.fx_out_db[i][1], self.fx_block_out_peak[i][1]);
            self.meters.fx_gr_db[i] = self.fx_block_gr[i];
            self.meters.fx_band_gr_db[i] = self.fx_block_band_gr[i];
        }
        self.meters.rta_bins_db = self.rta.bins_db;

        // Emit meters at ~31 Hz (every 12 blocks of 128 samples @ 48 kHz)
        self.meter_emit_counter += 1;
        if self.meter_emit_counter >= 12 {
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
        let has_in = buf_has_signal(&self.bus_buf[b_idx]);
        let bus = &self.console.mix_buses[b_idx];
        let insert_fx = if bus.insert.on && bus.insert.fx_slot < 8 {
            let fx_i = bus.insert.fx_slot;
            if self.console.fx_rack.slots[fx_i].insert_mode {
                Some(fx_i)
            } else {
                None
            }
        } else {
            None
        };
        let is_rta_selected = self.console.rta_follow_selected
            && self.console.selected == SelectedStrip::MixBus(b_idx);

        if has_in || insert_fx.is_some() || is_rta_selected {
            self.bus_silent_blocks[b_idx] = 0;
        } else if self.bus_silent_blocks[b_idx] >= 8 {
            self.bus_buf[b_idx].fill(0.0);
            self.bus_pre_buf[b_idx].fill(0.0);
            *peak_out = 0.0;
            *comp_gr_out = 0.0;
            return;
        }

        let eq_on = bus.eq.on;
        if eq_on {
            for band in 0..6 {
                self.bus_dsp[b_idx].eq[band]
                    .update_from_band(&bus.eq.bands[band], self.sample_rate);
            }
        }
        let dyn_cfg = bus.dynamics.clone();
        let muted = bus.mute || self.console.is_mute_group_active(bus.mute_group_mask);
        let post_gain = if muted {
            0.0
        } else {
            fader_to_linear(bus.fader) * self.console.dca_gain_linear(bus.dca_mask)
        };
        let main_st = bus.main_st;
        let main_mono = bus.main_mono;
        let (pan_l, pan_r) = equal_power_pan(bus.pan);
        let solo = bus.solo;
        let solo_pfl = self.console.monitor.bus_solo_mode == SoloMode::Pfl;

        let mut mtx_sends = [ActiveMatrixSend {
            mtx_idx: 0,
            gain: 0.0,
            pre_fader: false,
        }; 6];
        let mut num_mtx = 0usize;
        for m_idx in 0..6 {
            let ms = &bus.matrix_sends[m_idx];
            if ms.on && ms.level > 0.001 {
                mtx_sends[num_mtx] = ActiveMatrixSend {
                    mtx_idx: m_idx,
                    gain: fader_to_linear(ms.level),
                    pre_fader: ms.pre_fader,
                };
                num_mtx += 1;
            }
        }

        let mut pk = 0.0_f32;
        let mut gr_pk = 0.0_f32;
        for s in 0..BLOCK_SIZE {
            let mut x = self.bus_buf[b_idx][s];
            if eq_on {
                let dsp = &mut self.bus_dsp[b_idx];
                for band in 0..6 {
                    x = dsp.eq[band].process(x);
                }
            }
            if let Some(fx_idx) = insert_fx {
                let slot = &self.console.fx_rack.slots[fx_idx];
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
            let (cx, gr) = self.bus_dsp[b_idx]
                .comp
                .process(x, x, &dyn_cfg, self.sample_rate);
            gr_pk = gr_pk.max(gr);
            self.bus_pre_buf[b_idx][s] = cx;

            let post = cx * post_gain;
            self.bus_buf[b_idx][s] = post;
            pk = pk.max(post.abs());

            if is_rta_selected {
                self.rta.push_sample(post, self.sample_rate);
            }

            if main_st {
                self.main_l_buf[s] += post * pan_l;
                self.main_r_buf[s] += post * pan_r;
            }
            if main_mono {
                self.main_mc_buf[s] += post;
            }
            if solo {
                let solo_sig = if solo_pfl { cx } else { post };
                self.solo_l_buf[s] += solo_sig;
                self.solo_r_buf[s] += solo_sig;
            }

            for ms in &mtx_sends[..num_mtx] {
                let sig = if ms.pre_fader { cx } else { post };
                self.matrix_buf[ms.mtx_idx][s] += sig * ms.gain;
            }
        }
        *peak_out = pk;
        *comp_gr_out = gr_pk;

        if !has_in && pk <= 1e-7 {
            self.bus_silent_blocks[b_idx] = self.bus_silent_blocks[b_idx].saturating_add(1);
        } else {
            self.bus_silent_blocks[b_idx] = 0;
        }
    }

    #[inline]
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

    #[inline]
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

    #[inline]
    fn direct_local_sample(&self, local_idx: usize, s: usize) -> f32 {
        if let Some(stem_idx) = self.local_in_stem[local_idx] {
            self.stage_stems[stem_idx][s]
        } else {
            0.0
        }
    }

    #[inline]
    fn direct_card_sample(&self, card_idx: usize, s: usize) -> f32 {
        if self.usb_connected && card_idx < 32 {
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
