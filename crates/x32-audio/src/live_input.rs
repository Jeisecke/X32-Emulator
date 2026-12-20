use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use crossbeam_channel::{bounded, Receiver, Sender};
use x32_core::{db_to_linear, linear_to_db};
use x32_dsp::{LiveInputHook, BLOCK_SIZE};

const LIVE_IN_QUEUE_BLOCKS: usize = 128;

struct LiveAudioInputInner {
    tx: Sender<([f32; BLOCK_SIZE], [f32; BLOCK_SIZE])>,
    rx: Receiver<([f32; BLOCK_SIZE], [f32; BLOCK_SIZE])>,
    running: AtomicBool,
    gain_db_bits: AtomicU32,
    peak_l_bits: AtomicU32,
    peak_r_bits: AtomicU32,
    status: Mutex<String>,
    #[cfg(target_os = "macos")]
    mac_unit: Mutex<Option<MacInputUnit>>,
    #[cfg(target_os = "linux")]
    stop_flag: Arc<AtomicBool>,
}

/// Lock-free hardware microphone / audio-interface live input feeding `JackId::LiveAudioIn(0..2)`.
#[derive(Clone)]
pub struct LiveAudioInput {
    inner: Arc<LiveAudioInputInner>,
}

impl Default for LiveAudioInput {
    fn default() -> Self {
        Self::new()
    }
}

impl LiveAudioInput {
    pub fn new() -> Self {
        let (tx, rx) = bounded(LIVE_IN_QUEUE_BLOCKS);
        Self {
            inner: Arc::new(LiveAudioInputInner {
                tx,
                rx,
                running: AtomicBool::new(false),
                gain_db_bits: AtomicU32::new(0.0_f32.to_bits()),
                peak_l_bits: AtomicU32::new(0.0_f32.to_bits()),
                peak_r_bits: AtomicU32::new(0.0_f32.to_bits()),
                status: Mutex::new("Bereit (Inaktiv)".to_string()),
                #[cfg(target_os = "macos")]
                mac_unit: Mutex::new(None),
                #[cfg(target_os = "linux")]
                stop_flag: Arc::new(AtomicBool::new(false)),
            }),
        }
    }

    pub fn audio_hook(&self) -> Box<dyn LiveInputHook> {
        Box::new(LiveAudioInputHook {
            inner: Arc::clone(&self.inner),
        })
    }

    pub fn is_running(&self) -> bool {
        self.inner.running.load(Ordering::Acquire)
    }

    pub fn gain_db(&self) -> f32 {
        f32::from_bits(self.inner.gain_db_bits.load(Ordering::Relaxed))
    }

    pub fn set_gain_db(&self, db: f32) {
        self.inner
            .gain_db_bits
            .store(db.clamp(-24.0, 24.0).to_bits(), Ordering::Relaxed);
    }

    pub fn level_db(&self) -> [f32; 2] {
        let l = f32::from_bits(self.inner.peak_l_bits.load(Ordering::Relaxed));
        let r = f32::from_bits(self.inner.peak_r_bits.load(Ordering::Relaxed));
        [linear_to_db(l), linear_to_db(r)]
    }

    pub fn status(&self) -> String {
        self.inner
            .status
            .lock()
            .map(|s| s.clone())
            .unwrap_or_default()
    }

    fn set_status(&self, msg: impl Into<String>) {
        if let Ok(mut s) = self.inner.status.lock() {
            *s = msg.into();
        }
    }

    /// Injects a stereo block directly into the live input queue (useful for tests & diagnostics).
    pub fn push_test_block(&self, l: [f32; BLOCK_SIZE], r: [f32; BLOCK_SIZE]) {
        self.inner.running.store(true, Ordering::Release);
        let _ = self.inner.tx.try_send((l, r));
    }

