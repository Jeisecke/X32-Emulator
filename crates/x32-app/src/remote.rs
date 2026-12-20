use std::collections::VecDeque;
use std::fs::File;
use std::io::Read;
use std::net::{SocketAddr, UdpSocket};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::thread::{self, JoinHandle};

use crossbeam_channel::{bounded, Receiver};
use x32_core::{
    apply_midi_to_console, apply_osc_to_console, ConsoleState, MidiMessage, MidiStreamParser,
    OscMessage,
};

/// Manages the non-blocking X32 OSC UDP server (default port 10023) and Linux RawMIDI controller input.
pub struct RemoteControlServer {
    pub osc_enabled: bool,
    pub osc_port: u16,
    osc_socket: Option<UdpSocket>,
    pub osc_status: String,
    pub last_osc_client: Option<SocketAddr>,

    pub midi_devices: Vec<String>,
    pub selected_midi_device: Option<String>,
    pub midi_status: String,
    midi_running: Arc<AtomicBool>,
    midi_rx: Option<Receiver<MidiMessage>>,
    midi_join: Option<JoinHandle<()>>,

    pub recent_log: VecDeque<String>,
}

impl Default for RemoteControlServer {
    fn default() -> Self {
        Self {
            osc_enabled: false,
            osc_port: 10023,
            osc_socket: None,
            osc_status: "Ausgeschaltet".to_string(),
            last_osc_client: None,
            midi_devices: Self::scan_midi_devices(),
            selected_midi_device: None,
            midi_status: "Nicht verbunden".to_string(),
            midi_running: Arc::new(AtomicBool::new(false)),
            midi_rx: None,
            midi_join: None,
            recent_log: VecDeque::with_capacity(10),
        }
    }
}

impl RemoteControlServer {
    pub fn scan_midi_devices() -> Vec<String> {
        let mut devs = Vec::new();
        if let Ok(entries) = std::fs::read_dir("/dev/snd") {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if name.starts_with("midi") {
                    devs.push(format!("/dev/snd/{name}"));
                }
            }
        }
        devs.sort();
        devs
    }

    pub fn refresh_midi_devices(&mut self) {
        self.midi_devices = Self::scan_midi_devices();
    }

    pub fn is_osc_running(&self) -> bool {
        self.osc_socket.is_some()
    }

    pub fn is_midi_running(&self) -> bool {
        self.midi_running.load(Ordering::Relaxed)
    }

    pub fn is_any_active(&self) -> bool {
        self.is_osc_running() || self.is_midi_running()
    }

    pub fn start_osc(&mut self) {
        self.stop_osc();
        let addr = format!("0.0.0.0:{}", self.osc_port);
        match UdpSocket::bind(&addr) {
            Ok(sock) => {
                let _ = sock.set_nonblocking(true);
                self.osc_socket = Some(sock);
                self.osc_enabled = true;
                self.osc_status = format!("Lauscht auf UDP :{}" , self.osc_port);
                self.push_log(format!("OSC Server gestartet ({addr})"));
            }
            Err(e) => {
                self.osc_enabled = false;
                self.osc_status = format!("Fehler ({addr}): {e}");
            }
        }
    }

    pub fn stop_osc(&mut self) {
        self.osc_socket = None;
        self.osc_enabled = false;
        self.osc_status = "Ausgeschaltet".to_string();
    }

    pub fn start_midi(&mut self, path: &str) {
        self.stop_midi();
        let file = match File::open(path) {
            Ok(f) => f,
            Err(e) => {
                self.midi_status = format!("Öffnen fehlgeschlagen: {e}");
                return;
            }
        };

        let (tx, rx) = bounded(128);
        let running = Arc::new(AtomicBool::new(true));
        let run_flag = Arc::clone(&running);
        let path_owned = path.to_string();

        match thread::Builder::new()
            .name("x32-midi-in".to_string())
            .spawn(move || {
                let mut f = file;
                let mut parser = MidiStreamParser::default();
                let mut buf = [0u8; 64];
                while run_flag.load(Ordering::Relaxed) {
                    match f.read(&mut buf) {
                        Ok(0) => thread::sleep(std::time::Duration::from_millis(5)),
                        Ok(n) => {
                            for msg in parser.push_bytes(&buf[..n]) {
                                let _ = tx.try_send(msg);
                            }
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::sleep(std::time::Duration::from_millis(5));
                        }
                        Err(_) => break,
                    }
                }
                run_flag.store(false, Ordering::Relaxed);
            }) {
            Ok(join) => {
                self.midi_running = running;
                self.midi_rx = Some(rx);
                self.midi_join = Some(join);
                self.selected_midi_device = Some(path_owned.clone());
                self.midi_status = format!("Verbunden: {path_owned}");
                self.push_log(format!("MIDI verbunden: {path_owned}"));
            }
            Err(e) => {
                self.midi_status = format!("Thread-Fehler: {e}");
            }
        }
    }

    pub fn stop_midi(&mut self) {
        self.midi_running.store(false, Ordering::Relaxed);
        self.midi_rx = None;
        if let Some(j) = self.midi_join.take() {
            // RawMIDI read may block; detach cleanly if needed
            let _ = j.thread().id();
        }
        self.midi_status = "Nicht verbunden".to_string();
    }

    fn push_log(&mut self, entry: String) {
        if self.recent_log.len() >= 10 {
            self.recent_log.pop_front();
        }
        self.recent_log.push_back(entry);
    }

    /// Polls pending UDP OSC packets and RawMIDI messages; returns `true` if `console` changed.
    pub fn poll(&mut self, console: &mut ConsoleState) -> bool {
        let mut changed = false;

        if let Some(ref sock) = self.osc_socket {
            let mut buf = [0u8; 2048];
            let mut pending_replies: Vec<(SocketAddr, Vec<u8>)> = Vec::new();
            let mut logs: Vec<String> = Vec::new();

            loop {
                match sock.recv_from(&mut buf) {
                    Ok((len, src)) => {
                        self.last_osc_client = Some(src);
                        if let Ok(msg) = OscMessage::decode(&buf[..len]) {
                            let (c, reply) = apply_osc_to_console(&msg, console);
                            changed |= c;
                            if msg.address != "/xremote" {
                                logs.push(format!("OSC {} ({} args)", msg.address, msg.args.len()));
                            }
                            if let Some(rep) = reply {
                                pending_replies.push((src, rep.encode()));
                            }
                        }
                    }
                    Err(_) => break,
                }
            }

            for (dst, pkt) in pending_replies {
                let _ = sock.send_to(&pkt, dst);
            }
            for l in logs {
                self.push_log(l);
            }
        }

        let mut midi_msgs = Vec::new();
        if let Some(ref rx) = self.midi_rx {
            while let Ok(m) = rx.try_recv() {
                midi_msgs.push(m);
            }
        }
        for m in midi_msgs {
            if apply_midi_to_console(m, console) {
                changed = true;
            }
            match m {
                MidiMessage::ControlChange {
                    channel,
                    controller,
                    value,
                } => {
                    self.push_log(format!(
                        "MIDI Ch{} CC{} = {}",
                        channel + 1,
                        controller,
                        value
                    ));
                }
                MidiMessage::ProgramChange { channel, program } => {
                    self.push_log(format!("MIDI Ch{} PC {}", channel + 1, program));
                }
            }
        }

        changed
    }
}

impl Drop for RemoteControlServer {
    fn drop(&mut self) {
        self.stop_osc();
        self.stop_midi();
    }
}
