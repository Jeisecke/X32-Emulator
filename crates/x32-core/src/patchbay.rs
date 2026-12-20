use serde::{Deserialize, Serialize};

/// Type of microphone/source connected at a virtual stage stem output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MicType {
    /// Dynamic microphone or passive source (does not require +48V)
    Dynamic,
    /// Condenser microphone or active DI (requires +48V phantom power from X32 preamp)
    Condenser48V,
    /// Line-level instrument/DI output (does not require +48V)
    Line,
}

impl MicType {
    pub const ALL: [Self; 3] = [Self::Dynamic, Self::Condenser48V, Self::Line];

    pub fn label(self) -> &'static str {
        match self {
            Self::Dynamic => "Dynamic Mic",
            Self::Condenser48V => "Condenser (+48V)",
            Self::Line => "Line / Active",
        }
    }
}

/// Physical cable/connector standard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CableKind {
    Xlr,
    Trs,
    Aes50Cat5,
    Usb,
}

impl CableKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Xlr => "XLR",
            Self::Trs => "TRS 6.3mm",
            Self::Aes50Cat5 => "AES50 Cat5e",
            Self::Usb => "USB-B",
        }
    }
}

/// Virtual Behringer S16 Stagebox connected via AES50 Cat5e.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageboxUnit {
    pub id: usize,         // stable id in 0..4
    pub name: String,      // e.g. "Behringer S16 #1"
    pub aes50_port: usize, // 0 = AES50-A, 1 = AES50-B
    pub aes50_slot: usize, // 0 = Ch 1-16, 1 = Ch 17-32
}

/// Resolved input source feeding a Local In or S16 Stagebox preamp jack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PatchInputSource {
    StageStem(usize), // 0..32
    LiveIn(usize),    // 0..2
}

/// Unique physical jack identifier across Stage, S16 Stageboxes, X32 Compact Rear Panel, and PA/Monitoring.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JackId {
    // Stage / Multitrack / Live Audio source outputs
    StageStemOut(usize), // 0..32
    LiveAudioIn(usize),  // 0..2 (hardware mic/interface input)
    MultitrackUsbOut,

    // Virtual Behringer S16 Stagebox #0 (legacy variant kept for serde compatibility)
    S16In(usize),  // 0..16 (XLR Female)
    S16Out(usize), // 0..8 (XLR Male)
    S16Aes50A,     // AES50-A Cat5e port

    // Additional virtual Behringer S16 Stageboxes (box_idx >= 1)
    StageboxIn { box_idx: usize, ch: usize },
    StageboxOut { box_idx: usize, ch: usize },
    StageboxAes50 { box_idx: usize },

    // X32 Compact Rear Panel Inputs
    X32LocalIn(usize), // 0..16 (XLR Female)
    X32AuxIn(usize),   // 0..6 (TRS)
    X32UsbCard,        // USB-B Card port
    X32Aes50(usize),   // 0=A, 1=B

    // X32 Compact Rear Panel Outputs
    X32XlrOut(usize),     // 0..8 (XLR Male)
    X32AuxOut(usize),     // 0..6 (TRS)
    X32MonitorOut(usize), // 0=L, 1=R (TRS)

    // PA & Stage Monitors
    MainPaIn(usize),     // 0=L, 1=R (XLR Female)
    SubwooferIn,         // XLR Female
    StageWedgeIn(usize), // 0..4 (XLR Female)
}

impl JackId {
    pub fn stagebox_in(box_idx: usize, ch: usize) -> Self {
        if box_idx == 0 {
            Self::S16In(ch)
        } else {
            Self::StageboxIn { box_idx, ch }
        }
    }

    pub fn stagebox_out(box_idx: usize, ch: usize) -> Self {
        if box_idx == 0 {
            Self::S16Out(ch)
        } else {
            Self::StageboxOut { box_idx, ch }
        }
    }

    pub fn stagebox_aes50(box_idx: usize) -> Self {
        if box_idx == 0 {
            Self::S16Aes50A
        } else {
            Self::StageboxAes50 { box_idx }
        }
    }

