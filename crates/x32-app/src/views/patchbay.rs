use std::collections::HashMap;

use egui::{
    epaint::CubicBezierShape, Color32, ComboBox, Pos2, Rect, RichText, Sense, Stroke, StrokeKind,
    Ui, UiBuilder, Vec2,
};
use x32_audio::LiveAudioInput;
use x32_core::{
    CableColor, CableKind, ConsoleState, InputBlockSource, JackId, ListenPoint, MeterSnapshot,
    MicType, PatchbayState,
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
        }
    }
}

/// Renders the non-piling, truly resizable Virtual Patchbay (Visual Cables or Compact Patch Matrix).
pub fn render_patchbay_view(
    ui: &mut Ui,
    console: &mut ConsoleState,
    patchbay: &mut PatchbayState,
    meters: &MeterSnapshot,
    live_input: &LiveAudioInput,
    ui_state: &mut PatchbayUiState,
) -> bool {
    let mut changed = false;
    let avail_w = (ui.available_width() - 8.0).max(240.0);

    // Toolbar
    ui.horizontal_wrapped(|ui| {
        if ui
            .selectable_label(
                ui_state.mode == PatchbayMode::VisualCables,
                "Kabel-Ansicht (Visuell)",
            )
            .clicked()
        {
            ui_state.mode = PatchbayMode::VisualCables;
        }
        if ui
            .selectable_label(
                ui_state.mode == PatchbayMode::CompactMatrix,
                "Patch-Matrix (Kompakt)",
            )
            .clicked()
        {
            ui_state.mode = PatchbayMode::CompactMatrix;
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
                    .min_size(Vec2::new(18.0, 18.0));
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
        if ui
            .button("+ S16 Stagebox (32 Ch)")
            .on_hover_text("Verbindet virtuelle Behringer S16 via AES50-A (Stems 17-32 -> Ch 17-32)")
            .clicked()
        {
            patchbay.quick_patch_with_s16();
            console.routing.input_blocks[2] = InputBlockSource::Aes50A1_8;
            console.routing.input_blocks[3] = InputBlockSource::Aes50A9_16;
            ui_state.show_stems_17_32 = true;
            ui_state.last_error = None;
            ui_state.selected_jack = None;
            changed = true;
        }
        if ui.button("Alle Kabel ziehen").clicked() {
            patchbay.disconnect_all();
            ui_state.last_error = None;
            ui_state.selected_jack = None;
            changed = true;
        }
        ui.separator();
        if ui_state.mode == PatchbayMode::VisualCables {
            ui.checkbox(&mut ui_state.show_stems_17_32, "Stems 17-32");
            ui.separator();
        }
        if ui
            .checkbox(&mut patchbay.feedback_sim_on, "Feedback-Sim (Wedge 1)")
            .changed()
        {
            changed = true;
        }
        if patchbay.feedback_sim_on {
            changed |= x32_compact_bar(
                ui,
                "Freq",
                &mut patchbay.feedback_sim_freq_hz,
                250.0,
                6300.0,
                1000.0,
                "Hz",
                Color32::from_rgb(245, 165, 45),
                true,
                110.0,
            )
            .changed();
        }
    });

    if let Some(ref err) = ui_state.last_error {
        ui.label(RichText::new(err).color(Color32::from_rgb(245, 95, 95)));
    } else if ui_state.mode == PatchbayMode::VisualCables {
        ui.label(
            RichText::new(
                "Tipp: Kabel zwischen Buchsen ziehen (oder 2 Buchsen anklicken). Rechtsklick = Kabel ziehen.",
            )
            .size(10.5)
            .color(Color32::from_rgb(155, 165, 180)),
        );
    }

    ui.add_space(4.0_f32);

    // Compact Live Audio Interface Input Control Bar
    egui::Frame::new()
        .fill(Color32::from_rgb(20, 26, 34))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(48, 66, 90)))
        .corner_radius(5.0_f32)
        .inner_margin(6.0_f32)
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let running = live_input.is_running();
                ui.label(
                    RichText::new("LIVE AUDIO INPUT (Mikrofon / Interface):")
                        .strong()
                        .size(10.0_f32)
                        .color(Color32::from_rgb(100, 200, 245)),
                );
                if ui
                    .button(if running { "■ Live-Input Stop" } else { "● Live-Input Start" })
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
                    95.0_f32,
                )
                .changed()
                {
                    live_input.set_gain_db(gain_db);
                }
                let [ll, lr] = live_input.level_db();
                level_meter_vertical(ui, ll, 8.0_f32, 18.0_f32);
                level_meter_vertical(ui, lr, 8.0_f32, 18.0_f32);
                let s16_lbl = match patchbay.s16_connected_port() {
                    Some(0) => "S16: AES50-A LINK OK",
                    Some(1) => "S16: AES50-B LINK OK",
                    _ => "S16: Nicht verbunden",
                };
                ui.label(
                    RichText::new(format!("| {} | {s16_lbl}", live_input.status()))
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
            changed |= render_compact_matrix(ui, patchbay, meters, avail_w);
        }
        PatchbayMode::VisualCables => {
            changed |= render_visual_cables(ui, patchbay, meters, live_input, ui_state, avail_w);
        }
    }

    changed
}

