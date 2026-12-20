use std::collections::{HashMap, VecDeque};
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use crossbeam_channel::{bounded, Receiver, Sender};
use x32_core::{
    apply_x32_midi, apply_x32_osc, decode_osc, encode_osc, ConsoleState, MidiMessage, OscMessage,
    Scene,
};

const MAX_LOG_ENTRIES: usize = 16;
const XREMOTE_TTL_SECS: u64 = 12;

/// Combined OSC UDP server (Behringer X32 protocol, default port 10023) & native MIDI receiver.
pub struct RemoteController {
    // OSC UDP
    osc_socket: Option<UdpSocket>,
    pub osc_port: u16,
    pub osc_status: String,
    xremote_subs: HashMap<SocketAddr, Instant>,
    recv_buf: [u8; 2048],

    // MIDI Input
    midi_rx: Receiver<MidiMessage>,
    midi_tx: Sender<MidiMessage>,
    pub midi_running: bool,
    pub midi_sources: Vec<String>,
    pub midi_status: String,
    #[cfg(target_os = "macos")]
    mac_midi: Option<mac_midi::MacMidiHandle>,

    // Recent message monitor
    pub log: VecDeque<String>,
}

impl Default for RemoteController {
    fn default() -> Self {
        Self::new()
    }
}

impl RemoteController {
    pub fn new() -> Self {
        let (midi_tx, midi_rx) = bounded(256);
        Self {
            osc_socket: None,
            osc_port: 10023,
            osc_status: "Gestoppt".to_string(),
            xremote_subs: HashMap::new(),
            recv_buf: [0; 2048],
            midi_rx,
            midi_tx,
            midi_running: false,
            midi_sources: Vec::new(),
            midi_status: "Gestoppt".to_string(),
            #[cfg(target_os = "macos")]
            mac_midi: None,
            log: VecDeque::with_capacity(MAX_LOG_ENTRIES),
        }
    }

    pub fn is_osc_running(&self) -> bool {
        self.osc_socket.is_some()
    }

    pub fn xremote_count(&self) -> usize {
        self.xremote_subs.len()
    }

    pub fn start_osc(&mut self, port: u16) -> Result<(), String> {
        self.stop_osc();
        let addr = format!("0.0.0.0:{port}");
        let sock = UdpSocket::bind(&addr).map_err(|e| format!("UDP Bind {addr} fehlgeschlagen: {e}"))?;
        sock.set_nonblocking(true)
            .map_err(|e| format!("Nonblocking-Modus fehlgeschlagen: {e}"))?;
        self.osc_port = port;
        self.osc_status = format!("Aktiv auf UDP {port}");
        self.osc_socket = Some(sock);
        self.push_log(format!("OSC Server gestartet auf UDP {port}"));
        Ok(())
    }

    pub fn stop_osc(&mut self) {
        self.osc_socket = None;
        self.xremote_subs.clear();
        self.osc_status = "Gestoppt".to_string();
    }

    pub fn start_midi(&mut self) -> Result<(), String> {
        self.stop_midi();
        #[cfg(target_os = "macos")]
        {
            match mac_midi::start_coremidi(self.midi_tx.clone()) {
                Ok((handle, sources)) => {
                    self.midi_running = true;
                    self.midi_sources = sources;
                    self.midi_status = if self.midi_sources.is_empty() {
                        "Aktiv (0 Geräte verbunden)".to_string()
                    } else {
                        format!("Aktiv ({} Gerät(e))", self.midi_sources.len())
                    };
                    self.mac_midi = Some(handle);
                    self.push_log(format!("CoreMIDI gestartet: {}", self.midi_status));
                    Ok(())
                }
                Err(e) => {
                    self.midi_status = format!("Fehler: {e}");
                    Err(e)
                }
            }
        }
        #[cfg(not(target_os = "macos"))]
        {
            self.midi_status = "Hardware-MIDI auf diesem OS nicht aktiviert (Test-Injektion aktiv)".to_string();
            Err(self.midi_status.clone())
        }
    }

    pub fn stop_midi(&mut self) {
        #[cfg(target_os = "macos")]
        {
            if let Some(h) = self.mac_midi.take() {
                mac_midi::stop_coremidi(h);
            }
        }
        self.midi_running = false;
        self.midi_sources.clear();
        self.midi_status = "Gestoppt".to_string();
    }

    pub fn stop_all(&mut self) {
        self.stop_osc();
        self.stop_midi();
    }