    pub fn as_stagebox_out(self) -> Option<(usize, usize)> {
        match self {
            Self::S16Out(ch) => Some((0, ch)),
            Self::StageboxOut { box_idx, ch } => Some((box_idx, ch)),
            _ => None,
        }
    }

    pub fn belongs_to_stagebox(self, box_idx: usize) -> bool {
        match self {
            Self::S16In(_) | Self::S16Out(_) | Self::S16Aes50A => box_idx == 0,
            Self::StageboxIn { box_idx: b, .. }
            | Self::StageboxOut { box_idx: b, .. }
            | Self::StageboxAes50 { box_idx: b } => b == box_idx,
            _ => false,
        }
    }

    pub fn is_output(self) -> bool {
        matches!(
            self,
            Self::StageStemOut(_)
                | Self::LiveAudioIn(_)
                | Self::MultitrackUsbOut
                | Self::S16Out(_)
                | Self::S16Aes50A
                | Self::StageboxOut { .. }
                | Self::StageboxAes50 { .. }
                | Self::X32XlrOut(_)
                | Self::X32AuxOut(_)
                | Self::X32MonitorOut(_)
        )
    }

    pub fn is_input(self) -> bool {
        !self.is_output()
    }

    pub fn cable_kind(self) -> CableKind {
        match self {
            Self::StageStemOut(_)
            | Self::LiveAudioIn(_)
            | Self::S16In(_)
            | Self::S16Out(_)
            | Self::StageboxIn { .. }
            | Self::StageboxOut { .. }
            | Self::X32LocalIn(_)
            | Self::X32XlrOut(_)
            | Self::MainPaIn(_)
            | Self::SubwooferIn
            | Self::StageWedgeIn(_) => CableKind::Xlr,
            Self::X32AuxIn(_) | Self::X32AuxOut(_) | Self::X32MonitorOut(_) => CableKind::Trs,
            Self::X32Aes50(_) | Self::S16Aes50A | Self::StageboxAes50 { .. } => {
                CableKind::Aes50Cat5
            }
            Self::MultitrackUsbOut | Self::X32UsbCard => CableKind::Usb,
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::StageStemOut(i) => format!("Stage Stem {}", i + 1),
            Self::LiveAudioIn(0) => "Live Audio In 1 (L)".to_string(),
            Self::LiveAudioIn(_) => "Live Audio In 2 (R)".to_string(),
            Self::MultitrackUsbOut => "PC Multitrack USB".to_string(),
            Self::S16In(i) => format!("S16 #1 In {}", i + 1),
            Self::S16Out(i) => format!("S16 #1 Out {}", i + 1),
            Self::S16Aes50A => "S16 #1 AES50".to_string(),
            Self::StageboxIn { box_idx, ch } => format!("S16 #{} In {}", box_idx + 1, ch + 1),
            Self::StageboxOut { box_idx, ch } => format!("S16 #{} Out {}", box_idx + 1, ch + 1),
            Self::StageboxAes50 { box_idx } => format!("S16 #{} AES50", box_idx + 1),
            Self::X32LocalIn(i) => format!("X32 Local In {}", i + 1),
            Self::X32AuxIn(i) => format!("X32 Aux In {}", i + 1),
            Self::X32UsbCard => "X32 X-USB Card".to_string(),
            Self::X32Aes50(0) => "X32 AES50 A".to_string(),
            Self::X32Aes50(_) => "X32 AES50 B".to_string(),
            Self::X32XlrOut(i) => format!("X32 XLR Out {}", i + 1),
            Self::X32AuxOut(i) => format!("X32 Aux Out {}", i + 1),
            Self::X32MonitorOut(0) => "X32 Monitor L".to_string(),
            Self::X32MonitorOut(_) => "X32 Monitor R".to_string(),
            Self::MainPaIn(0) => "Main PA Left".to_string(),
            Self::MainPaIn(_) => "Main PA Right".to_string(),
            Self::SubwooferIn => "Main Subwoofer".to_string(),
            Self::StageWedgeIn(i) => format!("Stage Wedge {}", i + 1),
        }
    }
}

/// Visual color palette for virtual patch cables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CableColor {
    Black,
    Red,
    Blue,
    Yellow,
    Green,
    Orange,
}

