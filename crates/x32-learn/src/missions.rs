use x32_core::{
    ConsoleState, InputBlockSource, JackId, ListenPoint, MeterSnapshot, MicType, OutputSource,
    PatchbayState, SendTapPoint,
};

/// UI area hint to highlight for the learner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HighlightArea {
    Transport,
    Patchbay,
    Preamp,
    Gate,
    Dynamics,
    Equalizer,
    Faders,
    SendsOnFader,
    TftRouting,
    TftEffects,
    ScenesAndDca,
    ListenPoint,
}

impl HighlightArea {
    pub fn label(self) -> &'static str {
        match self {
            Self::Transport => "Stems / Transport",
            Self::Patchbay => "Patchbay / Rückseite",
            Self::Preamp => "Channel Strip: Preamp / Config",
            Self::Gate => "Channel Strip: Gate",
            Self::Dynamics => "Channel Strip: Dynamics",
            Self::Equalizer => "Channel Strip: Equalizer / TFT EQ",
            Self::Faders => "Kanal- & Main-Fader",
            Self::SendsOnFader => "Sends on Fader & Bus-Sends",
            Self::TftRouting => "TFT: ROUTING",
            Self::TftEffects => "TFT: EFFECTS",
            Self::ScenesAndDca => "DCA & Szenen",
            Self::ListenPoint => "Hörpunkt-Auswahl",
        }
    }
}

/// One validated step within a learning mission.
pub struct MissionStep {
    pub title: &'static str,
    pub instruction: &'static str,
    pub hint: &'static str,
    pub highlight: HighlightArea,
    pub check: fn(&ConsoleState, &PatchbayState, &MeterSnapshot) -> bool,
}

/// A structured live-mixing lesson.
pub struct Mission {
    pub id: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub steps: Vec<MissionStep>,
}

/// Returns the 6 built-in German X32 Compact learning missions.
pub fn all_missions() -> Vec<Mission> {
    vec![
        mission_1_cables_and_signal(),
        mission_2_gain_staging(),
        mission_3_channel_strip(),
        mission_4_monitor_sends_on_fader(),
        mission_5_fx_routing(),
        mission_6_virtual_soundcheck(),
    ]
}

fn mission_1_cables_and_signal() -> Mission {
    Mission {
        id: "m1_signal",
        title: "1. Kabel & Signalfluss",
        subtitle: "Vom Bühnen-Stem über Local In bis zur Main PA",
        steps: vec![
            MissionStep {
                title: "Stage Stem 1 -> Local In 1 patchen",
                instruction: "Verbinde im Tab 'Patchbay / Rückseite' mindestens Stage Stem 1 per XLR-Kabel mit X32 Local In 1.",
                hint: "Ziehe ein Kabel von 'Stage Stem 1' (oben) auf 'Local In 1' (X32 Rückseite) oder klicke auf 'Standard-Verkabelung'.",
                highlight: HighlightArea::Patchbay,
                check: |_c, pb, _m| pb.stage_stem_for_local_in(0).is_some(),
            },
            MissionStep {
                title: "XLR Out 7/8 -> Main PA L/R verbinden",
                instruction: "Verbinde X32 XLR Out 7 mit Main PA Left und X32 XLR Out 8 mit Main PA Right.",
                hint: "Auf der X32-Rückseite liefern XLR Out 7 & 8 standardmäßig Main L & Main R.",
                highlight: HighlightArea::Patchbay,
                check: |_c, pb, _m| {
                    pb.source_for_input(JackId::MainPaIn(0)) == Some(JackId::X32XlrOut(6))
                        && pb.source_for_input(JackId::MainPaIn(1)) == Some(JackId::X32XlrOut(7))
                },
            },
            MissionStep {
                title: "Kanal 1 & Main LR Fader öffnen",
                instruction: "Schiebe den Fader von Kanal 1 mindestens auf -10 dB (ca. Mitte) und stelle sicher, dass Main LR nicht gemutet ist und offen steht.",
                hint: "Wähle Layer 'CH 1-8', ziehe Fader 1 hoch (Doppelklick setzt auf 0 dB Unity) und prüfe Main LR rechts.",
                highlight: HighlightArea::Faders,
                check: |c, _pb, _m| {
                    !c.is_channel_muted(0)
                        && c.channels[0].fader >= 0.45
                        && !c.main_bus.lr_mute
                        && c.main_bus.lr_fader >= 0.50
                },
            },
            MissionStep {
                title: "Signal an der Main PA messen",
                instruction: "Starte unter 'Stems / Transport' entweder deine Multitrack-Stems oder das Testsignal, bis Pegel an der Main PA ankommt.",
                hint: "Im Transport-Tab kannst du WAV/MP3/FLAC-Dateien laden oder für den schnellen Test 'Testsignal (4-Spur)' einschalten.",
                highlight: HighlightArea::Transport,
                check: |_c, _pb, m| m.main_pa_db[0] > -45.0 || m.main_pa_db[1] > -45.0,
            },
        ],
    }
}

