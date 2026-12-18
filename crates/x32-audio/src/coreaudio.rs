use std::ffi::c_void;
use std::mem::size_of;
use std::ptr;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

use log::{info, warn};
use x32_dsp::{DspEngine, MultitrackFrameProvider, BLOCK_SIZE, SAMPLE_RATE};

use crate::backend::AudioBackend;

type OSStatus = i32;
type OSType = u32;
type AudioComponent = *mut c_void;
type AudioComponentInstance = *mut c_void;
type AudioUnit = AudioComponentInstance;
type AudioUnitPropertyID = u32;
type AudioUnitScope = u32;
type AudioUnitElement = u32;
type AudioUnitRenderActionFlags = u32;

const NO_ERR: OSStatus = 0;

const K_AUDIO_UNIT_TYPE_OUTPUT: OSType = u32::from_be_bytes(*b"auou");
const K_AUDIO_UNIT_SUB_TYPE_DEFAULT_OUTPUT: OSType = u32::from_be_bytes(*b"def ");
const K_AUDIO_UNIT_MANUFACTURER_APPLE: OSType = u32::from_be_bytes(*b"appl");

const K_AUDIO_UNIT_PROPERTY_STREAM_FORMAT: AudioUnitPropertyID = 8;
const K_AUDIO_UNIT_PROPERTY_SET_RENDER_CALLBACK: AudioUnitPropertyID = 23;
const K_AUDIO_UNIT_SCOPE_INPUT: AudioUnitScope = 1;

const K_AUDIO_FORMAT_LINEAR_PCM: u32 = u32::from_be_bytes(*b"lpcm");
const K_AUDIO_FORMAT_FLAG_IS_FLOAT: u32 = 1 << 0;
const K_AUDIO_FORMAT_FLAG_IS_PACKED: u32 = 1 << 3;
const K_AUDIO_FORMAT_FLAG_IS_NON_INTERLEAVED: u32 = 1 << 5;

