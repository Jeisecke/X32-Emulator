use egui::{Align2, Color32, FontId, LayerId, Order, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};
use x32_core::fader_to_db;

/// Renders a 100mm-style X32 motorized fader with dB silkscreen scale, 3D metallic cap,
/// live drag HUD badge, smooth visual lerp, and double-click Unity (0.0 dB).
pub fn motorized_fader(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    target_val: &mut f32,
    width: f32,
    height: f32,
    cap_tint: Color32,
) -> Response {
    let fader_w = width.max(24.0_f32);
    let desired_size = Vec2::new(fader_w, height);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::click_and_drag());

    let id = ui.make_persistent_id(id_salt);
    let mut anim_val: f32 = ui
        .ctx()
        .data(|d| d.get_temp::<f32>(id))
        .unwrap_or(*target_val);

    let track_pad_y = 12.0_f32;
    let track_top = rect.top() + track_pad_y;
    let track_bottom = rect.bottom() - track_pad_y;
    let track_len = (track_bottom - track_top).max(20.0_f32);

    if response.double_clicked() {
        *target_val = 0.75_f32; // Unity 0.0 dB
        anim_val = 0.75_f32;
        response.mark_changed();
    } else if response.dragged() {
        if let Some(pos) = response.interact_pointer_pos() {
            let norm = 1.0_f32 - ((pos.y - track_top) / track_len).clamp(0.0_f32, 1.0_f32);
            if (*target_val - norm).abs() > 1e-4_f32 {
                *target_val = norm;
                anim_val = norm;
                response.mark_changed();
            }
        }
    } else if response.hovered() {
        let scale = crate::widgets::scroll_step_scale(ui.input(|i| i.raw_scroll_delta.y));
        if scale != 0.0_f32 {
            let step = if ui.input(|i| i.modifiers.shift) {
                0.005_f32
            } else {
                0.025_f32
            };
            *target_val = (*target_val + scale * step).clamp(0.0_f32, 1.0_f32);
            anim_val = *target_val;
            response.mark_changed();
        }
    }

    // Smooth ease-out motor animation toward target when switching layers / Sends on Fader
    if (anim_val - *target_val).abs() > 0.002_f32 {
        anim_val += (*target_val - anim_val) * 0.28_f32;
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(16));
    } else {
        anim_val = *target_val;
    }
    ui.ctx().data_mut(|d| d.insert_temp(id, anim_val));

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let show_labels = fader_w >= 34.0_f32;
        let cx = if show_labels {
            rect.center().x + 4.0_f32
        } else {
            rect.center().x + 1.0_f32
        };
        let cap_w = (fader_w - if show_labels { 10.0_f32 } else { 6.0_f32 }).clamp(16.0_f32, 26.0_f32);

        // Recessed brushed fader slot with inner groove shadow
        let slot_rect = Rect::from_center_size(
            Pos2::new(cx, rect.center().y),
            Vec2::new(5.5_f32, track_len + 6.0_f32),
        );
        painter.rect_filled(slot_rect, 2.0_f32, Color32::from_rgb(13, 14, 17));
        painter.rect_stroke(
            slot_rect,
            2.0_f32,
            Stroke::new(1.0_f32, Color32::from_rgb(52, 55, 62)),
            StrokeKind::Inside,
        );

        // Authentic X32 dB silkscreen scale
        let marks: [(f32, &str); 6] = [
            (1.0_f32, "+10"),
            (0.75_f32, "0"),
            (0.50_f32, "-10"),
            (0.32_f32, "-20"),
            (0.14_f32, "-40"),
            (0.0_f32, "∞"),
        ];
        let tick_span = (cap_w * 0.50_f32).max(7.0_f32);
        for (pos, lbl) in marks {
            let y = track_bottom - pos * track_len;
            let is_unity = (pos - 0.75_f32).abs() < 0.01_f32;
            let tick_color = if is_unity {
                Color32::from_rgb(235, 238, 244)
            } else {
                Color32::from_rgb(145, 150, 160)
            };
            painter.line_segment(
                [Pos2::new(cx - tick_span, y), Pos2::new(cx - 4.0_f32, y)],
                Stroke::new(if is_unity { 1.8_f32 } else { 1.0_f32 }, tick_color),
            );
            painter.line_segment(
                [Pos2::new(cx + 4.0_f32, y), Pos2::new(cx + tick_span - 2.0_f32, y)],
                Stroke::new(if is_unity { 1.8_f32 } else { 1.0_f32 }, tick_color),
            );
            if show_labels {
                painter.text(
                    Pos2::new(cx - tick_span - 2.0_f32, y),
                    Align2::RIGHT_CENTER,
                    lbl,
                    FontId::monospace(7.0_f32),
                    tick_color,
                );
            }
        }

        // Intermediate minor tick marks (+5, -5, -15, -30, -50)
        for pos in [0.875_f32, 0.625_f32, 0.41_f32, 0.23_f32, 0.07_f32] {
            let y = track_bottom - pos * track_len;
            painter.line_segment(
                [Pos2::new(cx - tick_span * 0.72_f32, y), Pos2::new(cx - 4.0_f32, y)],
                Stroke::new(0.8_f32, Color32::from_rgb(92, 96, 106)),
            );
            painter.line_segment(
                [Pos2::new(cx + 4.0_f32, y), Pos2::new(cx + tick_span * 0.68_f32, y)],
                Stroke::new(0.8_f32, Color32::from_rgb(92, 96, 106)),
            );
        }

        // Sculpted 3D metallic X32 fader cap
        let cap_y = track_bottom - anim_val.clamp(0.0_f32, 1.0_f32) * track_len;
        let cap_rect = Rect::from_center_size(Pos2::new(cx, cap_y), Vec2::new(cap_w, 24.0_f32));

        // Soft drop shadow on the console surface
        let shadow_rect = cap_rect.translate(Vec2::new(1.5_f32, 2.5_f32));
        painter.rect_filled(
            shadow_rect,
            3.0_f32,
            Color32::from_rgba_unmultiplied(0, 0, 0, 115),
        );

        // Main metallic body
        painter.rect_filled(cap_rect, 3.0_f32, cap_tint);

        // Top & bottom beveled faces for 3D sculpted contour
        let top_bevel = Rect::from_min_max(
            cap_rect.min,
            Pos2::new(cap_rect.right(), cap_rect.top() + 7.0_f32),
        );
        painter.rect_filled(
            top_bevel,
            2.0_f32,
            Color32::from_rgba_unmultiplied(255, 255, 255, 52),
        );
        let bot_bevel = Rect::from_min_max(
            Pos2::new(cap_rect.left(), cap_rect.bottom() - 7.0_f32),
            cap_rect.max,
        );
        painter.rect_filled(
            bot_bevel,
            2.0_f32,
            Color32::from_rgba_unmultiplied(0, 0, 0, 68),
        );

        painter.rect_stroke(
            cap_rect,
            3.0_f32,
            Stroke::new(1.0_f32, Color32::from_rgb(18, 20, 24)),
            StrokeKind::Inside,
        );

        // Concave finger trough + high-contrast white indicator line
        let mid_rect = Rect::from_center_size(Pos2::new(cx, cap_y), Vec2::new(cap_w - 2.0_f32, 8.0_f32));
        painter.rect_filled(mid_rect, 1.5_f32, Color32::from_rgb(28, 32, 38));
        painter.line_segment(
            [
                Pos2::new(cx - cap_w * 0.44_f32, cap_y),
                Pos2::new(cx + cap_w * 0.44_f32, cap_y),
            ],
            Stroke::new(1.8_f32, Color32::from_rgb(242, 246, 252)),
        );

        // Live dB HUD pill when actively dragging
        if response.dragged() {
            let db = fader_to_db(*target_val);
            let fine = ui.input(|i| i.modifiers.shift);
            let hud_txt = if db.is_finite() {
                if fine {
                    format!("{db:+.1} dB [FINE]")
                } else {
                    format!("{db:+.1} dB")
                }
            } else {
                "-inf dB".to_string()
            };
            let hud_w = if fine { 90.0_f32 } else { 58.0_f32 };
            let hud_pos = Pos2::new(cx, (cap_rect.top() - 12.0_f32).max(14.0_f32));
            let hud_rect = Rect::from_center_size(hud_pos, Vec2::new(hud_w, 16.0_f32));
            let fg_painter = ui.ctx().layer_painter(LayerId::new(Order::Tooltip, id));
            fg_painter.rect_filled(hud_rect, 3.0_f32, Color32::from_rgb(14, 22, 34));
            fg_painter.rect_stroke(
                hud_rect,
                3.0_f32,
                Stroke::new(1.0_f32, Color32::from_rgb(240, 185, 55)),
                StrokeKind::Inside,
            );
            fg_painter.text(
                hud_rect.center(),
                Align2::CENTER_CENTER,
                hud_txt,
                FontId::monospace(9.0_f32),
                Color32::from_rgb(245, 248, 252),
            );
        }
    }

    let db = fader_to_db(*target_val);
    let db_str = if db.is_finite() {
        format!("{db:+.1} dB")
    } else {
        "-inf dB".to_string()
    };
    response.on_hover_text(format!("{db_str}\nDoppelklick = 0.0 dB (Unity) | Shift = Fein"))
}