fn mission_2_gain_staging() -> Mission {
    Mission {
        id: "m2_gain",
        title: "2. Gain Staging & +48V",
        subtitle: "Kondensatormikrofone speisen, Preamp einpegeln & Trittschall filtern",
        steps: vec![
            MissionStep {
                title: "Quelle 1 auf Kondensatormikrofon stellen",
                instruction: "Schalte im Patchbay bei Stage Stem 1 den Mikrofontyp auf 'Condenser (+48V)'.",
                hint: "Unter 'Bühnen-Stems' im Patchbay findest du pro Spur den Wahlschalter Dynamic / Condenser (+48V) / Line.",
                highlight: HighlightArea::Patchbay,
                check: |_c, pb, _m| pb.stage_mic_types[0] == MicType::Condenser48V,
            },
            MissionStep {
                title: "+48V Phantomspeisung auf Ch 1 aktivieren",
                instruction: "Aktiviere im Channel Strip (Config/Preamp) für Kanal 1 den '+48V'-Taster.",
                hint: "Kanal 1 mit SELECT wählen, dann oben links im Preamp-Bereich '+48V' einschalten (rote LED).",
                highlight: HighlightArea::Preamp,
                check: |c, _pb, _m| c.channels[0].preamp.phantom_48v,
            },
            MissionStep {
                title: "Preamp-Gain sauber einpegeln (-24..-6 dBFS)",
                instruction: "Stelle den Gain von Kanal 1 so ein, dass das Pre-Fader-Meter sauber zwischen -24 dBFS und -6 dBFS liegt (kein Clipping!).",
                hint: "Drehe am GAIN-Encoder auf Kanal 1 und beobachte das grüne/gelbe LED-Meter bei laufendem Audio.",
                highlight: HighlightArea::Preamp,
                check: |c, _pb, m| {
                    c.channels[0].preamp.gain_db.abs() > 0.5
                        && m.ch_pre_db[0] >= -24.0
                        && m.ch_pre_db[0] <= -4.0
                },
            },
            MissionStep {
                title: "Low-Cut (HPF) aktivieren",
                instruction: "Schalte auf Kanal 1 den Low-Cut (High-Pass Filter) ein und setze ihn auf mindestens 60 Hz, um Rumpeln zu entfernen.",
                hint: "Im Preamp-Block den Taster 'LOW CUT' aktivieren und den Frequenzregler >= 60 Hz drehen.",
                highlight: HighlightArea::Preamp,
                check: |c, _pb, _m| c.channels[0].preamp.low_cut_on && c.channels[0].preamp.low_cut_freq >= 60.0,
            },
        ],
    }
}

