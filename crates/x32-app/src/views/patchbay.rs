use std::collections::HashMap;

use egui::{
    epaint::CubicBezierShape, Color32, ComboBox, Pos2, Rect, RichText, Sense, Stroke, StrokeKind,
    Ui, UiBuilder, Vec2,
};
use x32_audio::LiveAudioInput;
use x32_core::{
    CableColor, CableKind, ConsoleState, InputBlockSource, JackId, ListenPoint, MeterSnapshot,
    MicType, PatchbayState, StageboxUnit,
};

use crate::widgets::{level_meter_vertical, x32_compact_bar};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatchbayMode {
    VisualCables,
    CompactMatrix,
}

pub struct PatchbayUiState {
    pub mode: PatchbayMode,
    pub active_color: CableColor,
    pub selected_jack: Option<JackId>,
    pub dragging_from: Option<JackId>,
    pub last_error: Option<String>,
    pub show_stems_17_32: bool,
    pub show_all_cables_bright: bool,
}

impl Default for PatchbayUiState {
    fn default() -> Self {
        Self {
            mode: PatchbayMode::VisualCables,
            active_color: CableColor::Red,
            selected_jack: None,
            dragging_from: None,
            last_error: None,
            show_stems_17_32: false,
            show_all_cables_bright: false,
        }
    }
}

/// Renders the redesigned, clip-safe Virtual Patchbay (Patch-Matrix & Visual Cables) with multi-stagebox support.
pub fn render_patchbay_view(
    ui: &mut Ui,
    console: &mut ConsoleState,
    patchbay: &mut PatchbayState,
    meters: &MeterSnapshot,
    live_input: &LiveAudioInput,
    ui_state: &mut PatchbayUiState,
) -> bool {
    let mut changed = false;
    let avail_w = (ui.available_width() - 8.0_f32).max(240.0_f32);

    // 1) Clean Toolbar
    ui.horizontal_wrapped(|ui| {
        if ui
            .selectable_label(
                ui_state.mode == PatchbayMode::CompactMatrix,
                "Patch-Matrix (Kompakt)",
            )
            .clicked()
        {
            ui_state.mode = PatchbayMode::CompactMatrix;
        }
        if ui
            .selectable_label(
                ui_state.mode == PatchbayMode::VisualCables,
                "Kabel-Ansicht (Visuell)",
            )
            .clicked()
        {
            ui_state.mode = PatchbayMode::VisualCables;
        }
        ui.separator();

        if ui_state.mode == PatchbayMode::VisualCables {
            ui.label(RichText::new("Farbe:").strong());
            for c in CableColor::ALL {
                let [r, g, b] = c.rgb();
                let active = ui_state.active_color == c;
                let btn = egui::Button::new(" ")
                    .fill(Color32::from_rgb(r, g, b))
                    .stroke(if active {
                        Stroke::new(2.0_f32, Color32::WHITE)
                    } else {
                        Stroke::NONE
                    })
                    .min_size(Vec2::new(16.0_f32, 16.0_f32));
                if ui.add(btn).clicked() {
                    ui_state.active_color = c;
                }
            }
            ui.separator();
        }

        if ui.button("Standard-Verkabelung").clicked() {
            patchbay.quick_patch_default();
            ui_state.last_error = None;
            ui_state.selected_jack = None;
            changed = true;
        }

        let sb_count = patchbay.stageboxes.len();
        let can_add_sb = sb_count < 4;
        if ui
            .add_enabled(
                can_add_sb,
                egui::Button::new(format!("+ Stagebox S16 ({sb_count}/4)")),
            )
            .on_hover_text("Fügt eine weitere virtuelle Behringer S16 hinzu und verbindet sie via AES50")
            .clicked()
        {
            if let Some(id) = patchbay.add_stagebox() {
                if id == 0 && console.routing.input_blocks[2] != InputBlockSource::Aes50A1_8 {
                    console.routing.input_blocks[2] = InputBlockSource::Aes50A1_8;
                    console.routing.input_blocks[3] = InputBlockSource::Aes50A9_16;
                }
                ui_state.show_stems_17_32 = true;
                ui_state.last_error = None;
                ui_state.selected_jack = None;
                changed = true;
            }
        }

        if ui.button("Alle Kabel ziehen").clicked() {
            patchbay.disconnect_all();
            ui_state.last_error = None;
            ui_state.selected_jack = None;
            changed = true;
        }

        if ui_state.mode == PatchbayMode::VisualCables {
            ui.separator();
            ui.checkbox(&mut ui_state.show_stems_17_32, "Stems 17–32");
            ui.checkbox(&mut ui_state.show_all_cables_bright, "Alle Kabel hell")
                .on_hover_text("Aus = Fokus-Modus (nur gehoverte/gewählte Kabel leuchten hell)");
        }

        ui.separator();
        if ui
            .checkbox(&mut patchbay.feedback_sim_on, "Feedback-Sim")
            .on_hover_text("Feedback-Simulator auf Wedge 1")
            .changed()
        {
            changed = true;
        }
        if patchbay.feedback_sim_on {
            changed |= x32_compact_bar(
                ui,
                "Freq",
                &mut patchbay.feedback_sim_freq_hz,
                250.0_f32,
                6300.0_f32,
                1000.0_f32,
                "Hz",
                Color32::from_rgb(245, 165, 45),
                true,
                105.0_f32,
            )
            .changed();
        }
    });

    if let Some(ref err) = ui_state.last_error {
        ui.label(RichText::new(err).color(Color32::from_rgb(245, 95, 95)));
    } else if ui_state.mode == PatchbayMode::VisualCables {
        let info_txt = if let Some(j) = ui_state.selected_jack {
            let links: Vec<String> = patchbay
                .cables
                .iter()
                .filter(|c| c.from == j || c.to == j)
                .map(|c| format!("{} → {}", c.from.label(), c.to.label()))
                .collect();
            if links.is_empty() {
                format!("Ausgewählt: {} (nicht verbunden) — Ziel-Buchse anklicken", j.label())
            } else {
                format!("Verbunden: {}", links.join("  |  "))
            }
        } else {
            "Tipp: Buchse anklicken oder ziehen zum Verbinden • Fokus-Modus blendet andere Kabel ab • Rechtsklick = Kabel ziehen.".to_string()
        };
        ui.label(
            RichText::new(info_txt)
                .size(10.0_f32)
                .color(Color32::from_rgb(155, 175, 200)),
        );
    }

    ui.add_space(4.0_f32);

    // 2) Live Audio Input Control Bar (always visible & properly clipped above ScrollArea)
    egui::Frame::new()
        .fill(Color32::from_rgb(20, 26, 34))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(48, 66, 90)))
        .corner_radius(5.0_f32)
        .inner_margin(egui::Margin::symmetric(8, 5))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let running = live_input.is_running();
                ui.label(
                    RichText::new("LIVE AUDIO INPUT:")
                        .strong()
                        .size(10.0_f32)
                        .color(Color32::from_rgb(100, 200, 245)),
                );
                if ui
                    .button(if running {
                        "■ Live-Input Stop"
                    } else {
                        "● Live-Input Start"
                    })
                    .clicked()
                {
                    if running {
                        live_input.stop();
                    } else if let Err(e) = live_input.start() {
                        ui_state.last_error = Some(e);
                    }
                }
                let mut gain_db = live_input.gain_db();
                if x32_compact_bar(
                    ui,
                    "Trim",
                    &mut gain_db,
                    -24.0_f32,
                    24.0_f32,
                    0.0_f32,
                    "dB",
                    Color32::from_rgb(245, 175, 45),
                    true,
                    92.0_f32,
                )
                .changed()
                {
                    live_input.set_gain_db(gain_db);
                }
                let [ll, lr] = live_input.level_db();
                level_meter_vertical(ui, ll, 7.0_f32, 16.0_f32);
                level_meter_vertical(ui, lr, 7.0_f32, 16.0_f32);

                let sb_summary = if patchbay.stageboxes.is_empty() {
                    "Stageboxen: keine".to_string()
                } else {
                    let parts: Vec<String> = patchbay
                        .stageboxes
                        .iter()
                        .map(|u| {
                            let port = match patchbay.stagebox_connected_port(u.id) {
                                Some(0) => "A",
                                Some(1) => "B",
                                _ => "—",
                            };
                            format!("#{} ({port}:{})", u.id + 1, if u.aes50_slot == 0 { "1-16" } else { "17-32" })
                        })
                        .collect();
                    format!("S16: {}", parts.join(", "))
                };
                ui.label(
                    RichText::new(format!("| {} | {sb_summary}", live_input.status()))
                        .size(9.5_f32)
                        .color(if running {
                            Color32::from_rgb(80, 225, 130)
                        } else {
                            Color32::from_rgb(165, 175, 190)
                        }),
                );
            });
        });

    ui.add_space(4.0_f32);

    match ui_state.mode {
        PatchbayMode::CompactMatrix => {
            changed |= render_compact_matrix(ui, console, patchbay, meters, avail_w);
        }
        PatchbayMode::VisualCables => {
            changed |= render_visual_cables(ui, patchbay, meters, live_input, ui_state, avail_w);
        }
    }

    changed
}

