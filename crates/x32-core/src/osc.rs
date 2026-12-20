use crate::ConsoleState;

/// OSC 1.0 argument types used by Behringer X32 / X32-Edit / Mixing Station.
#[derive(Debug, Clone, PartialEq)]
pub enum OscArg {
    Float(f32),
    Int(i32),
    Str(String),
}

/// Decoded OSC 1.0 message.
#[derive(Debug, Clone, PartialEq)]
pub struct OscMessage {
    pub address: String,
    pub args: Vec<OscArg>,
}

fn push_padded_str(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(s.as_bytes());
    out.push(0);
    while !out.len().is_multiple_of(4) {
        out.push(0);
    }
}

fn read_padded_str(bytes: &[u8], cursor: &mut usize) -> Result<String, &'static str> {
    let start = *cursor;
    if start >= bytes.len() {
        return Err("Unerwartetes Ende beim Lesen eines OSC-Strings");
    }
    let nul_rel = bytes[start..]
        .iter()
        .position(|&b| b == 0)
        .ok_or("Fehlende Null-Terminierung im OSC-String")?;
    let end = start + nul_rel;
    let s = std::str::from_utf8(&bytes[start..end])
        .map_err(|_| "Ungültiges UTF-8 im OSC-String")?
        .to_string();
    let padded_len = (nul_rel + 1).div_ceil(4) * 4;
    if start + padded_len > bytes.len() {
        *cursor = bytes.len();
    } else {
        *cursor = start + padded_len;
    }
    Ok(s)
}