fn mission_3_channel_strip() -> Mission {
    Mission {
        id: "m3_strip",
        title: "3. Gate, EQ & Kompressor",
        subtitle: "Dynamik kontrollieren und Frequenzen mit dem RTA formen",
        steps: vec![
            MissionStep {
                title: "Noise Gate aktivieren",
                instruction: "Aktiviere auf Kanal 1 das Noise Gate und stelle den Threshold über -65 dB ein.",
                hint: "Wähle Kanal 1 und drücke im Channel Strip unter GATE auf 'ON'.",
                highlight: HighlightArea::Gate,
                check: |c, _pb, _m| c.channels[0].gate.on && c.channels[0].gate.threshold_db > -65.0,
            },
            MissionStep {
                title: "4-Band EQ mit Klangformung nutzen",
                instruction: "Schalte den EQ auf Kanal 1 ein und verändere mindestens ein Band um >= 2 dB (Boost oder Cut).",
                hint: "Aktiviere im EQUALIZER-Bereich 'EQ ON' und ziehe im 7''-TFT-Screen einen EQ-Punkt oder drehe an den EQ-Encodern.",
                highlight: HighlightArea::Equalizer,
                check: |c, _pb, _m| {
                    c.channels[0].eq.on
                        && c.channels[0].eq.bands.iter().any(|b| b.gain_db.abs() >= 2.0)
                },
            },
            MissionStep {
                title: "Kompressor mit mindestens 2 dB Gain Reduction",
                instruction: "Aktiviere auf Kanal 1 den Kompressor (Ratio >= 2.5:1) und senke den Threshold so weit ab, dass das GR-Meter >= 2 dB anzeigt.",
                hint: "Unter DYNAMICS 'COMP ON' drücken, Ratio auf ~4:1 stellen und Threshold herunterdrehen, während Signal anliegt.",
                highlight: HighlightArea::Dynamics,
                check: |c, _pb, m| {
                    c.channels[0].dynamics.on
                        && c.channels[0].dynamics.ratio >= 2.5
                        && m.ch_comp_gr_db[0] >= 2.0
                },
            },
        ],
    }
}

fn mission_4_monitor_sends_on_fader() -> Mission {
    Mission {
        id: "m4_monitors",
        title: "4. Monitor-Mix (Sends on Fader)",
        subtitle: "Einen unabhängigen Pre-Fader Bühnenmonitor mischen",
        steps: vec![
            MissionStep {
                title: "XLR Out 1 -> Stage Wedge 1 verkabeln",
                instruction: "Stelle sicher, dass XLR Out 1 im Patchbay mit 'Stage Wedge 1' verbunden ist und Out 1 im Routing auf MixBus 01 steht.",
                hint: "Im Patchbay XLR Out 1 -> Stage Wedge 1 patchen; im TFT unter ROUTING -> Out 1-16 ist Out 1 ab Werk MixBus 01.",
                highlight: HighlightArea::Patchbay,
                check: |c, pb, _m| {
                    pb.source_for_input(JackId::StageWedgeIn(0)) == Some(JackId::X32XlrOut(0))
                        && c.routing.outputs[0].source == OutputSource::MixBus(0)
                },
            },
            MissionStep {
                title: "Hörpunkt auf Stage Wedge 1 umschalten",
                instruction: "Schalte oben in der Werkzeugleiste den Hörpunkt auf 'Bühnenmonitor (Wedge 1)', um genau das zu hören, was der Musiker hört.",
                hint: "Oben in der Leiste neben 'Hörpunkt' 'Wedge 1' auswählen.",
                highlight: HighlightArea::ListenPoint,
                check: |_c, pb, _m| pb.listen_point == ListenPoint::StageWedge(0),
            },
            MissionStep {
                title: "SENDS ON FADER aktivieren & Bus 1 wählen",
                instruction: "Drücke auf dem Pult die blinkende Taste 'SENDS ON FADER' und wähle MixBus 1 als Zielbus aus.",
                hint: "Drücke 'SENDS ON FADER' zwischen den beiden Fader-Bänken und klicke auf Bus 1 (SELECT).",
                highlight: HighlightArea::SendsOnFader,
                check: |c, _pb, _m| c.sends_on_fader && c.active_bus_for_sends == 0,
            },
            MissionStep {
                title: "Pre-Fader Mix auf Monitor 1 erstellen",
                instruction: "Schiebe bei aktivem 'SENDS ON FADER' die Kanal-Fader (z. B. Ch 1) hoch, während Bus 1 als Pre-Fader sendet und Pegel auf Wedge 1 ankommt.",
                hint: "Mit aktiviertem Sends on Fader steuern die linken 8 Fader direkt den Pegel für Monitor 1!",
                highlight: HighlightArea::Faders,
                check: |c, _pb, m| {
                    c.channels[0].sends[0].on
                        && c.channels[0].sends[0].tap == SendTapPoint::PreFader
                        && c.channels[0].sends[0].level >= 0.45
                        && m.wedge_db[0] > -45.0
                },
            },
        ],
    }
}