fn aes50_slot_label(port: usize, slot: usize) -> &'static str {
    match (port, slot) {
        (0, 0) => "AES50-A 1–16",
        (0, _) => "AES50-A 17–32",
        (_, 0) => "AES50-B 1–16",
        _ => "AES50-B 17–32",
    }
}

fn render_compact_matrix(
    ui: &mut Ui,
    console: &mut ConsoleState,
    patchbay: &mut PatchbayState,
    meters: &MeterSnapshot,
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let col_w = ((avail_w - 28.0_f32) * 0.5_f32).max(260.0_f32);

    egui::ScrollArea::vertical()
        .id_salt("patchbay_matrix_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0_f32;

                // LEFT COLUMN: X32 Local In 1-16 + Connected Stageboxes
                ui.vertical(|ui| {
                    ui.set_width(col_w);
                    ui.spacing_mut().item_spacing.y = 8.0_f32;

                    // Card 1: X32 Local In 1-16
                    egui::Frame::new()
                        .fill(Color32::from_rgb(24, 30, 38))
                        .stroke(Stroke::new(1.2_f32, Color32::from_rgb(50, 62, 78)))
                        .corner_radius(6.0_f32)
                        .inner_margin(8.0_f32)
                        .show(ui, |ui| {
                            ui.set_width((col_w - 16.0_f32).max(220.0_f32));
                            ui.label(
                                RichText::new("EINGÄNGE: X32 LOCAL IN 1–16")
                                    .strong()
                                    .size(10.5_f32)
                                    .color(Color32::from_rgb(100, 195, 250)),
                            );
                            ui.add_space(4.0_f32);
                            for local_idx in 0..16 {
                                changed |= render_input_matrix_row(
                                    ui,
                                    patchbay,
                                    JackId::X32LocalIn(local_idx),
                                    &format!("In {:02}", local_idx + 1),
                                    meters.ch_pre_db[local_idx],
                                    (col_w - 16.0_f32).max(220.0_f32),
                                    ("mat_loc", local_idx),
                                );
                            }
                        });

                    // Cards 2..N: Connected S16 Stageboxes
                    let units: Vec<StageboxUnit> = patchbay.stageboxes.clone();
                    if units.is_empty() {
                        egui::Frame::new()
                            .fill(Color32::from_rgb(20, 26, 32))
                            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(48, 60, 74)))
                            .corner_radius(6.0_f32)
                            .inner_margin(8.0_f32)
                            .show(ui, |ui| {
                                ui.set_width((col_w - 16.0_f32).max(220.0_f32));
                                ui.label(
                                    RichText::new("Keine S16 Stagebox verbunden — oben '+ Stagebox S16' klicken.")
                                        .size(10.0_f32)
                                        .color(Color32::from_rgb(145, 160, 178)),
                                );
                            });
                    } else {
                        for unit in units {
                            changed |= render_stagebox_matrix_card(
                                ui,
                                patchbay,
                                &unit,
                                meters,
                                (col_w - 16.0_f32).max(220.0_f32),
                            );
                        }
                    }
                });

                // RIGHT COLUMN: PA & Stage Monitors + Digital/Routing Quick Actions
                ui.vertical(|ui| {
                    ui.set_width(col_w);
                    ui.spacing_mut().item_spacing.y = 8.0_f32;

                    // Card 1: PA & Wedges
                    egui::Frame::new()
                        .fill(Color32::from_rgb(24, 30, 38))
                        .stroke(Stroke::new(1.2_f32, Color32::from_rgb(55, 85, 65)))
                        .corner_radius(6.0_f32)
                        .inner_margin(8.0_f32)
                        .show(ui, |ui| {
                            ui.set_width((col_w - 16.0_f32).max(220.0_f32));
                            ui.label(
                                RichText::new("AUSGÄNGE: PA & BÜHNENMONITORE")
                                    .strong()
                                    .size(10.5_f32)
                                    .color(Color32::from_rgb(100, 225, 145)),
                            );
                            ui.add_space(4.0_f32);

                            let dests = [
                                (JackId::MainPaIn(0), "Main PA L", meters.main_pa_db[0], Some(ListenPoint::MainPa)),
                                (JackId::MainPaIn(1), "Main PA R", meters.main_pa_db[1], Some(ListenPoint::MainPa)),
                                (JackId::SubwooferIn, "Subwoofer", meters.sub_db, None),
                                (JackId::StageWedgeIn(0), "Wedge 1", meters.wedge_db[0], Some(ListenPoint::StageWedge(0))),
                                (JackId::StageWedgeIn(1), "Wedge 2", meters.wedge_db[1], Some(ListenPoint::StageWedge(1))),
                                (JackId::StageWedgeIn(2), "Wedge 3", meters.wedge_db[2], Some(ListenPoint::StageWedge(2))),
                                (JackId::StageWedgeIn(3), "Wedge 4", meters.wedge_db[3], Some(ListenPoint::StageWedge(3))),
                            ];

                            let mut out_sources: Vec<(JackId, String)> = Vec::with_capacity(8 + patchbay.stageboxes.len() * 8);
                            for x in 0..8 {
                                out_sources.push((JackId::X32XlrOut(x), format!("X32 XLR Out {}", x + 1)));
                            }
                            for u in &patchbay.stageboxes {
                                for x in 0..8 {
                                    out_sources.push((
                                        JackId::stagebox_out(u.id, x),
                                        format!("S16 #{} Out {}", u.id + 1, x + 1),
                                    ));
                                }
                            }

                            let combo_w = ((col_w - 16.0_f32) - 188.0_f32).max(95.0_f32);
                            for (dest_jack, lbl, db, lp_opt) in dests {
                                let cur_src = patchbay.source_for_input(dest_jack);
                                let cur_txt = cur_src
                                    .map(|j| j.label())
                                    .unwrap_or_else(|| "(Offen)".to_string());
                                ui.horizontal(|ui| {
                                    ui.add_sized(
                                        Vec2::new(62.0_f32, 18.0_f32),
                                        egui::Label::new(RichText::new(lbl).strong().size(9.5_f32)),
                                    );
                                    ComboBox::from_id_salt(("mat_out", dest_jack))
                                        .width(combo_w)
                                        .selected_text(cur_txt)
                                        .show_ui(ui, |ui| {
                                            if ui.selectable_label(cur_src.is_none(), "(Offen)").clicked() {
                                                patchbay.disconnect_jack(dest_jack);
                                                changed = true;
                                            }
                                            for (src_j, src_lbl) in &out_sources {
                                                if ui
                                                    .selectable_label(cur_src == Some(*src_j), src_lbl)
                                                    .clicked()
                                                {
                                                    let _ = patchbay.connect(*src_j, dest_jack, CableColor::Red);
                                                    changed = true;
                                                }
                                            }
                                        });
                                    ui.add_sized(
                                        Vec2::new(42.0_f32, 18.0_f32),
                                        egui::Label::new(RichText::new(format!("{db:.0}dB")).monospace().size(9.0_f32)),
                                    );
                                    if let Some(lp) = lp_opt {
                                        if ui
                                            .selectable_label(patchbay.listen_point == lp, "Anhören")
                                            .clicked()
                                        {
                                            patchbay.listen_point = lp;
                                            changed = true;
                                        }
                                    }
                                });
                            }
                        });

                    // Card 2: Digital & Routing Quick Actions
                    egui::Frame::new()
                        .fill(Color32::from_rgb(22, 28, 36))
                        .stroke(Stroke::new(1.2_f32, Color32::from_rgb(55, 72, 96)))
                        .corner_radius(6.0_f32)
                        .inner_margin(8.0_f32)
                        .show(ui, |ui| {
                            ui.set_width((col_w - 16.0_f32).max(220.0_f32));
                            ui.label(
                                RichText::new("DIGITAL-VERBINDUNGEN & AES50-ROUTING")
                                    .strong()
                                    .size(10.5_f32)
                                    .color(Color32::from_rgb(130, 195, 250)),
                            );
                            ui.add_space(4.0_f32);
                            let mut usb_on = patchbay.is_usb_connected();
                            if ui
                                .checkbox(&mut usb_on, "PC Multitrack USB → X32 X-USB Card verbunden")
                                .changed()
                            {
                                if usb_on {
                                    let _ = patchbay.connect(
                                        JackId::MultitrackUsbOut,
                                        JackId::X32UsbCard,
                                        CableColor::Blue,
                                    );
                                } else {
                                    patchbay.disconnect_jack(JackId::X32UsbCard);
                                }
                                changed = true;
                            }
                            ui.add_space(4.0_f32);
                            ui.horizontal_wrapped(|ui| {
                                if ui
                                    .button("AES50-A 1–16 → Ch 17–32 routen")
                                    .clicked()
                                {
                                    console.routing.input_blocks[2] = InputBlockSource::Aes50A1_8;
                                    console.routing.input_blocks[3] = InputBlockSource::Aes50A9_16;
                                    changed = true;
                                }
                                if ui
                                    .button("AES50-B 1–16 → Ch 17–32 routen")
                                    .clicked()
                                {
                                    console.routing.input_blocks[2] = InputBlockSource::Aes50B1_8;
                                    console.routing.input_blocks[3] = InputBlockSource::Aes50B9_16;
                                    changed = true;
                                }
                            });
                        });
                });
            });
        });

    changed
}

