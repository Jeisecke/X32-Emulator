use egui::{Color32, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};
use x32_core::fader_to_db;

/// Renders a 100mm-style X32 motorized fader with dB scale, smooth visual lerp, and double-click Unity (0 dB).
pub fn motorized_fader(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    target_val: &mut f32,
    width: f32,
    height: f32,
    cap_tint: Color32,
) -> Response {
    let fader_w = width.max(24.0);
    let desired_size = Vec2::new(fader_w, height);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::click_and_drag());

    let id = ui.make_persistent_id(id_salt);
    let mut anim_val: f32 = ui
        .ctx()
        .data(|d| d.get_temp::<f32>(id))
        .unwrap_or(*target_val);

    let track_pad_y = 12.0;
    let track_top = rect.top() + track_pad_y;
    let track_bottom = rect.bottom() - track_pad_y;
    let track_len = (track_bottom - track_top).max(20.0);

    if response.double_clicked() {
        *target_val = 0.75; // Unity 0.0 dB
        anim_val = 0.75;
        response.mark_changed();
    } else if response.dragged() {
        if let Some(pos) = response.interact_pointer_pos() {
            let norm = 1.0 - ((pos.y - track_top) / track_len).clamp(0.0, 1.0);
            if (*target_val - norm).abs() > 1e-4 {
                *target_val = norm;
                anim_val = norm;
                response.mark_changed();
            }
        }
    } else if response.hovered() {
        let scale = crate::widgets::scroll_step_scale(ui.input(|i| i.raw_scroll_delta.y));
        if scale != 0.0 {
            let step = if ui.input(|i| i.modifiers.shift) {
                0.005
            } else {
                0.025
            };
            *target_val = (*target_val + scale * step).clamp(0.0, 1.0);
            anim_val = *target_val;
            response.mark_changed();
        }
    }

    // Smooth motor animation toward target when switching layers / Sends on Fader
    if (anim_val - *target_val).abs() > 0.002 {
        anim_val += (*target_val - anim_val) * 0.35;
        ui.ctx().request_repaint();
    } else {
        anim_val = *target_val;
    }
    ui.ctx().data_mut(|d| d.insert_temp(id, anim_val));

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let cx = rect.center().x + 2.0;
        let cap_w = (fader_w - 6.0).clamp(16.0, 24.0);

        // Fader recessed slot
        let slot_rect = Rect::from_center_size(
            Pos2::new(cx, rect.center().y),
            Vec2::new(5.0, track_len + 6.0),
        );
        painter.rect_filled(slot_rect, 2.0, Color32::from_rgb(12, 14, 18));
        painter.rect_stroke(
            slot_rect,
            2.0,
            Stroke::new(1.0, Color32::from_rgb(45, 50, 58)),
            StrokeKind::Inside,
        );

        // dB scale ticks
        let marks = [1.0_f32, 0.75, 0.50, 0.25, 0.0625];
        let tick_span = (cap_w * 0.48).max(7.0);
        for pos in marks {
            let y = track_bottom - pos * track_len;
            let is_unity = (pos - 0.75).abs() < 0.01;
            let tick_color = if is_unity {
                Color32::from_rgb(235, 180, 55)
            } else {
                Color32::from_rgb(115, 122, 134)
            };
            painter.line_segment(
                [Pos2::new(cx - tick_span, y), Pos2::new(cx - 4.0, y)],
                Stroke::new(if is_unity { 1.6 } else { 1.0 }, tick_color),
            );
            painter.line_segment(
                [Pos2::new(cx + 4.0, y), Pos2::new(cx + tick_span - 2.0, y)],
                Stroke::new(if is_unity { 1.6 } else { 1.0 }, tick_color),
            );
        }

        // Motorized fader cap
        let cap_y = track_bottom - anim_val.clamp(0.0, 1.0) * track_len;
        let cap_rect = Rect::from_center_size(Pos2::new(cx, cap_y), Vec2::new(cap_w, 22.0));
        painter.rect_filled(cap_rect, 3.0, cap_tint);
        painter.rect_stroke(
            cap_rect,
            3.0,
            Stroke::new(1.0, Color32::from_rgb(20, 22, 26)),
            StrokeKind::Inside,
        );
        // Sculpted center groove + white pointer line
        let mid_rect = Rect::from_center_size(Pos2::new(cx, cap_y), Vec2::new(cap_w - 2.0, 7.0));
        painter.rect_filled(mid_rect, 1.0, Color32::from_rgb(35, 38, 44));
        painter.line_segment(
            [
                Pos2::new(cx - cap_w * 0.42, cap_y),
                Pos2::new(cx + cap_w * 0.42, cap_y),
            ],
            Stroke::new(1.5, Color32::from_rgb(235, 240, 245)),
        );
    }

    let db = fader_to_db(*target_val);
    let db_str = if db.is_finite() {
        format!("{db:+.1} dB")
    } else {
        "-inf dB".to_string()
    };
    response.on_hover_text(format!("{db_str}\nDoppelklick = 0.0 dB (Unity)"))
}
