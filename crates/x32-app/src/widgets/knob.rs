use std::f32::consts::PI;

use egui::{
    Align2, Color32, FontId, LayerId, Order, Pos2, Rect, Response, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2,
};
use x32_core::fader_to_db;

fn norm_to_val(t: f32, min: f32, max: f32, logarithmic: bool) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if logarithmic {
        let lo = min.max(1e-4);
        let hi = max.max(lo * 1.01);
        lo * (hi / lo).powf(t)
    } else {
        min + t * (max - min)
    }
}

fn val_to_norm(val: f32, min: f32, max: f32, logarithmic: bool) -> f32 {
    if logarithmic {
        let lo = min.max(1e-4);
        let hi = max.max(lo * 1.01);
        ((val.clamp(lo, hi) / lo).ln() / (hi / lo).ln()).clamp(0.0, 1.0)
    } else {
        let span = (max - min).max(1e-5);
        ((val - min) / span).clamp(0.0, 1.0)
    }
}

fn format_x32_value(val: f32, min: f32, max: f32, unit: &str) -> String {
    match unit {
        "Pan" => {
            let p = (val * 100.0).round() as i32;
            if p == 0 {
                "C".to_string()
            } else if p < 0 {
                format!("L{}", -p)
            } else {
                format!("R{p}")
            }
        }
        "dB_fader" => {
            let db = fader_to_db(val);
            if db.is_finite() {
                format!("{db:+.1}")
            } else {
                "-inf".to_string()
            }
        }
        ":1" => format!("{val:.1}:1"),
        "Hz" => {
            if val >= 10000.0 {
                format!("{:.1}k", val / 1000.0)
            } else if val >= 1000.0 {
                format!("{:.2}k", val / 1000.0)
            } else {
                format!("{val:.0}Hz")
            }
        }
        "%" => {
            if max <= 2.5 {
                format!("{:.0}%", val * 100.0)
            } else {
                format!("{val:.0}%")
            }
        }
        _ => {
            let span = (max - min).abs();
            if unit.is_empty() && max <= 1.5 && min >= 0.0 {
                format!("{val:.2}")
            } else if span <= 10.0 {
                format!("{val:.1}{unit}")
            } else {
                format!("{val:.0}{unit}")
            }
        }
    }
}