fn render_input_matrix_row(
    ui: &mut Ui,
    patchbay: &mut PatchbayState,
    dest: JackId,
    row_lbl: &str,
    db: f32,
    inner_w: f32,
    id_salt: impl std::hash::Hash,
) -> bool {
    let mut changed = false;
    let cur_src = patchbay.source_for_input(dest);
    let cur_label = match cur_src {
        Some(JackId::StageStemOut(s)) if s < 32 => {
            format!("{:02}: {}", s + 1, patchbay.stage_stem_labels[s])
        }
        Some(JackId::LiveAudioIn(li)) => format!("Live In {}", li + 1),
        Some(other) => other.label(),
        None => "(Offen)".to_string(),
    };
    let combo_w = (inner_w - 138.0_f32).max(95.0_f32);

    ui.horizontal(|ui| {
        ui.add_sized(
            Vec2::new(38.0_f32, 18.0_f32),
            egui::Label::new(RichText::new(row_lbl).monospace().size(9.5_f32)),
        );
        ComboBox::from_id_salt(id_salt)
            .width(combo_w)
            .selected_text(cur_label)
            .show_ui(ui, |ui| {
                if ui.selectable_label(cur_src.is_none(), "(Offen)").clicked() {
                    patchbay.disconnect_jack(dest);
                    changed = true;
                }
                for li in 0..2 {
                    let j = JackId::LiveAudioIn(li);
                    if ui
                        .selectable_label(cur_src == Some(j), format!("Live In {} (Mic/Interface)", li + 1))
                        .clicked()
                    {
                        let _ = patchbay.connect(j, dest, CableColor::Red);
                        changed = true;
                    }
                }
                ui.separator();
                for s in 0..32 {
                    let lbl = format!("{:02}: {}", s + 1, patchbay.stage_stem_labels[s]);
                    if ui
                        .selectable_label(cur_src == Some(JackId::StageStemOut(s)), lbl)
                        .clicked()
                    {
                        let _ = patchbay.connect(JackId::StageStemOut(s), dest, CableColor::Blue);
                        changed = true;
                    }
                }
            });

        if let Some(JackId::StageStemOut(s)) = cur_src {
            if s < 32 {
                let mt = &mut patchbay.stage_mic_types[s];
                let (badge, col) = match mt {
                    MicType::Dynamic => ("DYN", Color32::LIGHT_GRAY),
                    MicType::Condenser48V => ("+48V", Color32::from_rgb(235, 95, 95)),
                    MicType::Line => ("LINE", Color32::from_rgb(95, 190, 235)),
                };
                if ui
                    .add(
                        egui::Button::new(RichText::new(badge).size(8.5_f32).color(col))
                            .min_size(Vec2::new(38.0_f32, 17.0_f32)),
                    )
                    .clicked()
                {
                    *mt = match mt {
                        MicType::Dynamic => MicType::Condenser48V,
                        MicType::Condenser48V => MicType::Line,
                        MicType::Line => MicType::Dynamic,
                    };
                    changed = true;
                }
            }
        } else {
            ui.add_space(40.0_f32);
        }

        ui.label(
            RichText::new(format!("{db:.0}dB"))
                .monospace()
                .size(8.5_f32)
                .color(Color32::from_rgb(175, 188, 204)),
        );
    });
    changed
}