    /// Starts capturing live audio from the OS default microphone / audio interface.
    pub fn start(&self) -> Result<(), String> {
        if self.is_running() {
            return Ok(());
        }
        while self.inner.rx.try_recv().is_ok() {}

        #[cfg(target_os = "macos")]
        {
            match start_macos_input(Arc::clone(&self.inner)) {
                Ok(unit) => {
                    if let Ok(mut guard) = self.inner.mac_unit.lock() {
                        *guard = Some(unit);
                    }
                    self.inner.running.store(true, Ordering::Release);
                    self.set_status("Aktiv (CoreAudio Input)");
                    Ok(())
                }
                Err(e) => {
                    self.set_status(format!("Fehler: {e}"));
                    Err(e)
                }
            }
        }

        #[cfg(target_os = "linux")]
        {
            self.inner.stop_flag.store(false, Ordering::Release);
            match start_linux_pulse_input(Arc::clone(&self.inner)) {
                Ok(()) => {
                    self.inner.running.store(true, Ordering::Release);
                    self.set_status("Aktiv (PulseAudio Input)");
                    Ok(())
                }
                Err(e) => {
                    self.set_status(format!("Fehler: {e}"));
                    Err(e)
                }
            }
        }

        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        {
            let msg = "Live-Audio-Input auf diesem OS nicht unterstützt.".to_string();
            self.set_status(msg.clone());
            Err(msg)
        }
    }

    pub fn stop(&self) {
        self.inner.running.store(false, Ordering::Release);
        #[cfg(target_os = "macos")]
        {
            if let Ok(mut guard) = self.inner.mac_unit.lock() {
                if let Some(unit) = guard.take() {
                    stop_macos_input(unit);
                }
            }
        }
        #[cfg(target_os = "linux")]
        {
            self.inner.stop_flag.store(true, Ordering::Release);
        }
        self.inner
            .peak_l_bits
            .store(0.0_f32.to_bits(), Ordering::Relaxed);
        self.inner
            .peak_r_bits
            .store(0.0_f32.to_bits(), Ordering::Relaxed);
        self.set_status("Gestoppt");
    }
}

struct LiveAudioInputHook {
    inner: Arc<LiveAudioInputInner>,
}

impl LiveInputHook for LiveAudioInputHook {
    fn fill_live_input(&mut self, l: &mut [f32; BLOCK_SIZE], r: &mut [f32; BLOCK_SIZE]) -> bool {
        if !self.inner.running.load(Ordering::Acquire) {
            return false;
        }
        let Ok((in_l, in_r)) = self.inner.rx.try_recv() else {
            return false;
        };
        let gain = db_to_linear(f32::from_bits(
            self.inner.gain_db_bits.load(Ordering::Relaxed),
        ));
        let mut pk_l = 0.0_f32;
        let mut pk_r = 0.0_f32;
        for i in 0..BLOCK_SIZE {
            let sl = in_l[i] * gain;
            let sr = in_r[i] * gain;
            l[i] = sl;
            r[i] = sr;
            pk_l = pk_l.max(sl.abs());
            pk_r = pk_r.max(sr.abs());
        }
        self.inner
            .peak_l_bits
            .store(pk_l.to_bits(), Ordering::Relaxed);
        self.inner
            .peak_r_bits
            .store(pk_r.to_bits(), Ordering::Relaxed);
        true
    }
}

// =========================================================================
// macOS CoreAudio HAL Input AudioUnit (zero external crates)
// =========================================================================
#[cfg(target_os = "macos")]
mod mac_in {
    use super::*;
    use std::ffi::c_void;
    use std::mem::size_of;
    use std::ptr;

    type OSStatus = i32;
    type OSType = u32;
    type AudioObjectID = u32;
    type AudioUnit = *mut c_void;
    type AudioComponent = *mut c_void;