/// Authentic Behringer X32-Edit style virtual rotary dial with smooth arc and recessed digital readout.
#[allow(clippy::too_many_arguments)]
pub fn x32_dial(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    min: f32,
    max: f32,
    default: f32,
    unit: &str,
    color: Color32,
    size: f32,
    logarithmic: bool,
    bipolar: bool,
) -> Response {
    let w = (size + 18.0).max(50.0);
    let h = size + 28.0;
    let (rect, mut response) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click_and_drag());

    let mut t = val_to_norm(*value, min, max, logarithmic);
    if response.double_clicked() {
        *value = default.clamp(min, max);
        t = val_to_norm(*value, min, max, logarithmic);
        response.mark_changed();
    } else if response.dragged() {
        let dy = -response.drag_delta().y;
        let fine = if ui.input(|i| i.modifiers.shift) {
            0.2
        } else {
            1.0
        };
        let dt = (dy / 140.0) * fine;
        if dt.abs() > 0.0 {
            t = (t + dt).clamp(0.0, 1.0);
            *value = norm_to_val(t, min, max, logarithmic).clamp(min, max);
            response.mark_changed();
        }
    } else if response.hovered() {
        let scale = crate::widgets::scroll_step_scale(ui.input(|i| i.raw_scroll_delta.y));
        if scale != 0.0 {
            let fine = if ui.input(|i| i.modifiers.shift) {
                0.25
            } else {
                1.0
            };
            t = (t + scale * 0.025 * fine).clamp(0.0, 1.0);
            *value = norm_to_val(t, min, max, logarithmic).clamp(min, max);
            response.mark_changed();
        }
    }

    let val_text = format_x32_value(*value, min, max, unit);

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        // Top label
        p.text(
            Pos2::new(rect.center().x, rect.top() + 6.0),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(9.0),
            Color32::from_rgb(178, 190, 206),
        );

        let center = Pos2::new(rect.center().x, rect.top() + 13.0 + size * 0.48);
        let radius = size * 0.36;
        let arc_r = radius + 4.5;
        let start_ang = 0.75 * PI;
        let sweep = 1.5 * PI;
        let steps = 24usize;

        // Background track arc
        let bg_pts: Vec<Pos2> = (0..=steps)
            .map(|i| {
                let ang = start_ang + (i as f32 / steps as f32) * sweep;
                center + Vec2::new(ang.cos(), ang.sin()) * arc_r
            })
            .collect();
        p.add(Shape::line(
            bg_pts,
            Stroke::new(3.0_f32, Color32::from_rgb(32, 38, 48)),
        ));

        // Active colored arc
        let cur_ang = start_ang + t * sweep;
        let (arc_a0, arc_a1) = if bipolar {
            let mid_ang = 1.5 * PI;
            if cur_ang >= mid_ang {
                (mid_ang, cur_ang)
            } else {
                (cur_ang, mid_ang)
            }
        } else {
            (start_ang, cur_ang)
        };
        if (arc_a1 - arc_a0).abs() > 0.01 {
            let fg_steps = ((arc_a1 - arc_a0) / sweep * steps as f32).ceil().max(2.0) as usize;
            let fg_pts: Vec<Pos2> = (0..=fg_steps)
                .map(|i| {
                    let ang = arc_a0 + (i as f32 / fg_steps as f32) * (arc_a1 - arc_a0);
                    center + Vec2::new(ang.cos(), ang.sin()) * arc_r
                })
                .collect();
            p.add(Shape::line(fg_pts, Stroke::new(3.0_f32, color)));
        }

        // Dial body & crisp pointer
        p.circle_filled(center, radius, Color32::from_rgb(44, 50, 60));
        p.circle_stroke(center, radius, Stroke::new(1.2_f32, Color32::from_rgb(22, 26, 32)));
        let p_in = center + Vec2::new(cur_ang.cos(), cur_ang.sin()) * (radius * 0.22);
        let p_out = center + Vec2::new(cur_ang.cos(), cur_ang.sin()) * (radius * 0.88);
        p.line_segment([p_in, p_out], Stroke::new(2.0_f32, Color32::from_rgb(238, 244, 250)));

        // Bottom recessed digital readout pill
        let pill = Rect::from_min_max(
            Pos2::new(rect.left() + 2.0, rect.bottom() - 14.0),
            Pos2::new(rect.right() - 2.0, rect.bottom() - 1.0),
        );
        p.rect_filled(pill, 2.0, Color32::from_rgb(14, 18, 26));
        p.rect_stroke(
            pill,
            2.0,
            Stroke::new(0.8_f32, Color32::from_rgb(42, 50, 64)),
            StrokeKind::Inside,
        );
        p.text(
            pill.center(),
            Align2::CENTER_CENTER,
            &val_text,
            FontId::monospace(9.0),
            color,
        );
    }

    response.on_hover_text(format!(
        "{label}: {val_text}\n(Ziehen / Scrollen, Shift = Fein, Doppelklick = Reset)"
    ))
}