fn render_stagebox_matrix_card(
    ui: &mut Ui,
    patchbay: &mut PatchbayState,
    unit: &StageboxUnit,
    meters: &MeterSnapshot,
    inner_w: f32,
) -> bool {
    let mut changed = false;
    let mut remove_me = false;
    let linked_port = patchbay.stagebox_connected_port(unit.id);

    egui::Frame::new()
        .fill(Color32::from_rgb(18, 28, 30))
        .stroke(Stroke::new(
            1.2_f32,
            if linked_port.is_some() {
                Color32::from_rgb(65, 205, 130)
            } else {
                Color32::from_rgb(65, 78, 86)
            },
        ))
        .corner_radius(6.0_f32)
        .inner_margin(8.0_f32)
        .show(ui, |ui| {
            ui.set_width(inner_w);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(&unit.name)
                        .strong()
                        .size(10.0_f32)
                        .color(Color32::from_rgb(95, 230, 155)),
                );
                let mut port = unit.aes50_port;
                let mut slot = unit.aes50_slot;
                ComboBox::from_id_salt(("sb_mat_port", unit.id))
                    .width(108.0_f32)
                    .selected_text(aes50_slot_label(port, slot))
                    .show_ui(ui, |ui| {
                        for (p, s) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                            if ui
                                .selectable_label(port == p && slot == s, aes50_slot_label(p, s))
                                .clicked()
                            {
                                port = p;
                                slot = s;
                                patchbay.set_stagebox_aes50(unit.id, port, slot);
                                changed = true;
                            }
                        }
                    });
                if ui.small_button("Auto-Patch").clicked() {
                    let start = if unit.aes50_slot == 0 { 0 } else { 16 };
                    patchbay.quick_patch_stagebox_stems(unit.id, start);
                    changed = true;
                }
                if ui
                    .small_button(RichText::new("✕ Entfernen").color(Color32::from_rgb(245, 105, 95)))
                    .clicked()
                {
                    remove_me = true;
                }
            });

            egui::CollapsingHeader::new(format!("Eingänge S01–S16 ({})", aes50_slot_label(unit.aes50_port, unit.aes50_slot)))
                .id_salt(("sb_mat_hdr", unit.id))
                .default_open(unit.id == 0)
                .show(ui, |ui| {
                    for ch in 0..16 {
                        let db = match patchbay.input_source_for_stagebox_in(unit.id, ch) {
                            Some(x32_core::PatchInputSource::StageStem(s)) if s < 32 => meters.stage_stem_db[s],
                            _ => -120.0_f32,
                        };
                        changed |= render_input_matrix_row(
                            ui,
                            patchbay,
                            JackId::stagebox_in(unit.id, ch),
                            &format!("S{:02}", ch + 1),
                            db,
                            inner_w - 8.0_f32,
                            ("mat_sb", unit.id, ch),
                        );
                    }
                });
        });

    if remove_me {
        patchbay.remove_stagebox(unit.id);
        changed = true;
    }
    changed
}

