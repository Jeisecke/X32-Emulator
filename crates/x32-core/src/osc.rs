use serde::{Deserialize, Serialize};

use crate::{ConsoleState, Scene};

/// OSC 1.0 argument value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum OscArg {
    Int(i32),
    Float(f32),
    Str(String),
    Blob(Vec<u8>),
}

/// Parsed or outbound OSC 1.0 message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OscMessage {
    pub address: String,
    pub args: Vec<OscArg>,
}

impl OscMessage {
    pub fn new(address: impl Into<String>, args: Vec<OscArg>) -> Self {
        Self {
            address: address.into(),
            args,
        }
    }

    pub fn first_float(&self) -> Option<f32> {
        match self.args.first()? {
            OscArg::Float(f) => Some(*f),
            OscArg::Int(i) => Some(*i as f32),
            _ => None,
        }
    }

    pub fn first_int(&self) -> Option<i32> {
        match self.args.first()? {
            OscArg::Int(i) => Some(*i),
            OscArg::Float(f) => Some(if *f >= 0.5 { 1 } else { 0 }),
            _ => None,
        }
    }

    pub fn first_str(&self) -> Option<&str> {
        match self.args.first()? {
            OscArg::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }
}

/// Result of dispatching a Behringer X32 OSC message against `ConsoleState`.
#[derive(Debug, Clone, Default)]
pub struct OscApplyResult {
    pub console_changed: bool,
    pub reply: Option<OscMessage>,
    pub register_xremote: bool,
}

fn push_osc_string(buf: &mut Vec<u8>, s: &str) {
    buf.extend_from_slice(s.as_bytes());
    buf.push(0);
    while buf.len() % 4 != 0 {
        buf.push(0);
    }
}

fn read_osc_string(data: &[u8], cursor: &mut usize) -> Result<String, String> {
    let start = *cursor;
    let rel_end = data[start..]
        .iter()
        .position(|&b| b == 0)
        .ok_or_else(|| "OSC-String nicht null-terminiert".to_string())?;
    let s = std::str::from_utf8(&data[start..start + rel_end])
        .map_err(|e| format!("Ungültiges UTF-8 im OSC-String: {e}"))?
        .to_string();
    let padded = (rel_end + 1 + 3) & !3;
    *cursor = (start + padded).min(data.len());
    Ok(s)
}

/// Encodes an `OscMessage` into a 4-byte-aligned OSC 1.0 UDP packet.
pub fn encode_osc(msg: &OscMessage) -> Vec<u8> {
    let mut out = Vec::with_capacity(64);
    push_osc_string(&mut out, &msg.address);

    let mut tags = String::with_capacity(1 + msg.args.len());
    tags.push(',');
    for arg in &msg.args {
        tags.push(match arg {
            OscArg::Int(_) => 'i',
            OscArg::Float(_) => 'f',
            OscArg::Str(_) => 's',
            OscArg::Blob(_) => 'b',
        });
    }
    push_osc_string(&mut out, &tags);

    for arg in &msg.args {
        match arg {
            OscArg::Int(v) => out.extend_from_slice(&v.to_be_bytes()),
            OscArg::Float(v) => out.extend_from_slice(&v.to_be_bytes()),
            OscArg::Str(s) => push_osc_string(&mut out, s),
            OscArg::Blob(b) => {
                out.extend_from_slice(&(b.len() as i32).to_be_bytes());
                out.extend_from_slice(b);
                while out.len() % 4 != 0 {
                    out.push(0);
                }
            }
        }
    }
    out
}

/// Decodes a single OSC 1.0 UDP packet into an `OscMessage`.
pub fn decode_osc(data: &[u8]) -> Result<OscMessage, String> {
    if data.is_empty() {
        return Err("Leeres OSC-Paket".to_string());
    }
    let mut cursor = 0usize;
    let address = read_osc_string(data, &mut cursor)?;
    if cursor >= data.len() {
        return Ok(OscMessage::new(address, Vec::new()));
    }
    let tags = read_osc_string(data, &mut cursor)?;
    let mut args = Vec::new();
    for ch in tags.chars().skip_while(|&c| c == ',') {
        match ch {
            'i' => {
                if cursor + 4 > data.len() {
                    return Err("OSC-Int abgeschnitten".to_string());
                }
                let v = i32::from_be_bytes(data[cursor..cursor + 4].try_into().unwrap());
                cursor += 4;
                args.push(OscArg::Int(v));
            }
            'f' => {
                if cursor + 4 > data.len() {
                    return Err("OSC-Float abgeschnitten".to_string());
                }
                let v = f32::from_be_bytes(data[cursor..cursor + 4].try_into().unwrap());
                cursor += 4;
                args.push(OscArg::Float(v));
            }
            's' => {
                args.push(OscArg::Str(read_osc_string(data, &mut cursor)?));
            }
            'b' => {
                if cursor + 4 > data.len() {
                    return Err("OSC-Blob-Länge abgeschnitten".to_string());
                }
                let len = i32::from_be_bytes(data[cursor..cursor + 4].try_into().unwrap()).max(0) as usize;
                cursor += 4;
                if cursor + len > data.len() {
                    return Err("OSC-Blob abgeschnitten".to_string());
                }
                args.push(OscArg::Blob(data[cursor..cursor + len].to_vec()));
                let padded = (len + 3) & !3;
                cursor = (cursor + padded).min(data.len());
            }
            _ => {}
        }
    }
    Ok(OscMessage::new(address, args))
}

/// Applies an incoming Behringer X32 OSC message (SET or GET query) to `ConsoleState`.
pub fn apply_x32_osc(
    console: &mut ConsoleState,
    scenes: &[Scene],
    msg: &OscMessage,
) -> OscApplyResult {
    let addr = msg.address.as_str();
    let is_get = msg.args.is_empty();

    match addr {
        "/xinfo" => {
            return OscApplyResult {
                console_changed: false,
                reply: Some(OscMessage::new(
                    "/xinfo",
                    vec![
                        OscArg::Str("127.0.0.1".to_string()),
                        OscArg::Str("X32-EMU".to_string()),
                        OscArg::Str("X32C".to_string()),
                        OscArg::Str("4.06".to_string()),
                    ],
                )),
                register_xremote: false,
            };
        }
        "/info" => {
            return OscApplyResult {
                console_changed: false,
                reply: Some(OscMessage::new(
                    "/info",
                    vec![
                        OscArg::Str("V2.07".to_string()),
                        OscArg::Str("X32-EMU".to_string()),
                        OscArg::Str("X32C".to_string()),
                        OscArg::Str("4.06".to_string()),
                    ],
                )),
                register_xremote: false,
            };
        }
        "/status" => {
            return OscApplyResult {
                console_changed: false,
                reply: Some(OscMessage::new(
                    "/status",
                    vec![
                        OscArg::Str("active".to_string()),
                        OscArg::Str("127.0.0.1".to_string()),
                        OscArg::Str("X32-EMU".to_string()),
                    ],
                )),
                register_xremote: false,
            };
        }
        "/xremote" => {
            return OscApplyResult {
                console_changed: false,
                reply: None,
                register_xremote: true,
            };
        }
        "/-action/clearsolo" => {
            if msg.first_int().unwrap_or(1) != 0 {
                console.clear_all_solos();
                return OscApplyResult {
                    console_changed: true,
                    reply: None,
                    register_xremote: false,
                };
            }
            return OscApplyResult::default();
        }
        "/-action/goscene" => {
            if let Some(idx) = msg.first_int() {
                let u = idx.max(0) as usize;
                if let Some(sc) = scenes.get(u) {
                    let safes = console.recall_safes;
                    sc.recall_into(console, &safes);
                    return OscApplyResult {
                        console_changed: true,
                        reply: None,
                        register_xremote: false,
                    };
                }
            }
            return OscApplyResult::default();
        }
        _ => {}
    }

    let parts: Vec<&str> = addr.split('/').filter(|p| !p.is_empty()).collect();
    let mut res = OscApplyResult::default();

    match parts.as_slice() {
        // /ch/01..32/...
        ["ch", ch_s, rest @ ..] => {
            if let Ok(num) = ch_s.parse::<usize>() {
                if (1..=32).contains(&num) {
                    let ch = &mut console.channels[num - 1];
                    match rest {
                        ["mix", "fader"] => {
                            if is_get {
                                res.reply = Some(OscMessage::new(addr, vec![OscArg::Float(ch.fader)]));
                            } else if let Some(v) = msg.first_float() {
                                ch.fader = v.clamp(0.0, 1.0);
                                res.console_changed = true;
                            }
                        }
                        ["mix", "on"] => {
                            if is_get {
                                res.reply = Some(OscMessage::new(addr, vec![OscArg::Int(if ch.mute { 0 } else { 1 })]));
                            } else if let Some(v) = msg.first_int() {
                                ch.mute = v == 0;
                                res.console_changed = true;
                            }
                        }
                        ["mix", "pan"] => {
                            if is_get {
                                res.reply = Some(OscMessage::new(addr, vec![OscArg::Float((ch.pan + 1.0) * 0.5)]));
                            } else if let Some(v) = msg.first_float() {
                                ch.pan = (v.clamp(0.0, 1.0) * 2.0) - 1.0;
                                res.console_changed = true;
                            }
                        }
                        ["mix", b_s, "level"] => {
                            if let Ok(b) = b_s.parse::<usize>() {
                                if (1..=16).contains(&b) {
                                    if is_get {
                                        res.reply = Some(OscMessage::new(addr, vec![OscArg::Float(ch.sends[b - 1].level)]));
                                    } else if let Some(v) = msg.first_float() {
                                        ch.sends[b - 1].level = v.clamp(0.0, 1.0);
                                        res.console_changed = true;
                                    }
                                }
                            }
                        }
                        ["mix", b_s, "on"] => {
                            if let Ok(b) = b_s.parse::<usize>() {
                                if (1..=16).contains(&b) {
                                    if is_get {
                                        res.reply = Some(OscMessage::new(addr, vec![OscArg::Int(if ch.sends[b - 1].on { 1 } else { 0 })]));
                                    } else if let Some(v) = msg.first_int() {
                                        ch.sends[b - 1].on = v != 0;
                                        res.console_changed = true;
                                    }
                                }
                            }
                        }
                        ["config", "name"] => {
                            if is_get {
                                res.reply = Some(OscMessage::new(addr, vec![OscArg::Str(ch.scribble.name.clone())]));
                            } else if let Some(s) = msg.first_str() {
                                ch.scribble.name = s.chars().take(12).collect();
                                res.console_changed = true;
                            }
                        }
                        ["config", "color"] => {
                            if is_get {
                                let idx = crate::ScribbleColor::ALL
                                    .iter()
                                    .position(|&c| c == ch.scribble.color)
                                    .unwrap_or(2) as i32;
                                res.reply = Some(OscMessage::new(addr, vec![OscArg::Int(idx)]));
                            } else if let Some(v) = msg.first_int() {
                                let idx = (v.clamp(0, 7)) as usize;
                                ch.scribble.color = crate::ScribbleColor::ALL[idx];
                                res.console_changed = true;
                            }
                        }
                        ["eq", "on"] => {
                            if is_get {
                                res.reply = Some(OscMessage::new(addr, vec![OscArg::Int(if ch.eq.on { 1 } else { 0 })]));
                            } else if let Some(v) = msg.first_int() {
                                ch.eq.on = v != 0;
                                res.console_changed = true;
                            }
                        }
                        ["gate", "on"] => {
                            if is_get {
                                res.reply = Some(OscMessage::new(addr, vec![OscArg::Int(if ch.gate.on { 1 } else { 0 })]));
                            } else if let Some(v) = msg.first_int() {
                                ch.gate.on = v != 0;
                                res.console_changed = true;
                            }
                        }
                        ["dyn", "on"] => {
                            if is_get {
                                res.reply = Some(OscMessage::new(addr, vec![OscArg::Int(if ch.dynamics.on { 1 } else { 0 })]));
                            } else if let Some(v) = msg.first_int() {
                                ch.dynamics.on = v != 0;
                                res.console_changed = true;
                            }
                        }
                        ["preamp", "trim"] => {
                            if is_get {
                                let norm = (ch.preamp.gain_db + 12.0) / 72.0;
                                res.reply = Some(OscMessage::new(addr, vec![OscArg::Float(norm.clamp(0.0, 1.0))]));
                            } else if let Some(v) = msg.first_float() {
                                ch.preamp.gain_db = -12.0 + v.clamp(0.0, 1.0) * 72.0;
                                res.console_changed = true;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        // /headamp/000..031/gain|phantom
        ["headamp", ha_s, param] => {
            if let Ok(idx) = ha_s.parse::<usize>() {
                if idx < 32 {
                    let p = &mut console.channels[idx].preamp;
                    match *param {
                        "gain" => {
                            if is_get {
                                res.reply = Some(OscMessage::new(addr, vec![OscArg::Float(((p.gain_db + 12.0) / 72.0).clamp(0.0, 1.0))]));
                            } else if let Some(v) = msg.first_float() {
                                p.gain_db = -12.0 + v.clamp(0.0, 1.0) * 72.0;
                                res.console_changed = true;
                            }
                        }
                        "phantom" => {
                            if is_get {
                                res.reply = Some(OscMessage::new(addr, vec![OscArg::Int(if p.phantom_48v { 1 } else { 0 })]));
                            } else if let Some(v) = msg.first_int() {
                                p.phantom_48v = v != 0;
                                res.console_changed = true;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        // /bus/01..16/mix/fader|on|pan
        ["bus", b_s, "mix", param] => {
            if let Ok(num) = b_s.parse::<usize>() {
                if (1..=16).contains(&num) {
                    let b = &mut console.mix_buses[num - 1];
                    match *param {
                        "fader" => {
                            if is_get {
                                res.reply = Some(OscMessage::new(addr, vec![OscArg::Float(b.fader)]));
                            } else if let Some(v) = msg.first_float() {
                                b.fader = v.clamp(0.0, 1.0);
                                res.console_changed = true;
                            }
                        }
                        "on" => {
                            if is_get {
                                res.reply = Some(OscMessage::new(addr, vec![OscArg::Int(if b.mute { 0 } else { 1 })]));
                            } else if let Some(v) = msg.first_int() {
                                b.mute = v == 0;
                                res.console_changed = true;
                            }
                        }
                        "pan" => {
                            if is_get {
                                res.reply = Some(OscMessage::new(addr, vec![OscArg::Float((b.pan + 1.0) * 0.5)]));
                            } else if let Some(v) = msg.first_float() {
                                b.pan = v.clamp(0.0, 1.0) * 2.0 - 1.0;
                                res.console_changed = true;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        // /mtx/01..06/mix/fader|on
        ["mtx", m_s, "mix", param] => {
            if let Ok(num) = m_s.parse::<usize>() {
                if (1..=6).contains(&num) {
                    let m = &mut console.matrices[num - 1];
                    match *param {
                        "fader" => {
                            if is_get {
                                res.reply = Some(OscMessage::new(addr, vec![OscArg::Float(m.fader)]));
                            } else if let Some(v) = msg.first_float() {
                                m.fader = v.clamp(0.0, 1.0);
                                res.console_changed = true;
                            }
                        }
                        "on" => {
                            if is_get {
                                res.reply = Some(OscMessage::new(addr, vec![OscArg::Int(if m.mute { 0 } else { 1 })]));
                            } else if let Some(v) = msg.first_int() {
                                m.mute = v == 0;
                                res.console_changed = true;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        // /main/st/mix/fader|on|pan
        ["main", "st", "mix", param] => match *param {
            "fader" => {
                if is_get {
                    res.reply = Some(OscMessage::new(addr, vec![OscArg::Float(console.main_bus.lr_fader)]));
                } else if let Some(v) = msg.first_float() {
                    console.main_bus.lr_fader = v.clamp(0.0, 1.0);
                    res.console_changed = true;
                }
            }
            "on" => {
                if is_get {
                    res.reply = Some(OscMessage::new(addr, vec![OscArg::Int(if console.main_bus.lr_mute { 0 } else { 1 })]));
                } else if let Some(v) = msg.first_int() {
                    console.main_bus.lr_mute = v == 0;
                    res.console_changed = true;
                }
            }
            "pan" => {
                if is_get {
                    res.reply = Some(OscMessage::new(addr, vec![OscArg::Float((console.main_bus.lr_pan + 1.0) * 0.5)]));
                } else if let Some(v) = msg.first_float() {
                    console.main_bus.lr_pan = v.clamp(0.0, 1.0) * 2.0 - 1.0;
                    res.console_changed = true;
                }
            }
            _ => {}
        },
        // /main/m/mix/fader|on
        ["main", "m", "mix", param] => match *param {
            "fader" => {
                if is_get {
                    res.reply = Some(OscMessage::new(addr, vec![OscArg::Float(console.main_bus.mc_fader)]));
                } else if let Some(v) = msg.first_float() {
                    console.main_bus.mc_fader = v.clamp(0.0, 1.0);
                    res.console_changed = true;
                }
            }
            "on" => {
                if is_get {
                    res.reply = Some(OscMessage::new(addr, vec![OscArg::Int(if console.main_bus.mc_mute { 0 } else { 1 })]));
                } else if let Some(v) = msg.first_int() {
                    console.main_bus.mc_mute = v == 0;
                    res.console_changed = true;
                }
            }
            _ => {}
        },
        // /dca/1..8/fader|on
        ["dca", d_s, param] => {
            if let Ok(num) = d_s.parse::<usize>() {
                if (1..=8).contains(&num) {
                    let d = &mut console.dcas[num - 1];
                    match *param {
                        "fader" => {
                            if is_get {
                                res.reply = Some(OscMessage::new(addr, vec![OscArg::Float(d.fader)]));
                            } else if let Some(v) = msg.first_float() {
                                d.fader = v.clamp(0.0, 1.0);
                                res.console_changed = true;
                            }
                        }
                        "on" => {
                            if is_get {
                                res.reply = Some(OscMessage::new(addr, vec![OscArg::Int(if d.mute { 0 } else { 1 })]));
                            } else if let Some(v) = msg.first_int() {
                                d.mute = v == 0;
                                res.console_changed = true;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        // /config/mute/1..6
        ["config", "mute", mg_s] => {
            if let Ok(num) = mg_s.parse::<usize>() {
                if (1..=6).contains(&num) {
                    let mg = &mut console.mute_groups[num - 1];
                    if is_get {
                        res.reply = Some(OscMessage::new(addr, vec![OscArg::Int(if mg.active { 1 } else { 0 })]));
                    } else if let Some(v) = msg.first_int() {
                        mg.active = v != 0;
                        res.console_changed = true;
                    }
                }
            }
        }
        _ => {}
    }

    res
}