    fn push_log(&mut self, entry: String) {
        if self.log.len() >= MAX_LOG_ENTRIES {
            self.log.pop_front();
        }
        self.log.push_back(entry);
    }

    pub fn inject_test_osc(
        &mut self,
        console: &mut ConsoleState,
        scenes: &[Scene],
        msg: OscMessage,
    ) -> bool {
        let res = apply_x32_osc(console, scenes, &msg);
        if let Some(reply) = res.reply {
            self.push_log(format!("OSC TX {} -> {:?}", reply.address, reply.args));
        } else {
            self.push_log(format!("OSC RX {} {:?}", msg.address, msg.args));
        }
        res.console_changed
    }

    pub fn inject_test_midi(
        &mut self,
        console: &mut ConsoleState,
        scenes: &[Scene],
        msg: MidiMessage,
    ) -> bool {
        let chg = apply_x32_midi(console, scenes, msg);
        self.push_log(format!("MIDI {} ({})", msg.describe(), if chg { "OK" } else { "ignoriert" }));
        chg
    }

    /// Non-blocking poll called once per UI frame. Returns `true` if `console` changed.
    pub fn poll(&mut self, console: &mut ConsoleState, scenes: &[Scene]) -> bool {
        let mut changed = false;
        let now = Instant::now();
        self.xremote_subs
            .retain(|_, ts| now.duration_since(*ts) < Duration::from_secs(XREMOTE_TTL_SECS));

        // 1) Drain incoming OSC UDP datagrams
        let mut pending_osc: Vec<(SocketAddr, OscMessage)> = Vec::new();
        if let Some(ref sock) = self.osc_socket {
            while let Ok((len, src)) = sock.recv_from(&mut self.recv_buf) {
                if let Ok(msg) = decode_osc(&self.recv_buf[..len]) {
                    pending_osc.push((src, msg));
                }
            }
        }
        for (src, msg) in pending_osc {
            let res = apply_x32_osc(console, scenes, &msg);
            if res.register_xremote {
                self.xremote_subs.insert(src, now);
            }
            if res.console_changed {
                changed = true;
            }
            self.push_log(format!("OSC {src}: {}", msg.address));
            if let (Some(reply), Some(ref sock)) = (res.reply, &self.osc_socket) {
                let bytes = encode_osc(&reply);
                let _ = sock.send_to(&bytes, src);
            }
        }

        // 2) Drain incoming MIDI messages
        let mut pending_midi = Vec::new();
        while let Ok(msg) = self.midi_rx.try_recv() {
            pending_midi.push(msg);
        }
        for msg in pending_midi {
            if apply_x32_midi(console, scenes, msg) {
                changed = true;
            }
            self.push_log(msg.describe());
        }

        changed
    }
}

// =========================================================================
// Native macOS CoreMIDI Input (zero external crates)
// =========================================================================
#[cfg(target_os = "macos")]
mod mac_midi {
    use super::*;
    use std::ffi::c_void;
    use std::ptr;

    type OSStatus = i32;
    type MIDIClientRef = u32;
    type MIDIPortRef = u32;
    type MIDIEndpointRef = u32;
    type CFStringRef = *const c_void;

    #[repr(C)]
    struct MIDIPacket {
        time_stamp: u64,
        length: u16,
        data: [u8; 256],
    }

    #[repr(C)]
    struct MIDIPacketList {
        num_packets: u32,
        packet: [MIDIPacket; 1],
    }

