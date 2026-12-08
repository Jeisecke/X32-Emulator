use std::collections::HashMap;

use egui::{
    epaint::CubicBezierShape, Color32, Pos2, RichText, Sense, Stroke, StrokeKind, Ui, Vec2,
};
use x32_core::{CableColor, CableKind, JackId, ListenPoint, MeterSnapshot, MicType, PatchbayState};

pub struct PatchbayUiState {
    pub active_color: CableColor,
    pub selected_jack: Option<JackId>,
    pub dragging_from: Option<JackId>,
    pub last_error: Option<String>,
    pub show_stems_17_32: bool,
}

impl Default for PatchbayUiState {
    fn default() -> Self {
        Self {
            active_color: CableColor::Red,
            selected_jack: None,
            dragging_from: None,
            last_error: None,
            show_stems_17_32: false,
        }
    }
}

/// Renders the interactive virtual cabling Patchbay (Stage Stems, X32 Compact Rear Panel, PA & Wedges).
pub fn render_patchbay_view(
    ui: &mut Ui,
    patchbay: &mut PatchbayState,
    meters: &MeterSnapshot,
    ui_state: &mut PatchbayUiState,
) -> bool {
    let mut changed = false;

    // Toolbar
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Kabelfarbe:").strong());
        for c in CableColor::ALL {
            let [r, g, b] = c.rgb();
            let active = ui_state.active_color == c;
            let btn = egui::Button::new(" ")
                .fill(Color32::from_rgb(r, g, b))
                .stroke(if active {
                    Stroke::new(2.0, Color32::WHITE)
                } else {
                    Stroke::NONE
                })
                .min_size(Vec2::new(20.0, 20.0));
            if ui.add(btn).clicked() {
                ui_state.active_color = c;
            }
        }
        ui.separator();
        if ui.button("Standard-Verkabelung").clicked() {
            patchbay.quick_patch_default();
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
        ui.checkbox(&mut ui_state.show_stems_17_32, "Stems 17-32 anzeigen");
        ui.separator();
        if ui
            .checkbox(&mut patchbay.feedback_sim_on, "Feedback-Simulator (Wedge 1)")
            .changed()
        {
            changed = true;
        }
        if patchbay.feedback_sim_on {
            changed |= ui
                .add(
                    egui::Slider::new(&mut patchbay.feedback_sim_freq_hz, 250.0..=6300.0)
                        .logarithmic(true)
                        .suffix(" Hz"),
                )
                .changed();
        }
    });

    if let Some(ref err) = ui_state.last_error {
        ui.label(RichText::new(err).color(Color32::from_rgb(245, 95, 95)));
    } else {
        ui.label(
            RichText::new(
                "Tipp: Ziehe ein Kabel von einer Buchse zur anderen (oder klicke nacheinander auf 2 Buchsen). Rechtsklick zieht das Kabel ab.",
            )
            .size(11.0)
            .color(Color32::from_rgb(155, 165, 180)),
        );
    }

    ui.add_space(6.0);

    let mut jack_positions: HashMap<JackId, Pos2> = HashMap::new();
    let mut hovered_jack: Option<JackId> = None;

    egui::ScrollArea::vertical()
        .id_salt("patchbay_scroll")
        .show(ui, |ui| {
            // 1) STAGE / MULTITRACK RACK
            egui::Frame::new()
                .fill(Color32::from_rgb(24, 30, 38))
                .stroke(Stroke::new(1.5, Color32::from_rgb(50, 62, 78)))
                .corner_radius(6.0)
                .inner_margin(10.0)
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("BÜHNE & MULTITRACK-RACK (Signal-Ausgänge)")
                            .strong()
                            .color(Color32::from_rgb(100, 195, 250)),
                    );
                    ui.add_space(6.0);
                    let stem_range = if ui_state.show_stems_17_32 {
                        0..32
                    } else {
                        0..16
                    };
                    ui.horizontal_wrapped(|ui| {
                        for i in stem_range {
                            egui::Frame::new()
                                .fill(Color32::from_rgb(32, 38, 46))
                                .corner_radius(4.0)
                                .inner_margin(4.0)
                                .show(ui, |ui| {
                                    ui.set_width(72.0);
                                    ui.vertical_centered(|ui| {
                                        let lbl = &patchbay.stage_stem_labels[i];
                                        let short: String = lbl.chars().take(10).collect();
                                        ui.label(RichText::new(format!("{:02}: {short}", i + 1)).size(9.5));

                                        let jack = JackId::StageStemOut(i);
                                        let db = meters.stage_stem_db[i];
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

                                        // MicType selector
                                        let mt = &mut patchbay.stage_mic_types[i];
                                        let badge = match mt {
                                            MicType::Dynamic => "DYN",
                                            MicType::Condenser48V => "+48V",
                                            MicType::Line => "LINE",
                                        };
                                        let col = match mt {
                                            MicType::Condenser48V => Color32::from_rgb(235, 95, 95),
                                            MicType::Line => Color32::from_rgb(95, 190, 235),
                                            MicType::Dynamic => Color32::from_rgb(160, 170, 185),
                                        };
                                        if ui
                                            .add(
                                                egui::Button::new(RichText::new(badge).size(9.0).color(col))
                                                    .min_size(Vec2::new(48.0, 16.0)),
                                            )
                                            .on_hover_text("Klicken zum Wechseln: Dynamic / Condenser (+48V) / Line")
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

                        // Multitrack USB-B Out
                        egui::Frame::new()
                            .fill(Color32::from_rgb(28, 40, 56))
                            .stroke(Stroke::new(1.0, Color32::from_rgb(70, 145, 225)))
                            .corner_radius(4.0)
                            .inner_margin(6.0)
                            .show(ui, |ui| {
                                ui.set_width(110.0);
                                ui.vertical_centered(|ui| {
                                    ui.label(RichText::new("PC 32-Track USB").strong().size(10.0));
                                    draw_jack(
                                        ui,
                                        JackId::MultitrackUsbOut,
                                        meters.stage_stem_db[0],
                                        patchbay,
                                        ui_state,
                                        &mut jack_positions,
                                        &mut hovered_jack,
                                        &mut changed,
                                    );
                                    ui.label(RichText::new("USB-B").size(9.0).color(Color32::LIGHT_BLUE));
                                });
                            });
                    });
                });

            ui.add_space(26.0);

            // 2) X32 COMPACT REAR PANEL
            egui::Frame::new()
                .fill(Color32::from_rgb(20, 22, 26))
                .stroke(Stroke::new(2.0, Color32::from_rgb(65, 72, 84)))
                .corner_radius(6.0)
                .inner_margin(10.0)
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("BEHRINGER X32 COMPACT — RÜCKSEITE")
                            .strong()
                            .color(Color32::from_rgb(245, 185, 55)),
                    );
                    ui.add_space(6.0);

                    // Top row of rear panel: Local In 1-16
                    ui.label(RichText::new("LOCAL MIC/LINE INPUTS 1 - 16 (XLR)").size(10.0).color(Color32::GRAY));
                    ui.horizontal_wrapped(|ui| {
                        for i in 0..16 {
                            ui.vertical_centered(|ui| {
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
                                ui.label(RichText::new(format!("In {}", i + 1)).size(9.5));
                            });
                        }
                    });

                    ui.add_space(8.0);
                    // Bottom row of rear panel: Aux In 1-6 | X-USB Card | AES50 A/B | XLR Out 1-8 | Monitor Out
                    ui.horizontal_wrapped(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("AUX IN 1-6 (TRS)").size(9.5).color(Color32::GRAY));
                            ui.horizontal(|ui| {
                                for i in 0..6 {
                                    ui.vertical_centered(|ui| {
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
                                        ui.label(RichText::new(format!("A{}", i + 1)).size(9.0));
                                    });
                                }
                            });
                        });

                        ui.separator();

                        ui.vertical(|ui| {
                            ui.label(RichText::new("X-USB / AES50").size(9.5).color(Color32::GRAY));
                            ui.horizontal(|ui| {
                                for (jack, lbl) in [
                                    (JackId::X32UsbCard, "X-USB"),
                                    (JackId::X32Aes50(0), "AES50 A"),
                                    (JackId::X32Aes50(1), "AES50 B"),
                                ] {
                                    ui.vertical_centered(|ui| {
                                        draw_jack(
                                            ui,
                                            jack,
                                            -120.0,
                                            patchbay,
                                            ui_state,
                                            &mut jack_positions,
                                            &mut hovered_jack,
                                            &mut changed,
                                        );
                                        ui.label(RichText::new(lbl).size(9.0));
                                    });
                                }
                            });
                        });

                        ui.separator();

                        ui.vertical(|ui| {
                            ui.label(RichText::new("XLR OUTPUTS 1 - 8").size(9.5).color(Color32::GRAY));
                            ui.horizontal(|ui| {
                                for i in 0..8 {
                                    ui.vertical_centered(|ui| {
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
                                        ui.label(RichText::new(format!("Out {}", i + 1)).size(9.0));
                                    });
                                }
                            });
                        });

                        ui.separator();

                        ui.vertical(|ui| {
                            ui.label(RichText::new("MONITOR OUT").size(9.5).color(Color32::GRAY));
                            ui.horizontal(|ui| {
                                for (idx, lbl) in [(0, "Mon L"), (1, "Mon R")] {
                                    ui.vertical_centered(|ui| {
                                        draw_jack(
                                            ui,
                                            JackId::X32MonitorOut(idx),
                                            meters.solo_lr_db[idx],
                                            patchbay,
                                            ui_state,
                                            &mut jack_positions,
                                            &mut hovered_jack,
                                            &mut changed,
                                        );
                                        ui.label(RichText::new(lbl).size(9.0));
                                    });
                                }
                            });
                        });
                    });
                });

            ui.add_space(26.0);

            // 3) PA & STAGE MONITORS
            egui::Frame::new()
                .fill(Color32::from_rgb(24, 30, 38))
                .stroke(Stroke::new(1.5, Color32::from_rgb(55, 85, 65)))
                .corner_radius(6.0)
                .inner_margin(10.0)
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("PA-ANLAGE & BÜHNENMONITORE (Signal-Eingänge)")
                            .strong()
                            .color(Color32::from_rgb(80, 225, 130)),
                    );
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        for (idx, lbl, lp) in [
                            (0usize, "Main PA Left", ListenPoint::MainPa),
                            (1usize, "Main PA Right", ListenPoint::MainPa),
                        ] {
                            egui::Frame::new()
                                .fill(Color32::from_rgb(32, 38, 46))
                                .corner_radius(4.0)
                                .inner_margin(6.0)
                                .show(ui, |ui| {
                                    ui.vertical_centered(|ui| {
                                        ui.label(RichText::new(lbl).strong().size(10.5));
                                        draw_jack(
                                            ui,
                                            JackId::MainPaIn(idx),
                                            meters.main_pa_db[idx],
                                            patchbay,
                                            ui_state,
                                            &mut jack_positions,
                                            &mut hovered_jack,
                                            &mut changed,
                                        );
                                        ui.label(format!("{:.1} dB", meters.main_pa_db[idx]));
                                        if ui
                                            .selectable_label(patchbay.listen_point == lp, "Anhören")
                                            .clicked()
                                        {
                                            patchbay.listen_point = lp;
                                            changed = true;
                                        }
                                    });
                                });
                        }

                        egui::Frame::new()
                            .fill(Color32::from_rgb(32, 38, 46))
                            .corner_radius(4.0)
                            .inner_margin(6.0)
                            .show(ui, |ui| {
                                ui.vertical_centered(|ui| {
                                    ui.label(RichText::new("Subwoofer").strong().size(10.5));
                                    draw_jack(
                                        ui,
                                        JackId::SubwooferIn,
                                        meters.sub_db,
                                        patchbay,
                                        ui_state,
                                        &mut jack_positions,
                                        &mut hovered_jack,
                                        &mut changed,
                                    );
                                    ui.label(format!("{:.1} dB", meters.sub_db));
                                });
                            });

                        ui.separator();

                        for w in 0..4 {
                            egui::Frame::new()
                                .fill(Color32::from_rgb(36, 34, 28))
                                .corner_radius(4.0)
                                .inner_margin(6.0)
                                .show(ui, |ui| {
                                    ui.vertical_centered(|ui| {
                                        ui.label(RichText::new(format!("Stage Wedge {}", w + 1)).strong().size(10.5));
                                        draw_jack(
                                            ui,
                                            JackId::StageWedgeIn(w),
                                            meters.wedge_db[w],
                                            patchbay,
                                            ui_state,
                                            &mut jack_positions,
                                            &mut hovered_jack,
                                            &mut changed,
                                        );
                                        ui.label(format!("{:.1} dB", meters.wedge_db[w]));
                                        if ui
                                            .selectable_label(
                                                patchbay.listen_point == ListenPoint::StageWedge(w),
                                                "Anhören",
                                            )
                                            .clicked()
                                        {
                                            patchbay.listen_point = ListenPoint::StageWedge(w);
                                            changed = true;
                                        }
                                    });
                                });
                        }
                    });
                });

            // Handle release of drag onto a hovered jack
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

            // Draw drooping Bezier cables on foreground layer
            let painter = ui.painter();
            for cable in &patchbay.cables {
                if let (Some(&p1), Some(&p2)) =
                    (jack_positions.get(&cable.from), jack_positions.get(&cable.to))
                {
                    let [r, g, b] = cable.color.rgb();
                    let col = Color32::from_rgba_unmultiplied(r, g, b, 215);
                    draw_drooping_cable(painter, p1, p2, col, 3.2);
                }
            }

            // Draw active dragged cable preview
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
    let size = Vec2::new(30.0, 30.0);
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

        painter.circle_filled(center, 12.5, outer_col);
        painter.circle_filled(center, 8.5, Color32::from_rgb(14, 16, 20));

        // 3 XLR pins or center hole
        if jack.cable_kind() == CableKind::Xlr {
            let pin_col = if is_connected {
                Color32::from_rgb(235, 195, 65)
            } else {
                Color32::from_rgb(130, 138, 150)
            };
            for (dx, dy) in [(-3.0, -2.0), (3.0, -2.0), (0.0, 3.0)] {
                painter.circle_filled(center + Vec2::new(dx, dy), 1.6, pin_col);
            }
        }

        // Signal present LED on top-right rim
        let sig_col = if db > -45.0 {
            Color32::from_rgb(45, 225, 95)
        } else {
            Color32::from_rgb(35, 42, 48)
        };
        painter.circle_filled(Pos2::new(rect.right() - 4.0, rect.top() + 4.0), 2.5, sig_col);

        if is_selected {
            painter.circle_stroke(center, 14.0, Stroke::new(2.0, Color32::from_rgb(250, 190, 45)));
        } else if response.hovered() {
            painter.circle_stroke(center, 14.0, Stroke::new(1.5, Color32::WHITE));
        } else if is_connected {
            painter.rect_stroke(
                rect,
                14.0,
                Stroke::new(1.0, Color32::from_rgb(80, 175, 240)),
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
    let droop = (dist * 0.28).clamp(24.0, 120.0);
    let cp1 = Pos2::new(p1.x, p1.y + droop);
    let cp2 = Pos2::new(p2.x, p2.y + droop);
    let shape = CubicBezierShape::from_points_stroke(
        [p1, cp1, cp2, p2],
        false,
        Color32::TRANSPARENT,
        Stroke::new(width, color),
    );
    painter.add(shape);
    painter.circle_filled(p1, 4.0, color);
    painter.circle_filled(p2, 4.0, color);
}