fn render_compact_matrix(
    ui: &mut Ui,
    patchbay: &mut PatchbayState,
    meters: &MeterSnapshot,
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let col_w = ((avail_w - 24.0) * 0.5).max(240.0);

    egui::ScrollArea::vertical()
        .id_salt("patchbay_matrix_scroll")
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                // Left column: Stage Stems -> X32 Local In 1..16
                egui::Frame::new()
                    .fill(Color32::from_rgb(24, 30, 38))
                    .stroke(Stroke::new(1.2_f32, Color32::from_rgb(50, 62, 78)))
                    .corner_radius(6.0)
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.set_width(col_w);
                        ui.label(
                            RichText::new("EINGANGS-PATCH: BÜHNE -> X32 LOCAL IN 1-16")
                                .strong()
                                .color(Color32::from_rgb(100, 195, 250)),
                        );
                        ui.add_space(4.0);
                        for local_idx in 0..16 {
                            let cur_stem = patchbay.stage_stem_for_local_in(local_idx);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("In {:02}", local_idx + 1))
                                        .monospace()
                                        .size(10.5),
                                );
                                let cur_label = match cur_stem {
                                    Some(s) => {
                                        format!("{:02}: {}", s + 1, patchbay.stage_stem_labels[s])
                                    }
                                    None => "(Offen)".to_string(),
                                };
                                ComboBox::from_id_salt(("mat_local", local_idx))
                                    .width((col_w - 150.0).max(95.0))
                                    .selected_text(cur_label)
                                    .show_ui(ui, |ui| {
                                        if ui
                                            .selectable_label(cur_stem.is_none(), "(Offen)")
                                            .clicked()
                                        {
                                            patchbay.disconnect_jack(JackId::X32LocalIn(local_idx));
                                            changed = true;
                                        }
                                        for s in 0..32 {
                                            let lbl = format!(
                                                "{:02}: {}",
                                                s + 1,
                                                patchbay.stage_stem_labels[s]
                                            );
                                            if ui
                                                .selectable_label(cur_stem == Some(s), lbl)
                                                .clicked()
                                            {
                                                let _ = patchbay.connect(
                                                    JackId::StageStemOut(s),
                                                    JackId::X32LocalIn(local_idx),
                                                    CableColor::Blue,
                                                );
                                                changed = true;
                                            }
                                        }
                                    });

                                if let Some(s) = cur_stem {
                                    let mt = &mut patchbay.stage_mic_types[s];
                                    let (badge, col) = match mt {
                                        MicType::Dynamic => ("DYN", Color32::LIGHT_GRAY),
                                        MicType::Condenser48V => {
                                            ("+48V", Color32::from_rgb(235, 95, 95))
                                        }
                                        MicType::Line => ("LINE", Color32::from_rgb(95, 190, 235)),
                                    };
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new(badge).size(9.0).color(col),
                                            )
                                            .min_size(Vec2::new(40.0, 17.0)),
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
                                    ui.label(
                                        RichText::new(format!(
                                            "{:.0}dB",
                                            meters.ch_pre_db[local_idx]
                                        ))
                                        .monospace()
                                        .size(9.5),
                                    );
                                }
                            });
                        }
                    });

                ui.add_space(8.0);

                // Right column: X32 Outputs -> PA / Wedges + X-USB Card
                egui::Frame::new()
                    .fill(Color32::from_rgb(24, 30, 38))
                    .stroke(Stroke::new(1.2_f32, Color32::from_rgb(55, 85, 65)))
                    .corner_radius(6.0)
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.set_width(col_w);
                        ui.label(
                            RichText::new("AUSGANGS-PATCH: X32 XLR OUT -> PA & MONITOR")
                                .strong()
                                .color(Color32::from_rgb(80, 225, 130)),
                        );
                        ui.add_space(6.0);

                        let targets = [
                            (
                                JackId::MainPaIn(0),
                                "Main PA Left",
                                meters.main_pa_db[0],
                                Some(ListenPoint::MainPa),
                            ),
                            (
                                JackId::MainPaIn(1),
                                "Main PA Right",
                                meters.main_pa_db[1],
                                Some(ListenPoint::MainPa),
                            ),
                            (JackId::SubwooferIn, "Subwoofer", meters.sub_db, None),
                            (
                                JackId::StageWedgeIn(0),
                                "Stage Wedge 1",
                                meters.wedge_db[0],
                                Some(ListenPoint::StageWedge(0)),
                            ),
                            (
                                JackId::StageWedgeIn(1),
                                "Stage Wedge 2",
                                meters.wedge_db[1],
                                Some(ListenPoint::StageWedge(1)),
                            ),
                            (
                                JackId::StageWedgeIn(2),
                                "Stage Wedge 3",
                                meters.wedge_db[2],
                                Some(ListenPoint::StageWedge(2)),
                            ),
                            (
                                JackId::StageWedgeIn(3),
                                "Stage Wedge 4",
                                meters.wedge_db[3],
                                Some(ListenPoint::StageWedge(3)),
                            ),
                        ];

                        for (dest, name, db, lp_opt) in targets {
                            let cur = patchbay.source_for_input(dest);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("{name:<13}"))
                                        .monospace()
                                        .size(10.5),
                                );
                                let cur_lbl = match cur {
                                    Some(j) => j.label(),
                                    None => "(Offen)".to_string(),
                                };
                                ComboBox::from_id_salt(("mat_out", dest))
                                    .width((col_w - 175.0).max(95.0))
                                    .selected_text(cur_lbl)
                                    .show_ui(ui, |ui| {
                                        if ui
                                            .selectable_label(cur.is_none(), "(Offen)")
                                            .clicked()
                                        {
                                            patchbay.disconnect_jack(dest);
                                            changed = true;
                                        }
                                        for x in 0..8 {
                                            let src = JackId::X32XlrOut(x);
                                            if ui
                                                .selectable_label(cur == Some(src), src.label())
                                                .clicked()
                                            {
                                                let _ = patchbay.connect(src, dest, CableColor::Red);
                                                changed = true;
                                            }
                                        }
                                    });
                                ui.label(RichText::new(format!("{db:.0}dB")).monospace().size(9.5));
                                if let Some(lp) = lp_opt {
                                    if ui
                                        .selectable_label(patchbay.listen_point == lp, "Hören")
                                        .clicked()
                                    {
                                        patchbay.listen_point = lp;
                                        changed = true;
                                    }
                                }
                            });
                        }

                        ui.add_space(10.0_f32);
                        ui.separator();
                        ui.label(
                            RichText::new("DIGITAL-VERBINDUNG (X-USB CARD & S16 AES50)")
                                .strong()
                                .color(Color32::from_rgb(130, 195, 250)),
                        );
                        let mut usb_on = patchbay.is_usb_connected();
                        if ui
                            .checkbox(&mut usb_on, "PC Multitrack USB <-> X32 X-USB Card (32 Spuren)")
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
                        let mut s16_a = patchbay.s16_connected_port() == Some(0);
                        if ui
                            .checkbox(&mut s16_a, "S16 Stagebox <-> X32 AES50-A (Cat5e)")
                            .changed()
                        {
                            if s16_a {
                                let _ = patchbay.connect(
                                    JackId::S16Aes50A,
                                    JackId::X32Aes50(0),
                                    CableColor::Blue,
                                );
                            } else {
                                patchbay.disconnect_jack(JackId::X32Aes50(0));
                            }
                            changed = true;
                        }
                    });
            });
        });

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
        .show(ui, |ui| {
            let panel_w = avail_w.max(240.0);

            // 1) STAGE / MULTITRACK RACK (Exact 8-column grid)
            draw_panel_box(ui, panel_w, Color32::from_rgb(24, 30, 38), Color32::from_rgb(50, 62, 78), |ui, inner_w| {
                ui.label(
                    RichText::new("BÜHNE & MULTITRACK-RACK (Signal-Ausgänge)")
                        .strong()
                        .size(11.0)
                        .color(Color32::from_rgb(100, 195, 250)),
                );
                ui.add_space(4.0);

                let row_count = if ui_state.show_stems_17_32 { 4 } else { 2 };
                for row in 0..row_count {
                    let row_h = 68.0;
                    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(inner_w, row_h), Sense::hover());
                    let col_w = inner_w / 8.0;
                    for col in 0..8 {
                        let i = row * 8 + col;
                        let c_rect = Rect::from_min_size(
                            Pos2::new(row_rect.left() + col as f32 * col_w + 2.0, row_rect.top()),
                            Vec2::new((col_w - 4.0).max(20.0), row_h),
                        );
                        let cp = ui.painter_at(c_rect);
                        cp.rect_filled(c_rect, 4.0, Color32::from_rgb(32, 38, 46));
                        ui.scope_builder(UiBuilder::new().max_rect(c_rect.shrink(2.0)), |ui| {
                            ui.set_clip_rect(c_rect);
                            ui.vertical_centered(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.5;
                                let lbl = &patchbay.stage_stem_labels[i];
                                let short: String = lbl.chars().take(7).collect();
                                ui.label(RichText::new(format!("{:02}:{short}", i + 1)).size(8.5));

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
                                        egui::Button::new(RichText::new(badge).size(8.0).color(col))
                                            .min_size(Vec2::new((c_rect.width() - 8.0).clamp(24.0, 44.0), 14.0)),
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
                    ui.add_space(3.0);
                }
            });

            ui.add_space(16.0);

            // 2) X32 COMPACT REAR PANEL (3 exact non-piling grid rows)
            draw_panel_box(ui, panel_w, Color32::from_rgb(20, 22, 26), Color32::from_rgb(65, 72, 84), |ui, inner_w| {
                ui.label(
                    RichText::new("BEHRINGER X32 COMPACT — RÜCKSEITE")
                        .strong()
                        .size(11.0)
                        .color(Color32::from_rgb(245, 185, 55)),
                );
                ui.add_space(3.0);

                // Row 1: Local In 1..16 (16 exact equal columns)
                ui.label(RichText::new("LOCAL MIC/LINE INPUTS 1 - 16 (XLR)").size(9.0).color(Color32::GRAY));
                let r1_h = 46.0;
                let (r1_rect, _) = ui.allocate_exact_size(Vec2::new(inner_w, r1_h), Sense::hover());
                let c16_w = inner_w / 16.0;
                for i in 0..16 {
                    let c_rect = Rect::from_min_size(
                        Pos2::new(r1_rect.left() + i as f32 * c16_w, r1_rect.top()),
                        Vec2::new(c16_w, r1_h),
                    );
                    ui.scope_builder(UiBuilder::new().max_rect(c_rect), |ui| {
                        ui.set_clip_rect(c_rect);
                        ui.vertical_centered(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            draw_jack(
                                ui,
                                JackId::X32LocalIn(i),
                                meters.ch_pre_db[i],
                                patchbay,
                                ui_state,
                                &mut jack_positions,
                                &mut hovered_jack,
                                &mut changed,
                            );
                            ui.label(RichText::new(format!("In{}", i + 1)).size(8.5));
                        });
                    });
                }

                ui.add_space(4.0);

                // Row 2: XLR Outputs 1-8 (8 cols) + Aux In 1-6 (6 cols) -> 14 exact equal columns!
                ui.label(RichText::new("XLR OUTPUTS 1 - 8   |   AUX IN 1 - 6 (TRS)").size(9.0).color(Color32::GRAY));
                let r2_h = 46.0;
                let (r2_rect, _) = ui.allocate_exact_size(Vec2::new(inner_w, r2_h), Sense::hover());
                let c14_w = inner_w / 14.0;
                for i in 0..8 {
                    let c_rect = Rect::from_min_size(
                        Pos2::new(r2_rect.left() + i as f32 * c14_w, r2_rect.top()),
                        Vec2::new(c14_w, r2_h),
                    );
                    ui.scope_builder(UiBuilder::new().max_rect(c_rect), |ui| {
                        ui.set_clip_rect(c_rect);
                        ui.vertical_centered(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            draw_jack(
                                ui,
                                JackId::X32XlrOut(i),
                                -30.0,
                                patchbay,
                                ui_state,
                                &mut jack_positions,
                                &mut hovered_jack,
                                &mut changed,
                            );
                            ui.label(RichText::new(format!("Out{}", i + 1)).size(8.5));
                        });
                    });
                }
                for i in 0..6 {
                    let col = 8 + i;
                    let c_rect = Rect::from_min_size(
                        Pos2::new(r2_rect.left() + col as f32 * c14_w, r2_rect.top()),
                        Vec2::new(c14_w, r2_h),
                    );
                    ui.scope_builder(UiBuilder::new().max_rect(c_rect), |ui| {
                        ui.set_clip_rect(c_rect);
                        ui.vertical_centered(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            draw_jack(
                                ui,
                                JackId::X32AuxIn(i),
                                meters.aux_db[i],
                                patchbay,
                                ui_state,
                                &mut jack_positions,
                                &mut hovered_jack,
                                &mut changed,
                            );
                            ui.label(RichText::new(format!("Aux{}", i + 1)).size(8.5));
                        });
                    });
                }

                ui.add_space(4.0);

                // Row 3: PC 32-Track USB | X32 X-USB | AES50 A | AES50 B | Monitor L | Monitor R (6 exact equal columns)
                ui.label(RichText::new("DIGITAL & MONITOR I/O (USB / AES50 / MONITOR / LIVE IN)").size(9.0_f32).color(Color32::GRAY));
                let r3_h = 46.0_f32;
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
                        ui.set_clip_rect(c_rect);
                        ui.vertical_centered(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0_f32;
                            draw_jack(
                                ui,
                                jack,
                                db,
                                patchbay,
                                ui_state,
                                &mut jack_positions,
                                &mut hovered_jack,
                                &mut changed,
                            );
                            ui.label(RichText::new(lbl).size(8.5_f32));
                        });
                    });
                }
            });

            ui.add_space(12.0_f32);

            // 2b) VIRTUAL BEHRINGER S16 STAGEBOX (AES50 Cat5e + 16 XLR In + 8 XLR Out)
            let s16_linked = patchbay.s16_connected_port().is_some();
            draw_panel_box(
                ui,
                panel_w,
                Color32::from_rgb(20, 26, 30),
                if s16_linked {
                    Color32::from_rgb(65, 200, 115)
                } else {
                    Color32::from_rgb(62, 68, 78)
                },
                |ui, inner_w| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("BEHRINGER S16 STAGEBOX (16 IN / 8 OUT — AES50)")
                                .strong()
                                .size(10.5_f32)
                                .color(Color32::from_rgb(120, 215, 250)),
                        );
                        ui.label(
                            RichText::new(if s16_linked { "● SYNC OK" } else { "○ NO SYNC" })
                                .size(9.5_f32)
                                .color(if s16_linked {
                                    Color32::from_rgb(80, 235, 130)
                                } else {
                                    Color32::from_rgb(155, 160, 172)
                                }),
                        );
                    });
                    let s16_h = 44.0_f32;
                    let (s16_rect, _) = ui.allocate_exact_size(Vec2::new(inner_w, s16_h), Sense::hover());
                    let c16_w = inner_w / 16.0_f32;
                    for i in 0..16 {
                        let c_rect = Rect::from_min_size(
                            Pos2::new(s16_rect.left() + i as f32 * c16_w, s16_rect.top()),
                            Vec2::new(c16_w, s16_h),
                        );
                        ui.scope_builder(UiBuilder::new().max_rect(c_rect), |ui| {
                            ui.set_clip_rect(c_rect);
                            ui.vertical_centered(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0_f32;
                                draw_jack(
                                    ui,
                                    JackId::S16In(i),
                                    meters.ch_pre_db[16 + i],
                                    patchbay,
                                    ui_state,
                                    &mut jack_positions,
                                    &mut hovered_jack,
                                    &mut changed,
                                );
                                ui.label(RichText::new(format!("S{}", i + 1)).size(7.5_f32));
                            });
                        });
                    }
                    let out_h = 42.0_f32;
                    let (out_rect, _) = ui.allocate_exact_size(Vec2::new(inner_w, out_h), Sense::hover());
                    let c9_w = inner_w / 9.0_f32;
                    for i in 0..8 {
                        let c_rect = Rect::from_min_size(
                            Pos2::new(out_rect.left() + i as f32 * c9_w, out_rect.top()),
                            Vec2::new(c9_w, out_h),
                        );
                        ui.scope_builder(UiBuilder::new().max_rect(c_rect), |ui| {
                            ui.set_clip_rect(c_rect);
                            ui.vertical_centered(|ui| {
                                draw_jack(
                                    ui,
                                    JackId::S16Out(i),
                                    meters.out16_db[i],
                                    patchbay,
                                    ui_state,
                                    &mut jack_positions,
                                    &mut hovered_jack,
                                    &mut changed,
                                );
                                ui.label(RichText::new(format!("Out{}", i + 1)).size(8.0_f32));
                            });
                        });
                    }
                    let a_rect = Rect::from_min_size(
                        Pos2::new(out_rect.left() + 8.0_f32 * c9_w, out_rect.top()),
                        Vec2::new(c9_w, out_h),
                    );
                    ui.scope_builder(UiBuilder::new().max_rect(a_rect), |ui| {
                        ui.set_clip_rect(a_rect);
                        ui.vertical_centered(|ui| {
                            draw_jack(
                                ui,
                                JackId::S16Aes50A,
                                if s16_linked { -12.0_f32 } else { -120.0_f32 },
                                patchbay,
                                ui_state,
                                &mut jack_positions,
                                &mut hovered_jack,
                                &mut changed,
                            );
                            ui.label(RichText::new("AES50-A").size(8.0_f32).color(Color32::from_rgb(120, 215, 250)));
                        });
                    });
                },
            );

            ui.add_space(16.0);

            // 3) PA & STAGE MONITORS (Exact 7-column grid)
            draw_panel_box(ui, panel_w, Color32::from_rgb(24, 30, 38), Color32::from_rgb(55, 85, 65), |ui, inner_w| {
                ui.label(
                    RichText::new("PA-ANLAGE & BÜHNENMONITORE (Signal-Eingänge)")
                        .strong()
                        .size(11.0)
                        .color(Color32::from_rgb(80, 225, 130)),
                );
                ui.add_space(4.0);
                let row_h = 84.0;
                let (row_rect, _) = ui.allocate_exact_size(Vec2::new(inner_w, row_h), Sense::hover());
                let c7_w = inner_w / 7.0;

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
                        Pos2::new(row_rect.left() + col as f32 * c7_w + 2.0, row_rect.top()),
                        Vec2::new((c7_w - 4.0).max(24.0), row_h),
                    );
                    let cp = ui.painter_at(c_rect);
                    cp.rect_filled(c_rect, 4.0, Color32::from_rgb(32, 38, 46));
                    ui.scope_builder(UiBuilder::new().max_rect(c_rect.shrink(3.0)), |ui| {
                        ui.set_clip_rect(c_rect);
                        ui.vertical_centered(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.5;
                            ui.label(RichText::new(lbl).strong().size(9.5));
                            draw_jack(
                                ui,
                                jack,
                                db,
                                patchbay,
                                ui_state,
                                &mut jack_positions,
                                &mut hovered_jack,
                                &mut changed,
                            );
                            ui.label(RichText::new(format!("{db:.1} dB")).size(9.0));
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
            });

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

            let painter = ui.painter();
            for cable in &patchbay.cables {
                if let (Some(&p1), Some(&p2)) =
                    (jack_positions.get(&cable.from), jack_positions.get(&cable.to))
                {
                    let [r, g, b] = cable.color.rgb();
                    let col = Color32::from_rgba_unmultiplied(r, g, b, 210);
                    draw_drooping_cable(painter, p1, p2, col, 3.0);
                }
            }

            if let Some(src_jack) = ui_state.dragging_from {
                if let (Some(&p1), Some(ptr)) =
                    (jack_positions.get(&src_jack), ui.ctx().pointer_latest_pos())
                {
                    let [r, g, b] = ui_state.active_color.rgb();
                    draw_drooping_cable(
                        painter,
                        p1,
                        ptr,
                        Color32::from_rgba_unmultiplied(r, g, b, 175),
                        3.0,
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
    let inner_w = (panel_w - 16.0).max(200.0);
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.5_f32, border))
        .corner_radius(6.0)
        .inner_margin(8.0)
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
    let size = Vec2::new(26.0, 26.0);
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

        painter.circle_filled(center, 11.0, outer_col);
        painter.circle_filled(center, 7.2, Color32::from_rgb(14, 16, 20));

        if jack.cable_kind() == CableKind::Xlr {
            let pin_col = if is_connected {
                Color32::from_rgb(235, 195, 65)
            } else {
                Color32::from_rgb(130, 138, 150)
            };
            for (dx, dy) in [(-2.5, -1.8), (2.5, -1.8), (0.0, 2.6)] {
                painter.circle_filled(center + Vec2::new(dx, dy), 1.4, pin_col);
            }
        }

        let sig_col = if db > -45.0 {
            Color32::from_rgb(45, 225, 95)
        } else {
            Color32::from_rgb(35, 42, 48)
        };
        painter.circle_filled(Pos2::new(rect.right() - 3.0, rect.top() + 3.0), 2.2, sig_col);

        if is_selected {
            painter.circle_stroke(center, 12.5, Stroke::new(2.0_f32, Color32::from_rgb(250, 190, 45)));
        } else if response.hovered() {
            painter.circle_stroke(center, 12.5, Stroke::new(1.5_f32, Color32::WHITE));
        } else if is_connected {
            painter.rect_stroke(
                rect,
                12.5,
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
    let droop = (dist * 0.25).clamp(20.0, 95.0);
    let cp1 = Pos2::new(p1.x, p1.y + droop);
    let cp2 = Pos2::new(p2.x, p2.y + droop);
    let shape = CubicBezierShape::from_points_stroke(
        [p1, cp1, cp2, p2],
        false,
        Color32::TRANSPARENT,
        Stroke::new(width, color),
    );
    painter.add(shape);
    painter.circle_filled(p1, 3.8, color);
    painter.circle_filled(p2, 3.8, color);
}