impl CableColor {
    pub const ALL: [Self; 6] = [
        Self::Black,
        Self::Red,
        Self::Blue,
        Self::Yellow,
        Self::Green,
        Self::Orange,
    ];

    pub fn rgb(self) -> [u8; 3] {
        match self {
            Self::Black => [52, 56, 66],
            Self::Red => [215, 65, 65],
            Self::Blue => [65, 145, 235],
            Self::Yellow => [235, 195, 50],
            Self::Green => [60, 190, 95],
            Self::Orange => [235, 125, 45],
        }
    }
}

/// A physical virtual cable connecting an output jack to an input jack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cable {
    pub from: JackId,
    pub to: JackId,
    pub kind: CableKind,
    pub color: CableColor,
}

/// What the user physically listens to through their real computer speakers/headphones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ListenPoint {
    MainPa,
    HeadphonesSolo,
    StageWedge(usize), // 0..4
}

impl ListenPoint {
    pub fn label(self) -> String {
        match self {
            Self::MainPa => "Main PA (FOH)".to_string(),
            Self::HeadphonesSolo => "Kopfhörer (Solo/Mon)".to_string(),
            Self::StageWedge(i) => format!("Bühnenmonitor (Wedge {})", i + 1),
        }
    }
}

/// Complete physical wiring state between Stage, X32 Compact Rear Panel, and PA/Monitoring.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PatchbayState {
    pub cables: Vec<Cable>,
    #[serde(default)]
    pub stageboxes: Vec<StageboxUnit>,
    pub stage_mic_types: [MicType; 32],
    pub stage_stem_labels: [String; 32],
    pub listen_point: ListenPoint,
    /// Optional feedback simulator for learning monitor ringing/GEQ notches
    pub feedback_sim_on: bool,
    pub feedback_sim_freq_hz: f32,
}

impl Default for PatchbayState {
    fn default() -> Self {
        let mut state = Self {
            cables: Vec::new(),
            stageboxes: Vec::new(),
            stage_mic_types: [MicType::Dynamic; 32],
            stage_stem_labels: std::array::from_fn(|i| format!("Track {:02}", i + 1)),
            listen_point: ListenPoint::MainPa,
            feedback_sim_on: false,
            feedback_sim_freq_hz: 1250.0,
        };
        state.quick_patch_default();
        state
    }
}

impl PatchbayState {
    /// Checks if two jacks can be legally connected (one output, one input, same connector kind).
    pub fn can_connect(a: JackId, b: JackId) -> Result<(JackId, JackId, CableKind), &'static str> {
        if a == b {
            return Err("Ein Anschluss kann nicht mit sich selbst verbunden werden.");
        }
        let (from, to) = if a.is_output() && b.is_input() {
            (a, b)
        } else if b.is_output() && a.is_input() {
            (b, a)
        } else {
            return Err("Es muss immer ein Ausgang mit einem Eingang verbunden werden.");
        };

        if from.cable_kind() != to.cable_kind() {
            return Err("Steckertypen sind inkompatibel (z. B. XLR vs. TRS vs. USB).");
        }