fn mission_5_fx_routing() -> Mission {
    Mission {
        id: "m5_fx",
        title: "5. FX-Routing (Hall & Delay)",
        subtitle: "Send/Return Effektwege über MixBus 13 & FX1 Return aufbauen",
        steps: vec![
            MissionStep {
                title: "Kanal 1 Post-Fader auf Bus 13 (FX1) senden",
                instruction: "Aktiviere auf Kanal 1 den Send zu Bus 13 (FX 1) im Post-Fader-Modus und drehe den Send-Pegel auf mindestens -10 dB.",
                hint: "Wähle Kanal 1, öffne im TFT oder via Sends on Fader den Bus 13 ('FX 1'), schalte ihn ON und schiebe den Send hoch.",
                highlight: HighlightArea::SendsOnFader,
                check: |c, _pb, _m| {
                    c.channels[0].sends[12].on
                        && c.channels[0].sends[12].level >= 0.45
                        && c.channels[0].sends[12].tap == SendTapPoint::PostFader
                },
            },
            MissionStep {
                title: "FX 1 Return auf Main LR öffnen",
                instruction: "Wechsle auf den Layer 'FX RTN' und schiebe den 'FX 1 Rtn'-Fader hoch (mindestens -10 dB), nicht gemutet.",
                hint: "Links bei den Layer-Tasten 'FX RTN' wählen und Fader 1 hochziehen.",
                highlight: HighlightArea::Faders,
                check: |c, _pb, m| {
                    !c.fx_returns[0].mute
                        && c.fx_returns[0].main_st
                        && c.fx_returns[0].fader >= 0.45
                        && m.fx_rtn_db[0][0] > -60.0
                },
            },
            MissionStep {
                title: "Reverb-Parameter im EFFECTS-Menü anpassen",
                instruction: "Öffne im 7''-TFT das 'EFFECTS'-Menü und passe bei FX 1 (Hall/Reverb) die Decay-Zeit auf >= 2.0 Sekunden an.",
                hint: "Drücke rechts neben dem Display auf 'EFFECTS' und erhöhe bei FX 1 'Decay'.",
                highlight: HighlightArea::TftEffects,
                check: |c, _pb, _m| c.fx_rack.slots[0].rev_decay_s >= 2.0,
            },
        ],
    }
}

fn mission_6_virtual_soundcheck() -> Mission {
    Mission {
        id: "m6_soundcheck",
        title: "6. Virtueller Soundcheck & DCA",
        subtitle: "32-Spur X-USB Card Routing, DCA-Gruppen & Szenen-Speicher",
        steps: vec![
            MissionStep {
                title: "USB-Kabel an X-USB Card stecken",
                instruction: "Verbinde im Patchbay 'PC Multitrack USB' mit dem 'X32 X-USB Card'-Port.",
                hint: "Im Patchbay das blaue USB-Kabel vom Multitrack-Rack zur X-USB Card der Konsole ziehen.",
                highlight: HighlightArea::Patchbay,
                check: |_c, pb, _m| pb.is_usb_connected(),
            },
            MissionStep {
                title: "Eingangsblock Ch 1-8 auf Card 1-8 umschalten",
                instruction: "Öffne im TFT 'ROUTING' -> 'Home' und schalte den ersten Eingangsblock (Ch 1-8) auf 'Card 1-8'.",
                hint: "So schaltest du blitzschnell zwischen Live-Preamps (Local) und Mehrspur-Recording (Card) um.",
                highlight: HighlightArea::TftRouting,
                check: |c, _pb, _m| c.routing.input_blocks[0] == InputBlockSource::Card1_8,
            },
            MissionStep {
                title: "Kanäle 1 & 2 einer DCA-Gruppe zuweisen",
                instruction: "Weise mindestens zwei Kanäle (z. B. Ch 1 & Ch 2) der DCA 1 zu.",
                hint: "Im Channel Strip oder Home-Tab des Kanals unter 'DCA' die Gruppe '1' aktivieren.",
                highlight: HighlightArea::ScenesAndDca,
                check: |c, _pb, _m| {
                    let count = c.channels.iter().filter(|ch| (ch.dca_mask & 1) != 0).count();
                    count >= 2
                },
            },
        ],
    }
}