    const NO_ERR: OSStatus = 0;
    const K_AUDIO_UNIT_TYPE_OUTPUT: OSType = u32::from_be_bytes(*b"auou");
    const K_AUDIO_UNIT_SUB_TYPE_HAL_OUTPUT: OSType = u32::from_be_bytes(*b"ahal");
    const K_AUDIO_UNIT_MANUFACTURER_APPLE: OSType = u32::from_be_bytes(*b"appl");
    const K_AUDIO_OUTPUT_UNIT_PROP_ENABLE_IO: u32 = 2003;
    const K_AUDIO_OUTPUT_UNIT_PROP_CURRENT_DEVICE: u32 = 2000;
    const K_AUDIO_OUTPUT_UNIT_PROP_SET_INPUT_CALLBACK: u32 = 2005;
    const K_AUDIO_UNIT_PROP_STREAM_FORMAT: u32 = 8;
    const K_AUDIO_UNIT_SCOPE_INPUT: u32 = 1;
    const K_AUDIO_UNIT_SCOPE_OUTPUT: u32 = 2;
    const K_AUDIO_FORMAT_LINEAR_PCM: u32 = u32::from_be_bytes(*b"lpcm");
    const K_AUDIO_FORMAT_FLAG_IS_FLOAT: u32 = 1 << 0;
    const K_AUDIO_FORMAT_FLAG_IS_PACKED: u32 = 1 << 3;
    const K_AUDIO_HARDWARE_PROP_DEFAULT_INPUT_DEVICE: u32 = u32::from_be_bytes(*b"dIn ");
    const K_AUDIO_OBJECT_PROP_SCOPE_GLOBAL: u32 = u32::from_be_bytes(*b"glob");
    const K_AUDIO_OBJECT_SYSTEM_OBJECT: AudioObjectID = 1;

    #[repr(C)]
    struct AudioComponentDescription {
        component_type: OSType,
        component_sub_type: OSType,
        component_manufacturer: OSType,
        component_flags: u32,
        component_flags_mask: u32,
    }

    #[repr(C)]
    struct AudioObjectPropertyAddress {
        m_selector: u32,
        m_scope: u32,
        m_element: u32,
    }

    #[repr(C)]
    struct AudioStreamBasicDescription {
        m_sample_rate: f64,
        m_format_id: u32,
        m_format_flags: u32,
        m_bytes_per_packet: u32,
        m_frames_per_packet: u32,
        m_bytes_per_frame: u32,
        m_channels_per_frame: u32,
        m_bits_per_channel: u32,
        m_reserved: u32,
    }

    #[repr(C)]
    struct AudioBuffer {
        m_number_channels: u32,
        m_data_byte_size: u32,
        m_data: *mut c_void,
    }

    #[repr(C)]
    struct AudioBufferList {
        m_number_buffers: u32,
        m_buffers: [AudioBuffer; 1],
    }

    type InputCallback = unsafe extern "C" fn(
        in_ref_con: *mut c_void,
        io_action_flags: *mut u32,
        in_time_stamp: *const c_void,
        in_bus_number: u32,
        in_number_frames: u32,
        io_data: *mut AudioBufferList,
    ) -> OSStatus;

    #[repr(C)]
    struct AURenderCallbackStruct {
        input_proc: Option<InputCallback>,
        input_proc_ref_con: *mut c_void,
    }

    #[link(name = "AudioToolbox", kind = "framework")]
    extern "C" {
        fn AudioComponentFindNext(in_comp: AudioComponent, in_desc: *const AudioComponentDescription) -> AudioComponent;
        fn AudioComponentInstanceNew(in_comp: AudioComponent, out_inst: *mut AudioUnit) -> OSStatus;
        fn AudioComponentInstanceDispose(in_inst: AudioUnit) -> OSStatus;
        fn AudioUnitSetProperty(unit: AudioUnit, id: u32, scope: u32, elem: u32, data: *const c_void, size: u32) -> OSStatus;
        fn AudioUnitGetProperty(unit: AudioUnit, id: u32, scope: u32, elem: u32, data: *mut c_void, size: *mut u32) -> OSStatus;
        fn AudioUnitInitialize(unit: AudioUnit) -> OSStatus;
        fn AudioUnitUninitialize(unit: AudioUnit) -> OSStatus;
        fn AudioOutputUnitStart(unit: AudioUnit) -> OSStatus;
        fn AudioOutputUnitStop(unit: AudioUnit) -> OSStatus;
        fn AudioUnitRender(
            unit: AudioUnit,
            flags: *mut u32,
            ts: *const c_void,
            bus: u32,
            frames: u32,
            data: *mut AudioBufferList,
        ) -> OSStatus;
    }

    #[link(name = "CoreAudio", kind = "framework")]
    extern "C" {
        fn AudioObjectGetPropertyData(
            obj: AudioObjectID,
            addr: *const AudioObjectPropertyAddress,
            qual_size: u32,
            qual_data: *const c_void,
            data_size: *mut u32,
            out_data: *mut c_void,
        ) -> OSStatus;
    }

