use crate::ConsoleState;

/// Decoded MIDI channel message for X32 hardware faderbox / remote control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MidiMessage {
    ControlChange {
        channel: u8,
        controller: u8,
        value: u8,
    },
    ProgramChange {
        channel: u8,
        program: u8,
    },
}

/// Stateful byte-stream MIDI parser (supports Running Status & ignores Realtime bytes).
#[derive(Debug, Default, Clone)]
pub struct MidiStreamParser {
    running_status: u8,
    data_buf: [u8; 2],
    data_len: usize,
}

impl MidiStreamParser {
    pub fn push_byte(&mut self, b: u8) -> Option<MidiMessage> {
        // System Realtime (0xF8..0xFF): ignore without clearing running status
        if b >= 0xF8 {
            return None;
        }
        // Status byte
        if (b & 0x80) != 0 {
            if b >= 0xF0 {
                self.running_status = 0;
            } else {
                self.running_status = b;
            }
            self.data_len = 0;
            return None;
        }

        // Data byte (0x00..0x7F)
        let status = self.running_status;
        if status == 0 {
            return None;
        }
        let msg_type = status & 0xF0;
        let ch = status & 0x0F;
        let expected_len = match msg_type {
            0xC0 | 0xD0 => 1, // Program Change / Channel Pressure
            0x80 | 0x90 | 0xA0 | 0xB0 | 0xE0 => 2,
            _ => return None,
        };

        self.data_buf[self.data_len] = b;
        self.data_len += 1;

        if self.data_len < expected_len {
            return None;
        }
        self.data_len = 0;

        match msg_type {
            0xB0 => Some(MidiMessage::ControlChange {
                channel: ch,
                controller: self.data_buf[0],
                value: self.data_buf[1],
            }),
            0xC0 => Some(MidiMessage::ProgramChange {
                channel: ch,
                program: self.data_buf[0],
            }),
            _ => None,
        }
    }

    pub fn push_bytes(&mut self, bytes: &[u8]) -> Vec<MidiMessage> {
        let mut out = Vec::new();
        for &b in bytes {
            if let Some(msg) = self.push_byte(b) {
                out.push(msg);
            }
        }
        out
    }
}

/// Applies X32-standard MIDI Control Change mapping to `ConsoleState`:
/// - MIDI Ch 1 (`channel == 0`): CC 0..31 -> Ch 1..32 Fader, CC 32..47 -> Bus 1..16 Fader, CC 70 -> Main LR Fader
/// - MIDI Ch 2 (`channel == 1`): CC 0..31 -> Ch 1..32 Mute (`value >= 64`), CC 32..47 -> Bus Mute, CC 70 -> Main LR Mute
/// - MIDI Ch 3 (`channel == 2`): CC 0..31 -> Ch 1..32 Pan (`0..127` -> `-1.0..+1.0`)
pub fn apply_midi_to_console(msg: MidiMessage, console: &mut ConsoleState) -> bool {
    match msg {
        MidiMessage::ControlChange {
            channel,
            controller,
            value,
        } => {
            let norm = (value as f32 / 127.0).clamp(0.0, 1.0);
            match channel {
                0 => {
                    if controller < 32 {
                        console.channels[controller as usize].fader = norm;
                        true
                    } else if (32..48).contains(&controller) {
                        console.mix_buses[(controller - 32) as usize].fader = norm;
                        true
                    } else if controller == 70 {
                        console.main_bus.lr_fader = norm;
                        true
                    } else {
                        false
                    }
                }
                1 => {
                    let muted = value >= 64;
                    if controller < 32 {
                        console.channels[controller as usize].mute = muted;
                        true
                    } else if (32..48).contains(&controller) {
                        console.mix_buses[(controller - 32) as usize].mute = muted;
                        true
                    } else if controller == 70 {
                        console.main_bus.lr_mute = muted;
                        true
                    } else {
                        false
                    }
                }
                2 => {
                    if controller < 32 {
                        console.channels[controller as usize].pan = norm * 2.0 - 1.0;
                        true
                    } else {
                        false
                    }
                }
                _ => false,
            }
        }
        MidiMessage::ProgramChange { .. } => false,
    }
}