#[repr(C)]
struct AudioComponentDescription {
    component_type: OSType,
    component_sub_type: OSType,
    component_manufacturer: OSType,
    component_flags: u32,
    component_flags_mask: u32,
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

type AURenderCallback = unsafe extern "C" fn(
    in_ref_con: *mut c_void,
    io_action_flags: *mut AudioUnitRenderActionFlags,
    in_time_stamp: *const c_void,
    in_bus_number: u32,
    in_number_frames: u32,
    io_data: *mut AudioBufferList,
) -> OSStatus;

#[repr(C)]
struct AURenderCallbackStruct {
    input_proc: Option<AURenderCallback>,
    input_proc_ref_con: *mut c_void,
}

#[link(name = "AudioToolbox", kind = "framework")]
extern "C" {
    fn AudioComponentFindNext(
        in_component: AudioComponent,
        in_desc: *const AudioComponentDescription,
    ) -> AudioComponent;
    fn AudioComponentInstanceNew(
        in_component: AudioComponent,
        out_instance: *mut AudioComponentInstance,
    ) -> OSStatus;
    fn AudioComponentInstanceDispose(in_instance: AudioComponentInstance) -> OSStatus;
    fn AudioUnitSetProperty(
        in_unit: AudioUnit,
        in_id: AudioUnitPropertyID,
        in_scope: AudioUnitScope,
        in_element: AudioUnitElement,
        in_data: *const c_void,
        in_data_size: u32,
    ) -> OSStatus;
    fn AudioUnitInitialize(in_unit: AudioUnit) -> OSStatus;
    fn AudioUnitUninitialize(in_unit: AudioUnit) -> OSStatus;
    fn AudioOutputUnitStart(ci: AudioUnit) -> OSStatus;
    fn AudioOutputUnitStop(ci: AudioUnit) -> OSStatus;
}

struct RenderState {
    engine: DspEngine,
    provider: Box<dyn MultitrackFrameProvider>,
    running: Arc<AtomicBool>,
    buf_l: [f32; BLOCK_SIZE],
    buf_r: [f32; BLOCK_SIZE],
    buf_pos: usize,
}

unsafe extern "C" fn render_callback(
    in_ref_con: *mut c_void,
    _io_action_flags: *mut AudioUnitRenderActionFlags,
    _in_time_stamp: *const c_void,
    _in_bus_number: u32,
    in_number_frames: u32,
    io_data: *mut AudioBufferList,
) -> OSStatus {
    if in_ref_con.is_null() || io_data.is_null() {
        return NO_ERR;
    }

    let state = &mut *(in_ref_con as *mut RenderState);
    let num_frames = in_number_frames as usize;
    let num_buffers = (*io_data).m_number_buffers as usize;
    let buffers_ptr = ptr::addr_of_mut!((*io_data).m_buffers) as *mut AudioBuffer;
    let buffers = std::slice::from_raw_parts_mut(buffers_ptr, num_buffers);

    if !state.running.load(Ordering::Relaxed) {
        for buf in buffers.iter_mut() {
            if !buf.m_data.is_null() && buf.m_data_byte_size > 0 {
                ptr::write_bytes(buf.m_data as *mut u8, 0, buf.m_data_byte_size as usize);
            }
        }
        return NO_ERR;
    }

    if num_buffers >= 2 {
        // Non-interleaved stereo (standard CoreAudio canonical layout)
        let left_ptr = buffers[0].m_data as *mut f32;
        let right_ptr = buffers[1].m_data as *mut f32;
        let left_cap = buffers[0].m_data_byte_size as usize / size_of::<f32>();
        let right_cap = buffers[1].m_data_byte_size as usize / size_of::<f32>();
        let frames = num_frames.min(left_cap).min(right_cap);

        if left_ptr.is_null() || right_ptr.is_null() {
            return NO_ERR;
        }
        let out_l = std::slice::from_raw_parts_mut(left_ptr, frames);
        let out_r = std::slice::from_raw_parts_mut(right_ptr, frames);

        let mut written = 0usize;
        while written < frames {
            if state.buf_pos >= BLOCK_SIZE {
                state
                    .engine
                    .process_block(state.provider.as_mut(), &mut state.buf_l, &mut state.buf_r);
                state.buf_pos = 0;
            }
            let avail = BLOCK_SIZE - state.buf_pos;
            let count = (frames - written).min(avail);
            out_l[written..written + count]
                .copy_from_slice(&state.buf_l[state.buf_pos..state.buf_pos + count]);
            out_r[written..written + count]
                .copy_from_slice(&state.buf_r[state.buf_pos..state.buf_pos + count]);
            written += count;
            state.buf_pos += count;
        }
    } else if num_buffers == 1 {
        // Fallback if host provides a single interleaved buffer
        let ch = buffers[0].m_number_channels.max(1) as usize;
        let data_ptr = buffers[0].m_data as *mut f32;
        let cap_frames = (buffers[0].m_data_byte_size as usize / size_of::<f32>()) / ch;
        let frames = num_frames.min(cap_frames);
        if data_ptr.is_null() {
            return NO_ERR;
        }
        let out = std::slice::from_raw_parts_mut(data_ptr, frames * ch);

        let mut written = 0usize;
        while written < frames {
            if state.buf_pos >= BLOCK_SIZE {
                state
                    .engine
                    .process_block(state.provider.as_mut(), &mut state.buf_l, &mut state.buf_r);
                state.buf_pos = 0;
            }
            let avail = BLOCK_SIZE - state.buf_pos;
            let count = (frames - written).min(avail);
            for i in 0..count {
                let l = state.buf_l[state.buf_pos + i];
                let r = state.buf_r[state.buf_pos + i];
                let base = (written + i) * ch;
                if ch == 1 {
                    out[base] = 0.5 * (l + r);
                } else {
                    out[base] = l;
                    out[base + 1] = r;
                    for extra in 2..ch {
                        out[base + extra] = 0.0;
                    }
                }
            }
            written += count;
            state.buf_pos += count;
        }
    }

    NO_ERR
}

/// Native macOS CoreAudio (`AudioUnit` `DefaultOutput`) real-time audio backend.
/// Automatically adapts to the system default output device and sample rate.
pub struct CoreAudioBackend {
    unit: AudioUnit,
    state_ptr: *mut RenderState,
    running: Arc<AtomicBool>,
}

// `unit` and `state_ptr` are only touched on the owning thread during start/stop/drop;
// CoreAudio's render callback accesses `state_ptr` exclusively while the unit is started.
unsafe impl Send for CoreAudioBackend {}

impl CoreAudioBackend {
    pub fn start(
        engine: DspEngine,
        provider: Box<dyn MultitrackFrameProvider>,
    ) -> Result<Self, (DspEngine, Box<dyn MultitrackFrameProvider>, String)> {
        let desc = AudioComponentDescription {
            component_type: K_AUDIO_UNIT_TYPE_OUTPUT,
            component_sub_type: K_AUDIO_UNIT_SUB_TYPE_DEFAULT_OUTPUT,
            component_manufacturer: K_AUDIO_UNIT_MANUFACTURER_APPLE,
            component_flags: 0,
            component_flags_mask: 0,
        };

        let component = unsafe { AudioComponentFindNext(ptr::null_mut(), &desc) };
        if component.is_null() {
            return Err((
                engine,
                provider,
                "CoreAudio DefaultOutput AudioComponent nicht gefunden.".to_string(),
            ));
        }

        let mut unit: AudioUnit = ptr::null_mut();
        let status = unsafe { AudioComponentInstanceNew(component, &mut unit) };
        if status != NO_ERR || unit.is_null() {
            return Err((
                engine,
                provider,
                format!("AudioComponentInstanceNew fehlgeschlagen (OSStatus {status})"),
            ));
        }

        // Configure 48 kHz stereo float32 non-interleaved input format.
        // DefaultOutput AudioUnit handles hardware sample-rate conversion automatically.
        let asbd = AudioStreamBasicDescription {
            m_sample_rate: SAMPLE_RATE as f64,
            m_format_id: K_AUDIO_FORMAT_LINEAR_PCM,
            m_format_flags: K_AUDIO_FORMAT_FLAG_IS_FLOAT
                | K_AUDIO_FORMAT_FLAG_IS_PACKED
                | K_AUDIO_FORMAT_FLAG_IS_NON_INTERLEAVED,
            m_bytes_per_packet: size_of::<f32>() as u32,
            m_frames_per_packet: 1,
            m_bytes_per_frame: size_of::<f32>() as u32,
            m_channels_per_frame: 2,
            m_bits_per_channel: 32,
            m_reserved: 0,
        };

        let status = unsafe {
            AudioUnitSetProperty(
                unit,
                K_AUDIO_UNIT_PROPERTY_STREAM_FORMAT,
                K_AUDIO_UNIT_SCOPE_INPUT,
                0,
                &asbd as *const _ as *const c_void,
                size_of::<AudioStreamBasicDescription>() as u32,
            )
        };
        if status != NO_ERR {
            unsafe {
                AudioComponentInstanceDispose(unit);
            }
            return Err((
                engine,
                provider,
                format!("CoreAudio StreamFormat konnte nicht gesetzt werden (OSStatus {status})"),
            ));
        }

        let running = Arc::new(AtomicBool::new(true));
        let state = Box::new(RenderState {
            engine,
            provider,
            running: Arc::clone(&running),
            buf_l: [0.0; BLOCK_SIZE],
            buf_r: [0.0; BLOCK_SIZE],
            buf_pos: BLOCK_SIZE,
        });
        let state_ptr = Box::into_raw(state);

        let cb_struct = AURenderCallbackStruct {
            input_proc: Some(render_callback),
            input_proc_ref_con: state_ptr as *mut c_void,
        };

        let status = unsafe {
            AudioUnitSetProperty(
                unit,
                K_AUDIO_UNIT_PROPERTY_SET_RENDER_CALLBACK,
                K_AUDIO_UNIT_SCOPE_INPUT,
                0,
                &cb_struct as *const _ as *const c_void,
                size_of::<AURenderCallbackStruct>() as u32,
            )
        };
        if status != NO_ERR {
            let recovered = unsafe { Box::from_raw(state_ptr) };
            unsafe {
                AudioComponentInstanceDispose(unit);
            }
            return Err((
                recovered.engine,
                recovered.provider,
                format!("CoreAudio RenderCallback fehlgeschlagen (OSStatus {status})"),
            ));
        }

        let status = unsafe { AudioUnitInitialize(unit) };
        if status != NO_ERR {
            let recovered = unsafe { Box::from_raw(state_ptr) };
            unsafe {
                AudioComponentInstanceDispose(unit);
            }
            return Err((
                recovered.engine,
                recovered.provider,
                format!("AudioUnitInitialize fehlgeschlagen (OSStatus {status})"),
            ));
        }

        let status = unsafe { AudioOutputUnitStart(unit) };
        if status != NO_ERR {
            unsafe {
                AudioUnitUninitialize(unit);
                AudioComponentInstanceDispose(unit);
            }
            let recovered = unsafe { Box::from_raw(state_ptr) };
            return Err((
                recovered.engine,
                recovered.provider,
                format!("AudioOutputUnitStart fehlgeschlagen (OSStatus {status})"),
            ));
        }

        info!("macOS CoreAudio AudioUnit Backend gestartet (48 kHz, Stereo float32)");
        Ok(Self {
            unit,
            state_ptr,
            running,
        })
    }
}

impl AudioBackend for CoreAudioBackend {
    fn backend_name(&self) -> &str {
        "CoreAudio (48 kHz)"
    }

