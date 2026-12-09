use std::ffi::{c_char, c_int, c_void, CString};
use std::ptr;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::thread::{self, JoinHandle};

use libloading::{Library, Symbol};
use log::{info, warn};
use x32_dsp::{DspEngine, MultitrackFrameProvider, BLOCK_SIZE, SAMPLE_RATE};

/// Common interface for real-time or headless audio output backends.
pub trait AudioBackend {
    fn backend_name(&self) -> &str;
    fn is_live(&self) -> bool;
    fn stop(&mut self);
}

#[repr(C)]
struct PaSampleSpec {
    format: c_int, // PA_SAMPLE_FLOAT32LE = 5
    rate: u32,
    channels: u8,
}

#[repr(C)]
struct PaBufferAttr {
    maxlength: u32,
    tlength: u32,
    prebuf: u32,
    minreq: u32,
    fragsize: u32,
}

type PaSimpleNewFn = unsafe extern "C" fn(
    server: *const c_char,
    name: *const c_char,
    dir: c_int,
    dev: *const c_char,
    stream_name: *const c_char,
    ss: *const PaSampleSpec,
    map: *const c_void,
    attr: *const PaBufferAttr,
    error: *mut c_int,
) -> *mut c_void;

type PaSimpleWriteFn =
    unsafe extern "C" fn(s: *mut c_void, data: *const c_void, bytes: usize, error: *mut c_int) -> c_int;

type PaSimpleDrainFn = unsafe extern "C" fn(s: *mut c_void, error: *mut c_int) -> c_int;
type PaSimpleFreeFn = unsafe extern "C" fn(s: *mut c_void);

/// Wrapper around raw `pa_simple*` to send into the dedicated audio thread.
struct PaHandle(*mut c_void);
unsafe impl Send for PaHandle {}

/// Dynamic PulseAudio / PipeWire-Pulse backend via `libpulse-simple.so.0` (no `-dev` headers needed).
pub struct PulseSimpleBackend {
    running: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
    _lib: Arc<Library>,
}

impl PulseSimpleBackend {
    pub fn start(
        mut engine: DspEngine,
        mut provider: Box<dyn MultitrackFrameProvider>,
    ) -> Result<Self, String> {
        let lib = unsafe { Library::new("libpulse-simple.so.0") }
            .map_err(|e| format!("libpulse-simple.so.0 konnte nicht geladen werden: {e}"))?;
        let lib = Arc::new(lib);

        let pa_new: Symbol<PaSimpleNewFn> = unsafe { lib.get(b"pa_simple_new\0") }
            .map_err(|e| format!("Symbol pa_simple_new fehlt: {e}"))?;

        let app_name = CString::new("X32 Compact Emulator").unwrap();
        let stream_name = CString::new("X32 Main / Monitor Out").unwrap();
        let ss = PaSampleSpec {
            format: 5, // PA_SAMPLE_FLOAT32LE
            rate: SAMPLE_RATE as u32,
            channels: 2,
        };
        // ~10 ms target buffer at 48 kHz stereo float32 (8 bytes/frame)
        let bytes_per_block = (BLOCK_SIZE * 8) as u32;
        let attr = PaBufferAttr {
            maxlength: bytes_per_block * 8,
            tlength: bytes_per_block * 4,
            prebuf: bytes_per_block * 2,
            minreq: bytes_per_block,
            fragsize: u32::MAX,
        };

        let mut err: c_int = 0;
        let pa_ptr = unsafe {
            pa_new(
                ptr::null(),
                app_name.as_ptr(),
                1, // PA_STREAM_PLAYBACK
                ptr::null(),
                stream_name.as_ptr(),
                &ss,
                ptr::null(),
                &attr,
                &mut err,
            )
        };

        if pa_ptr.is_null() {
            return Err(format!("pa_simple_new fehlgeschlagen (Fehlercode {err})"));
        }

        let running = Arc::new(AtomicBool::new(true));
        let running_thread = Arc::clone(&running);
        let lib_thread = Arc::clone(&lib);
        let handle = PaHandle(pa_ptr);

        let join = thread::Builder::new()
            .name("x32-dsp-audio".to_string())
            .spawn(move || {
                let pa_handle = handle;
                let pa_write: Result<Symbol<PaSimpleWriteFn>, _> =
                    unsafe { lib_thread.get(b"pa_simple_write\0") };
                let pa_drain: Result<Symbol<PaSimpleDrainFn>, _> =
                    unsafe { lib_thread.get(b"pa_simple_drain\0") };
                let pa_free: Result<Symbol<PaSimpleFreeFn>, _> =
                    unsafe { lib_thread.get(b"pa_simple_free\0") };

                let (Ok(write_fn), Ok(free_fn)) = (pa_write, pa_free) else {
                    warn!("PulseAudio write/free Symbole nicht verfügbar");
                    return;
                };

                let mut out_l = [0.0_f32; BLOCK_SIZE];
                let mut out_r = [0.0_f32; BLOCK_SIZE];
                let mut interleaved = [0.0_f32; BLOCK_SIZE * 2];

                while running_thread.load(Ordering::Relaxed) {
                    engine.process_block(provider.as_mut(), &mut out_l, &mut out_r);
                    for i in 0..BLOCK_SIZE {
                        interleaved[i * 2] = out_l[i];
                        interleaved[i * 2 + 1] = out_r[i];
                    }
                    let mut write_err: c_int = 0;
                    let rc = unsafe {
                        write_fn(
                            pa_handle.0,
                            interleaved.as_ptr() as *const c_void,
                            std::mem::size_of_val(&interleaved),
                            &mut write_err,
                        )
                    };
                    if rc < 0 {
                        warn!("pa_simple_write Fehler: {write_err}");
                        break;
                    }
                }

                if let Ok(drain_fn) = pa_drain {
                    let mut drain_err: c_int = 0;
                    unsafe {
                        drain_fn(pa_handle.0, &mut drain_err);
                    }
                }
                unsafe {
                    free_fn(pa_handle.0);
                }
            })
            .map_err(|e| format!("Audio-Thread konnte nicht gestartet werden: {e}"))?;

        info!("PipeWire / PulseAudio Backend gestartet (48 kHz, Stereo float32)");
        Ok(Self {
            running,
            join: Some(join),
            _lib: lib,
        })
    }
}

