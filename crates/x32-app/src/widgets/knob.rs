use std::f32::consts::PI;

use egui::{Align2, Color32, FontId, Pos2, Response, Sense, Stroke, Ui, Vec2};

/// Hardware-style X32 rotary encoder with glowing LED collar ring.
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
    let total_size = Vec2::new(size.max(48.0), size + 24.0);
    let (rect, mut response) = ui.allocate_exact_size(total_size, Sense::click_and_drag());

    let span = (max - min).max(1e-5);
    if response.double_clicked() {
        *value = default.clamp(min, max);
        response.mark_changed();
    } else if response.dragged() {
        let delta_y = -response.drag_delta().y;
        let fine = if ui.input(|i| i.modifiers.shift) {
            0.2
        } else {
            1.0
        };
        let step = (delta_y / 140.0) * span * fine;
        if step.abs() > 0.0 {
            *value = (*value + step).clamp(min, max);
            response.mark_changed();
        }
    } else if response.hovered() {
        let scroll = ui.input(|i| i.raw_scroll_delta.y);
        if scroll.abs() > 0.1 {
            let step = scroll.signum() * span * 0.025;
            *value = (*value + step).clamp(min, max);
            response.mark_changed();
        }
    }

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let center = Pos2::new(rect.center().x, rect.top() + size * 0.5);
        let radius = size * 0.36;

        // Label above/below
        painter.text(
            Pos2::new(rect.center().x, rect.bottom() - 12.0),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(10.0),
            Color32::from_rgb(190, 198, 210),
        );

        let val_text = if span >= 500.0 && *value >= 1000.0 {
            format!("{:.1}k{unit}", *value / 1000.0)
        } else if span <= 20.0 {
            format!("{:.1}{unit}", *value)
        } else {
            format!("{:.0}{unit}", *value)
        };
        painter.text(
            Pos2::new(rect.center().x, rect.bottom() - 2.0),
            Align2::CENTER_CENTER,
            val_text,
            FontId::monospace(9.5),
            ring_color,
        );

        // LED collar segments (13 LEDs from 135° to 405°)
        let start_ang = 0.75 * PI;
        let sweep = 1.5 * PI;
        let norm = ((*value - min) / span).clamp(0.0, 1.0);
        let active_leds = (norm * 13.0).round() as usize;

        for i in 0..=12 {
            let t = i as f32 / 12.0;
            let ang = start_ang + t * sweep;
            let led_pos = center + Vec2::new(ang.cos(), ang.sin()) * (radius + 5.5);
            let lit = i <= active_leds;
            let c = if lit {
                ring_color
            } else {
                Color32::from_rgb(42, 46, 54)
            };
            painter.circle_filled(led_pos, 1.9, c);
        }

        // Physical metallic cap
        painter.circle_filled(center, radius, Color32::from_rgb(46, 50, 58));
        painter.circle_stroke(center, radius, Stroke::new(1.3, Color32::from_rgb(20, 22, 26)));

        // Pointer notch
        let pointer_ang = start_ang + norm * sweep;
        let p_in = center + Vec2::new(pointer_ang.cos(), pointer_ang.sin()) * (radius * 0.25);
        let p_out = center + Vec2::new(pointer_ang.cos(), pointer_ang.sin()) * (radius * 0.85);
        painter.line_segment([p_in, p_out], Stroke::new(2.0, Color32::from_rgb(240, 244, 248)));
    }

    response.on_hover_text(format!("{label}: {:.2} {unit} (Doppelklick = Reset)", *value))
}