    fn is_live(&self) -> bool {
        self.running.load(Ordering::Relaxed) && !self.unit.is_null()
    }

    fn stop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
        if !self.unit.is_null() {
            unsafe {
                let st = AudioOutputUnitStop(self.unit);
                if st != NO_ERR {
                    warn!("AudioOutputUnitStop OSStatus {st}");
                }
                AudioUnitUninitialize(self.unit);
                AudioComponentInstanceDispose(self.unit);
            }
            self.unit = ptr::null_mut();
        }
        if !self.state_ptr.is_null() {
            unsafe {
                drop(Box::from_raw(self.state_ptr));
            }
            self.state_ptr = ptr::null_mut();
        }
    }
}

impl Drop for CoreAudioBackend {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use x32_core::{ConsoleState, MeterSnapshot, PatchbayState};

    struct ConstProvider(f32);
    impl MultitrackFrameProvider for ConstProvider {
        fn fill_stage_block(&mut self, stems: &mut [[f32; BLOCK_SIZE]; 32]) {
            for ch in stems.iter_mut() {
                ch.fill(0.0);
            }
            stems[0].fill(self.0);
        }
    }

    #[test]
    fn render_callback_handles_arbitrary_frame_counts_non_interleaved() {
        let (_cmd_tx, cmd_rx) = crossbeam_channel::bounded(8);
        let (meter_tx, meter_rx) = crossbeam_channel::bounded::<MeterSnapshot>(8);
        let mut console = ConsoleState::default();
        console.channels[0].fader = 0.75;
        console.main_bus.lr_fader = 0.75;
        let engine = DspEngine::new(console, PatchbayState::default(), cmd_rx, meter_tx);

        let running = Arc::new(AtomicBool::new(true));
        let mut state = RenderState {
            engine,
            provider: Box::new(ConstProvider(0.25)),
            running,
            buf_l: [0.0; BLOCK_SIZE],
            buf_r: [0.0; BLOCK_SIZE],
            buf_pos: BLOCK_SIZE,
        };

        // Test awkward CoreAudio callback sizes (e.g. 64, 470, 512) that cross 128-sample boundaries
        #[repr(C)]
        struct StereoBufferList {
            m_number_buffers: u32,
            m_buffers: [AudioBuffer; 2],
        }

        for &frames in &[64usize, 470, 512, 137, 512] {
            let mut left = vec![0.0_f32; frames];
            let mut right = vec![0.0_f32; frames];
            let mut abl = StereoBufferList {
                m_number_buffers: 2,
                m_buffers: [
                    AudioBuffer {
                        m_number_channels: 1,
                        m_data_byte_size: (frames * size_of::<f32>()) as u32,
                        m_data: left.as_mut_ptr() as *mut c_void,
                    },
                    AudioBuffer {
                        m_number_channels: 1,
                        m_data_byte_size: (frames * size_of::<f32>()) as u32,
                        m_data: right.as_mut_ptr() as *mut c_void,
                    },
                ],
            };
            let mut flags = 0u32;
            let status = unsafe {
                render_callback(
                    &mut state as *mut RenderState as *mut c_void,
                    &mut flags,
                    ptr::null(),
                    0,
                    frames as u32,
                    &mut abl as *mut StereoBufferList as *mut AudioBufferList,
                )
            };
            assert_eq!(status, NO_ERR);
            assert!(left.iter().all(|s| s.is_finite()));
            assert!(right.iter().all(|s| s.is_finite()));
        }

        // Total rendered = 1695 frames (>= 12 * 128 = 1536), so at least one MeterSnapshot must exist
        assert!(
            meter_rx.try_recv().is_ok(),
            "Expected DspEngine to emit a MeterSnapshot across callbacks"
        );
    }
}