    type MIDIReadProc = unsafe extern "C" fn(
        pktlist: *const MIDIPacketList,
        read_proc_ref_con: *mut c_void,
        src_conn_ref_con: *mut c_void,
    );

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFStringCreateWithBytes(
            alloc: *const c_void,
            bytes: *const u8,
            num_bytes: isize,
            encoding: u32,
            is_external_rep: u8,
        ) -> CFStringRef;
        fn CFRelease(cf: *const c_void);
    }

    #[link(name = "CoreMIDI", kind = "framework")]
    extern "C" {
        fn MIDIClientCreate(
            name: CFStringRef,
            notify_proc: *const c_void,
            notify_ref_con: *mut c_void,
            out_client: *mut MIDIClientRef,
        ) -> OSStatus;
        fn MIDIInputPortCreate(
            client: MIDIClientRef,
            port_name: CFStringRef,
            read_proc: MIDIReadProc,
            ref_con: *mut c_void,
            out_port: *mut MIDIPortRef,
        ) -> OSStatus;
        fn MIDIGetNumberOfSources() -> usize;
        fn MIDIGetSource(source_index: usize) -> MIDIEndpointRef;
        fn MIDIPortConnectSource(
            port: MIDIPortRef,
            source: MIDIEndpointRef,
            conn_ref_con: *mut c_void,
        ) -> OSStatus;
        fn MIDIPortDispose(port: MIDIPortRef) -> OSStatus;
        fn MIDIClientDispose(client: MIDIClientRef) -> OSStatus;
    }

    const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;

    unsafe fn make_cf_string(s: &str) -> CFStringRef {
        CFStringCreateWithBytes(
            ptr::null(),
            s.as_ptr(),
            s.len() as isize,
            K_CF_STRING_ENCODING_UTF8,
            0,
        )
    }

    unsafe extern "C" fn midi_read_cb(
        pktlist: *const MIDIPacketList,
        read_proc_ref_con: *mut c_void,
        _src_conn_ref_con: *mut c_void,
    ) {
        if pktlist.is_null() || read_proc_ref_con.is_null() {
            return;
        }
        let tx = &*(read_proc_ref_con as *const Sender<MidiMessage>);
        let list = &*pktlist;
        let mut pkt_ptr = list.packet.as_ptr();
        for _ in 0..list.num_packets {
            let pkt = &*pkt_ptr;
            let len = (pkt.length as usize).min(256);
            let mut i = 0usize;
            while i < len {
                let status = pkt.data[i];
                if status & 0xF0 == 0xC0 && i + 1 < len {
                    let _ = tx.try_send(MidiMessage {
                        status,
                        data1: pkt.data[i + 1],
                        data2: 0,
                    });
                    i += 2;
                } else if (status & 0xF0 == 0xB0 || status & 0xF0 == 0x90) && i + 2 < len {
                    let _ = tx.try_send(MidiMessage {
                        status,
                        data1: pkt.data[i + 1],
                        data2: pkt.data[i + 2],
                    });
                    i += 3;
                } else {
                    i += 1;
                }
            }
            // Advance pointer to next MIDIPacket (aligned to 4 bytes on ARM64 macOS)
            let next_offset = (10 + len + 3) & !3;
            pkt_ptr = (pkt_ptr as *const u8).add(next_offset) as *const MIDIPacket;
        }
    }

    pub struct MacMidiHandle {
        client: MIDIClientRef,
        port: MIDIPortRef,
        tx_ptr: *mut Sender<MidiMessage>,
    }

    unsafe impl Send for MacMidiHandle {}

    pub fn start_coremidi(tx: Sender<MidiMessage>) -> Result<(MacMidiHandle, Vec<String>), String> {
        unsafe {
            let client_name = make_cf_string("X32-Emulator");
            let port_name = make_cf_string("X32-MIDI-In");
            let mut client: MIDIClientRef = 0;
            let err = MIDIClientCreate(client_name, ptr::null(), ptr::null_mut(), &mut client);
            CFRelease(client_name);
            if err != 0 {
                CFRelease(port_name);
                return Err(format!("MIDIClientCreate Fehler ({err})"));
            }

            let tx_ptr = Box::into_raw(Box::new(tx));
            let mut port: MIDIPortRef = 0;
            let err = MIDIInputPortCreate(client, port_name, midi_read_cb, tx_ptr as *mut c_void, &mut port);
            CFRelease(port_name);
            if err != 0 {
                let _ = Box::from_raw(tx_ptr);
                let _ = MIDIClientDispose(client);
                return Err(format!("MIDIInputPortCreate Fehler ({err})"));
            }

            let count = MIDIGetNumberOfSources();
            let mut names = Vec::with_capacity(count);
            for i in 0..count {
                let src = MIDIGetSource(i);
                if src != 0 {
                    let _ = MIDIPortConnectSource(port, src, ptr::null_mut());
                    names.push(format!("MIDI Quelle {}", i + 1));
                }
            }
            Ok((MacMidiHandle { client, port, tx_ptr }, names))
        }
    }

    pub fn stop_coremidi(h: MacMidiHandle) {
        unsafe {
            let _ = MIDIPortDispose(h.port);
            let _ = MIDIClientDispose(h.client);
            if !h.tx_ptr.is_null() {
                let _ = Box::from_raw(h.tx_ptr);
            }
        }
    }
}
