use std::ffi::{c_char, c_int, c_void, CString};
use std::ptr;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::thread::{self, JoinHandle};

use crossbeam_channel::{bounded, Receiver, Sender};
use libloading::{Library, Symbol};
use x32_dsp::{BLOCK_SIZE, SAMPLE_RATE};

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

type PaSimpleReadFn =
    unsafe extern "C" fn(s: *mut c_void, data: *mut c_void, bytes: usize, error: *mut c_int) -> c_int;
type PaSimpleFreeFn = unsafe extern "C" fn(s: *mut c_void);

struct PaRecordHandle(*mut c_void);
unsafe impl Send for PaRecordHandle {}

/// Captures live stereo microphone / audio-interface input via PipeWire/PulseAudio (`PA_STREAM_RECORD`)
/// and streams 128-sample blocks lock-free to `TransportAudioProvider`.
pub struct LiveInputController {
    active: Arc<AtomicBool>,
    status: Arc<Mutex<String>>,
    tx: Sender<([f32; BLOCK_SIZE], [f32; BLOCK_SIZE])>,
    join: Option<JoinHandle<()>>,
}

impl LiveInputController {
    pub fn new() -> (Self, Receiver<([f32; BLOCK_SIZE], [f32; BLOCK_SIZE])>) {
        let (tx, rx) = bounded(16);
        let ctrl = Self {
            active: Arc::new(AtomicBool::new(false)),
            status: Arc::new(Mutex::new("Ausgeschaltet".to_string())),
            tx,
            join: None,
        };
        (ctrl, rx)
    }

    pub fn is_active(&self) -> bool {
        self.active.load(Ordering::Relaxed)
    }

    pub fn status_text(&self) -> String {
        self.status
            .lock()
            .map(|s| s.clone())
            .unwrap_or_else(|_| "Status unbekannt".to_string())
    }

    pub fn start(&mut self) -> Result<(), String> {
        if self.is_active() {
            return Ok(());
        }

        let lib = unsafe { Library::new("libpulse-simple.so.0") }
            .map_err(|e| format!("libpulse-simple.so.0 nicht gefunden: {e}"))?;
        let lib = Arc::new(lib);

        let pa_new: Symbol<PaSimpleNewFn> = unsafe { lib.get(b"pa_simple_new\0") }
            .map_err(|e| format!("Symbol pa_simple_new fehlt: {e}"))?;

        let app_name = CString::new("X32 Compact Emulator").unwrap();
        let stream_name = CString::new("X32 Live Mic/Line In").unwrap();
        let ss = PaSampleSpec {
            format: 5, // PA_SAMPLE_FLOAT32LE
            rate: SAMPLE_RATE as u32,
            channels: 2,
        };
        let bytes_per_block = (BLOCK_SIZE * 8) as u32;
        let attr = PaBufferAttr {
            maxlength: bytes_per_block * 8,
            tlength: u32::MAX,
            prebuf: u32::MAX,
            minreq: u32::MAX,
            fragsize: bytes_per_block * 2,
        };

        let mut err: c_int = 0;
        let pa_ptr = unsafe {
            pa_new(
                ptr::null(),
                app_name.as_ptr(),
                2, // PA_STREAM_RECORD
                ptr::null(),
                stream_name.as_ptr(),
                &ss,
                ptr::null(),
                &attr,
                &mut err,
            )
        };
        if pa_ptr.is_null() {
            let msg = format!("Mikrofon-Stream konnte nicht geöffnet werden (Fehler {err})");
            if let Ok(mut s) = self.status.lock() {
                *s = msg.clone();
            }
            return Err(msg);
        }

        self.active.store(true, Ordering::Relaxed);
        if let Ok(mut s) = self.status.lock() {
            *s = "Aktiv (48 kHz Stereo PipeWire/PulseAudio)".to_string();
        }

        let active = Arc::clone(&self.active);
        let status = Arc::clone(&self.status);
        let tx = self.tx.clone();
        let handle = PaRecordHandle(pa_ptr);

        let join = thread::Builder::new()
            .name("x32-live-input".to_string())
            .spawn(move || {
                let pa_handle = handle;
                let pa_read: Result<Symbol<PaSimpleReadFn>, _> =
                    unsafe { lib.get(b"pa_simple_read\0") };
                let pa_free: Result<Symbol<PaSimpleFreeFn>, _> =
                    unsafe { lib.get(b"pa_simple_free\0") };

                if let (Ok(read_fn), Ok(free_fn)) = (pa_read, pa_free) {
                    let mut interleaved = [0.0_f32; BLOCK_SIZE * 2];
                    let mut left = [0.0_f32; BLOCK_SIZE];
                    let mut right = [0.0_f32; BLOCK_SIZE];
                    while active.load(Ordering::Relaxed) {
                        let mut read_err: c_int = 0;
                        let rc = unsafe {
                            read_fn(
                                pa_handle.0,
                                interleaved.as_mut_ptr() as *mut c_void,
                                std::mem::size_of_val(&interleaved),
                                &mut read_err,
                            )
                        };
                        if rc < 0 {
                            if let Ok(mut s) = status.lock() {
                                *s = format!("Aufnahme beendet (Fehler {read_err})");
                            }
                            break;
                        }
                        for i in 0..BLOCK_SIZE {
                            left[i] = interleaved[i * 2];
                            right[i] = interleaved[i * 2 + 1];
                        }
                        let _ = tx.try_send((left, right));
                    }
                    unsafe {
                        free_fn(pa_handle.0);
                    }
                }
                active.store(false, Ordering::Relaxed);
            })
            .map_err(|e| format!("Live-Input-Thread Fehler: {e}"))?;

        self.join = Some(join);
        Ok(())
    }

    pub fn stop(&mut self) {
        self.active.store(false, Ordering::Relaxed);
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
        if let Ok(mut s) = self.status.lock() {
            *s = "Ausgeschaltet".to_string();
        }
    }
}

impl Drop for LiveInputController {
    fn drop(&mut self) {
        self.stop();
    }
}
