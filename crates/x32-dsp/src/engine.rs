use std::f32::consts::PI;

use crossbeam_channel::{Receiver, Sender};
use x32_core::{
    db_to_linear, fader_to_linear, linear_to_db, AuxInRemap, ChannelSource, ConsoleCommand,
    ConsoleState, EqMode, FxSource, InputBlockSource, InsertConfig, InsertSide, JackId, KeySource,
    ListenPoint, MeterSnapshot, MicType, MonitorSource, OscillatorType, OutputAssignment,
    OutputBlockSource, OutputSource, OutputTap, PatchInputSource, PatchbayState, SelectedStrip,
    SendTapPoint, SoloMode, UsbRecSource, XlrOutBlockSource,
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

/// Optional hook for zero-allocation USB 2-Track stereo WAV recording & playback on Aux 7/8.
pub trait UsbTapeHook: Send + 'static {
    fn on_record_block(&mut self, l: &[f32; BLOCK_SIZE], r: &[f32; BLOCK_SIZE]);
    fn fill_playback_block(&mut self, l: &mut [f32; BLOCK_SIZE], r: &mut [f32; BLOCK_SIZE]) -> bool;
}

/// Optional hook for real-time stereo microphone / audio-interface live input.
pub trait LiveInputHook: Send + 'static {
    fn fill_live_input(&mut self, l: &mut [f32; BLOCK_SIZE], r: &mut [f32; BLOCK_SIZE]) -> bool;
}

#[inline]
fn equal_power_pan(pan: f32) -> (f32, f32) {
    let l = ((1.0 - pan) * 0.5).clamp(0.0, 1.0).sqrt();
    let r = ((1.0 + pan) * 0.5).clamp(0.0, 1.0).sqrt();
    (l, r)
}