        Ok((from, to, from.cable_kind()))
    }

    /// Connects two jacks, replacing any existing cable plugged into the same destination input.
    /// AES50 ports allow daisy-chaining multiple stageboxes onto the same X32 AES50-A/B jack.
    pub fn connect(&mut self, a: JackId, b: JackId, color: CableColor) -> Result<(), &'static str> {
        let (from, to, kind) = Self::can_connect(a, b)?;
        if matches!(to, JackId::X32Aes50(_)) {
            self.cables.retain(|c| c.from != from);
        } else {
            self.cables.retain(|c| c.to != to);
        }
        self.cables.push(Cable {
            from,
            to,
            kind,
            color,
        });
        Ok(())
    }

    /// Adds a virtual Behringer S16 stagebox (up to 4 total) and links it via AES50 Cat5e.
    pub fn add_stagebox(&mut self) -> Option<usize> {
        let id = (0..4).find(|cand| !self.stageboxes.iter().any(|u| u.id == *cand))?;
        let preferred = [(0usize, 0usize), (0, 1), (1, 0), (1, 1)];
        let (aes50_port, aes50_slot) = preferred
            .into_iter()
            .find(|&(p, s)| {
                !self
                    .stageboxes
                    .iter()
                    .any(|u| u.aes50_port == p && u.aes50_slot == s)
            })
            .unwrap_or((id / 2, id % 2));
        self.stageboxes.push(StageboxUnit {
            id,
            name: format!("Behringer S16 #{}", id + 1),
            aes50_port,
            aes50_slot,
        });
        let _ = self.connect(
            JackId::stagebox_aes50(id),
            JackId::X32Aes50(aes50_port),
            CableColor::Blue,
        );
        Some(id)
    }

    /// Removes a virtual S16 stagebox and disconnects all cables attached to it.
    pub fn remove_stagebox(&mut self, id: usize) {
        self.stageboxes.retain(|u| u.id != id);
        self.cables
            .retain(|c| !c.from.belongs_to_stagebox(id) && !c.to.belongs_to_stagebox(id));
    }

    /// Updates the AES50 port (0=A, 1=B) and slot (0=Ch 1-16, 1=Ch 17-32) for a stagebox.
    pub fn set_stagebox_aes50(&mut self, id: usize, port: usize, slot: usize) {
        let port = port.min(1);
        let slot = slot.min(1);
        if let Some(u) = self.stageboxes.iter_mut().find(|u| u.id == id) {
            u.aes50_port = port;
            u.aes50_slot = slot;
        }
        let _ = self.connect(
            JackId::stagebox_aes50(id),
            JackId::X32Aes50(port),
            CableColor::Blue,
        );
    }

    /// Patches up to 16 consecutive stage stems starting at `start_stem` into the given stagebox.
    pub fn quick_patch_stagebox_stems(&mut self, id: usize, start_stem: usize) {
        for i in 0..16 {
            let stem = start_stem + i;
            if stem >= 32 {
                break;
            }
            let color = match i % 4 {
                0 => CableColor::Green,
                1 => CableColor::Blue,
                2 => CableColor::Yellow,
                _ => CableColor::Black,
            };
            let _ = self.connect(
                JackId::StageStemOut(stem),
                JackId::stagebox_in(id, i),
                color,
            );
        }
    }

    /// Disconnects any cable attached to the specified jack (as source or destination).
    pub fn disconnect_jack(&mut self, jack: JackId) {
        self.cables.retain(|c| c.from != jack && c.to != jack);
    }

    /// Removes all cables.
    pub fn disconnect_all(&mut self) {
        self.cables.clear();
    }

    /// Standard live setup wiring:
    /// - Stage Stems 1..16 -> X32 Local In 1..16 (XLR)
    /// - Multitrack USB -> X32 X-USB Card (USB)
    /// - X32 XLR Out 1..4 -> Stage Wedge 1..4 (XLR)
    /// - X32 XLR Out 7..8 -> Main PA L/R (XLR)
    pub fn quick_patch_default(&mut self) {
        self.cables.clear();
        self.stageboxes.clear();
        for i in 0..16 {
            let color = match i % 4 {
                0 => CableColor::Black,
                1 => CableColor::Blue,
                2 => CableColor::Green,
                _ => CableColor::Yellow,
            };
            let _ = self.connect(JackId::StageStemOut(i), JackId::X32LocalIn(i), color);
        }
        let _ = self.connect(
            JackId::MultitrackUsbOut,
            JackId::X32UsbCard,
            CableColor::Blue,
        );
        for w in 0..4 {
            let _ = self.connect(
                JackId::X32XlrOut(w),
                JackId::StageWedgeIn(w),
                CableColor::Orange,
            );
        }
        let _ = self.connect(JackId::X32XlrOut(6), JackId::MainPaIn(0), CableColor::Red);
        let _ = self.connect(JackId::X32XlrOut(7), JackId::MainPaIn(1), CableColor::Red);
    }

    /// Full 32-channel wiring with a virtual Behringer S16 Stagebox on AES50-A:
    /// - Stage Stems 1..16 -> X32 Local In 1..16
    /// - Stage Stems 17..32 -> S16 #1 In 1..16 (via AES50-A Cat5e)
    /// - Multitrack USB -> X32 X-USB Card
    /// - X32 XLR Out 1..4 -> Stage Wedge 1..4
    /// - X32 XLR Out 7..8 -> Main PA L/R
    pub fn quick_patch_with_s16(&mut self) {
        self.quick_patch_default();
        if let Some(id) = self.add_stagebox() {
            self.quick_patch_stagebox_stems(id, 16);
        }
    }

    /// Returns the source jack currently plugged into `dest`, if any.
    pub fn source_for_input(&self, dest: JackId) -> Option<JackId> {
        self.cables.iter().find(|c| c.to == dest).map(|c| c.from)
    }

    /// Returns true if the X32 X-USB Card is physically cabled to the Multitrack USB source.
    pub fn is_usb_connected(&self) -> bool {
        self.source_for_input(JackId::X32UsbCard) == Some(JackId::MultitrackUsbOut)
    }

    /// Returns `Some(0)` if stagebox `id` is connected to AES50-A, `Some(1)` for AES50-B, or `None`.
    pub fn stagebox_connected_port(&self, id: usize) -> Option<usize> {
        let jack = JackId::stagebox_aes50(id);
        self.cables.iter().find_map(|c| {
            if c.from == jack {
                match c.to {
                    JackId::X32Aes50(p) => Some(p),
                    _ => None,
                }
            } else {
                None
            }
        })
    }

    /// Returns `Some(0)` if the primary virtual S16 Stagebox (#0) is connected to AES50-A, `Some(1)` for AES50-B, or `None`.
    pub fn s16_connected_port(&self) -> Option<usize> {
        self.stagebox_connected_port(0)
    }

    /// Resolves which input source (`StageStem` or `LiveIn`) feeds `X32LocalIn(local_idx)`.
    pub fn input_source_for_local_in(&self, local_idx: usize) -> Option<PatchInputSource> {
        match self.source_for_input(JackId::X32LocalIn(local_idx)) {
            Some(JackId::StageStemOut(stem_idx)) if stem_idx < 32 => {
                Some(PatchInputSource::StageStem(stem_idx))
            }
            Some(JackId::LiveAudioIn(li)) if li < 2 => Some(PatchInputSource::LiveIn(li)),
            _ => None,
        }
    }

    /// Resolves which input source (`StageStem` or `LiveIn`) feeds input `ch` of stagebox `box_idx`.
    pub fn input_source_for_stagebox_in(
        &self,
        box_idx: usize,
        ch: usize,
    ) -> Option<PatchInputSource> {
        match self.source_for_input(JackId::stagebox_in(box_idx, ch)) {
            Some(JackId::StageStemOut(stem_idx)) if stem_idx < 32 => {
                Some(PatchInputSource::StageStem(stem_idx))
            }
            Some(JackId::LiveAudioIn(li)) if li < 2 => Some(PatchInputSource::LiveIn(li)),
            _ => None,
        }
    }

    /// Resolves which input source (`StageStem` or `LiveIn`) feeds `S16In(s16_idx)`.
    pub fn input_source_for_s16_in(&self, s16_idx: usize) -> Option<PatchInputSource> {
        self.input_source_for_stagebox_in(0, s16_idx)
    }

    /// Resolves which `StageStemOut(idx)` feeds `X32LocalIn(local_idx)`, if any.
    pub fn stage_stem_for_local_in(&self, local_idx: usize) -> Option<usize> {
        match self.input_source_for_local_in(local_idx) {
            Some(PatchInputSource::StageStem(stem_idx)) => Some(stem_idx),
            _ => None,
        }
    }

    /// Resolves which `StageStemOut(idx)` feeds `X32AuxIn(aux_idx)`, if any.
    pub fn stage_stem_for_aux_in(&self, aux_idx: usize) -> Option<usize> {
        match self.source_for_input(JackId::X32AuxIn(aux_idx)) {
            Some(JackId::StageStemOut(stem_idx)) => Some(stem_idx),
            _ => None,
        }
    }
}