    struct CaptureCtx {
        unit: AudioUnit,
        tx: Sender<([f32; BLOCK_SIZE], [f32; BLOCK_SIZE])>,
        scratch: Vec<f32>,
        cur_l: [f32; BLOCK_SIZE],
        cur_r: [f32; BLOCK_SIZE],
        pos: usize,
        channels: usize,
    }

    pub struct MacInputUnit {
        unit: AudioUnit,
        ctx_ptr: *mut CaptureCtx,
    }

    unsafe impl Send for MacInputUnit {}

    unsafe extern "C" fn input_cb(
        in_ref_con: *mut c_void,
        io_action_flags: *mut u32,
        in_time_stamp: *const c_void,
        in_bus_number: u32,
        in_number_frames: u32,
        _io_data: *mut AudioBufferList,
    ) -> OSStatus {
        if in_ref_con.is_null() {
            return -1;
        }
        let ctx = &mut *(in_ref_con as *mut CaptureCtx);
        let frames = in_number_frames as usize;
        let chs = ctx.channels.max(1);
        let needed = frames * chs;
        if ctx.scratch.len() < needed {
            ctx.scratch.resize(needed, 0.0);
        }
        let mut abl = AudioBufferList {
            m_number_buffers: 1,
            m_buffers: [AudioBuffer {
                m_number_channels: chs as u32,
                m_data_byte_size: (needed * size_of::<f32>()) as u32,
                m_data: ctx.scratch.as_mut_ptr() as *mut c_void,
            }],
        };
        let status = AudioUnitRender(
            ctx.unit,
            io_action_flags,
            in_time_stamp,
            in_bus_number,
            in_number_frames,
            &mut abl,
        );
        if status != NO_ERR {
            return status;
        }
        for i in 0..frames {
            let l = ctx.scratch[i * chs];
            let r = if chs > 1 { ctx.scratch[i * chs + 1] } else { l };
            ctx.cur_l[ctx.pos] = l;
            ctx.cur_r[ctx.pos] = r;
            ctx.pos += 1;
            if ctx.pos >= BLOCK_SIZE {
                let _ = ctx.tx.try_send((ctx.cur_l, ctx.cur_r));
                ctx.pos = 0;
            }
        }
        NO_ERR
    }