fn render_visual_cables(
    ui: &mut Ui,
    patchbay: &mut PatchbayState,
    meters: &MeterSnapshot,
    live_input: &LiveAudioInput,
    ui_state: &mut PatchbayUiState,
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let mut jack_positions: HashMap<JackId, Pos2> = HashMap::new();
    let mut hovered_jack: Option<JackId> = None;

    egui::ScrollArea::vertical()
        .id_salt("patchbay_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let scroll_clip = ui.clip_rect();
            let panel_w = avail_w.max(240.0_f32);

            // 1) STAGE / MULTITRACK RACK (Exact 8-column grid)
            draw_panel_box(
                ui,
                panel_w,
                Color32::from_rgb(24, 30, 38),
                Color32::from_rgb(50, 62, 78),
                |ui, inner_w| {
                    ui.label(
                        RichText::new("BÜHNE & MULTITRACK-RACK (Signal-Ausgänge)")
                            .strong()
                            .size(10.5_f32)
                            .color(Color32::from_rgb(100, 195, 250)),
                    );
                    ui.add_space(4.0_f32);

                    let row_count = if ui_state.show_stems_17_32 { 4 } else { 2 };
                    for row in 0..row_count {
                        let row_h = 66.0_f32;
                        let (row_rect, _) =
                            ui.allocate_exact_size(Vec2::new(inner_w, row_h), Sense::hover());
                        let col_w = inner_w / 8.0_f32;
                        for col in 0..8 {
                            let i = row * 8 + col;
                            let c_rect = Rect::from_min_size(
                                Pos2::new(row_rect.left() + col as f32 * col_w + 2.0_f32, row_rect.top()),
                                Vec2::new((col_w - 4.0_f32).max(20.0_f32), row_h),
                            );
                            let clipped = scroll_clip.intersect(c_rect);
                            if clipped.is_positive() {
                                ui.painter_at(clipped)
                                    .rect_filled(c_rect, 4.0_f32, Color32::from_rgb(32, 38, 46));
                            }
                            ui.scope_builder(UiBuilder::new().max_rect(c_rect.shrink(2.0_f32)), |ui| {
                                ui.set_clip_rect(clipped);
                                ui.vertical_centered(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.5_f32;
                                    let lbl = &patchbay.stage_stem_labels[i];
                                    let short: String = lbl.chars().take(8).collect();
                                    ui.label(RichText::new(format!("{:02}:{short}", i + 1)).size(8.5_f32));

                                    draw_jack(
                                        ui,
                                        JackId::StageStemOut(i),
                                        meters.stage_stem_db[i],
                                        patchbay,
                                        ui_state,
                                        &mut jack_positions,
                                        &mut hovered_jack,
                                        &mut changed,
                                    );

                                    let mt = &mut patchbay.stage_mic_types[i];
                                    let (badge, col) = match mt {
                                        MicType::Dynamic => ("DYN", Color32::from_rgb(160, 170, 185)),
                                        MicType::Condenser48V => ("+48V", Color32::from_rgb(235, 95, 95)),
                                        MicType::Line => ("LINE", Color32::from_rgb(95, 190, 235)),
                                    };
                                    if ui
                                        .add(
                                            egui::Button::new(RichText::new(badge).size(8.0_f32).color(col))
                                                .min_size(Vec2::new((c_rect.width() - 8.0_f32).clamp(24.0_f32, 44.0_f32), 14.0_f32)),
                                        )
                                        .clicked()
                                    {
                                        *mt = match mt {
                                            MicType::Dynamic => MicType::Condenser48V,
                                            MicType::Condenser48V => MicType::Line,
                                            MicType::Line => MicType::Dynamic,
                                        };
                                        changed = true;
                                    }
                                });
                            });
                        }
                        ui.add_space(3.0_f32);
                    }
                },
            );

            ui.add_space(12.0_f32);

            // 2) X32 COMPACT REAR PANEL
            draw_panel_box(
                ui,
                panel_w,
                Color32::from_rgb(20, 22, 26),
                Color32::from_rgb(65, 72, 84),
                |ui, inner_w| {
                    ui.label(
                        RichText::new("BEHRINGER X32 COMPACT — RÜCKSEITE")
                            .strong()
                            .size(10.5_f32)
                            .color(Color32::from_rgb(245, 185, 55)),
                    );
                    ui.add_space(3.0_f32);

                    // Row 1: Local In 1..16
                    ui.label(RichText::new("LOCAL MIC/LINE INPUTS 1–16 (XLR)").size(8.5_f32).color(Color32::GRAY));
                    let r1_h = 44.0_f32;
                    let (r1_rect, _) = ui.allocate_exact_size(Vec2::new(inner_w, r1_h), Sense::hover());
                    let c16_w = inner_w / 16.0_f32;
                    for i in 0..16 {
                        let c_rect = Rect::from_min_size(
                            Pos2::new(r1_rect.left() + i as f32 * c16_w, r1_rect.top()),
                            Vec2::new(c16_w, r1_h),
                        );
                        ui.scope_builder(UiBuilder::new().max_rect(c_rect), |ui| {
                            ui.set_clip_rect(scroll_clip.intersect(c_rect));
                            ui.vertical_centered(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0_f32;
                                draw_jack(ui, JackId::X32LocalIn(i), meters.ch_pre_db[i], patchbay, ui_state, &mut jack_positions, &mut hovered_jack, &mut changed);
                                ui.label(RichText::new(format!("In{}", i + 1)).size(8.0_f32));
                            });
                        });
                    }

                    ui.add_space(4.0_f32);

                    // Row 2: XLR Out 1..8 | Aux In 1..6
                    ui.label(RichText::new("XLR OUTPUTS 1–8   |   AUX IN 1–6 (TRS)").size(8.5_f32).color(Color32::GRAY));
                    let r2_h = 44.0_f32;
                    let (r2_rect, _) = ui.allocate_exact_size(Vec2::new(inner_w, r2_h), Sense::hover());
                    let c14_w = inner_w / 14.0_f32;
                    for i in 0..8 {
                        let c_rect = Rect::from_min_size(
                            Pos2::new(r2_rect.left() + i as f32 * c14_w, r2_rect.top()),
                            Vec2::new(c14_w, r2_h),
                        );
                        ui.scope_builder(UiBuilder::new().max_rect(c_rect), |ui| {
                            ui.set_clip_rect(scroll_clip.intersect(c_rect));
                            ui.vertical_centered(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0_f32;
                                draw_jack(ui, JackId::X32XlrOut(i), -30.0_f32, patchbay, ui_state, &mut jack_positions, &mut hovered_jack, &mut changed);
                                ui.label(RichText::new(format!("Out{}", i + 1)).size(8.0_f32));
                            });
                        });
                    }
                    for i in 0..6 {
                        let c_rect = Rect::from_min_size(
                            Pos2::new(r2_rect.left() + (8 + i) as f32 * c14_w, r2_rect.top()),
                            Vec2::new(c14_w, r2_h),
                        );
                        ui.scope_builder(UiBuilder::new().max_rect(c_rect), |ui| {
                            ui.set_clip_rect(scroll_clip.intersect(c_rect));
                            ui.vertical_centered(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0_f32;
                                draw_jack(ui, JackId::X32AuxIn(i), meters.aux_db[i], patchbay, ui_state, &mut jack_positions, &mut hovered_jack, &mut changed);
                                ui.label(RichText::new(format!("Aux{}", i + 1)).size(8.0_f32));
                            });
                        });
                    }

                    ui.add_space(4.0_f32);

                    // Row 3: Digital & Monitor I/O
                    ui.label(RichText::new("DIGITAL & MONITOR I/O (USB / AES50 / MONITOR / LIVE IN)").size(8.5_f32).color(Color32::GRAY));
                    let r3_h = 44.0_f32;
                    let (r3_rect, _) = ui.allocate_exact_size(Vec2::new(inner_w, r3_h), Sense::hover());
                    let c8_w = inner_w / 8.0_f32;
                    let [live_l, live_r] = live_input.level_db();
                    let digital_jacks = [
                        (JackId::MultitrackUsbOut, "PC USB Out", meters.stage_stem_db[0]),
                        (JackId::X32UsbCard, "X32 X-USB", -120.0_f32),
                        (JackId::X32Aes50(0), "AES50 A", -120.0_f32),
                        (JackId::X32Aes50(1), "AES50 B", -120.0_f32),
                        (JackId::X32MonitorOut(0), "Monitor L", meters.solo_lr_db[0]),
                        (JackId::X32MonitorOut(1), "Monitor R", meters.solo_lr_db[1]),
                        (JackId::LiveAudioIn(0), "Live In 1", live_l),
                        (JackId::LiveAudioIn(1), "Live In 2", live_r),
                    ];
                    for (col, (jack, lbl, db)) in digital_jacks.into_iter().enumerate() {
                        let c_rect = Rect::from_min_size(
                            Pos2::new(r3_rect.left() + col as f32 * c8_w, r3_rect.top()),
                            Vec2::new(c8_w, r3_h),
                        );
                        ui.scope_builder(UiBuilder::new().max_rect(c_rect), |ui| {
                            ui.set_clip_rect(scroll_clip.intersect(c_rect));
                            ui.vertical_centered(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0_f32;
                                draw_jack(ui, jack, db, patchbay, ui_state, &mut jack_positions, &mut hovered_jack, &mut changed);
                                ui.label(RichText::new(lbl).size(8.0_f32));
                            });
                        });
                    }
                },
            );

            // 3) DYNAMIC MULTI-STAGEBOX PANELS (0..4)
            let units: Vec<StageboxUnit> = patchbay.stageboxes.clone();
            let mut sb_to_remove: Option<usize> = None;
            for unit in units {
                ui.add_space(10.0_f32);
                let linked_port = patchbay.stagebox_connected_port(unit.id);
                draw_panel_box(
                    ui,
                    panel_w,
                    Color32::from_rgb(16, 28, 30),
                    if linked_port.is_some() {
                        Color32::from_rgb(65, 205, 130)
                    } else {
                        Color32::from_rgb(65, 78, 86)
                    },
                    |ui, inner_w| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(format!("{} (16 IN / 8 OUT)", unit.name.to_uppercase()))
                                    .strong()
                                    .size(10.0_f32)
                                    .color(Color32::from_rgb(95, 230, 155)),
                            );
                            ui.label(
                                RichText::new(if linked_port.is_some() {
                                    "● SYNC OK"
                                } else {
                                    "○ NICHT VERBUNDEN"
                                })
                                .size(9.0_f32)
                                .color(if linked_port.is_some() {
                                    Color32::from_rgb(80, 235, 130)
                                } else {
                                    Color32::from_rgb(235, 175, 65)
                                }),
                            );
                            let mut port = unit.aes50_port;
                            let mut slot = unit.aes50_slot;
                            ComboBox::from_id_salt(("sb_vis_port", unit.id))
                                .width(108.0_f32)
                                .selected_text(aes50_slot_label(port, slot))
                                .show_ui(ui, |ui| {
                                    for (p, s) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                                        if ui
                                            .selectable_label(port == p && slot == s, aes50_slot_label(p, s))
                                            .clicked()
                                        {
                                            port = p;
                                            slot = s;
                                            patchbay.set_stagebox_aes50(unit.id, port, slot);
                                            changed = true;
                                        }
                                    }
                                });
                            if ui.small_button("Auto-Patch").clicked() {
                                let start = if unit.aes50_slot == 0 { 0 } else { 16 };
                                patchbay.quick_patch_stagebox_stems(unit.id, start);
                                changed = true;
                            }
                            if ui
                                .small_button(RichText::new("✕ Entfernen").color(Color32::from_rgb(245, 105, 95)))
                                .clicked()
                            {
                                sb_to_remove = Some(unit.id);
                            }
                        });

                        // 16 XLR Inputs
                        let r_in_h = 44.0_f32;
                        let (r_in, _) = ui.allocate_exact_size(Vec2::new(inner_w, r_in_h), Sense::hover());
                        let c16_w = inner_w / 16.0_f32;
                        for i in 0..16 {
                            let c_rect = Rect::from_min_size(
                                Pos2::new(r_in.left() + i as f32 * c16_w, r_in.top()),
                                Vec2::new(c16_w, r_in_h),
                            );
                            let db = match patchbay.input_source_for_stagebox_in(unit.id, i) {
                                Some(x32_core::PatchInputSource::StageStem(s)) if s < 32 => meters.stage_stem_db[s],
                                _ => -120.0_f32,
                            };
                            ui.scope_builder(UiBuilder::new().max_rect(c_rect), |ui| {
                                ui.set_clip_rect(scroll_clip.intersect(c_rect));
                                ui.vertical_centered(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.0_f32;
                                    draw_jack(ui, JackId::stagebox_in(unit.id, i), db, patchbay, ui_state, &mut jack_positions, &mut hovered_jack, &mut changed);
                                    ui.label(RichText::new(format!("S{}", i + 1)).size(8.0_f32));
                                });
                            });
                        }

                        // 8 XLR Outputs + AES50 Cat5e
                        let r_out_h = 44.0_f32;
                        let (r_out, _) = ui.allocate_exact_size(Vec2::new(inner_w, r_out_h), Sense::hover());
                        let c9_w = inner_w / 9.0_f32;
                        for i in 0..8 {
                            let c_rect = Rect::from_min_size(
                                Pos2::new(r_out.left() + i as f32 * c9_w, r_out.top()),
                                Vec2::new(c9_w, r_out_h),
                            );
                            ui.scope_builder(UiBuilder::new().max_rect(c_rect), |ui| {
                                ui.set_clip_rect(scroll_clip.intersect(c_rect));
                                ui.vertical_centered(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.0_f32;
                                    draw_jack(ui, JackId::stagebox_out(unit.id, i), -120.0_f32, patchbay, ui_state, &mut jack_positions, &mut hovered_jack, &mut changed);
                                    ui.label(RichText::new(format!("Out{}", i + 1)).size(8.0_f32));
                                });
                            });
                        }
                        let aes_rect = Rect::from_min_size(
                            Pos2::new(r_out.left() + 8.0_f32 * c9_w, r_out.top()),
                            Vec2::new(c9_w, r_out_h),
                        );
                        ui.scope_builder(UiBuilder::new().max_rect(aes_rect), |ui| {
                            ui.set_clip_rect(scroll_clip.intersect(aes_rect));
                            ui.vertical_centered(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0_f32;
                                draw_jack(ui, JackId::stagebox_aes50(unit.id), if linked_port.is_some() { 0.0_f32 } else { -120.0_f32 }, patchbay, ui_state, &mut jack_positions, &mut hovered_jack, &mut changed);
                                ui.label(RichText::new("AES50").size(8.0_f32));
                            });
                        });
                    },
                );
            }
            if let Some(rm_id) = sb_to_remove {
                patchbay.remove_stagebox(rm_id);
                changed = true;
            }

            ui.add_space(12.0_f32);

            // 4) PA & STAGE MONITORS
            draw_panel_box(
                ui,
                panel_w,
                Color32::from_rgb(24, 30, 38),
                Color32::from_rgb(55, 85, 65),
                |ui, inner_w| {
                    ui.label(
                        RichText::new("PA-ANLAGE & BÜHNENMONITORE (Signal-Eingänge)")
                            .strong()
                            .size(10.5_f32)
                            .color(Color32::from_rgb(100, 225, 145)),
                    );
                    ui.add_space(4.0_f32);
                    let row_h = 84.0_f32;
                    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(inner_w, row_h), Sense::hover());
                    let c7_w = inner_w / 7.0_f32;
                    let items = [
                        (JackId::MainPaIn(0), "Main PA L", meters.main_pa_db[0], Some(ListenPoint::MainPa)),
                        (JackId::MainPaIn(1), "Main PA R", meters.main_pa_db[1], Some(ListenPoint::MainPa)),
                        (JackId::SubwooferIn, "Subwoofer", meters.sub_db, None),
                        (JackId::StageWedgeIn(0), "Wedge 1", meters.wedge_db[0], Some(ListenPoint::StageWedge(0))),
                        (JackId::StageWedgeIn(1), "Wedge 2", meters.wedge_db[1], Some(ListenPoint::StageWedge(1))),
                        (JackId::StageWedgeIn(2), "Wedge 3", meters.wedge_db[2], Some(ListenPoint::StageWedge(2))),
                        (JackId::StageWedgeIn(3), "Wedge 4", meters.wedge_db[3], Some(ListenPoint::StageWedge(3))),
                    ];
                    for (col, (jack, lbl, db, lp_opt)) in items.into_iter().enumerate() {
                        let c_rect = Rect::from_min_size(
                            Pos2::new(row_rect.left() + col as f32 * c7_w + 2.0_f32, row_rect.top()),
                            Vec2::new((c7_w - 4.0_f32).max(24.0_f32), row_h),
                        );
                        let clipped = scroll_clip.intersect(c_rect);
                        if clipped.is_positive() {
                            ui.painter_at(clipped)
                                .rect_filled(c_rect, 4.0_f32, Color32::from_rgb(32, 38, 46));
                        }
                        ui.scope_builder(UiBuilder::new().max_rect(c_rect.shrink(3.0_f32)), |ui| {
                            ui.set_clip_rect(clipped);
                            ui.vertical_centered(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.5_f32;
                                ui.label(RichText::new(lbl).strong().size(9.0_f32));
                                draw_jack(ui, jack, db, patchbay, ui_state, &mut jack_positions, &mut hovered_jack, &mut changed);
                                ui.label(RichText::new(format!("{db:.1} dB")).size(8.5_f32));
                                if let Some(lp) = lp_opt {
                                    if ui
                                        .selectable_label(patchbay.listen_point == lp, "Anhören")
                                        .clicked()
                                    {
                                        patchbay.listen_point = lp;
                                        changed = true;
                                    }
                                }
                            });
                        });
                    }
                },
            );

            // Finish cable drag-drop
            if ui.input(|i| i.pointer.any_released()) {
                if let (Some(from_j), Some(to_j)) = (ui_state.dragging_from.take(), hovered_jack) {
                    if from_j != to_j {
                        match patchbay.connect(from_j, to_j, ui_state.active_color) {
                            Ok(()) => {
                                ui_state.last_error = None;
                                ui_state.selected_jack = None;
                                changed = true;
                            }
                            Err(e) => {
                                ui_state.last_error = Some(e.to_string());
                            }
                        }
                    }
                } else {
                    ui_state.dragging_from = None;
                }
            }

            // Focus-mode cable rendering (clipped strictly to ScrollArea)
            let painter = ui.painter_at(scroll_clip);
            let focus_jack = ui_state
                .dragging_from
                .or(hovered_jack)
                .or(ui_state.selected_jack);

            let is_focused = |from: JackId, to: JackId| -> bool {
                focus_jack.is_some_and(|fj| fj == from || fj == to)
            };

            // Pass 1: Non-focused cables (subtle, translucent)
            let idle_alpha: u8 = if ui_state.show_all_cables_bright {
                185
            } else if focus_jack.is_some() {
                26
            } else {
                55
            };
            let idle_w = if ui_state.show_all_cables_bright { 2.4_f32 } else { 1.6_f32 };
            for cable in &patchbay.cables {
                if is_focused(cable.from, cable.to) {
                    continue;
                }
                if let (Some(&p1), Some(&p2)) =
                    (jack_positions.get(&cable.from), jack_positions.get(&cable.to))
                {
                    let [r, g, b] = cable.color.rgb();
                    draw_drooping_cable(&painter, p1, p2, Color32::from_rgba_unmultiplied(r, g, b, idle_alpha), idle_w);
                }
            }

            // Pass 2: Focused cables on top with high contrast outline
            for cable in &patchbay.cables {
                if !is_focused(cable.from, cable.to) {
                    continue;
                }
                if let (Some(&p1), Some(&p2)) =
                    (jack_positions.get(&cable.from), jack_positions.get(&cable.to))
                {
                    let [r, g, b] = cable.color.rgb();
                    draw_drooping_cable(&painter, p1, p2, Color32::from_rgba_unmultiplied(8, 10, 14, 190), 5.0_f32);
                    draw_drooping_cable(&painter, p1, p2, Color32::from_rgba_unmultiplied(r, g, b, 245), 3.2_f32);
                }
            }

            // Active drag preview cable
            if let Some(src_jack) = ui_state.dragging_from {
                if let (Some(&p1), Some(ptr)) =
                    (jack_positions.get(&src_jack), ui.ctx().pointer_latest_pos())
                {
                    let [r, g, b] = ui_state.active_color.rgb();
                    draw_drooping_cable(
                        &painter,
                        p1,
                        ptr,
                        Color32::from_rgba_unmultiplied(r, g, b, 200),
                        3.0_f32,
                    );
                }
            }
        });

    changed
}