/// Compact vertical X32-Edit send fader (0.0..=1.0) with Unity tick and metallic cap.
pub fn x32_mini_fader(
    ui: &mut Ui,
    value: &mut f32,
    default: f32,
    accent: Color32,
    width: f32,
    height: f32,
) -> Response {
    let (rect, mut response) =
        ui.allocate_exact_size(Vec2::new(width.max(18.0), height.max(32.0)), Sense::click_and_drag());

    if response.double_clicked() {
        *value = default.clamp(0.0, 1.0);
        response.mark_changed();
    } else if response.dragged() {
        let dy = -response.drag_delta().y;
        let fine = if ui.input(|i| i.modifiers.shift) { 0.25 } else { 1.0 };
        let travel = (rect.height() - 12.0).max(16.0);
        *value = (*value + (dy / travel) * fine).clamp(0.0, 1.0);
        response.mark_changed();
    } else if response.hovered() {
        let scale = crate::widgets::scroll_step_scale(ui.input(|i| i.raw_scroll_delta.y));
        if scale != 0.0 {
            *value = (*value + scale * 0.025).clamp(0.0, 1.0);
            response.mark_changed();
        }
    }

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let pad_v = 6.0;
        let top_y = rect.top() + pad_v;
        let bot_y = rect.bottom() - pad_v;
        let travel = (bot_y - top_y).max(10.0);

        // Recessed track slot
        let slot = Rect::from_center_size(rect.center(), Vec2::new(4.0, travel));
        p.rect_filled(slot, 1.5, Color32::from_rgb(12, 15, 22));
        p.rect_stroke(slot, 1.5, Stroke::new(0.8_f32, Color32::from_rgb(38, 44, 56)), StrokeKind::Inside);

        // Unity (0.75) tick mark
        let unity_y = bot_y - 0.75 * travel;
        p.line_segment(
            [Pos2::new(rect.left() + 2.0, unity_y), Pos2::new(rect.right() - 2.0, unity_y)],
            Stroke::new(1.0_f32, Color32::from_rgb(95, 110, 130)),
        );

        // Colored fill bar from bottom
        let cap_y = bot_y - value.clamp(0.0, 1.0) * travel;
        let fill = Rect::from_min_max(Pos2::new(slot.left(), cap_y), Pos2::new(slot.right(), bot_y));
        p.rect_filled(fill, 1.0, accent);

        // Crisp metallic thumb cap
        let cap = Rect::from_center_size(Pos2::new(rect.center().x, cap_y), Vec2::new(width.min(20.0), 8.0));
        p.rect_filled(cap, 1.5, Color32::from_rgb(205, 212, 222));
        p.rect_stroke(cap, 1.5, Stroke::new(1.0_f32, Color32::from_rgb(28, 32, 40)), StrokeKind::Inside);
        p.line_segment(
            [Pos2::new(cap.left() + 2.0, cap.center().y), Pos2::new(cap.right() - 2.0, cap.center().y)],
            Stroke::new(1.0_f32, Color32::from_rgb(20, 24, 30)),
        );
    }

    let db = fader_to_db(*value);
    let txt = if db.is_finite() { format!("{db:+.1} dB") } else { "-inf dB".to_string() };
    response.on_hover_text(format!("Send: {txt}\n(Ziehen / Scrollen, Doppelklick = -inf)"))
}

/// Custom X32-Edit 31-band GEQ vertical fader (-15.0..=15.0 dB) with 0 dB center notch.
#[allow(dead_code)]
pub fn x32_geq_fader(ui: &mut Ui, value_db: &mut f32, width: f32, height: f32) -> Response {
    let (rect, mut response) =
        ui.allocate_exact_size(Vec2::new(width.max(14.0), height.max(48.0)), Sense::click_and_drag());

    if response.double_clicked() {
        *value_db = 0.0;
        response.mark_changed();
    } else if response.dragged() {
        let dy = -response.drag_delta().y;
        let fine = if ui.input(|i| i.modifiers.shift) { 0.2 } else { 1.0 };
        let travel = (rect.height() - 12.0).max(20.0);
        *value_db = (*value_db + (dy / travel) * 30.0 * fine).clamp(-15.0, 15.0);
        response.mark_changed();
    } else if response.hovered() {
        let scale = crate::widgets::scroll_step_scale(ui.input(|i| i.raw_scroll_delta.y));
        if scale != 0.0 {
            *value_db = (*value_db + scale * 0.5).clamp(-15.0, 15.0);
            response.mark_changed();
        }
    }

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let pad_v = 6.0;
        let top_y = rect.top() + pad_v;
        let bot_y = rect.bottom() - pad_v;
        let travel = (bot_y - top_y).max(10.0);
        let mid_y = 0.5 * (top_y + bot_y);

        let slot = Rect::from_center_size(rect.center(), Vec2::new(3.5, travel));
        p.rect_filled(slot, 1.5, Color32::from_rgb(12, 15, 22));
        p.rect_stroke(slot, 1.5, Stroke::new(0.8_f32, Color32::from_rgb(38, 44, 56)), StrokeKind::Inside);

        // 0 dB center notch
        p.line_segment(
            [Pos2::new(rect.left() + 1.0, mid_y), Pos2::new(rect.right() - 1.0, mid_y)],
            Stroke::new(1.0_f32, Color32::from_rgb(90, 102, 120)),
        );

        let norm = ((*value_db + 15.0) / 30.0).clamp(0.0, 1.0);
        let cap_y = bot_y - norm * travel;
        let bar_color = if *value_db >= 0.0 {
            Color32::from_rgb(65, 195, 250)
        } else {
            Color32::from_rgb(245, 165, 45)
        };
        let (f_top, f_bot) = if cap_y <= mid_y { (cap_y, mid_y) } else { (mid_y, cap_y) };
        if (f_bot - f_top) > 0.5 {
            p.rect_filled(
                Rect::from_min_max(Pos2::new(slot.left(), f_top), Pos2::new(slot.right(), f_bot)),
                1.0,
                bar_color,
            );
        }

        let cap = Rect::from_center_size(Pos2::new(rect.center().x, cap_y), Vec2::new(width.min(16.0), 7.0));
        p.rect_filled(cap, 1.5, Color32::from_rgb(200, 208, 218));
        p.rect_stroke(cap, 1.5, Stroke::new(0.9_f32, Color32::from_rgb(24, 28, 36)), StrokeKind::Inside);
    }

    response.on_hover_text(format!("{:+.1} dB (Doppelklick = 0.0 dB)", *value_db))
}