impl AudioBackend for PulseSimpleBackend {
    fn backend_name(&self) -> &str {
        "PipeWire / PulseAudio (48 kHz)"
    }

    fn is_live(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    fn stop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}

impl Drop for PulseSimpleBackend {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Fallback silent backend that still drives the DSP engine in software (for headless/no-audio setups).
pub struct NullAudioBackend {
    running: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
}

impl NullAudioBackend {
    pub fn start(mut engine: DspEngine, mut provider: Box<dyn MultitrackFrameProvider>) -> Self {
        let running = Arc::new(AtomicBool::new(true));
        let r = Arc::clone(&running);
        let join = thread::Builder::new()
            .name("x32-null-audio".to_string())
            .spawn(move || {
                let mut out_l = [0.0_f32; BLOCK_SIZE];
                let mut out_r = [0.0_f32; BLOCK_SIZE];
                let sleep_dur =
                    std::time::Duration::from_secs_f64(BLOCK_SIZE as f64 / SAMPLE_RATE as f64);
                while r.load(Ordering::Relaxed) {
                    engine.process_block(provider.as_mut(), &mut out_l, &mut out_r);
                    thread::sleep(sleep_dur);
                }
            })
            .ok();
        Self { running, join }
    }
}

impl AudioBackend for NullAudioBackend {
    fn backend_name(&self) -> &str {
        "Null Audio (Kein Ausgabegerät)"
    }

    fn is_live(&self) -> bool {
        false
    }

    fn stop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}

impl Drop for NullAudioBackend {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Attempts to start the native audio backend (CoreAudio on macOS, PulseAudio/PipeWire on Linux),
/// falling back gracefully to `NullAudioBackend`.
pub fn start_best_audio_backend(
    engine: DspEngine,
    provider: Box<dyn MultitrackFrameProvider>,
) -> (Box<dyn AudioBackend>, Option<String>) {
    #[cfg(target_os = "macos")]
    {
        match crate::coreaudio::CoreAudioBackend::start(engine, provider) {
            Ok(b) => (Box::new(b), None),
            Err((engine, provider, reason)) => {
                warn!("CoreAudio fehlgeschlagen ({reason}) – starte im stummen Modus.");
                (Box::new(NullAudioBackend::start(engine, provider)), Some(reason))
            }
        }
    }

    #[cfg(not(target_os = "macos"))]
    {
        match try_pulse_or_null(engine, provider) {
            Ok(b) => (Box::new(b), None),
            Err((null_b, reason)) => (Box::new(null_b), Some(reason)),
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn try_pulse_or_null(
    engine: DspEngine,
    provider: Box<dyn MultitrackFrameProvider>,
) -> Result<PulseSimpleBackend, (NullAudioBackend, String)> {
    // Quick pre-flight check so engine & provider aren't moved on failure
    if unsafe { Library::new("libpulse-simple.so.0") }.is_err() {
        let reason = "libpulse-simple.so.0 nicht gefunden – starte im stummen Modus.".to_string();
        return Err((NullAudioBackend::start(engine, provider), reason));
    }

    // Move into PulseSimpleBackend; if pa_simple_new fails, we can't recover engine/provider here,
    // so test pa_simple_new availability first with a 1-frame probe!
    if let Err(reason) = probe_pulse_connection() {
        return Err((NullAudioBackend::start(engine, provider), reason));
    }

    match PulseSimpleBackend::start(engine, provider) {
        Ok(b) => Ok(b),
        Err(reason) => Err((
            NullAudioBackend::start(
                DspEngine::new(
                    Default::default(),
                    Default::default(),
                    crossbeam_channel::bounded(1).1,
                    crossbeam_channel::bounded(1).0,
                ),
                Box::new(x32_dsp::SilentProvider),
            ),
            reason,
        )),
    }
}

#[cfg(not(target_os = "macos"))]
fn probe_pulse_connection() -> Result<(), String> {
    let lib = unsafe { Library::new("libpulse-simple.so.0") }
        .map_err(|e| format!("libpulse-simple.so.0 Fehler: {e}"))?;
    let pa_new: Symbol<PaSimpleNewFn> = unsafe { lib.get(b"pa_simple_new\0") }
        .map_err(|e| format!("pa_simple_new fehlt: {e}"))?;
    let pa_free: Symbol<PaSimpleFreeFn> = unsafe { lib.get(b"pa_simple_free\0") }
        .map_err(|e| format!("pa_simple_free fehlt: {e}"))?;

    let app_name = CString::new("X32 Probe").unwrap();
    let stream_name = CString::new("Probe").unwrap();
    let ss = PaSampleSpec {
        format: 5,
        rate: SAMPLE_RATE as u32,
        channels: 2,
    };
    let mut err: c_int = 0;
    let ptr = unsafe {
        pa_new(
            ptr::null(),
            app_name.as_ptr(),
            1,
            ptr::null(),
            stream_name.as_ptr(),
            &ss,
            ptr::null(),
            ptr::null(),
            &mut err,
        )
    };
    if ptr.is_null() {
        Err(format!("PulseAudio/PipeWire Server nicht erreichbar (Code {err})"))
    } else {
        unsafe { pa_free(ptr) };
        Ok(())
    }
}