fn draw_panel_box(
    ui: &mut Ui,
    panel_w: f32,
    fill: Color32,
    border: Color32,
    add_contents: impl FnOnce(&mut Ui, f32),
) {
    let inner_w = (panel_w - 16.0_f32).max(200.0_f32);
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.5_f32, border))
        .corner_radius(6.0_f32)
        .inner_margin(8.0_f32)
        .show(ui, |ui| {
            ui.set_min_width(inner_w);
            ui.set_max_width(inner_w);
            add_contents(ui, inner_w);
        });
}

#[allow(clippy::too_many_arguments)]
fn draw_jack(
    ui: &mut Ui,
    jack: JackId,
    db: f32,
    patchbay: &mut PatchbayState,
    ui_state: &mut PatchbayUiState,
    positions: &mut HashMap<JackId, Pos2>,
    hovered_jack: &mut Option<JackId>,
    changed: &mut bool,
) {
    let size = Vec2::new(26.0_f32, 26.0_f32);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let center = rect.center();
    positions.insert(jack, center);

    if response.hovered() {
        *hovered_jack = Some(jack);
    }
    if response.drag_started() {
        ui_state.dragging_from = Some(jack);
        ui_state.selected_jack = Some(jack);
    }
    if response.clicked() {
        if let Some(prev) = ui_state.selected_jack {
            if prev == jack {
                ui_state.selected_jack = None;
            } else {
                match patchbay.connect(prev, jack, ui_state.active_color) {
                    Ok(()) => {
                        ui_state.last_error = None;
                        ui_state.selected_jack = None;
                        *changed = true;
                    }
                    Err(e) => {
                        ui_state.last_error = Some(e.to_string());
                        ui_state.selected_jack = Some(jack);
                    }
                }
            }
        } else {
            ui_state.selected_jack = Some(jack);
        }
    }
    if response.secondary_clicked() {
        patchbay.disconnect_jack(jack);
        ui_state.selected_jack = None;
        *changed = true;
    }

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let is_connected = patchbay
            .cables
            .iter()
            .any(|c| c.from == jack || c.to == jack);
        let is_selected = ui_state.selected_jack == Some(jack);

        let outer_col = match jack.cable_kind() {
            CableKind::Xlr => Color32::from_rgb(70, 76, 86),
            CableKind::Trs => Color32::from_rgb(95, 88, 68),
            CableKind::Usb => Color32::from_rgb(55, 115, 185),
            CableKind::Aes50Cat5 => Color32::from_rgb(165, 125, 45),
        };

        painter.circle_filled(center, 11.0_f32, outer_col);
        painter.circle_filled(center, 7.2_f32, Color32::from_rgb(14, 16, 20));

        if jack.cable_kind() == CableKind::Xlr {
            let pin_col = if is_connected {
                Color32::from_rgb(235, 195, 65)
            } else {
                Color32::from_rgb(130, 138, 150)
            };
            for (dx, dy) in [(-2.5_f32, -1.8_f32), (2.5_f32, -1.8_f32), (0.0_f32, 2.6_f32)] {
                painter.circle_filled(center + Vec2::new(dx, dy), 1.4_f32, pin_col);
            }
        }

        let sig_col = if db > -45.0_f32 {
            Color32::from_rgb(45, 225, 95)
        } else {
            Color32::from_rgb(35, 42, 48)
        };
        painter.circle_filled(Pos2::new(rect.right() - 3.0_f32, rect.top() + 3.0_f32), 2.2_f32, sig_col);

        if is_selected {
            painter.circle_stroke(center, 12.5_f32, Stroke::new(2.0_f32, Color32::from_rgb(250, 190, 45)));
        } else if response.hovered() {
            painter.circle_stroke(center, 12.5_f32, Stroke::new(1.5_f32, Color32::WHITE));
        } else if is_connected {
            painter.rect_stroke(
                rect,
                12.5_f32,
                Stroke::new(1.0_f32, Color32::from_rgb(80, 175, 240)),
                StrokeKind::Inside,
            );
        }
    }

    let dir = if jack.is_output() { "Ausgang" } else { "Eingang" };
    response.on_hover_text(format!(
        "{}\nTyp: {} ({dir})\nPegel: {:.1} dBFS\n(Rechtsklick = Kabel ziehen)",
        jack.label(),
        jack.cable_kind().label(),
        db
    ));
}

fn draw_drooping_cable(painter: &egui::Painter, p1: Pos2, p2: Pos2, color: Color32, width: f32) {
    let dist = p1.distance(p2);
    let droop = (dist * 0.25_f32).clamp(20.0_f32, 95.0_f32);
    let cp1 = Pos2::new(p1.x, p1.y + droop);
    let cp2 = Pos2::new(p2.x, p2.y + droop);
    let shape = CubicBezierShape::from_points_stroke(
        [p1, cp1, cp2, p2],
        false,
        Color32::TRANSPARENT,
        Stroke::new(width, color),
    );
    painter.add(shape);
    painter.circle_filled(p1, 3.8_f32, color);
    painter.circle_filled(p2, 3.8_f32, color);
}