/// Sleek inline X32-Edit dark bar + readout for tight toolbars and matrix cells.
#[allow(clippy::too_many_arguments)]
pub fn x32_compact_bar(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    min: f32,
    max: f32,
    default: f32,
    unit: &str,
    color: Color32,
    logarithmic: bool,
    width: f32,
) -> Response {
    let bar_h = if width < 78.0_f32 { 16.0_f32 } else { 18.0_f32 };
    let (rect, mut response) =
        ui.allocate_exact_size(Vec2::new(width.max(36.0_f32), bar_h), Sense::click_and_drag());

    let mut t = val_to_norm(*value, min, max, logarithmic);
    if response.double_clicked() {
        *value = default.clamp(min, max);
        t = val_to_norm(*value, min, max, logarithmic);
        response.mark_changed();
    } else if response.dragged() {
        let dx = response.drag_delta().x;
        let fine = if ui.input(|i| i.modifiers.shift) { 0.2 } else { 1.0 };
        let dt = (dx / rect.width().max(40.0)) * fine;
        if dt.abs() > 0.0 {
            t = (t + dt).clamp(0.0, 1.0);
            *value = norm_to_val(t, min, max, logarithmic).clamp(min, max);
            response.mark_changed();
        }
    } else if response.hovered() {
        let scale = crate::widgets::scroll_step_scale(ui.input(|i| i.raw_scroll_delta.y));
        if scale != 0.0 {
            t = (t + scale * 0.025).clamp(0.0, 1.0);
            *value = norm_to_val(t, min, max, logarithmic).clamp(min, max);
            response.mark_changed();
        }
    }

    let val_text = format_x32_value(*value, min, max, unit);
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        p.rect_filled(rect, 3.0, Color32::from_rgb(16, 20, 28));
        let fill_w = (t * rect.width()).clamp(0.0, rect.width());
        if fill_w > 1.0 {
            let fill = Rect::from_min_size(rect.min, Vec2::new(fill_w, rect.height()));
            p.rect_filled(fill, 3.0, color.linear_multiply(0.35));
            p.line_segment(
                [Pos2::new(rect.left() + fill_w, rect.top() + 2.0), Pos2::new(rect.left() + fill_w, rect.bottom() - 2.0)],
                Stroke::new(1.5_f32, color),
            );
        }
        p.rect_stroke(rect, 3.0, Stroke::new(1.0_f32, Color32::from_rgb(48, 56, 70)), StrokeKind::Inside);

        let text = if label.is_empty() {
            val_text.clone()
        } else {
            format!("{label}: {val_text}")
        };
        let text_p = ui
            .painter()
            .with_clip_rect(rect.shrink2(Vec2::new(2.0_f32, 0.0_f32)));
        let font_sz = if rect.width() < 74.0_f32 {
            8.0_f32
        } else {
            9.5_f32
        };
        text_p.text(
            rect.center(),
            Align2::CENTER_CENTER,
            text,
            FontId::monospace(font_sz),
            Color32::from_rgb(232, 238, 246),
        );
    }

    response.on_hover_text(format!("{label}: {val_text}\n(Horizontal ziehen / Scrollen, Doppelklick = Reset)"))
}