#[inline]
fn lcr_pan(pan: f32) -> (f32, f32, f32) {
    if pan <= 0.0 {
        let t = (pan + 1.0).clamp(0.0, 1.0);
        ((1.0 - t).sqrt(), t.sqrt(), 0.0)
    } else {
        let t = pan.clamp(0.0, 1.0);
        (0.0, (1.0 - t).sqrt(), t.sqrt())
    }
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

fn box_zero_buf<const N: usize>() -> Box<[[f32; BLOCK_SIZE]; N]> {
    vec![[0.0_f32; BLOCK_SIZE]; N]
        .into_boxed_slice()
        .try_into()
        .unwrap_or_else(|_| unreachable!())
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
    tb_phase: f32,
    noise_lfsr: u32,
    pink_b: [f32; 3],
    feedback_phase: f32,
    feedback_env: f32,
    mon_delay_l: DelayLine,
    mon_delay_r: DelayLine,
    usb_tape: Option<Box<dyn UsbTapeHook>>,
    live_input: Option<Box<dyn LiveInputHook>>,

    // Pre-resolved patchbay & routing cache (rebuilt only on routing/patchbay changes)
    routing_dirty: bool,
    usb_connected: bool,
    aes50_a_in_src: [Option<PatchInputSource>; 32],
    aes50_b_in_src: [Option<PatchInputSource>; 32],
    stagebox_out_routing: [Option<(usize, usize)>; 4],
    local_in_src: [Option<PatchInputSource>; 16],
    local_in_stem: [Option<usize>; 16],
    aux_in_stem: [Option<usize>; 6],
    ch_input_src: [Option<PatchInputSource>; 32],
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

    // Pre-allocated heap scratch buffers (zero heap allocations in audio callback; keeps struct small on stack)
    stage_stems: Box<[[f32; BLOCK_SIZE]; 32]>,
    ch_post_buf: Box<[[f32; BLOCK_SIZE]; 32]>,
    bus_buf: Box<[[f32; BLOCK_SIZE]; 16]>,
    prev_bus_buf: Box<[[f32; BLOCK_SIZE]; 16]>,
    bus_pre_buf: Box<[[f32; BLOCK_SIZE]; 16]>,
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
    out16_buf: Box<[[f32; BLOCK_SIZE]; 16]>,
    aux_out_buf: [[f32; BLOCK_SIZE]; 6],
    p16_buf: Box<[[f32; BLOCK_SIZE]; 16]>,
    xlr_out_buf: Box<[[f32; BLOCK_SIZE]; 8]>,
    s16_out_buf: Box<[[[f32; BLOCK_SIZE]; 8]; 4]>,
    live_in_buf: [[f32; BLOCK_SIZE]; 2],
    aux_post_buf: Box<[[f32; BLOCK_SIZE]; 8]>,
    key_solo_buf: [f32; BLOCK_SIZE],
    usb_play_l: [f32; BLOCK_SIZE],
    usb_play_r: [f32; BLOCK_SIZE],
    usb_rec_l: [f32; BLOCK_SIZE],
    usb_rec_r: [f32; BLOCK_SIZE],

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
            tb_phase: 0.0,
            noise_lfsr: 0x1234_5678,
            pink_b: [0.0; 3],
            feedback_phase: 0.0,
            feedback_env: 0.0,
            mon_delay_l: DelayLine::new((0.55 * sr) as usize + 16),
            mon_delay_r: DelayLine::new((0.55 * sr) as usize + 16),
            usb_tape: None,
            live_input: None,
            routing_dirty: true,
            usb_connected: false,
            aes50_a_in_src: [None; 32],
            aes50_b_in_src: [None; 32],
            stagebox_out_routing: [None; 4],
            local_in_src: [None; 16],
            local_in_stem: [None; 16],
            aux_in_stem: [None; 6],
            ch_input_src: [None; 32],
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
            stage_stems: box_zero_buf::<32>(),
            ch_post_buf: box_zero_buf::<32>(),
            bus_buf: box_zero_buf::<16>(),
            prev_bus_buf: box_zero_buf::<16>(),
            bus_pre_buf: box_zero_buf::<16>(),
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
            out16_buf: box_zero_buf::<16>(),
            aux_out_buf: [[0.0; BLOCK_SIZE]; 6],
            p16_buf: box_zero_buf::<16>(),
            xlr_out_buf: box_zero_buf::<8>(),
            s16_out_buf: Box::new([[[0.0; BLOCK_SIZE]; 8]; 4]),
            live_in_buf: [[0.0; BLOCK_SIZE]; 2],
            aux_post_buf: box_zero_buf::<8>(),
            key_solo_buf: [0.0; BLOCK_SIZE],
            usb_play_l: [0.0; BLOCK_SIZE],
            usb_play_r: [0.0; BLOCK_SIZE],
            usb_rec_l: [0.0; BLOCK_SIZE],
            usb_rec_r: [0.0; BLOCK_SIZE],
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

    pub fn set_usb_tape_hook(&mut self, hook: Box<dyn UsbTapeHook>) {
        self.usb_tape = Some(hook);
    }

    pub fn set_live_input_hook(&mut self, hook: Box<dyn LiveInputHook>) {
        self.live_input = Some(hook);
    }

    fn drain_commands(&mut self) {
        while let Ok(cmd) = self.cmd_rx.try_recv() {
            match cmd {
                ConsoleCommand::UpdateConsole(c) => {
                    let rta_target_changed = self.console.selected != c.selected
                        || self.console.rta_follow_selected != c.rta_follow_selected;
                    self.console = c;
                    if rta_target_changed {
                        self.rta.reset();
                        self.meters.rta_bins_db = [-90.0; 31];
                    }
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
        self.aes50_a_in_src = [None; 32];
        self.aes50_b_in_src = [None; 32];
        self.stagebox_out_routing = [None; 4];

        for unit in &self.patchbay.stageboxes {
            if unit.id >= 4 {
                continue;
            }
            if let Some(port) = self.patchbay.stagebox_connected_port(unit.id) {
                let slot = unit.aes50_slot.min(1);
                self.stagebox_out_routing[unit.id] = Some((port, slot));
                let base = slot * 16;
                let target = if port == 0 {
                    &mut self.aes50_a_in_src
                } else {
                    &mut self.aes50_b_in_src
                };
                for ch in 0..16 {
                    target[base + ch] = self.patchbay.input_source_for_stagebox_in(unit.id, ch);
                }
            }
        }
        // Fallback for legacy shows that have S16 #0 cables without a stageboxes entry
        if self.patchbay.stageboxes.is_empty() {
            if let Some(port) = self.patchbay.stagebox_connected_port(0) {
                self.stagebox_out_routing[0] = Some((port, 0));
                let target = if port == 0 {
                    &mut self.aes50_a_in_src
                } else {
                    &mut self.aes50_b_in_src
                };
                for ch in 0..16 {
                    target[ch] = self.patchbay.input_source_for_stagebox_in(0, ch);
                }
            }
        }

        for i in 0..16 {
            self.local_in_src[i] = self.patchbay.input_source_for_local_in(i);
            self.local_in_stem[i] = match self.local_in_src[i] {
                Some(PatchInputSource::StageStem(st)) => Some(st),
                _ => None,
            };
        }
        for i in 0..6 {
            self.aux_in_stem[i] = self.patchbay.stage_stem_for_aux_in(i);
        }
        for ch_idx in 0..32 {
            let block_idx = ch_idx / 8;
            let offset = ch_idx % 8;
            let src = self.console.routing.input_blocks[block_idx];
            let phantom_on = self.console.channels[ch_idx].preamp.phantom_48v;

            let check_src = |src_opt: Option<PatchInputSource>| -> Option<PatchInputSource> {
                match src_opt? {
                    PatchInputSource::StageStem(stem_idx) => {
                        if self.patchbay.stage_mic_types[stem_idx] == MicType::Condenser48V
                            && !phantom_on
                        {
                            None
                        } else {
                            Some(PatchInputSource::StageStem(stem_idx))
                        }
                    }
                    PatchInputSource::LiveIn(li) if li < 2 => Some(PatchInputSource::LiveIn(li)),
                    _ => None,
                }
            };
            let card_resolved = |card_idx: usize| -> Option<PatchInputSource> {
                if self.usb_connected && card_idx < 32 {
                    Some(PatchInputSource::StageStem(card_idx))
                } else {
                    None
                }
            };

            self.ch_input_src[ch_idx] = match src {
                InputBlockSource::Local1_8 => check_src(self.local_in_src[offset]),
                InputBlockSource::Local9_16 => check_src(self.local_in_src[8 + offset]),
                InputBlockSource::Local17_24 | InputBlockSource::Local25_32 => None,
                InputBlockSource::Card1_8 => card_resolved(offset),
                InputBlockSource::Card9_16 => card_resolved(8 + offset),
                InputBlockSource::Card17_24 => card_resolved(16 + offset),
                InputBlockSource::Card25_32 => card_resolved(24 + offset),
                InputBlockSource::Aes50A1_8 => check_src(self.aes50_a_in_src[offset]),
                InputBlockSource::Aes50A9_16 => check_src(self.aes50_a_in_src[8 + offset]),
                InputBlockSource::Aes50A17_24 => check_src(self.aes50_a_in_src[16 + offset]),
                InputBlockSource::Aes50A25_32 => check_src(self.aes50_a_in_src[24 + offset]),
                InputBlockSource::Aes50B1_8 => check_src(self.aes50_b_in_src[offset]),
                InputBlockSource::Aes50B9_16 => check_src(self.aes50_b_in_src[8 + offset]),
                InputBlockSource::Aes50B17_24 => check_src(self.aes50_b_in_src[16 + offset]),
                InputBlockSource::Aes50B25_32 => check_src(self.aes50_b_in_src[24 + offset]),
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
                let freq = if self.console.monitor.osc_use_alt {
                    self.console.monitor.osc_freq_alt_hz
                } else {
                    self.console.monitor.osc_freq_hz
                }
                .clamp(20.0, 20000.0);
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
        for b in self.bus_buf.iter_mut() {
            b.fill(0.0);
        }
        for b in self.bus_pre_buf.iter_mut() {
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
        self.key_solo_buf.fill(0.0);

        let any_solo = self.console.any_solo_active();
        let mut any_key_solo = false;
        let lcr_mode = self.console.lcr_pan_mode;
        let dca_solo_mask: u8 = self
            .console
            .dcas
            .iter()
            .enumerate()
            .fold(0u8, |acc, (idx, d)| if d.solo { acc | (1 << idx) } else { acc });
        let dca_afl = self.console.monitor.dca_group_afl;
        let usb_playing = if let Some(hook) = self.usb_tape.as_mut() {
            hook.fill_playback_block(&mut self.usb_play_l, &mut self.usb_play_r)
        } else {
            false
        };

        let live_in_active = if let Some(hook) = self.live_input.as_mut() {
            let [live_l, live_r] = &mut self.live_in_buf;
            hook.fill_live_input(live_l, live_r)
        } else {
            false
        };
        if !live_in_active {
            self.live_in_buf[0].fill(0.0);
            self.live_in_buf[1].fill(0.0);
        }
        let live_peak = [
            if live_in_active {
                self.live_in_buf[0].iter().fold(0.0_f32, |m, &v| m.max(v.abs()))
            } else {
                0.0
            },
            if live_in_active {
                self.live_in_buf[1].iter().fold(0.0_f32, |m, &v| m.max(v.abs()))
            } else {
                0.0
            },
        ];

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
            let src_opt = self.ch_input_src[ch_idx];
            let has_input = match src_opt {
                Some(PatchInputSource::StageStem(st)) => stem_active[st],
                Some(PatchInputSource::LiveIn(li)) => live_peak[li] > 1e-7,
                None => false,
            };
            let ch = &self.console.channels[ch_idx];

            let is_rta_selected = self.console.rta_follow_selected
                && self.console.selected == SelectedStrip::Input(ch_idx);
            let ext_gate_key = ch.gate.on && ch.gate.key_source != KeySource::SelfCh;
            let ext_comp_key = ch.dynamics.on && ch.dynamics.key_source != KeySource::SelfCh;
            let src_override = ch.source_override;
            let has_override = src_override != ChannelSource::BlockDefault;
            let has_key_solo = ch.gate.key_solo || ch.dynamics.key_solo;

            if has_input
                || has_override
                || has_key_solo
                || ch.preamp.delay_on
                || ch.insert.on
                || ext_gate_key
                || ext_comp_key
                || is_rta_selected
            {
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
            let (lcr_l, lcr_c, lcr_r) = if lcr_mode {
                lcr_pan(ch.pan)
            } else {
                (0.0, 0.0, 0.0)
            };
            let main_st = ch.main_st;
            let main_mono = ch.main_mono;
            let mono_lin = fader_to_linear(ch.mono_level);
            let solo = ch.solo;
            let dca_soloed = (ch.dca_mask & dca_solo_mask) != 0;
            let solo_afl = self.console.monitor.channel_solo_mode == SoloMode::Afl;
            let post_eq_dyn = ch.dynamics.post_eq;
            let insert_cfg = active_insert(&ch.insert, &self.console.fx_rack.slots);
            let insert_fx_pre = insert_cfg.filter(|(_, post)| !*post).map(|(cfg, _)| cfg);
            let insert_fx_post = insert_cfg.filter(|(_, post)| *post).map(|(cfg, _)| cfg);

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

            let mut override_buf = [0.0_f32; BLOCK_SIZE];
            if has_override {
                for s in 0..BLOCK_SIZE {
                    override_buf[s] = self.resolve_override_sample(src_override, s);
                }
            }
            let raw_slice: Option<&[f32; BLOCK_SIZE]> = if has_override {
                Some(&override_buf)
            } else {
                match src_opt {
                    Some(PatchInputSource::StageStem(st)) => Some(&self.stage_stems[st]),
                    Some(PatchInputSource::LiveIn(li)) => Some(&self.live_in_buf[li]),
                    None => None,
                }
            };
            let dsp = &mut self.ch_dsp[ch_idx];
            let ch_post_all = &mut *self.ch_post_buf;
            let bus_buf = &mut *self.bus_buf;
            let main_l_buf = &mut self.main_l_buf;
            let main_r_buf = &mut self.main_r_buf;
            let main_mc_buf = &mut self.main_mc_buf;
            let solo_l_buf = &mut self.solo_l_buf;
            let solo_r_buf = &mut self.solo_r_buf;
            let key_solo_buf = &mut self.key_solo_buf;
            let rta = &mut self.rta;
            let fx_slots = &mut self.fx_slots;
            let fx_cfg_slots = &self.console.fx_rack.slots;
            let fx_in_pk = &mut self.fx_block_in_peak;
            let fx_out_pk = &mut self.fx_block_out_peak;
            let fx_gr = &mut self.fx_block_gr;
            let fx_band_gr = &mut self.fx_block_band_gr;
            let sr = self.sample_rate;
            let gate_active = gate_cfg.on || gate_cfg.key_solo;
            let dyn_active = dyn_cfg.on || dyn_cfg.key_solo;

            for s in 0..BLOCK_SIZE {
                let raw = match raw_slice {
                    Some(arr) => arr[s],
                    None => 0.0,
                };
                let mut x = raw * gain_lin;

                if delay_active {
                    dsp.delay.push(x);
                    x = dsp.delay.read_frac(delay_samples);
                }
                if low_cut_on {
                    x = dsp.low_cut.process(x);
                }
                let tap_in_lc = x;
                pre_pk = pre_pk.max(x.abs());

                if gate_active {
                    let gate_key = match gate_key_src {
                        KeySource::SelfCh => x,
                        KeySource::Input(k) if k < 32 => ch_post_all[k][s],
                        KeySource::MixBus(b) if b < 16 => bus_buf[b][s],
                        _ => x,
                    };
                    let (gated, gate_gr) = dsp.gate.process(x, gate_key, &gate_cfg, sr);
                    if gate_cfg.key_solo {
                        any_key_solo = true;
                        key_solo_buf[s] += dsp.gate.last_key_sample;
                    }
                    x = gated;
                    g_gr_pk = g_gr_pk.max(gate_gr);
                }
                let tap_pre_eq = x;

                let comp_key_ext = if dyn_active {
                    match dyn_key_src {
                        KeySource::SelfCh => None,
                        KeySource::Input(k) if k < 32 => Some(ch_post_all[k][s]),
                        KeySource::MixBus(b) if b < 16 => Some(bus_buf[b][s]),
                        _ => None,
                    }
                } else {
                    None
                };

                if let Some((fx_idx, side)) = insert_fx_pre {
                    let slot = &fx_cfg_slots[fx_idx];
                    let proc_fx = &mut fx_slots[fx_idx];
                    let ix = proc_fx.process_mono_side(side, x, slot, sr);
                    record_fx_peak_mono(
                        fx_idx,
                        side,
                        x,
                        ix,
                        proc_fx,
                        fx_in_pk,
                        fx_out_pk,
                        fx_gr,
                        fx_band_gr,
                    );
                    x = ix;
                }

                if !post_eq_dyn && dyn_active {
                    let key = comp_key_ext.unwrap_or(x);
                    let (comped, comp_gr) = dsp.comp.process(x, key, &dyn_cfg, sr);
                    if dyn_cfg.key_solo {
                        any_key_solo = true;
                        key_solo_buf[s] += dsp.comp.last_key_sample;
                    }
                    x = comped;
                    c_gr_pk = c_gr_pk.max(comp_gr);
                }

                if eq_on {
                    for b in 0..4 {
                        x = dsp.eq[b].process(x);
                    }
                }
                let tap_post_eq = x;

                if post_eq_dyn && dyn_active {
                    let key = comp_key_ext.unwrap_or(x);
                    let (comped, comp_gr) = dsp.comp.process(x, key, &dyn_cfg, sr);
                    if dyn_cfg.key_solo {
                        any_key_solo = true;
                        key_solo_buf[s] += dsp.comp.last_key_sample;
                    }
                    x = comped;
                    c_gr_pk = c_gr_pk.max(comp_gr);
                }

                if let Some((fx_idx, side)) = insert_fx_post {
                    let slot = &fx_cfg_slots[fx_idx];
                    let proc_fx = &mut fx_slots[fx_idx];
                    let ix = proc_fx.process_mono_side(side, x, slot, sr);
                    record_fx_peak_mono(
                        fx_idx,
                        side,
                        x,
                        ix,
                        proc_fx,
                        fx_in_pk,
                        fx_out_pk,
                        fx_gr,
                        fx_band_gr,
                    );
                    x = ix;
                }
                let tap_pre_fader = x;

                let post_fader = tap_pre_fader * fader_lin;
                ch_post_all[ch_idx][s] = post_fader;
                post_pk = post_pk.max(post_fader.abs());

                if is_rta_selected {
                    rta.push_sample(tap_post_eq, sr);
                }

                if solo || dca_soloed {
                    let use_afl = if solo { solo_afl } else { dca_afl };
                    if use_afl {
                        solo_l_buf[s] += post_fader * pan_l;
                        solo_r_buf[s] += post_fader * pan_r;
                    } else {
                        solo_l_buf[s] += tap_pre_fader;
                        solo_r_buf[s] += tap_pre_fader;
                    }
                }

                if main_st {
                    if lcr_mode {
                        main_l_buf[s] += post_fader * lcr_l;
                        main_mc_buf[s] += post_fader * lcr_c;
                        main_r_buf[s] += post_fader * lcr_r;
                    } else {
                        main_l_buf[s] += post_fader * pan_l;
                        main_r_buf[s] += post_fader * pan_r;
                    }
                }
                if main_mono && !lcr_mode {
                    main_mc_buf[s] += post_fader * mono_lin;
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
                        bus_buf[send.bus_idx][s] += src * send.gain * send.pan_l;
                        bus_buf[send.bus_idx + 1][s] += src * send.gain * send.pan_r;
                    } else {
                        bus_buf[send.bus_idx][s] += src * send.gain;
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
            let src_override = self.console.aux_channels[aux_idx].source_override;
            let has_override = src_override != ChannelSource::BlockDefault;
            let is_usb_tap = usb_playing && (aux_idx == 6 || aux_idx == 7) && !has_override;
            let is_rta_selected = self.console.rta_follow_selected
                && self.console.selected == SelectedStrip::Aux(aux_idx);
            if has_input || has_override || is_usb_tap || is_rta_selected {
                self.aux_silent_blocks[aux_idx] = 0;
            } else if self.aux_silent_blocks[aux_idx] >= 8 {
                self.aux_post_buf[aux_idx].fill(0.0);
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
            let main_mono = aux.main_mono;
            let (pan_l, pan_r) = equal_power_pan(aux.pan);
            let (lcr_l, lcr_c, lcr_r) = lcr_pan(aux.pan);
            let solo = aux.solo;
            let dca_soloed = (aux.dca_mask & dca_solo_mask) != 0;
            let aux_solo_afl = self.console.monitor.aux_solo_mode == SoloMode::Afl;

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
                let raw = if has_override {
                    self.resolve_override_sample(src_override, s)
                } else if is_usb_tap {
                    if aux_idx == 6 {
                        self.usb_play_l[s]
                    } else {
                        self.usb_play_r[s]
                    }
                } else {
                    match stem_opt {
                        Some(st) => self.stage_stems[st][s],
                        None => 0.0,
                    }
                };
                let mut pre_fader_x = raw * trim_lin;
                if eq_on {
                    let eq_arr = &mut self.aux_dsp[aux_idx].eq;
                    for b in 0..4 {
                        pre_fader_x = eq_arr[b].process(pre_fader_x);
                    }
                }
                if is_rta_selected {
                    self.rta.push_sample(pre_fader_x, self.sample_rate);
                }
                let post = pre_fader_x * fader_lin;
                self.aux_post_buf[aux_idx][s] = post;
                pk = pk.max(post.abs());
                if main_st {
                    if lcr_mode {
                        self.main_l_buf[s] += post * lcr_l;
                        self.main_mc_buf[s] += post * lcr_c;
                        self.main_r_buf[s] += post * lcr_r;
                    } else {
                        self.main_l_buf[s] += post * pan_l;
                        self.main_r_buf[s] += post * pan_r;
                    }
                }
                if main_mono && !lcr_mode {
                    self.main_mc_buf[s] += post;
                }
                if solo || dca_soloed {
                    let use_afl = if solo { aux_solo_afl } else { dca_afl };
                    if use_afl {
                        self.solo_l_buf[s] += post * pan_l;
                        self.solo_r_buf[s] += post * pan_r;
                    } else {
                        self.solo_l_buf[s] += pre_fader_x;
                        self.solo_r_buf[s] += pre_fader_x;
                    }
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

        // Optional oscillator injection into Main / Bus / Matrix
        if self.console.monitor.osc_on {
            for s in 0..BLOCK_SIZE {
                let osc_sample = self.next_osc_sample();
                match self.console.monitor.osc_dest {
                    OutputSource::MainL => self.main_l_buf[s] += osc_sample,
                    OutputSource::MainR => self.main_r_buf[s] += osc_sample,
                    OutputSource::MainLR => {
                        self.main_l_buf[s] += osc_sample;
                        self.main_r_buf[s] += osc_sample;
                    }
                    OutputSource::MainMC => self.main_mc_buf[s] += osc_sample,
                    OutputSource::MixBus(b) if b < 16 => self.bus_buf[b][s] += osc_sample,
                    OutputSource::Matrix(m) if m < 6 => self.matrix_buf[m][s] += osc_sample,
                    _ => {
                        self.main_l_buf[s] += osc_sample;
                        self.main_r_buf[s] += osc_sample;
                    }
                }
            }
        }

        // Optional Talkback A/B injection into selected Mix Buses / Main LR / Main M/C
        let tb_a = self.console.monitor.talkback.talk_a_on;
        let tb_b = self.console.monitor.talkback.talk_b_on;
        if tb_a || tb_b {
            let dest_mask = (if tb_a {
                self.console.monitor.talkback.talk_a_dest_mask
            } else {
                0
            }) | (if tb_b {
                self.console.monitor.talkback.talk_b_dest_mask
            } else {
                0
            });
            let tb_gain =
                db_to_linear(self.console.monitor.talkback.gain_db - 24.0).clamp(0.0, 1.0);
            let tb_inc = 2.0 * PI * 440.0 / self.sample_rate;
            for s in 0..BLOCK_SIZE {
                self.tb_phase += tb_inc;
                if self.tb_phase > 2.0 * PI {
                    self.tb_phase -= 2.0 * PI;
                }
                let sig = ((self.tb_phase.sin() * 0.35) + ((self.tb_phase * 2.0).sin() * 0.15))
                    * tb_gain;
                for b in 0..16 {
                    if (dest_mask & (1 << b)) != 0 {
                        self.bus_buf[b][s] += sig;
                    }
                }
                if (dest_mask & (1 << 16)) != 0 {
                    self.main_l_buf[s] += sig;
                    self.main_r_buf[s] += sig;
                }
                if (dest_mask & (1 << 17)) != 0 {
                    self.main_mc_buf[s] += sig;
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
            let in_active = src_l_bus.is_some_and(|b| {
                let buf = if b >= 12 {
                    &self.bus_buf[b]
                } else {
                    &self.prev_bus_buf[b]
                };
                buf_has_signal(buf)
            }) || src_r_bus.is_some_and(|b| {
                let buf = if b >= 12 {
                    &self.bus_buf[b]
                } else {
                    &self.prev_bus_buf[b]
                };
                buf_has_signal(buf)
            });

            let is_rta_selected = self.console.rta_follow_selected
                && self.console.selected == SelectedStrip::FxReturn(fx_idx);
            if in_active || is_rta_selected {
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
            let dca_soloed = (rtn.dca_mask & dca_solo_mask) != 0;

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
                    Some(b) if b >= 12 => self.bus_buf[b][s],
                    Some(b) => self.prev_bus_buf[b][s],
                    None => 0.0,
                };
                let in_r = match src_r_bus {
                    Some(b) if b >= 12 => self.bus_buf[b][s],
                    Some(b) => self.prev_bus_buf[b][s],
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
                if is_rta_selected {
                    self.rta.push_sample((wl + wr) * 0.5, self.sample_rate);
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
                if solo || dca_soloed {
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
        // Snapshot processed bus outputs for feedback-safe next-block ChannelSource::MixBus & FX sends on Bus 1..12
        let any_bus_feedback = self
            .console
            .channels
            .iter()
            .any(|c| matches!(c.source_override, ChannelSource::MixBus(_)))
            || self
                .console
                .aux_channels
                .iter()
                .any(|a| matches!(a.source_override, ChannelSource::MixBus(_)))
            || (0..4).any(|fx| {
                let s = &self.console.fx_rack.slots[fx];
                !s.insert_mode
                    && (matches!(s.source_left, FxSource::MixBus(b) if b < 12)
                        || matches!(s.source_right, FxSource::MixBus(b) if b < 12))
            });
        if any_bus_feedback {
            self.prev_bus_buf.copy_from_slice(self.bus_buf.as_slice());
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
        let lr_insert_cfg = active_insert(&main.lr_insert, &self.console.fx_rack.slots);
        let lr_insert_pre = lr_insert_cfg.filter(|(_, post)| !*post).map(|(cfg, _)| cfg);
        let lr_insert_post = lr_insert_cfg.filter(|(_, post)| *post).map(|(cfg, _)| cfg);
        let mc_insert_cfg = active_insert(&main.mc_insert, &self.console.fx_rack.slots);
        let mc_insert_pre = mc_insert_cfg.filter(|(_, post)| !*post).map(|(cfg, _)| cfg);
        let mc_insert_post = mc_insert_cfg.filter(|(_, post)| *post).map(|(cfg, _)| cfg);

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
        let rta_main_lr = self.console.rta_follow_selected
            && self.console.selected == SelectedStrip::MainLr;
        let rta_main_mc = self.console.rta_follow_selected
            && self.console.selected == SelectedStrip::MainMc;

        for s in 0..BLOCK_SIZE {
            let mut l = self.main_l_buf[s];
            let mut r = self.main_r_buf[s];
            let mut mc = self.main_mc_buf[s];

            if let Some((fx_idx, _)) = lr_insert_pre {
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
            if main_lr_eq_on {
                for band in 0..6 {
                    l = self.main_lr_dsp.0.eq[band].process(l);
                    r = self.main_lr_dsp.1.eq[band].process(r);
                }
            }
            let (cl, gr_l) =
                self.main_lr_dsp.0.comp.process(l, l, &lr_dyn_cfg, self.sample_rate);
            let (cr, gr_r) =
                self.main_lr_dsp.1.comp.process(r, r, &lr_dyn_cfg, self.sample_rate);
            main_comp_gr = main_comp_gr.max(gr_l).max(gr_r);
            let (mut cl, mut cr) = (cl, cr);
            if let Some((fx_idx, _)) = lr_insert_post {
                let slot = &self.console.fx_rack.slots[fx_idx];
                let proc_fx = &mut self.fx_slots[fx_idx];
                let (il, ir) = proc_fx.process_stereo(cl, cr, slot, self.sample_rate);
                record_fx_peak(
                    fx_idx,
                    cl,
                    cr,
                    il,
                    ir,
                    proc_fx,
                    &mut self.fx_block_in_peak,
                    &mut self.fx_block_out_peak,
                    &mut self.fx_block_gr,
                    &mut self.fx_block_band_gr,
                );
                cl = il;
                cr = ir;
            }
            self.main_l_pre_buf[s] = cl;
            self.main_r_pre_buf[s] = cr;

            let post_l = cl * lr_gain * lr_pan_l;
            let post_r = cr * lr_gain * lr_pan_r;
            self.main_l_buf[s] = post_l;
            self.main_r_buf[s] = post_r;
            main_l_peak = main_l_peak.max(post_l.abs());
            main_r_peak = main_r_peak.max(post_r.abs());

            if let Some((fx_idx, side)) = mc_insert_pre {
                let slot = &self.console.fx_rack.slots[fx_idx];
                let proc_fx = &mut self.fx_slots[fx_idx];
                let imc = proc_fx.process_mono_side(side, mc, slot, self.sample_rate);
                record_fx_peak_mono(
                    fx_idx,
                    side,
                    mc,
                    imc,
                    proc_fx,
                    &mut self.fx_block_in_peak,
                    &mut self.fx_block_out_peak,
                    &mut self.fx_block_gr,
                    &mut self.fx_block_band_gr,
                );
                mc = imc;
            }
            if main_mc_eq_on {
                for band in 0..6 {
                    mc = self.main_mc_dsp.eq[band].process(mc);
                }
            }
            let (mut cmc, _) =
                self.main_mc_dsp.comp.process(mc, mc, &mc_dyn_cfg, self.sample_rate);
            if let Some((fx_idx, side)) = mc_insert_post {
                let slot = &self.console.fx_rack.slots[fx_idx];
                let proc_fx = &mut self.fx_slots[fx_idx];
                let imc = proc_fx.process_mono_side(side, cmc, slot, self.sample_rate);
                record_fx_peak_mono(
                    fx_idx,
                    side,
                    cmc,
                    imc,
                    proc_fx,
                    &mut self.fx_block_in_peak,
                    &mut self.fx_block_out_peak,
                    &mut self.fx_block_gr,
                    &mut self.fx_block_band_gr,
                );
                cmc = imc;
            }
            let post_mc = cmc * mc_gain;
            self.main_mc_buf[s] = post_mc;
            main_mc_peak = main_mc_peak.max(post_mc.abs());

            if rta_main_lr {
                self.rta.push_sample((cl + cr) * 0.5, self.sample_rate);
            }
            if rta_main_mc {
                self.rta.push_sample(cmc, self.sample_rate);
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
        let mut matrix_comp_gr = [0.0_f32; 6];
        for m_idx in 0..6 {
            let has_in = buf_has_signal(&self.matrix_buf[m_idx]);
            let mtx = &self.console.matrices[m_idx];
            let insert_cfg = active_insert(&mtx.insert, &self.console.fx_rack.slots);
            let insert_pre = insert_cfg.filter(|(_, post)| !*post).map(|(cfg, _)| cfg);
            let insert_post = insert_cfg.filter(|(_, post)| *post).map(|(cfg, _)| cfg);

            let is_rta_selected = self.console.rta_follow_selected
                && self.console.selected == SelectedStrip::Matrix(m_idx);
            if has_in || insert_cfg.is_some() || is_rta_selected {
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
                if let Some((fx_idx, side)) = insert_pre {
                    let slot = &self.console.fx_rack.slots[fx_idx];
                    let proc_fx = &mut self.fx_slots[fx_idx];
                    let ix = proc_fx.process_mono_side(side, x, slot, self.sample_rate);
                    record_fx_peak_mono(
                        fx_idx,
                        side,
                        x,
                        ix,
                        proc_fx,
                        &mut self.fx_block_in_peak,
                        &mut self.fx_block_out_peak,
                        &mut self.fx_block_gr,
                        &mut self.fx_block_band_gr,
                    );
                    x = ix;
                }
                if eq_on {
                    let dsp = &mut self.matrix_dsp[m_idx];
                    for band in 0..6 {
                        x = dsp.eq[band].process(x);
                    }
                }
                let (mut cx, mtx_gr) =
                    self.matrix_dsp[m_idx]
                        .comp
                        .process(x, x, &dyn_cfg, self.sample_rate);
                matrix_comp_gr[m_idx] = matrix_comp_gr[m_idx].max(mtx_gr);
                if let Some((fx_idx, side)) = insert_post {
                    let slot = &self.console.fx_rack.slots[fx_idx];
                    let proc_fx = &mut self.fx_slots[fx_idx];
                    let ix = proc_fx.process_mono_side(side, cx, slot, self.sample_rate);
                    record_fx_peak_mono(
                        fx_idx,
                        side,
                        cx,
                        ix,
                        proc_fx,
                        &mut self.fx_block_in_peak,
                        &mut self.fx_block_out_peak,
                        &mut self.fx_block_gr,
                        &mut self.fx_block_band_gr,
                    );
                    cx = ix;
                }
                if is_rta_selected {
                    self.rta.push_sample(cx, self.sample_rate);
                }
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

        // 7) Evaluate Monitor / Solo Matrix (Key Solo -> Solo -> Monitor Source, Delay, Mono, Dim, Master Fader)
        let mut solo_l_peak = 0.0_f32;
        let mut solo_r_peak = 0.0_f32;
        let mon = &self.console.monitor;
        let mon_gain = if mon.use_master_fader {
            fader_to_linear(self.console.main_bus.lr_fader)
        } else {
            fader_to_linear(mon.monitor_level)
        };
        let auto_dim_active =
            mon.talkback.auto_dim && (mon.talkback.talk_a_on || mon.talkback.talk_b_on);
        let dim_gain = if mon.dim_on || auto_dim_active {
            db_to_linear(-mon.dim_att_db)
        } else {
            1.0
        };
        let trim_gain = db_to_linear(mon.source_trim_db);
        let total_mon_gain = mon_gain * dim_gain;
        let mono_on = mon.mono_on;
        let mon_source = mon.monitor_source;
        let mon_delay_active = mon.monitor_delay_on && mon.monitor_delay_ms > 0.05;
        let mon_delay_samples = (mon.monitor_delay_ms * 0.001) * self.sample_rate;
        for s in 0..BLOCK_SIZE {
            let (mut ml, mut mr) = if any_key_solo {
                (self.key_solo_buf[s], self.key_solo_buf[s])
            } else if any_solo {
                (self.solo_l_buf[s], self.solo_r_buf[s])
            } else {
                let (sl, sr) = match mon_source {
                    MonitorSource::Off => (0.0, 0.0),
                    MonitorSource::LrBus | MonitorSource::LrAfl => {
                        (self.main_l_buf[s], self.main_r_buf[s])
                    }
                    MonitorSource::LrPlusMc => (
                        self.main_l_buf[s] + self.main_mc_buf[s] * 0.707,
                        self.main_r_buf[s] + self.main_mc_buf[s] * 0.707,
                    ),
                    MonitorSource::LrPfl => (self.main_l_pre_buf[s], self.main_r_pre_buf[s]),
                    MonitorSource::Aux56 => (self.aux_post_buf[4][s], self.aux_post_buf[5][s]),
                    MonitorSource::Aux78 => (self.aux_post_buf[6][s], self.aux_post_buf[7][s]),
                };
                (sl * trim_gain, sr * trim_gain)
            };
            if mon_delay_active {
                self.mon_delay_l.push(ml);
                self.mon_delay_r.push(mr);
                ml = self.mon_delay_l.read_frac(mon_delay_samples);
                mr = self.mon_delay_r.read_frac(mon_delay_samples);
            }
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

        // 8) Evaluate Out 1..16, Aux Out 1..6, P16 Out 1..16, USB 2-Track Record Tap, and XLR Out 1..8
        let mut out16_peak = [0.0_f32; 16];
        for out_idx in 0..16 {
            let assign = &self.console.routing.outputs[out_idx];
            let delay_active = assign.delay_on && assign.delay_ms > 0.05;
            if self.output_source_is_silent(assign.source) && !delay_active {
                self.out16_buf[out_idx].fill(0.0);
                continue;
            }
            let delay_samples = (assign.delay_ms * 0.001) * self.sample_rate;
            let mut pk = 0.0_f32;
            for s in 0..BLOCK_SIZE {
                let mut sig = self.eval_output_sample(assign, s);
                if assign.phase_invert {
                    sig = -sig;
                }
                let out_s = if delay_active {
                    self.out_delays[out_idx].push(sig);
                    self.out_delays[out_idx].read_frac(delay_samples)
                } else {
                    sig
                };
                self.out16_buf[out_idx][s] = out_s;
                pk = pk.max(out_s.abs());
            }
            out16_peak[out_idx] = pk;
        }
        let mut aux_out_peak = [0.0_f32; 6];
        for a_idx in 0..6 {
            let assign = &self.console.routing.aux_outputs[a_idx];
            if self.output_source_is_silent(assign.source) {
                self.aux_out_buf[a_idx].fill(0.0);
                continue;
            }
            let mut pk = 0.0_f32;
            for s in 0..BLOCK_SIZE {
                let mut sig = self.eval_output_sample(assign, s);
                if assign.phase_invert {
                    sig = -sig;
                }
                self.aux_out_buf[a_idx][s] = sig;
                pk = pk.max(sig.abs());
            }
            aux_out_peak[a_idx] = pk;
        }
        let mut p16_peak = [0.0_f32; 16];
        for p_idx in 0..16 {
            let assign = &self.console.routing.p16_outputs[p_idx];
            if self.output_source_is_silent(assign.source) {
                self.p16_buf[p_idx].fill(0.0);
                continue;
            }
            let mut pk = 0.0_f32;
            for s in 0..BLOCK_SIZE {
                let mut sig = self.eval_output_sample(assign, s);
                if assign.phase_invert {
                    sig = -sig;
                }
                self.p16_buf[p_idx][s] = sig;
                pk = pk.max(sig.abs());
            }
            p16_peak[p_idx] = pk;
        }
        if self.usb_tape.is_some() {
            let rec_src = self.console.monitor.usb_rec.source;
            let rec_trim = db_to_linear(self.console.monitor.usb_rec.trim_db);
            for s in 0..BLOCK_SIZE {
                let (rl, rr) = match rec_src {
                    UsbRecSource::MainLrPost => (self.main_l_buf[s], self.main_r_buf[s]),
                    UsbRecSource::MainLrPre => (self.main_l_pre_buf[s], self.main_r_pre_buf[s]),
                    UsbRecSource::MixBusPair(p) if p < 8 => {
                        (self.bus_buf[p * 2][s], self.bus_buf[p * 2 + 1][s])
                    }
                    UsbRecSource::MatrixPair(p) if p < 3 => {
                        (self.matrix_buf[p * 2][s], self.matrix_buf[p * 2 + 1][s])
                    }
                    _ => (self.main_l_buf[s], self.main_r_buf[s]),
                };
                self.usb_rec_l[s] = rl * rec_trim;
                self.usb_rec_r[s] = rr * rec_trim;
            }
            if let Some(hook) = self.usb_tape.as_mut() {
                hook.on_record_block(&self.usb_rec_l, &self.usb_rec_r);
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
        // Optional virtual S16 Stageboxes XLR Out 1..8 (up to 4 units across AES50-A/B slots 0 & 1)
        for box_idx in 0..4 {
            if let Some((port, slot)) = self.stagebox_out_routing[box_idx] {
                let blk_idx = (slot * 2).min(5);
                let out_blk = if port == 0 {
                    self.console.routing.aes50a_out_blocks[blk_idx]
                } else {
                    self.console.routing.aes50b_out_blocks[blk_idx]
                };
                for offset in 0..8 {
                    for s in 0..BLOCK_SIZE {
                        self.s16_out_buf[box_idx][offset][s] =
                            self.resolve_out_block_sample(out_blk, offset, s);
                    }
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
                    Some(j) if j.as_stagebox_out().is_some() => {
                        let (box_idx, idx) = j.as_stagebox_out().unwrap();
                        if box_idx < 4 && idx < 8 {
                            self.s16_out_buf[box_idx][idx][s]
                        } else {
                            0.0
                        }
                    }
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
            update_meter_db(&mut self.meters.out16_db[i], out16_peak[i]);
            update_meter_db(&mut self.meters.p16_db[i], p16_peak[i]);
        }
        for i in 0..6 {
            update_meter_db(&mut self.meters.matrix_db[i], matrix_peak[i]);
            self.meters.matrix_comp_gr_db[i] = matrix_comp_gr[i];
            update_meter_db(&mut self.meters.aux_out_db[i], aux_out_peak[i]);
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
        if !self.console.rta_follow_selected
            || matches!(self.console.selected, SelectedStrip::Dca(_))
        {
            self.rta.reset();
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
        let insert_cfg = active_insert(&bus.insert, &self.console.fx_rack.slots);
        let insert_pre = insert_cfg.filter(|(_, post)| !*post).map(|(cfg, _)| cfg);
        let insert_post = insert_cfg.filter(|(_, post)| *post).map(|(cfg, _)| cfg);
        let is_rta_selected = self.console.rta_follow_selected
            && self.console.selected == SelectedStrip::MixBus(b_idx);

        if has_in || insert_cfg.is_some() || is_rta_selected {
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
        let (lcr_l, lcr_c, lcr_r) = lcr_pan(bus.pan);
        let lcr_mode = self.console.lcr_pan_mode;
        let solo = bus.solo;
        let dca_soloed = self
            .console
            .dcas
            .iter()
            .enumerate()
            .any(|(idx, d)| d.solo && (bus.dca_mask & (1 << idx)) != 0);
        let dca_afl = self.console.monitor.dca_group_afl;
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
        let bus_buf = &mut self.bus_buf[b_idx];
        let bus_pre_buf = &mut self.bus_pre_buf[b_idx];
        let dsp = &mut self.bus_dsp[b_idx];
        let main_l_buf = &mut self.main_l_buf;
        let main_r_buf = &mut self.main_r_buf;
        let main_mc_buf = &mut self.main_mc_buf;
        let solo_l_buf = &mut self.solo_l_buf;
        let solo_r_buf = &mut self.solo_r_buf;
        let matrix_buf = &mut self.matrix_buf;
        let rta = &mut self.rta;
        let fx_slots = &mut self.fx_slots;
        let fx_cfg_slots = &self.console.fx_rack.slots;
        let fx_in_pk = &mut self.fx_block_in_peak;
        let fx_out_pk = &mut self.fx_block_out_peak;
        let fx_gr = &mut self.fx_block_gr;
        let fx_band_gr = &mut self.fx_block_band_gr;
        let sr = self.sample_rate;
        let dyn_on = dyn_cfg.on;

        for s in 0..BLOCK_SIZE {
            let mut x = bus_buf[s];
            if let Some((fx_idx, side)) = insert_pre {
                let slot = &fx_cfg_slots[fx_idx];
                let proc_fx = &mut fx_slots[fx_idx];
                let ix = proc_fx.process_mono_side(side, x, slot, sr);
                record_fx_peak_mono(
                    fx_idx,
                    side,
                    x,
                    ix,
                    proc_fx,
                    fx_in_pk,
                    fx_out_pk,
                    fx_gr,
                    fx_band_gr,
                );
                x = ix;
            }
            if eq_on {
                for band in 0..6 {
                    x = dsp.eq[band].process(x);
                }
            }
            let mut cx = if dyn_on {
                let (c, gr) = dsp.comp.process(x, x, &dyn_cfg, sr);
                gr_pk = gr_pk.max(gr);
                c
            } else {
                x
            };
            if let Some((fx_idx, side)) = insert_post {
                let slot = &fx_cfg_slots[fx_idx];
                let proc_fx = &mut fx_slots[fx_idx];
                let ix = proc_fx.process_mono_side(side, cx, slot, sr);
                record_fx_peak_mono(
                    fx_idx,
                    side,
                    cx,
                    ix,
                    proc_fx,
                    fx_in_pk,
                    fx_out_pk,
                    fx_gr,
                    fx_band_gr,
                );
                cx = ix;
            }
            bus_pre_buf[s] = cx;

            let post = cx * post_gain;
            bus_buf[s] = post;
            pk = pk.max(post.abs());

            if is_rta_selected {
                rta.push_sample(cx, sr);
            }

            if main_st {
                if lcr_mode {
                    main_l_buf[s] += post * lcr_l;
                    main_mc_buf[s] += post * lcr_c;
                    main_r_buf[s] += post * lcr_r;
                } else {
                    main_l_buf[s] += post * pan_l;
                    main_r_buf[s] += post * pan_r;
                }
            }
            if main_mono && !lcr_mode {
                main_mc_buf[s] += post;
            }
            if solo || dca_soloed {
                let use_pfl = if solo { solo_pfl } else { !dca_afl };
                let solo_sig = if use_pfl { cx } else { post };
                solo_l_buf[s] += solo_sig;
                solo_r_buf[s] += solo_sig;
            }

            for ms in &mtx_sends[..num_mtx] {
                let sig = if ms.pre_fader { cx } else { post };
                matrix_buf[ms.mtx_idx][s] += sig * ms.gain;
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
    fn output_source_is_silent(&self, src: OutputSource) -> bool {
        match src {
            OutputSource::Off => true,
            OutputSource::MixBus(b) if b < 16 => self.bus_silent_blocks[b] >= 8,
            OutputSource::Matrix(m) if m < 6 => self.matrix_silent_blocks[m] >= 8,
            OutputSource::DirectOut(c) if c < 32 => self.ch_silent_blocks[c] >= 8,
            _ => false,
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
    fn resolve_out_block_sample(&self, src: OutputBlockSource, offset: usize, s: usize) -> f32 {
        match src {
            OutputBlockSource::Out1_8 => self.out16_buf[offset][s],
            OutputBlockSource::Out9_16 => self.out16_buf[8 + offset][s],
            OutputBlockSource::P16_1_8 => self.p16_buf[offset][s],
            OutputBlockSource::P16_9_16 => self.p16_buf[8 + offset][s],
            OutputBlockSource::Local1_8 => self.direct_local_sample(offset, s),
            OutputBlockSource::Local9_16 => self.direct_local_sample(8 + offset, s),
            OutputBlockSource::Card1_8 => self.direct_card_sample(offset, s),
            OutputBlockSource::Card9_16 => self.direct_card_sample(8 + offset, s),
            OutputBlockSource::Card17_24 => self.direct_card_sample(16 + offset, s),
            OutputBlockSource::Card25_32 => self.direct_card_sample(24 + offset, s),
            OutputBlockSource::Aux1_6Mon => {
                if offset < 6 {
                    self.aux_out_buf[offset][s]
                } else if offset == 6 {
                    self.solo_l_buf[s]
                } else {
                    self.solo_r_buf[s]
                }
            }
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

    #[inline]
    fn resolve_override_sample(&self, src: ChannelSource, s: usize) -> f32 {
        match src {
            ChannelSource::BlockDefault | ChannelSource::Off => 0.0,
            ChannelSource::LocalIn(i) if i < 16 => self.direct_local_sample(i, s),
            ChannelSource::CardIn(i) if i < 32 => self.direct_card_sample(i, s),
            ChannelSource::AuxIn(i) if i < 6 => match self.aux_in_stem[i] {
                Some(st) => self.stage_stems[st][s],
                None => 0.0,
            },
            ChannelSource::MixBus(b) if b < 16 => self.prev_bus_buf[b][s],
            ChannelSource::FxReturn(fx, false) if fx < 4 => self.fx_rtn_l[fx][s],
            ChannelSource::FxReturn(fx, true) if fx < 4 => self.fx_rtn_r[fx][s],
            _ => 0.0,
        }
    }
}

#[inline]
fn active_insert(
    ins: &InsertConfig,
    slots: &[x32_core::FxSlot; 8],
) -> Option<((usize, InsertSide), bool)> {
    if ins.on && ins.fx_slot < 8 && slots[ins.fx_slot].insert_mode {
        Some(((ins.fx_slot, ins.side), ins.post_eq))
    } else {
        None
    }
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn record_fx_peak_mono(
    fx_idx: usize,
    side: InsertSide,
    in_x: f32,
    out_x: f32,
    proc_fx: &FxSlotProcessor,
    in_peak: &mut [[f32; 2]; 8],
    out_peak: &mut [[f32; 2]; 8],
    gr: &mut [f32; 8],
    band_gr: &mut [[f32; 5]; 8],
) {
    match side {
        InsertSide::LeftA => {
            in_peak[fx_idx][0] = in_peak[fx_idx][0].max(in_x.abs());
            out_peak[fx_idx][0] = out_peak[fx_idx][0].max(out_x.abs());
        }
        InsertSide::RightB => {
            in_peak[fx_idx][1] = in_peak[fx_idx][1].max(in_x.abs());
            out_peak[fx_idx][1] = out_peak[fx_idx][1].max(out_x.abs());
        }
        InsertSide::Stereo => {
            in_peak[fx_idx][0] = in_peak[fx_idx][0].max(in_x.abs());
            in_peak[fx_idx][1] = in_peak[fx_idx][1].max(in_x.abs());
            out_peak[fx_idx][0] = out_peak[fx_idx][0].max(out_x.abs());
            out_peak[fx_idx][1] = out_peak[fx_idx][1].max(out_x.abs());
        }
    }
    gr[fx_idx] = gr[fx_idx].max(proc_fx.last_gr_db);
    for b in 0..5 {
        band_gr[fx_idx][b] = band_gr[fx_idx][b].max(proc_fx.last_band_gr_db[b]);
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
