use crate::{ConsoleState, Scene};

/// Raw 3-byte MIDI channel voice message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MidiMessage {
    pub status: u8,
    pub data1: u8,
    pub data2: u8,
}

impl MidiMessage {
    pub fn cc(channel_1_based: u8, controller: u8, value: u8) -> Self {
        let ch = channel_1_based.saturating_sub(1).min(15);
        Self {
            status: 0xB0 | ch,
            data1: controller & 0x7F,
            data2: value & 0x7F,
        }
    }

    pub fn program_change(channel_1_based: u8, program: u8) -> Self {
        let ch = channel_1_based.saturating_sub(1).min(15);
        Self {
            status: 0xC0 | ch,
            data1: program & 0x7F,
            data2: 0,
        }
    }

    pub fn kind(self) -> u8 {
        self.status & 0xF0
    }

    pub fn channel(self) -> u8 {
        (self.status & 0x0F) + 1
    }

    pub fn describe(self) -> String {
        match self.kind() {
            0xB0 => format!("MIDI Ch{} CC{} = {}", self.channel(), self.data1, self.data2),
            0xC0 => format!("MIDI Ch{} PC {}", self.channel(), self.data1),
            _ => format!("MIDI 0x{:02X} {} {}", self.status, self.data1, self.data2),
        }
    }
}

/// Applies an X32-standard MIDI Control Change / Program Change message (Manual p. 66–67).
///
/// - **Ch 1 CC**: Faders (`0..31` Ch 1–32, `32..39` Aux 1–8, `40..43` FX Rtn 1–4, `48..63` Bus 1–16, `64..69` Matrix 1–6, `70` Main LR, `71` Main M/C, `72..79` DCA 1–8)
/// - **Ch 2 CC**: Mutes (`0..31` Ch 1–32, `48..63` Bus 1–16, `64..69` Matrix 1–6, `70` Main LR, `71` Main M/C, `72..79` DCA 1–8, `80..85` Mute Groups 1–6)
/// - **Ch 3 CC**: Pans (`0..31` Ch 1–32, `48..63` Bus 1–16, `70` Main LR)
/// - **Ch 1 Program Change**: Scene Recall (`0..scenes.len()`)
pub fn apply_x32_midi(console: &mut ConsoleState, scenes: &[Scene], msg: MidiMessage) -> bool {
    let norm = (msg.data2 as f32 / 127.0).clamp(0.0, 1.0);
    let pan = (norm * 2.0) - 1.0;
    let on_flag = msg.data2 >= 64;

    match (msg.kind(), msg.channel()) {
        // Ch 1 CC: Faders
        (0xB0, 1) => match msg.data1 {
            0..=31 => {
                console.channels[msg.data1 as usize].fader = norm;
                true
            }
            32..=39 => {
                console.aux_channels[(msg.data1 - 32) as usize].fader = norm;
                true
            }
            40..=43 => {
                console.fx_returns[(msg.data1 - 40) as usize].fader = norm;
                true
            }
            48..=63 => {
                console.mix_buses[(msg.data1 - 48) as usize].fader = norm;
                true
            }
            64..=69 => {
                console.matrices[(msg.data1 - 64) as usize].fader = norm;
                true
            }
            70 => {
                console.main_bus.lr_fader = norm;
                true
            }
            71 => {
                console.main_bus.mc_fader = norm;
                true
            }
            72..=79 => {
                console.dcas[(msg.data1 - 72) as usize].fader = norm;
                true
            }
            _ => false,
        },
        // Ch 2 CC: Mutes & Mute Groups (value >= 64 = muted/active)
        (0xB0, 2) => match msg.data1 {
            0..=31 => {
                console.channels[msg.data1 as usize].mute = on_flag;
                true
            }
            48..=63 => {
                console.mix_buses[(msg.data1 - 48) as usize].mute = on_flag;
                true
            }
            64..=69 => {
                console.matrices[(msg.data1 - 64) as usize].mute = on_flag;
                true
            }
            70 => {
                console.main_bus.lr_mute = on_flag;
                true
            }
            71 => {
                console.main_bus.mc_mute = on_flag;
                true
            }
            72..=79 => {
                console.dcas[(msg.data1 - 72) as usize].mute = on_flag;
                true
            }
            80..=85 => {
                console.mute_groups[(msg.data1 - 80) as usize].active = on_flag;
                true
            }
            _ => false,
        },
        // Ch 3 CC: Pan
        (0xB0, 3) => match msg.data1 {
            0..=31 => {
                console.channels[msg.data1 as usize].pan = pan;
                true
            }
            48..=63 => {
                console.mix_buses[(msg.data1 - 48) as usize].pan = pan;
                true
            }
            70 => {
                console.main_bus.lr_pan = pan;
                true
            }
            _ => false,
        },
        // Ch 1 Program Change: Scene recall
        (0xC0, 1) => {
            if let Some(sc) = scenes.get(msg.data1 as usize) {
                let safes = console.recall_safes;
                sc.recall_into(console, &safes);
                true
            } else {
                false
            }
        }
        _ => false,
    }
}