/// Hardware-style X32 rotary encoder with glowing 13-LED collar ring for continuous values.
pub fn rotary_knob(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    min: f32,
    max: f32,
    default: f32,
    unit: &str,
    ring_color: Color32,
    size: f32,
) -> Response {
    rotary_knob_ex(ui, label, value, min, max, default, unit, ring_color, size, false, true)
}

/// Hardware-style X32 rotary encoder with center-out bipolar 13-LED collar (for Pan / EQ Gain).
pub fn rotary_knob_bipolar(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    min: f32,
    max: f32,
    default: f32,
    unit: &str,
    ring_color: Color32,
    size: f32,
) -> Response {
    rotary_knob_ex(ui, label, value, min, max, default, unit, ring_color, size, true, true)
}

/// Plain dark rubberized X32 TFT bottom hardware encoder without LED collar.
#[allow(clippy::too_many_arguments)]
pub fn rotary_knob_hardware_plain(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    min: f32,
    max: f32,
    default: f32,
    unit: &str,
    ring_color: Color32,
    size: f32,
) -> Response {
    rotary_knob_ex(ui, label, value, min, max, default, unit, ring_color, size, false, false)
}

#[allow(clippy::too_many_arguments)]
fn rotary_knob_ex(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    min: f32,
    max: f32,
    default: f32,
    unit: &str,
    ring_color: Color32,
    size: f32,
    bipolar: bool,
    show_led_collar: bool,
) -> Response {
    let total_size = Vec2::new(size.max(30.0_f32), size + 24.0_f32);
    let (rect, mut response) = ui.allocate_exact_size(total_size, Sense::click_and_drag());

    let span = (max - min).max(1e-5_f32);
    if response.double_clicked() {
        *value = default.clamp(min, max);
        response.mark_changed();
    } else if response.dragged() {
        let delta_y = -response.drag_delta().y;
        let fine = if ui.input(|i| i.modifiers.shift) {
            0.2_f32
        } else {
            1.0_f32
        };
        let step = (delta_y / 140.0_f32) * span * fine;
        if step.abs() > 0.0_f32 {
            *value = (*value + step).clamp(min, max);
            response.mark_changed();
        }
    } else if response.hovered() {
        let scale = crate::widgets::scroll_step_scale(ui.input(|i| i.raw_scroll_delta.y));
        if scale != 0.0_f32 {
            let fine = if ui.input(|i| i.modifiers.shift) {
                0.25_f32
            } else {
                1.0_f32
            };
            let step = scale * span * 0.025_f32 * fine;
            *value = (*value + step).clamp(min, max);
            response.mark_changed();
        }
    }

    let val_text = if unit == "Pan" {
        let p = (*value * 100.0_f32).round() as i32;
        if p == 0 {
            "C".to_string()
        } else if p < 0 {
            format!("L{}", -p)
        } else {
            format!("R{p}")
        }
    } else if span >= 500.0_f32 && *value >= 1000.0_f32 {
        format!("{:.1}k{unit}", *value / 1000.0_f32)
    } else if span <= 20.0_f32 {
        format!("{:.1}{unit}", *value)
    } else {
        format!("{:.0}{unit}", *value)
    };
    let norm = ((*value - min) / span).clamp(0.0_f32, 1.0_f32);

    if ui.is_rect_visible(rect) {
        draw_knob_visual(
            ui,
            rect,
            size,
            label,
            &val_text,
            norm,
            ring_color,
            bipolar,
            show_led_collar,
            response.dragged(),
        );
    }

    response.on_hover_text(format!(
        "{label}: {val_text} (Doppelklick = Reset | Shift = Fein)"
    ))
}