    pub fn start_macos_input(inner: Arc<LiveAudioInputInner>) -> Result<MacInputUnit, String> {
        unsafe {
            let desc = AudioComponentDescription {
                component_type: K_AUDIO_UNIT_TYPE_OUTPUT,
                component_sub_type: K_AUDIO_UNIT_SUB_TYPE_HAL_OUTPUT,
                component_manufacturer: K_AUDIO_UNIT_MANUFACTURER_APPLE,
                component_flags: 0,
                component_flags_mask: 0,
            };
            let comp = AudioComponentFindNext(ptr::null_mut(), &desc);
            if comp.is_null() {
                return Err("CoreAudio HALOutput Component nicht gefunden".to_string());
            }
            let mut unit: AudioUnit = ptr::null_mut();
            let err = AudioComponentInstanceNew(comp, &mut unit);
            if err != NO_ERR || unit.is_null() {
                return Err(format!("AudioUnit init fehlgeschlagen ({err})"));
            }

            let enable_io: u32 = 1;
            let disable_io: u32 = 0;
            let _ = AudioUnitSetProperty(unit, K_AUDIO_OUTPUT_UNIT_PROP_ENABLE_IO, K_AUDIO_UNIT_SCOPE_INPUT, 1, &enable_io as *const _ as *const c_void, size_of::<u32>() as u32);
            let _ = AudioUnitSetProperty(unit, K_AUDIO_OUTPUT_UNIT_PROP_ENABLE_IO, K_AUDIO_UNIT_SCOPE_OUTPUT, 0, &disable_io as *const _ as *const c_void, size_of::<u32>() as u32);

            let mut dev_id: AudioObjectID = 0;
            let mut dev_size = size_of::<AudioObjectID>() as u32;
            let addr = AudioObjectPropertyAddress {
                m_selector: K_AUDIO_HARDWARE_PROP_DEFAULT_INPUT_DEVICE,
                m_scope: K_AUDIO_OBJECT_PROP_SCOPE_GLOBAL,
                m_element: 0,
            };
            let err = AudioObjectGetPropertyData(K_AUDIO_OBJECT_SYSTEM_OBJECT, &addr, 0, ptr::null(), &mut dev_size, &mut dev_id as *mut _ as *mut c_void);
            if err != NO_ERR || dev_id == 0 {
                let _ = AudioComponentInstanceDispose(unit);
                return Err("Kein Standard-Audio-Eingangsgerät gefunden".to_string());
            }

            let err = AudioUnitSetProperty(unit, K_AUDIO_OUTPUT_UNIT_PROP_CURRENT_DEVICE, K_AUDIO_OBJECT_PROP_SCOPE_GLOBAL, 0, &dev_id as *const _ as *const c_void, size_of::<AudioObjectID>() as u32);
            if err != NO_ERR {
                let _ = AudioComponentInstanceDispose(unit);
                return Err(format!("Eingangsgerät konnte nicht gewählt werden ({err})"));
            }

            let mut hw_fmt = AudioStreamBasicDescription {
                m_sample_rate: 48_000.0,
                m_format_id: 0,
                m_format_flags: 0,
                m_bytes_per_packet: 0,
                m_frames_per_packet: 0,
                m_bytes_per_frame: 0,
                m_channels_per_frame: 0,
                m_bits_per_channel: 0,
                m_reserved: 0,
            };
            let mut fmt_size = size_of::<AudioStreamBasicDescription>() as u32;
            let _ = AudioUnitGetProperty(unit, K_AUDIO_UNIT_PROP_STREAM_FORMAT, K_AUDIO_UNIT_SCOPE_INPUT, 1, &mut hw_fmt as *mut _ as *mut c_void, &mut fmt_size);
            let chs = hw_fmt.m_channels_per_frame.clamp(1, 2);
            let sr = if hw_fmt.m_sample_rate > 8000.0 { hw_fmt.m_sample_rate } else { 48_000.0 };

            let asbd = AudioStreamBasicDescription {
                m_sample_rate: sr,
                m_format_id: K_AUDIO_FORMAT_LINEAR_PCM,
                m_format_flags: K_AUDIO_FORMAT_FLAG_IS_FLOAT | K_AUDIO_FORMAT_FLAG_IS_PACKED,
                m_bytes_per_packet: 4 * chs,
                m_frames_per_packet: 1,
                m_bytes_per_frame: 4 * chs,
                m_channels_per_frame: chs,
                m_bits_per_channel: 32,
                m_reserved: 0,
            };
            let err = AudioUnitSetProperty(unit, K_AUDIO_UNIT_PROP_STREAM_FORMAT, K_AUDIO_UNIT_SCOPE_OUTPUT, 1, &asbd as *const _ as *const c_void, size_of::<AudioStreamBasicDescription>() as u32);
            if err != NO_ERR {
                let _ = AudioComponentInstanceDispose(unit);
                return Err(format!("Input-Stream-Format abgelehnt ({err})"));
            }

            let ctx = Box::new(CaptureCtx {
                unit,
                tx: inner.tx.clone(),
                scratch: vec![0.0; 2048 * chs as usize],
                cur_l: [0.0; BLOCK_SIZE],
                cur_r: [0.0; BLOCK_SIZE],
                pos: 0,
                channels: chs as usize,
            });
            let ctx_ptr = Box::into_raw(ctx);
            let cb_struct = AURenderCallbackStruct {
                input_proc: Some(input_cb),
                input_proc_ref_con: ctx_ptr as *mut c_void,
            };
            let err = AudioUnitSetProperty(unit, K_AUDIO_OUTPUT_UNIT_PROP_SET_INPUT_CALLBACK, K_AUDIO_OBJECT_PROP_SCOPE_GLOBAL, 0, &cb_struct as *const _ as *const c_void, size_of::<AURenderCallbackStruct>() as u32);
            if err != NO_ERR {
                let _ = Box::from_raw(ctx_ptr);
                let _ = AudioComponentInstanceDispose(unit);
                return Err(format!("Input-Callback fehlgeschlagen ({err})"));
            }
            let err = AudioUnitInitialize(unit);
            if err != NO_ERR {
                let _ = Box::from_raw(ctx_ptr);
                let _ = AudioComponentInstanceDispose(unit);
                return Err(format!("AudioUnitInitialize fehlgeschlagen ({err})"));
            }
            let err = AudioOutputUnitStart(unit);
            if err != NO_ERR {
                let _ = AudioUnitUninitialize(unit);
                let _ = Box::from_raw(ctx_ptr);
                let _ = AudioComponentInstanceDispose(unit);
                return Err(format!("AudioOutputUnitStart fehlgeschlagen ({err} – Mikrofonberechtigung prüfen)"));
            }
            Ok(MacInputUnit { unit, ctx_ptr })
        }
    }