impl OscMessage {
    pub fn new(address: impl Into<String>, args: Vec<OscArg>) -> Self {
        Self {
            address: address.into(),
            args,
        }
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(64);
        push_padded_str(&mut out, &self.address);
        let mut tags = String::with_capacity(1 + self.args.len());
        tags.push(',');
        for arg in &self.args {
            match arg {
                OscArg::Float(_) => tags.push('f'),
                OscArg::Int(_) => tags.push('i'),
                OscArg::Str(_) => tags.push('s'),
            }
        }
        push_padded_str(&mut out, &tags);
        for arg in &self.args {
            match arg {
                OscArg::Float(f) => out.extend_from_slice(&f.to_be_bytes()),
                OscArg::Int(i) => out.extend_from_slice(&i.to_be_bytes()),
                OscArg::Str(s) => push_padded_str(&mut out, s),
            }
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.is_empty() || bytes[0] != b'/' {
            return Err("Kein gültiges OSC-Paket (muss mit '/' beginnen)");
        }
        let mut cursor = 0;
        let address = read_padded_str(bytes, &mut cursor)?;
        let mut args = Vec::new();
        if cursor < bytes.len() {
            let tags = read_padded_str(bytes, &mut cursor)?;
            if let Some(tag_chars) = tags.strip_prefix(',') {
                for ch in tag_chars.chars() {
                    match ch {
                        'f' => {
                            if cursor + 4 > bytes.len() {
                                return Err("OSC Float abgeschnitten");
                            }
                            let val = f32::from_be_bytes([
                                bytes[cursor],
                                bytes[cursor + 1],
                                bytes[cursor + 2],
                                bytes[cursor + 3],
                            ]);
                            cursor += 4;
                            args.push(OscArg::Float(val));
                        }
                        'i' => {
                            if cursor + 4 > bytes.len() {
                                return Err("OSC Int abgeschnitten");
                            }
                            let val = i32::from_be_bytes([
                                bytes[cursor],
                                bytes[cursor + 1],
                                bytes[cursor + 2],
                                bytes[cursor + 3],
                            ]);
                            cursor += 4;
                            args.push(OscArg::Int(val));
                        }
                        's' => {
                            let s = read_padded_str(bytes, &mut cursor)?;
                            args.push(OscArg::Str(s));
                        }
                        _ => {}
                    }
                }
            }
        }
        Ok(Self { address, args })
    }
}

fn parse_1based(seg: &str, max: usize) -> Option<usize> {
    let n: usize = seg.parse().ok()?;
    if (1..=max).contains(&n) {
        Some(n - 1)
    } else {
        None
    }
}

fn arg_as_f32(args: &[OscArg]) -> Option<f32> {
    match args.first()? {
        OscArg::Float(f) if f.is_finite() => Some(*f),
        OscArg::Int(i) => Some(*i as f32),
        _ => None,
    }
}

fn arg_as_bool(args: &[OscArg]) -> Option<bool> {
    match args.first()? {
        OscArg::Int(i) => Some(*i != 0),
        OscArg::Float(f) => Some(*f >= 0.5),
        _ => None,
    }
}

/// Applies an incoming X32 OSC message to `ConsoleState` (and handles queries).
/// Returns `(state_changed, optional_reply)`.
pub fn apply_osc_to_console(
    msg: &OscMessage,
    console: &mut ConsoleState,
) -> (bool, Option<OscMessage>) {
    let addr = msg.address.as_str();
    match addr {
        "/xinfo" => {
            return (
                false,
                Some(OscMessage::new(
                    "/xinfo",
                    vec![
                        OscArg::Str("127.0.0.1".to_string()),
                        OscArg::Str("X32-Emulator".to_string()),
                        OscArg::Str("X32C".to_string()),
                        OscArg::Str("4.06".to_string()),
                    ],
                )),
            );
        }
        "/info" => {
            return (
                false,
                Some(OscMessage::new(
                    "/info",
                    vec![
                        OscArg::Str("V2.07".to_string()),
                        OscArg::Str("X32-Emulator".to_string()),
                        OscArg::Str("X32C".to_string()),
                        OscArg::Str("4.06".to_string()),
                    ],
                )),
            );
        }
        "/xremote" => return (false, None),
        "/-action/clearsolo" => {
            if arg_as_bool(&msg.args) == Some(true) {
                console.clear_all_solos();
                return (true, None);
            }
            return (false, None);
        }
        _ => {}
    }

    let parts: Vec<&str> = addr.trim_start_matches('/').split('/').collect();
    match parts.as_slice() {
        ["ch", ch_s, "mix", "fader"] => {
            if let Some(ch) = parse_1based(ch_s, 32) {
                if let Some(v) = arg_as_f32(&msg.args) {
                    console.channels[ch].fader = v.clamp(0.0, 1.0);
                    return (true, None);
                }
                return (
                    false,
                    Some(OscMessage::new(
                        addr,
                        vec![OscArg::Float(console.channels[ch].fader)],
                    )),
                );
            }
        }
        ["ch", ch_s, "mix", "on"] => {
            if let Some(ch) = parse_1based(ch_s, 32) {
                if let Some(on) = arg_as_bool(&msg.args) {
                    console.channels[ch].mute = !on;
                    return (true, None);
                }
                return (
                    false,
                    Some(OscMessage::new(
                        addr,
                        vec![OscArg::Int(i32::from(!console.channels[ch].mute))],
                    )),
                );
            }
        }
        ["ch", ch_s, "mix", "pan"] => {
            if let Some(ch) = parse_1based(ch_s, 32) {
                if let Some(v) = arg_as_f32(&msg.args) {
                    console.channels[ch].pan = (v.clamp(0.0, 1.0) * 2.0) - 1.0;
                    return (true, None);
                }
                let pan01 = (console.channels[ch].pan * 0.5 + 0.5).clamp(0.0, 1.0);
                return (false, Some(OscMessage::new(addr, vec![OscArg::Float(pan01)])));
            }
        }
        ["ch", ch_s, "config", "name"] => {
            if let Some(ch) = parse_1based(ch_s, 32) {
                if let Some(OscArg::Str(name)) = msg.args.first() {
                    console.channels[ch].scribble.name = name.chars().take(12).collect();
                    return (true, None);
                }
                return (
                    false,
                    Some(OscMessage::new(
                        addr,
                        vec![OscArg::Str(console.channels[ch].scribble.name.clone())],
                    )),
                );
            }
        }
        ["ch", ch_s, "mix", bus_s, "level"] => {
            if let (Some(ch), Some(bus)) = (parse_1based(ch_s, 32), parse_1based(bus_s, 16)) {
                if let Some(v) = arg_as_f32(&msg.args) {
                    console.channels[ch].sends[bus].level = v.clamp(0.0, 1.0);
                    return (true, None);
                }
                return (
                    false,
                    Some(OscMessage::new(
                        addr,
                        vec![OscArg::Float(console.channels[ch].sends[bus].level)],
                    )),
                );
            }
        }
        ["bus", bus_s, "mix", "fader"] => {
            if let Some(bus) = parse_1based(bus_s, 16) {
                if let Some(v) = arg_as_f32(&msg.args) {
                    console.mix_buses[bus].fader = v.clamp(0.0, 1.0);
                    return (true, None);
                }
                return (
                    false,
                    Some(OscMessage::new(
                        addr,
                        vec![OscArg::Float(console.mix_buses[bus].fader)],
                    )),
                );
            }
        }
        ["bus", bus_s, "mix", "on"] => {
            if let Some(bus) = parse_1based(bus_s, 16) {
                if let Some(on) = arg_as_bool(&msg.args) {
                    console.mix_buses[bus].mute = !on;
                    return (true, None);
                }
                return (
                    false,
                    Some(OscMessage::new(
                        addr,
                        vec![OscArg::Int(i32::from(!console.mix_buses[bus].mute))],
                    )),
                );
            }
        }
        ["dca", dca_s, "fader"] => {
            if let Some(dca) = parse_1based(dca_s, 8) {
                if let Some(v) = arg_as_f32(&msg.args) {
                    console.dcas[dca].fader = v.clamp(0.0, 1.0);
                    return (true, None);
                }
                return (
                    false,
                    Some(OscMessage::new(
                        addr,
                        vec![OscArg::Float(console.dcas[dca].fader)],
                    )),
                );
            }
        }
        ["dca", dca_s, "on"] => {
            if let Some(dca) = parse_1based(dca_s, 8) {
                if let Some(on) = arg_as_bool(&msg.args) {
                    console.dcas[dca].mute = !on;
                    return (true, None);
                }
                return (
                    false,
                    Some(OscMessage::new(
                        addr,
                        vec![OscArg::Int(i32::from(!console.dcas[dca].mute))],
                    )),
                );
            }
        }
        ["fxrtn", fx_s, "mix", "fader"] => {
            if let Some(fx) = parse_1based(fx_s, 4) {
                if let Some(v) = arg_as_f32(&msg.args) {
                    console.fx_returns[fx].fader = v.clamp(0.0, 1.0);
                    return (true, None);
                }
                return (
                    false,
                    Some(OscMessage::new(
                        addr,
                        vec![OscArg::Float(console.fx_returns[fx].fader)],
                    )),
                );
            }
        }
        ["fxrtn", fx_s, "mix", "on"] => {
            if let Some(fx) = parse_1based(fx_s, 4) {
                if let Some(on) = arg_as_bool(&msg.args) {
                    console.fx_returns[fx].mute = !on;
                    return (true, None);
                }
                return (
                    false,
                    Some(OscMessage::new(
                        addr,
                        vec![OscArg::Int(i32::from(!console.fx_returns[fx].mute))],
                    )),
                );
            }
        }
        ["main", "st", "mix", "fader"] => {
            if let Some(v) = arg_as_f32(&msg.args) {
                console.main_bus.lr_fader = v.clamp(0.0, 1.0);
                return (true, None);
            }
            return (
                false,
                Some(OscMessage::new(
                    addr,
                    vec![OscArg::Float(console.main_bus.lr_fader)],
                )),
            );
        }
        ["main", "st", "mix", "on"] => {
            if let Some(on) = arg_as_bool(&msg.args) {
                console.main_bus.lr_mute = !on;
                return (true, None);
            }
            return (
                false,
                Some(OscMessage::new(
                    addr,
                    vec![OscArg::Int(i32::from(!console.main_bus.lr_mute))],
                )),
            );
        }
        ["-stat", "solosw", ch_s] => {
            if let Some(ch) = parse_1based(ch_s, 32) {
                if let Some(on) = arg_as_bool(&msg.args) {
                    console.channels[ch].solo = on;
                    return (true, None);
                }
                return (
                    false,
                    Some(OscMessage::new(
                        addr,
                        vec![OscArg::Int(i32::from(console.channels[ch].solo))],
                    )),
                );
            }
        }
        _ => {}
    }

    (false, None)
}