/// Discrete stepped rotary encoder for enum/list selections (e.g., EQ Mode, EQ Band).
///
/// Supports smooth stepped vertical dragging (16 px per step), mouse-wheel stepping, and single-click cycling.
pub fn discrete_knob(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    label: &str,
    index: &mut usize,
    labels: &[&str],
    ring_color: Color32,
    size: f32,
) -> Response {
    discrete_knob_ex(ui, id_salt, label, index, labels, ring_color, size, true)
}

/// Plain dark rubberized stepped TFT hardware encoder without LED collar.
#[allow(clippy::too_many_arguments)]
pub fn discrete_knob_hardware_plain(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    label: &str,
    index: &mut usize,
    labels: &[&str],
    ring_color: Color32,
    size: f32,
) -> Response {
    discrete_knob_ex(ui, id_salt, label, index, labels, ring_color, size, false)
}

#[allow(clippy::too_many_arguments)]
fn discrete_knob_ex(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    label: &str,
    index: &mut usize,
    labels: &[&str],
    ring_color: Color32,
    size: f32,
    show_led_collar: bool,
) -> Response {
    let total_size = Vec2::new(size.max(34.0_f32), size + 24.0_f32);
    let (rect, mut response) = ui.allocate_exact_size(total_size, Sense::click_and_drag());

    if labels.is_empty() {
        return response;
    }
    let max_idx = labels.len() - 1;
    *index = (*index).min(max_idx);

    let id = ui.make_persistent_id(("discrete_knob_accum", id_salt));
    let mut accum: f32 = ui.ctx().data(|d| d.get_temp::<f32>(id)).unwrap_or(0.0);

    if response.drag_started() {
        accum = 0.0;
    }

    if response.dragged() {
        accum += -response.drag_delta().y;
        const PX_PER_STEP: f32 = 16.0;
        while accum >= PX_PER_STEP {
            accum -= PX_PER_STEP;
            if *index < max_idx {
                *index += 1;
                response.mark_changed();
            }
        }
        while accum <= -PX_PER_STEP {
            accum += PX_PER_STEP;
            if *index > 0 {
                *index -= 1;
                response.mark_changed();
            }
        }
    } else if response.clicked() {
        *index = (*index + 1) % labels.len();
        response.mark_changed();
    } else if response.hovered() {
        let scroll = ui.input(|i| i.raw_scroll_delta.y);
        if scroll.abs() > 0.05 {
            accum += scroll;
            const SCROLL_PER_STEP: f32 = 24.0;
            while accum >= SCROLL_PER_STEP {
                accum -= SCROLL_PER_STEP;
                if *index < max_idx {
                    *index += 1;
                    response.mark_changed();
                }
            }
            while accum <= -SCROLL_PER_STEP {
                accum += SCROLL_PER_STEP;
                if *index > 0 {
                    *index -= 1;
                    response.mark_changed();
                }
            }
        }
    }

    ui.ctx().data_mut(|d| d.insert_temp(id, accum));

    let norm = if max_idx > 0 {
        *index as f32 / max_idx as f32
    } else {
        0.5
    };
    let val_text = labels[*index];

    if ui.is_rect_visible(rect) {
        draw_knob_visual(
            ui,
            rect,
            size,
            label,
            val_text,
            norm,
            ring_color,
            false,
            show_led_collar,
            response.dragged(),
        );
    }

    response.on_hover_text(format!(
        "{label}: {val_text}\n(Ziehen, Scrollen oder Klicken zum Wechseln)"
    ))
}