    pub fn stop_macos_input(u: MacInputUnit) {
        unsafe {
            let _ = AudioOutputUnitStop(u.unit);
            let _ = AudioUnitUninitialize(u.unit);
            let _ = AudioComponentInstanceDispose(u.unit);
            if !u.ctx_ptr.is_null() {
                let _ = Box::from_raw(u.ctx_ptr);
            }
        }
    }
}

#[cfg(target_os = "macos")]
use mac_in::{start_macos_input, stop_macos_input, MacInputUnit};

// =========================================================================
// Linux PulseAudio / PipeWire Input via libpulse-simple.so.0 (dynamic load)
// =========================================================================
#[cfg(target_os = "linux")]
fn start_linux_pulse_input(inner: Arc<LiveAudioInputInner>) -> Result<(), String> {
    use std::ffi::{c_char, c_int, c_void, CString};
    use std::ptr;

    #[repr(C)]
    struct PaSampleSpec {
        format: c_int,
        rate: u32,
        channels: u8,
    }
    const PA_SAMPLE_FLOAT32LE: c_int = 5;
    const PA_STREAM_RECORD: c_int = 2;

    type PaNewFn = unsafe extern "C" fn(*const c_char, *const c_char, c_int, *const c_char, *const c_char, *const PaSampleSpec, *const c_void, *const c_void, *mut c_int) -> *mut c_void;
    type PaReadFn = unsafe extern "C" fn(*mut c_void, *mut c_void, usize, *mut c_int) -> c_int;
    type PaFreeFn = unsafe extern "C" fn(*mut c_void);

    let lib = unsafe { libloading::Library::new("libpulse-simple.so.0") }
        .map_err(|e| format!("libpulse-simple.so.0 nicht gefunden: {e}"))?;

    let stop_flag = Arc::clone(&inner.stop_flag);
    let tx = inner.tx.clone();
    std::thread::Builder::new()
        .name("x32-live-input".to_string())
        .spawn(move || unsafe {
            let Ok(pa_new) = lib.get::<PaNewFn>(b"pa_simple_new\0") else { return };
            let Ok(pa_read) = lib.get::<PaReadFn>(b"pa_simple_read\0") else { return };
            let Ok(pa_free) = lib.get::<PaFreeFn>(b"pa_simple_free\0") else { return };
            let app = CString::new("X32-Emulator").unwrap();
            let desc = CString::new("X32 Live Input").unwrap();
            let spec = PaSampleSpec {
                format: PA_SAMPLE_FLOAT32LE,
                rate: 48_000,
                channels: 2,
            };
            let mut err: c_int = 0;
            let pa = pa_new(ptr::null(), app.as_ptr(), PA_STREAM_RECORD, ptr::null(), desc.as_ptr(), &spec, ptr::null(), ptr::null(), &mut err);
            if pa.is_null() {
                return;
            }
            let mut inter = [0.0_f32; BLOCK_SIZE * 2];
            let mut l = [0.0_f32; BLOCK_SIZE];
            let mut r = [0.0_f32; BLOCK_SIZE];
            while !stop_flag.load(Ordering::Acquire) {
                if pa_read(pa, inter.as_mut_ptr() as *mut c_void, inter.len() * 4, &mut err) < 0 {
                    break;
                }
                for i in 0..BLOCK_SIZE {
                    l[i] = inter[i * 2];
                    r[i] = inter[i * 2 + 1];
                }
                let _ = tx.try_send((l, r));
            }
            pa_free(pa);
        })
        .map_err(|e| format!("Input-Thread Fehler: {e}"))?;
    Ok(())
}