#[allow(clippy::too_many_arguments)]
fn draw_knob_visual(
    ui: &Ui,
    rect: egui::Rect,
    size: f32,
    label: &str,
    val_text: &str,
    norm: f32,
    ring_color: Color32,
    bipolar: bool,
    show_led_collar: bool,
    dragging: bool,
) {
    let painter = ui.painter();
    let center = Pos2::new(rect.center().x, rect.top() + size * 0.48_f32);
    let radius = size * 0.33_f32;

    painter.text(
        Pos2::new(rect.center().x, rect.bottom() - 14.5_f32),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(9.0_f32),
        Color32::from_rgb(188, 196, 210),
    );
    painter.text(
        Pos2::new(rect.center().x, rect.bottom() - 5.0_f32),
        Align2::CENTER_CENTER,
        val_text,
        FontId::monospace(9.0_f32),
        ring_color,
    );

    let start_ang = 0.75_f32 * PI;
    let sweep = 1.5_f32 * PI;

    if show_led_collar {
        // 13 discrete X32 LED collar segments across 270 deg arc
        let active_idx = (norm * 12.0_f32).round() as usize;

        for i in 0..=12 {
            let t = i as f32 / 12.0_f32;
            let ang = start_ang + t * sweep;
            let led_pos = center + Vec2::new(ang.cos(), ang.sin()) * (radius + 4.8_f32);
            let lit = if bipolar {
                if active_idx >= 6 {
                    i >= 6 && i <= active_idx
                } else {
                    i <= 6 && i >= active_idx
                }
            } else {
                i <= active_idx
            };
            let led_r = if bipolar && i == 6 { 2.0_f32 } else { 1.7_f32 };
            let c = if lit {
                ring_color
            } else {
                Color32::from_rgb(38, 42, 50)
            };
            if lit {
                painter.circle_filled(led_pos, led_r + 1.0_f32, ring_color.linear_multiply(0.24_f32));
            }
            painter.circle_filled(led_pos, led_r, c);
        }
    } else {
        // Recessed circular dark encoder bezel for plain TFT hardware encoders
        painter.circle_filled(center, radius + 4.2_f32, Color32::from_rgb(20, 22, 26));
        painter.circle_stroke(
            center,
            radius + 4.2_f32,
            Stroke::new(1.0_f32, Color32::from_rgb(56, 60, 68)),
        );
    }

    // Knurled metallic two-ring encoder cap + subtle drop shadow
    painter.circle_filled(
        center + Vec2::new(1.0_f32, 1.8_f32),
        radius + 0.5_f32,
        Color32::from_rgba_unmultiplied(0, 0, 0, 110),
    );
    painter.circle_filled(center, radius, Color32::from_rgb(54, 60, 70));
    painter.circle_stroke(
        center,
        radius,
        Stroke::new(1.3_f32, Color32::from_rgb(20, 22, 26)),
    );
    painter.circle_filled(center, radius * 0.76_f32, Color32::from_rgb(36, 40, 48));
    painter.circle_stroke(
        center,
        radius * 0.76_f32,
        Stroke::new(0.8_f32, Color32::from_rgb(76, 84, 96)),
    );

    let pointer_ang = start_ang + norm * sweep;
    let p_in = center + Vec2::new(pointer_ang.cos(), pointer_ang.sin()) * (radius * 0.22_f32);
    let p_out = center + Vec2::new(pointer_ang.cos(), pointer_ang.sin()) * (radius * 0.88_f32);
    painter.line_segment(
        [p_in, p_out],
        Stroke::new(2.0_f32, Color32::from_rgb(242, 246, 252)),
    );

    if dragging {
        let fine = ui.input(|i| i.modifiers.shift);
        let hud_txt = if fine {
            format!("{label}: {val_text} [FINE]")
        } else {
            format!("{label}: {val_text}")
        };
        let hud_w = (hud_txt.len() as f32 * 6.0_f32 + 12.0_f32).max(58.0_f32);
        let hud_pos = Pos2::new(rect.center().x, (rect.top() - 8.0_f32).max(12.0_f32));
        let hud_rect = Rect::from_center_size(hud_pos, Vec2::new(hud_w, 15.0_f32));
        let fg_painter = ui.ctx().layer_painter(LayerId::new(
            Order::Tooltip,
            ui.make_persistent_id(("knob_hud", rect.left().to_bits(), rect.top().to_bits())),
        ));
        fg_painter.rect_filled(hud_rect, 3.0_f32, Color32::from_rgb(14, 22, 34));
        fg_painter.rect_stroke(
            hud_rect,
            3.0_f32,
            Stroke::new(1.0_f32, ring_color),
            StrokeKind::Inside,
        );
        fg_painter.text(
            hud_rect.center(),
            Align2::CENTER_CENTER,
            hud_txt,
            FontId::monospace(8.5_f32),
            Color32::from_rgb(242, 246, 252),
        );
    }
}
