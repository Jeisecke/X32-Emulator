use std::f32::consts::PI;

use egui::{
    Align2, Color32, FontId, Id, LayerId, Order, Painter, Pos2, Rect, Response, Sense, Shape,
    Stroke, StrokeKind, Ui, Vec2,
};

/// Linear interpolation between two `Color32` values.
#[inline]
pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0_f32, 1.0_f32);
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t).round() as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t).round() as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t).round() as u8,
        (a.a() as f32 + (b.a() as f32 - a.a() as f32) * t).round() as u8,
    )
}

#[inline]
pub fn norm_to_val(t: f32, min: f32, max: f32, logarithmic: bool) -> f32 {
    let t = t.clamp(0.0_f32, 1.0_f32);
    if logarithmic {
        let lo = min.max(1e-4_f32);
        let hi = max.max(lo * 1.01_f32);
        lo * (hi / lo).powf(t)
    } else {
        min + t * (max - min)
    }
}

#[inline]
pub fn val_to_norm(val: f32, min: f32, max: f32, logarithmic: bool) -> f32 {
    if logarithmic {
        let lo = min.max(1e-4_f32);
        let hi = max.max(lo * 1.01_f32);
        ((val.clamp(lo, hi) / lo).ln() / (hi / lo).ln()).clamp(0.0_f32, 1.0_f32)
    } else {
        let span = (max - min).max(1e-5_f32);
        ((val - min) / span).clamp(0.0_f32, 1.0_f32)
    }
}

/// Paints a smooth vertical gradient rectangle using thin horizontal bands.
pub fn draw_v_gradient(p: &Painter, rect: Rect, top: Color32, mid: Color32, bottom: Color32, rounding: f32) {
    if rect.height() <= 1.0_f32 || rect.width() <= 1.0_f32 {
        return;
    }
    p.rect_filled(rect, rounding, mid);
    let bands = ((rect.height() / 3.5_f32).ceil() as usize).clamp(8, 42);
    let inset = (rounding * 0.35_f32).min(rect.width() * 0.1_f32);
    let bh = rect.height() / bands as f32;
    for i in 0..bands {
        let t = (i as f32 + 0.5_f32) / bands as f32;
        let col = if t < 0.5_f32 {
            lerp_color(top, mid, t * 2.0_f32)
        } else {
            lerp_color(mid, bottom, (t - 0.5_f32) * 2.0_f32)
        };
        let y0 = rect.top() + i as f32 * bh;
        let y1 = (y0 + bh + 0.5_f32).min(rect.bottom());
        let r = Rect::from_min_max(
            Pos2::new(rect.left() + if i == 0 || i + 1 == bands { inset } else { 0.0_f32 }, y0),
            Pos2::new(rect.right() - if i == 0 || i + 1 == bands { inset } else { 0.0_f32 }, y1),
        );
        p.rect_filled(r, 0.0_f32, col);
    }
}

/// Paints horizontal brushed-metal texture lines + optional vintage mottled aluminum patina.
pub fn draw_brushed_metal_plate(
    p: &Painter,
    rect: Rect,
    top_col: Color32,
    mid_col: Color32,
    bot_col: Color32,
    grain_alpha: u8,
    weathered: bool,
) {
    draw_v_gradient(p, rect, top_col, mid_col, bot_col, 2.0_f32);

    // Subtle horizontal brushed-metal hairlines (deterministic hash so zero flicker)
    let step = 3.0_f32;
    let lines = (rect.height() / step) as usize;
    for i in 0..lines {
        let h = ((i as u32).wrapping_mul(2654435761_u32) >> 24) as u8;
        let y = rect.top() + i as f32 * step;
        let col = if h & 1 == 0 {
            Color32::from_rgba_unmultiplied(255, 255, 255, (grain_alpha as u16 * (h as u16 % 4 + 1) / 4) as u8)
        } else {
            Color32::from_rgba_unmultiplied(0, 0, 0, (grain_alpha as u16 * (h as u16 % 4 + 1) / 4) as u8)
        };
        p.line_segment(
            [Pos2::new(rect.left() + 1.0_f32, y), Pos2::new(rect.right() - 1.0_f32, y)],
            Stroke::new(0.8_f32, col),
        );
    }

    // Optional subtle vintage brushed micro-scratches (fine hairlines, zero blotchy circles)
    if weathered {
        for idx in 0..18_u32 {
            let hx = idx.wrapping_mul(1664525).wrapping_add(1013904223);
            let hy = hx.wrapping_mul(22695477).wrapping_add(1);
            let hl = hy.wrapping_mul(1103515245).wrapping_add(12345);
            let fx = ((hx >> 8) & 0xFFFF) as f32 / 65535.0_f32;
            let fy = ((hy >> 8) & 0xFFFF) as f32 / 65535.0_f32;
            let len = 18.0_f32 + (((hl >> 16) & 0xFF) as f32 / 255.0_f32) * 34.0_f32;
            let ang = -0.35_f32 + (((hl >> 8) & 0xFF) as f32 / 255.0_f32) * 0.70_f32;
            let p0 = Pos2::new(rect.left() + fx * rect.width(), rect.top() + fy * rect.height());
            let p1 = p0 + Vec2::new(ang.cos(), ang.sin()) * len;
            let col = if (idx & 1) == 0 {
                Color32::from_rgba_unmultiplied(255, 255, 255, 14)
            } else {
                Color32::from_rgba_unmultiplied(0, 0, 0, 15)
            };
            p.line_segment([p0, p1], Stroke::new(0.7_f32, col));
        }
    }

    // Top specular bevel + bottom recessed shadow line
    p.line_segment(
        [Pos2::new(rect.left(), rect.top() + 0.8_f32), Pos2::new(rect.right(), rect.top() + 0.8_f32)],
        Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 70)),
    );
    p.line_segment(
        [Pos2::new(rect.left(), rect.bottom() - 0.8_f32), Pos2::new(rect.right(), rect.bottom() - 0.8_f32)],
        Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 110)),
    );
}

/// Realistic 3D Phillips-head mounting screw (dark anodized or stainless silver).
pub fn draw_phillips_screw(p: &Painter, center: Pos2, r: f32, dark: bool) {
    // Drop shadow
    p.circle_filled(
        center + Vec2::new(0.6_f32, 0.9_f32),
        r + 0.5_f32,
        Color32::from_rgba_unmultiplied(0, 0, 0, 115),
    );
    let (body, rim, hi, slot) = if dark {
        (
            Color32::from_rgb(24, 26, 30),
            Color32::from_rgb(8, 10, 12),
            Color32::from_rgba_unmultiplied(210, 218, 228, 70),
            Color32::from_rgb(6, 7, 9),
        )
    } else {
        (
            Color32::from_rgb(165, 170, 176),
            Color32::from_rgb(62, 66, 72),
            Color32::from_rgba_unmultiplied(255, 255, 255, 145),
            Color32::from_rgb(44, 48, 54),
        )
    };
    p.circle_filled(center, r, body);
    p.circle_stroke(center, r, Stroke::new(0.9_f32, rim));
    // Upper-left specular crescent
    p.circle_filled(center + Vec2::new(-r * 0.28_f32, -r * 0.28_f32), r * 0.38_f32, hi);

    // Phillips cross slot
    let s = r * 0.56_f32;
    let w = (r * 0.30_f32).clamp(0.9_f32, 1.8_f32);
    p.line_segment(
        [Pos2::new(center.x - s, center.y), Pos2::new(center.x + s, center.y)],
        Stroke::new(w, slot),
    );
    p.line_segment(
        [Pos2::new(center.x, center.y - s), Pos2::new(center.x, center.y + s)],
        Stroke::new(w, slot),
    );
}

/// Realistic 3D hardware indicator LED with radial glow halo and glass glint.
pub fn draw_jewel_led(p: &Painter, center: Pos2, r: f32, color: Color32, active: bool) {
    // Metallic bezel socket
    p.circle_filled(center, r + 1.7_f32, Color32::from_rgb(28, 30, 34));
    p.circle_stroke(center, r + 1.7_f32, Stroke::new(0.9_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 55)));

    if active {
        // Multi-ring radial glow halo
        p.circle_filled(
            center,
            r * 2.4_f32,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 36),
        );
        p.circle_filled(
            center,
            r * 1.55_f32,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 85),
        );
        p.circle_filled(center, r, color);
        // Bright incandescent core + top-left glass specular
        p.circle_filled(
            center + Vec2::new(-r * 0.15_f32, -r * 0.15_f32),
            r * 0.55_f32,
            lerp_color(color, Color32::WHITE, 0.55_f32),
        );
        p.circle_filled(
            center + Vec2::new(-r * 0.32_f32, -r * 0.32_f32),
            r * 0.24_f32,
            Color32::from_rgba_unmultiplied(255, 255, 255, 225),
        );
    } else {
        let dim = lerp_color(color, Color32::from_rgb(24, 24, 26), 0.78_f32);
        p.circle_filled(center, r, dim);
        p.circle_filled(
            center + Vec2::new(-r * 0.30_f32, -r * 0.30_f32),
            r * 0.24_f32,
            Color32::from_rgba_unmultiplied(255, 255, 255, 65),
        );
    }
}

/// Paints a classic backlit warm-amber analog VU meter modeled on the LA-2A / 1176 / Fairchild.
/// `value_db` in GR mode is positive dB of gain reduction (0.0 .. 20.0), resting at `0` (right side)
/// and deflecting left into `-1..-20`. In output VU mode, `-20..+3` deflects left to right.
#[allow(clippy::too_many_arguments)]
pub fn draw_vintage_vu_meter(
    p: &Painter,
    rect: Rect,
    value_db: f32,
    is_gr: bool,
    warm_gold: bool,
    header_text: &str,
    brand_text: &str,
) {
    // Cast shadow on metal chassis
    p.rect_filled(
        rect.translate(Vec2::new(1.5_f32, 2.5_f32)),
        3.0_f32,
        Color32::from_rgba_unmultiplied(0, 0, 0, 110),
    );

    // Heavy gloss-black molded Bakelite bezel
    p.rect_filled(rect, 2.5_f32, Color32::from_rgb(10, 11, 13));
    p.rect_stroke(
        rect,
        2.5_f32,
        Stroke::new(1.0_f32, Color32::from_rgb(56, 60, 66)),
        StrokeKind::Inside,
    );

    let bezel_t = (rect.height() * 0.13_f32).clamp(5.0_f32, 10.0_f32);
    let inner_frame = rect.shrink(bezel_t * 0.55_f32);
    p.rect_stroke(
        inner_frame,
        1.5_f32,
        Stroke::new(0.8_f32, Color32::from_rgb(42, 45, 50)),
        StrokeKind::Inside,
    );

    let face = rect.shrink2(Vec2::new(bezel_t * 1.15_f32, bezel_t * 1.05_f32));
    if face.width() < 20.0_f32 || face.height() < 16.0_f32 {
        return;
    }

    // Warm golden backlit meter dial (or cool studio cream)
    let (top_c, mid_c, bot_c) = if warm_gold {
        (
            Color32::from_rgb(228, 178, 52),
            Color32::from_rgb(248, 224, 118),
            Color32::from_rgb(224, 186, 78),
        )
    } else {
        (
            Color32::from_rgb(212, 218, 222),
            Color32::from_rgb(242, 245, 248),
            Color32::from_rgb(206, 214, 220),
        )
    };
    draw_v_gradient(p, face, top_c, mid_c, bot_c, 1.5_f32);

    // Center bulb radial glow
    p.circle_filled(
        Pos2::new(face.center().x, face.center().y + face.height() * 0.05_f32),
        face.width() * 0.34_f32,
        Color32::from_rgba_unmultiplied(255, 248, 195, if warm_gold { 68 } else { 42 }),
    );

    // Recessed inner window shadow along top & sides
    p.rect_stroke(
        face,
        1.5_f32,
        Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(20, 14, 6, 130)),
        StrokeKind::Inside,
    );

    let ink_dark = Color32::from_rgb(24, 20, 14);
    let ink_red = Color32::from_rgb(196, 28, 22);

    // Header text + VU side badges
    let micro_sz = (face.height() * 0.095_f32).clamp(5.5_f32, 7.5_f32);
    let vu_sz = (face.height() * 0.145_f32).clamp(7.0_f32, 10.5_f32);
    p.text(
        Pos2::new(face.center().x, face.top() + face.height() * 0.10_f32),
        Align2::CENTER_CENTER,
        header_text,
        FontId::proportional(micro_sz),
        ink_dark,
    );
    p.text(
        Pos2::new(face.left() + face.width() * 0.08_f32, face.top() + face.height() * 0.22_f32),
        Align2::LEFT_CENTER,
        "VU",
        FontId::proportional(vu_sz),
        ink_dark,
    );
    p.text(
        Pos2::new(face.right() - face.width() * 0.08_f32, face.top() + face.height() * 0.22_f32),
        Align2::RIGHT_CENTER,
        "VU",
        FontId::proportional(vu_sz),
        ink_red,
    );

    // Calibrated VU scale arc
    let pivot = Pos2::new(face.center().x, face.bottom() + face.height() * 0.36_f32);
    let arc_r = (face.height() * 0.96_f32).min(face.width() * 0.56_f32);
    let a_min = -0.735_f32 * PI;
    let a_max = -0.265_f32 * PI;
    let zero_t = 0.72_f32;
    let a_zero = a_min + zero_t * (a_max - a_min);

    // Black arc (-20 to 0)
    let black_steps = 18usize;
    let black_pts: Vec<Pos2> = (0..=black_steps)
        .map(|i| {
            let a = a_min + (i as f32 / black_steps as f32) * (a_zero - a_min);
            pivot + Vec2::new(a.cos(), a.sin()) * arc_r
        })
        .collect();
    p.add(Shape::line(black_pts, Stroke::new(1.3_f32, ink_dark)));

    // Red arc (0 to +3)
    let red_steps = 8usize;
    let red_pts: Vec<Pos2> = (0..=red_steps)
        .map(|i| {
            let a = a_zero + (i as f32 / red_steps as f32) * (a_max - a_zero);
            pivot + Vec2::new(a.cos(), a.sin()) * arc_r
        })
        .collect();
    p.add(Shape::line(red_pts, Stroke::new(2.6_f32, ink_red)));

    // Calibrated ticks & printed numbers: -20, -10, -7, -5, -3, -2, -1, 0, +1, +2, +3
    const MARKS: [(f32, &str, bool); 11] = [
        (0.00_f32, "-20", false),
        (0.14_f32, "-10", false),
        (0.25_f32, "-7", false),
        (0.35_f32, "-5", false),
        (0.47_f32, "-3", false),
        (0.56_f32, "-2", false),
        (0.64_f32, "-1", false),
        (0.72_f32, "0", false),
        (0.81_f32, "+1", true),
        (0.90_f32, "+2", true),
        (1.00_f32, "+3", true),
    ];
    let num_sz = (face.height() * 0.105_f32).clamp(5.8_f32, 8.0_f32);
    for &(t, lbl, is_red) in &MARKS {
        let a = a_min + t * (a_max - a_min);
        let dir = Vec2::new(a.cos(), a.sin());
        let p0 = pivot + dir * (arc_r - 2.5_f32);
        let p1 = pivot + dir * (arc_r + 3.5_f32);
        let col = if is_red { ink_red } else { ink_dark };
        p.line_segment([p0, p1], Stroke::new(1.1_f32, col));

        let text_pos = pivot + dir * (arc_r + 9.0_f32);
        if face.contains(text_pos) {
            p.text(text_pos, Align2::CENTER_CENTER, lbl, FontId::proportional(num_sz), col);
        }
    }

    // Center brand emblem printed on the dial face
    if !brand_text.is_empty() {
        p.text(
            Pos2::new(face.center().x, face.bottom() - face.height() * 0.24_f32),
            Align2::CENTER_CENTER,
            brand_text,
            FontId::monospace((face.height() * 0.135_f32).clamp(7.0_f32, 10.5_f32)),
            Color32::from_rgb(30, 26, 20),
        );
    }

    // Needle position (clipped to face rect so it cleanly emerges from the bottom bezel)
    let needle_t = if is_gr {
        // 0 dB GR rests at '0' mark (0.72), swings left toward -20 as GR increases
        let gr = value_db.clamp(0.0_f32, 20.0_f32);
        // Non-linear VU ballistics mapping matching LA-2A scale spacing
        let deflection = if gr <= 3.0_f32 {
            (gr / 3.0_f32) * 0.25_f32
        } else if gr <= 10.0_f32 {
            0.25_f32 + ((gr - 3.0_f32) / 7.0_f32) * 0.33_f32
        } else {
            0.58_f32 + ((gr - 10.0_f32) / 10.0_f32) * 0.14_f32
        };
        (zero_t - deflection).clamp(0.02_f32, zero_t)
    } else {
        ((value_db + 20.0_f32) / 23.0_f32).clamp(0.02_f32, 0.98_f32)
    };
    let needle_ang = a_min + needle_t * (a_max - a_min);
    let ndir = Vec2::new(needle_ang.cos(), needle_ang.sin());
    let face_painter = p.with_clip_rect(face);

    let n_base = pivot + ndir * (arc_r * 0.35_f32);
    let n_tip = pivot + ndir * (arc_r + 4.5_f32);
    // Needle drop shadow
    face_painter.line_segment(
        [n_base + Vec2::new(2.0_f32, 1.5_f32), n_tip + Vec2::new(2.0_f32, 1.5_f32)],
        Stroke::new(2.2_f32, Color32::from_rgba_unmultiplied(40, 28, 10, 55)),
    );
    // Tapered needle (thicker near base, fine tip)
    let n_mid = pivot + ndir * (arc_r * 0.72_f32);
    face_painter.line_segment([n_base, n_mid], Stroke::new(2.1_f32, Color32::from_rgb(18, 18, 20)));
    face_painter.line_segment([n_mid, n_tip], Stroke::new(1.3_f32, Color32::from_rgb(18, 18, 20)));

    // Subtle top glass reflection band
    let gloss = Rect::from_min_max(
        face.min,
        Pos2::new(face.right(), face.top() + face.height() * 0.18_f32),
    );
    face_painter.rect_filled(gloss, 1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 24));
}

/// Shared interaction handler for rotary hardware knobs:
/// vertical drag, Shift=fine, scroll wheel, double-click=reset.
fn handle_knob_interaction(
    ui: &Ui,
    response: &mut Response,
    value: &mut f32,
    min: f32,
    max: f32,
    default: f32,
    logarithmic: bool,
) -> f32 {
    let mut t = val_to_norm(*value, min, max, logarithmic);
    if response.double_clicked() {
        *value = default.clamp(min, max);
        t = val_to_norm(*value, min, max, logarithmic);
        response.mark_changed();
    } else if response.dragged() {
        let dy = -response.drag_delta().y;
        let fine = if ui.input(|i| i.modifiers.shift) { 0.2_f32 } else { 1.0_f32 };
        let dt = (dy / 140.0_f32) * fine;
        if dt.abs() > 0.0_f32 {
            t = (t + dt).clamp(0.0_f32, 1.0_f32);
            *value = norm_to_val(t, min, max, logarithmic).clamp(min, max);
            response.mark_changed();
        }
    } else if response.hovered() {
        let scale = crate::widgets::scroll_step_scale(ui.input(|i| i.raw_scroll_delta.y));
        if scale != 0.0_f32 {
            let fine = if ui.input(|i| i.modifiers.shift) { 0.25_f32 } else { 1.0_f32 };
            t = (t + scale * 0.025_f32 * fine).clamp(0.0_f32, 1.0_f32);
            *value = norm_to_val(t, min, max, logarithmic).clamp(min, max);
            response.mark_changed();
        }
    }
    t
}

/// Floating high-contrast readout pill rendered above a hardware knob while dragging or hovering.
pub fn draw_knob_hud(ui: &Ui, anchor_top: Pos2, text: &str, accent: Color32) {
    let fg = ui.ctx().layer_painter(LayerId::new(Order::Tooltip, Id::new("hw_knob_hud")));
    let w = (text.len() as f32 * 6.2_f32 + 12.0_f32).max(46.0_f32);
    let pill = Rect::from_center_size(Pos2::new(anchor_top.x, anchor_top.y - 11.0_f32), Vec2::new(w, 16.0_f32));
    fg.rect_filled(pill, 3.0_f32, Color32::from_rgba_unmultiplied(12, 16, 22, 238));
    fg.rect_stroke(pill, 3.0_f32, Stroke::new(1.0_f32, accent), StrokeKind::Inside);
    fg.text(pill.center(), Align2::CENTER_CENTER, text, FontId::monospace(9.0_f32), Color32::WHITE);
}

/// Vintage fluted black Bakelite knob (Teletronix LA-2A, Pultec EQP-1A, UREI 1176, Fairchild 670)
/// rendered at an explicit center position on a custom hardware faceplate!
#[allow(clippy::too_many_arguments)]
pub fn hw_bakelite_knob_at(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    center: Pos2,
    knob_radius: f32,
    value: &mut f32,
    min: f32,
    max: f32,
    default: f32,
    logarithmic: bool,
    scale_labels: &[&str],
    minor_ticks_per_seg: usize,
    light_faceplate: bool,
    hud_fmt: impl Fn(f32) -> String,
    tooltip: &str,
) -> Response {
    let hit_r = knob_radius + 14.0_f32;
    let hit_rect = Rect::from_center_size(center, Vec2::splat(hit_r * 2.0_f32));
    let mut response = ui.interact(hit_rect, ui.make_persistent_id(&id_salt), Sense::click_and_drag());
    let t = handle_knob_interaction(ui, &mut response, value, min, max, default, logarithmic);
    let hud_text = hud_fmt(*value);

    if ui.is_rect_visible(hit_rect) {
        let p = ui.painter();
        let start_ang = 0.72_f32 * PI; // ~7:30 o'clock
        let sweep = 1.56_f32 * PI;     // ~280 deg to ~4:30 o'clock
        let ink = if light_faceplate {
            Color32::from_rgb(24, 26, 30)
        } else {
            Color32::from_rgb(232, 236, 240)
        };

        // Calibrated surrounding tick marks & labels
        let n_major = scale_labels.len();
        if n_major >= 2 {
            let segs = n_major - 1;
            let total_ticks = segs * (minor_ticks_per_seg + 1);
            for i in 0..=total_ticks {
                let frac = i as f32 / total_ticks as f32;
                let a = start_ang + frac * sweep;
                let dir = Vec2::new(a.cos(), a.sin());
                let is_major = i % (minor_ticks_per_seg + 1) == 0;
                let r0 = knob_radius + 2.5_f32;
                let r1 = knob_radius + if is_major { 7.0_f32 } else { 4.8_f32 };
                p.line_segment(
                    [center + dir * r0, center + dir * r1],
                    Stroke::new(if is_major { 1.25_f32 } else { 0.8_f32 }, ink),
                );
                if is_major {
                    let lbl_idx = i / (minor_ticks_per_seg + 1);
                    if let Some(&lbl) = scale_labels.get(lbl_idx) {
                        if !lbl.is_empty() {
                            let tr = knob_radius + 13.5_f32;
                            p.text(
                                center + dir * tr,
                                Align2::CENTER_CENTER,
                                lbl,
                                FontId::proportional((knob_radius * 0.36_f32).clamp(7.0_f32, 9.2_f32)),
                                ink,
                            );
                        }
                    }
                }
            }
        }

        // Deep drop shadow onto aluminum chassis
        p.circle_filled(
            center + Vec2::new(2.0_f32, 3.2_f32),
            knob_radius + 1.5_f32,
            Color32::from_rgba_unmultiplied(0, 0, 0, 125),
        );

        // Outer metallic skirt rim (gives that vintage LA-2A bright silver-halo skirt contrast)
        p.circle_filled(center, knob_radius, Color32::from_rgb(36, 38, 42));
        p.circle_stroke(
            center,
            knob_radius,
            Stroke::new(
                1.4_f32,
                if response.hovered() || response.dragged() {
                    Color32::from_rgb(245, 195, 75)
                } else {
                    Color32::from_rgb(18, 20, 24)
                },
            ),
        );

        // 8 scalloped Bakelite flutes around the perimeter
        let cur_ang = start_ang + t * sweep;
        let flute_count = 8usize;
        for f in 0..flute_count {
            let fa = cur_ang + (f as f32 / flute_count as f32) * 2.0_f32 * PI + PI / flute_count as f32;
            let fpos = center + Vec2::new(fa.cos(), fa.sin()) * (knob_radius * 0.78_f32);
            // Light catches upper-left flutes
            let lit = (-fa.cos() - fa.sin()) * 0.5_f32;
            let fcol = if lit > 0.1_f32 {
                Color32::from_rgba_unmultiplied(150, 156, 166, (lit * 85.0_f32) as u8)
            } else {
                Color32::from_rgba_unmultiplied(8, 10, 12, 130)
            };
            p.circle_filled(fpos, knob_radius * 0.24_f32, fcol);
        }

        // Glossy inner black Bakelite cap
        let cap_r = knob_radius * 0.66_f32;
        p.circle_filled(center, cap_r, Color32::from_rgb(16, 18, 21));
        p.circle_stroke(center, cap_r, Stroke::new(1.0_f32, Color32::from_rgb(68, 72, 80)));

        // Upper-left metallic specular reflection crescent on cap
        p.circle_filled(
            center + Vec2::new(-cap_r * 0.26_f32, -cap_r * 0.28_f32),
            cap_r * 0.54_f32,
            Color32::from_rgba_unmultiplied(230, 236, 244, 48),
        );
        p.circle_filled(
            center + Vec2::new(cap_r * 0.06_f32, cap_r * 0.08_f32),
            cap_r * 0.48_f32,
            Color32::from_rgb(18, 20, 24),
        );

        // Crisp ivory-white pointer bar extending from inner cap to outer skirt
        let pdir = Vec2::new(cur_ang.cos(), cur_ang.sin());
        let p0 = center + pdir * (knob_radius * 0.14_f32);
        let p1 = center + pdir * (knob_radius * 0.94_f32);
        p.line_segment([p0, p1], Stroke::new(2.6_f32, Color32::from_rgb(240, 242, 246)));
        p.line_segment([p0, p1], Stroke::new(1.1_f32, Color32::WHITE));
    }

    if response.dragged() || response.hovered() {
        draw_knob_hud(
            ui,
            Pos2::new(center.x, center.y - knob_radius - 15.0_f32),
            &hud_text,
            Color32::from_rgb(245, 185, 60),
        );
    }

    response.on_hover_text(format!(
        "{tooltip}\nAktuell: {hud_text}\n(Ziehen / Mausrad, Shift = Fein, Doppelklick = Reset)"
    ))
}

/// Machined brushed-silver/gunmetal round hardware knob with white dot scale ring
/// (modeled directly on the Behringer X32 Sound Maxer / BBE Sonic Maximizer).
#[allow(clippy::too_many_arguments)]
pub fn hw_silver_dot_knob_at(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    center: Pos2,
    knob_radius: f32,
    value: &mut f32,
    min: f32,
    max: f32,
    default: f32,
    min_label: &str,
    max_label: &str,
    bottom_title: &str,
    hud_fmt: impl Fn(f32) -> String,
    tooltip: &str,
) -> Response {
    let hit_r = knob_radius + 14.0_f32;
    let hit_rect = Rect::from_center_size(center, Vec2::splat(hit_r * 2.0_f32));
    let mut response = ui.interact(hit_rect, ui.make_persistent_id(&id_salt), Sense::click_and_drag());
    let t = handle_knob_interaction(ui, &mut response, value, min, max, default, false);
    let hud_text = hud_fmt(*value);

    if ui.is_rect_visible(hit_rect) {
        let p = ui.painter();
        let start_ang = 0.74_f32 * PI;
        let sweep = 1.52_f32 * PI;

        // 9 crisp white indicator dots around the perimeter (larger at min, 12-o'clock, max)
        let dot_ring_r = knob_radius + 8.5_f32;
        for i in 0..9 {
            let a = start_ang + (i as f32 / 8.0_f32) * sweep;
            let pos = center + Vec2::new(a.cos(), a.sin()) * dot_ring_r;
            let dr = if i == 0 || i == 4 || i == 8 { 2.0_f32 } else { 1.35_f32 };
            p.circle_filled(pos, dr, Color32::from_rgb(245, 245, 245));
        }

        // Min & Max labels at bottom-left / bottom-right
        let lbl_sz = (knob_radius * 0.38_f32).clamp(7.5_f32, 9.5_f32);
        let a_l = start_ang - 0.16_f32;
        let a_r = start_ang + sweep + 0.16_f32;
        p.text(
            center + Vec2::new(a_l.cos(), a_l.sin()) * (knob_radius + 13.5_f32),
            Align2::CENTER_CENTER,
            min_label,
            FontId::proportional(lbl_sz),
            Color32::from_rgb(245, 242, 238),
        );
        p.text(
            center + Vec2::new(a_r.cos(), a_r.sin()) * (knob_radius + 13.5_f32),
            Align2::CENTER_CENTER,
            max_label,
            FontId::proportional(lbl_sz),
            Color32::from_rgb(245, 242, 238),
        );

        // Title directly below knob
        p.text(
            Pos2::new(center.x, center.y + knob_radius + 22.0_f32),
            Align2::CENTER_CENTER,
            bottom_title,
            FontId::proportional((knob_radius * 0.42_f32).clamp(8.0_f32, 10.5_f32)),
            Color32::from_rgb(246, 242, 238),
        );

        // Deep drop shadow onto crimson panel
        p.circle_filled(
            center + Vec2::new(1.8_f32, 3.0_f32),
            knob_radius + 1.4_f32,
            Color32::from_rgba_unmultiplied(18, 2, 2, 155),
        );

        // Dark machined outer collar
        p.circle_filled(center, knob_radius + 0.8_f32, Color32::from_rgb(22, 24, 28));

        // Machined silver-gunmetal dome with diagonal metallic specular shading
        p.circle_filled(center, knob_radius - 1.0_f32, Color32::from_rgb(92, 96, 104));
        // Diagonal dark lower-left crescent
        p.circle_filled(
            center + Vec2::new(-knob_radius * 0.16_f32, knob_radius * 0.18_f32),
            knob_radius * 0.74_f32,
            Color32::from_rgba_unmultiplied(36, 38, 44, 145),
        );
        // Diagonal bright upper-right brushed silver sheen
        p.circle_filled(
            center + Vec2::new(knob_radius * 0.18_f32, -knob_radius * 0.22_f32),
            knob_radius * 0.68_f32,
            Color32::from_rgba_unmultiplied(228, 232, 240, 150),
        );
        // Crisp beveled outer rim
        p.circle_stroke(
            center,
            knob_radius - 0.8_f32,
            Stroke::new(
                1.2_f32,
                if response.hovered() || response.dragged() {
                    Color32::from_rgb(255, 224, 95)
                } else {
                    Color32::from_rgb(185, 190, 198)
                },
            ),
        );

        // Recessed black dot indicator rotating around the silver cap
        let cur_ang = start_ang + t * sweep;
        let dot_pos = center + Vec2::new(cur_ang.cos(), cur_ang.sin()) * (knob_radius * 0.64_f32);
        p.circle_filled(dot_pos, (knob_radius * 0.14_f32).clamp(2.2_f32, 3.6_f32), Color32::from_rgb(12, 14, 16));
        p.circle_stroke(
            dot_pos,
            (knob_radius * 0.14_f32).clamp(2.2_f32, 3.6_f32),
            Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 95)),
        );
    }

    if response.dragged() || response.hovered() {
        draw_knob_hud(
            ui,
            Pos2::new(center.x, center.y - knob_radius - 13.0_f32),
            &hud_text,
            Color32::from_rgb(255, 225, 80),
        );
    }

    response.on_hover_text(format!(
        "{tooltip}\nAktuell: {hud_text}\n(Ziehen / Mausrad, Shift = Fein, Doppelklick = Reset)"
    ))
}

/// Interactive 3D chrome bat-handle toggle switch (e.g. LA-2A `ON` and `LIMIT / COMP`, Pultec `IN`).
#[allow(clippy::too_many_arguments)]
pub fn hw_toggle_switch_at(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    center: Pos2,
    state_up: &mut bool,
    top_label: &str,
    bottom_label: &str,
    light_faceplate: bool,
    tooltip: &str,
) -> Response {
    let hit_rect = Rect::from_center_size(center, Vec2::new(34.0_f32, 46.0_f32));
    let mut response = ui.interact(hit_rect, ui.make_persistent_id(id_salt), Sense::click());
    if response.clicked() {
        *state_up = !*state_up;
        response.mark_changed();
    }

    if ui.is_rect_visible(hit_rect) {
        let p = ui.painter();
        let ink = if light_faceplate {
            Color32::from_rgb(24, 26, 30)
        } else {
            Color32::from_rgb(235, 238, 242)
        };

        if !top_label.is_empty() {
            p.text(
                Pos2::new(center.x, center.y - 21.0_f32),
                Align2::CENTER_CENTER,
                top_label,
                FontId::proportional(9.5_f32),
                ink,
            );
        }
        if !bottom_label.is_empty() {
            p.text(
                Pos2::new(center.x, center.y + 21.0_f32),
                Align2::CENTER_CENTER,
                bottom_label,
                FontId::proportional(9.5_f32),
                ink,
            );
        }

        // Mounting washer shadow & hex nut
        p.circle_filled(
            center + Vec2::new(1.0_f32, 2.0_f32),
            10.5_f32,
            Color32::from_rgba_unmultiplied(0, 0, 0, 110),
        );
        p.circle_filled(center, 10.0_f32, Color32::from_rgb(48, 52, 58));
        p.circle_stroke(
            center,
            10.0_f32,
            Stroke::new(
                1.2_f32,
                if response.hovered() {
                    Color32::from_rgb(245, 195, 75)
                } else {
                    Color32::from_rgb(190, 196, 204)
                },
            ),
        );

        // Threaded silver bushing collar
        p.circle_filled(center, 7.2_f32, Color32::from_rgb(165, 170, 178));
        p.circle_filled(center, 4.6_f32, Color32::from_rgb(20, 22, 26));

        // Chrome bat handle leaning UP or DOWN
        let tip = if *state_up {
            Pos2::new(center.x, center.y - 12.0_f32)
        } else {
            Pos2::new(center.x, center.y + 12.0_f32)
        };
        // Bat shadow
        p.line_segment(
            [center + Vec2::new(2.0_f32, 1.5_f32), tip + Vec2::new(2.5_f32, 2.0_f32)],
            Stroke::new(5.2_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 95)),
        );
        // Dark chrome outline
        p.line_segment([center, tip], Stroke::new(5.4_f32, Color32::from_rgb(56, 60, 66)));
        // Bright silver shaft
        p.line_segment([center, tip], Stroke::new(3.6_f32, Color32::from_rgb(208, 214, 222)));
        // Specular white highlight along shaft + ball tip
        p.line_segment(
            [center + Vec2::new(-0.8_f32, 0.0_f32), tip + Vec2::new(-0.8_f32, 0.0_f32)],
            Stroke::new(1.2_f32, Color32::WHITE),
        );
        p.circle_filled(tip, 3.3_f32, Color32::from_rgb(224, 230, 238));
        p.circle_stroke(tip, 3.3_f32, Stroke::new(0.8_f32, Color32::from_rgb(58, 62, 68)));
        p.circle_filled(tip + Vec2::new(-1.0_f32, -1.0_f32), 1.3_f32, Color32::WHITE);
    }

    response.on_hover_text(tooltip)
}

/// Interactive recessed circular black hardware push-button with glowing indicator LED above
/// (modeled directly on the Sound Maxer `IN` button + yellow LED).
#[allow(clippy::too_many_arguments)]
pub fn hw_led_pushbutton_at(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    btn_center: Pos2,
    led_offset_y: f32,
    active: &mut bool,
    led_color: Color32,
    label: &str,
    tooltip: &str,
) -> Response {
    let hit_rect = Rect::from_min_max(
        Pos2::new(btn_center.x - 16.0_f32, btn_center.y + led_offset_y - 12.0_f32),
        Pos2::new(btn_center.x + 16.0_f32, btn_center.y + 22.0_f32),
    );
    let mut response = ui.interact(hit_rect, ui.make_persistent_id(id_salt), Sense::click());
    if response.clicked() {
        *active = !*active;
        response.mark_changed();
    }

    if ui.is_rect_visible(hit_rect) {
        let p = ui.painter();
        // LED lamp above button
        draw_jewel_led(p, Pos2::new(btn_center.x, btn_center.y + led_offset_y), 4.8_f32, led_color, *active);

        // Recessed socket
        p.circle_filled(btn_center + Vec2::new(0.8_f32, 1.5_f32), 8.2_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 145));
        p.circle_filled(btn_center, 7.8_f32, Color32::from_rgb(16, 16, 18));
        p.circle_stroke(
            btn_center,
            7.8_f32,
            Stroke::new(
                1.1_f32,
                if response.hovered() {
                    Color32::from_rgb(255, 224, 95)
                } else {
                    Color32::from_rgb(72, 22, 20)
                },
            ),
        );

        // Button cap (slightly depressed when active)
        let cap_r = if *active { 5.8_f32 } else { 6.5_f32 };
        p.circle_filled(btn_center, cap_r, Color32::from_rgb(28, 30, 34));
        p.circle_filled(
            btn_center + Vec2::new(-1.6_f32, -1.8_f32),
            cap_r * 0.48_f32,
            Color32::from_rgba_unmultiplied(210, 216, 226, 75),
        );

        if !label.is_empty() {
            p.text(
                Pos2::new(btn_center.x, btn_center.y + 16.5_f32),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(9.5_f32),
                Color32::from_rgb(245, 240, 236),
            );
        }
    }

    response.on_hover_text(tooltip)
}

/// Modern machined pro-audio hardware rotary knob (upgraded replacement for generic flat dials
/// on Reverbs, Delays, Modulation, Combinator, Precision Limiter, DeEsser, Enhancers).
/// Features a 3D machined aluminum/anodized body, glowing colored arc, fine tick marks,
/// crisp top silkscreen label, and recessed digital readout window below.
#[allow(clippy::too_many_arguments)]
pub fn hw_pro_knob(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    min: f32,
    max: f32,
    default: f32,
    unit: &str,
    accent: Color32,
    size: f32,
    logarithmic: bool,
    bipolar: bool,
) -> Response {
    let w = (size + 22.0_f32).max(54.0_f32);
    let h = size + 30.0_f32;
    let (rect, mut response) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click_and_drag());
    let t = handle_knob_interaction(ui, &mut response, value, min, max, default, logarithmic);

    let val_text = format_hw_value(*value, min, max, unit);

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        // Silk-screened top label
        p.text(
            Pos2::new(rect.center().x, rect.top() + 6.0_f32),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(8.8_f32),
            Color32::from_rgb(208, 218, 232),
        );

        let center = Pos2::new(rect.center().x, rect.top() + 13.5_f32 + size * 0.46_f32);
        let radius = size * 0.36_f32;
        let arc_r = radius + 5.0_f32;
        let start_ang = 0.75_f32 * PI;
        let sweep = 1.50_f32 * PI;

        // 11 fine radial tick marks outside the LED arc
        for i in 0..=10 {
            let a = start_ang + (i as f32 / 10.0_f32) * sweep;
            let dir = Vec2::new(a.cos(), a.sin());
            let major = i == 0 || i == 5 || i == 10;
            p.line_segment(
                [center + dir * (arc_r + 1.8_f32), center + dir * (arc_r + if major { 4.2_f32 } else { 3.0_f32 })],
                Stroke::new(if major { 1.0_f32 } else { 0.7_f32 }, Color32::from_rgba_unmultiplied(180, 195, 215, 115)),
            );
        }

        // Recessed dark track arc
        let steps = 24usize;
        let bg_pts: Vec<Pos2> = (0..=steps)
            .map(|i| {
                let a = start_ang + (i as f32 / steps as f32) * sweep;
                center + Vec2::new(a.cos(), a.sin()) * arc_r
            })
            .collect();
        p.add(Shape::line(bg_pts, Stroke::new(3.0_f32, Color32::from_rgb(16, 20, 28))));

        // Illuminated colored arc + soft glow
        let cur_ang = start_ang + t * sweep;
        let (a0, a1) = if bipolar {
            let mid = 1.5_f32 * PI;
            if cur_ang >= mid { (mid, cur_ang) } else { (cur_ang, mid) }
        } else {
            (start_ang, cur_ang)
        };
        if (a1 - a0).abs() > 0.01_f32 {
            let fg_steps = ((a1 - a0) / sweep * steps as f32).ceil().max(2.0_f32) as usize;
            let fg_pts: Vec<Pos2> = (0..=fg_steps)
                .map(|i| {
                    let a = a0 + (i as f32 / fg_steps as f32) * (a1 - a0);
                    center + Vec2::new(a.cos(), a.sin()) * arc_r
                })
                .collect();
            p.add(Shape::line(
                fg_pts.clone(),
                Stroke::new(5.0_f32, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 45)),
            ));
            p.add(Shape::line(fg_pts, Stroke::new(2.6_f32, accent)));
        }

        // 3D drop shadow
        p.circle_filled(
            center + Vec2::new(1.4_f32, 2.2_f32),
            radius + 0.8_f32,
            Color32::from_rgba_unmultiplied(0, 0, 0, 145),
        );

        // Knurled dark metallic skirt
        p.circle_filled(center, radius, Color32::from_rgb(30, 34, 42));
        p.circle_stroke(
            center,
            radius,
            Stroke::new(
                1.2_f32,
                if response.hovered() || response.dragged() {
                    accent
                } else {
                    Color32::from_rgb(76, 84, 96)
                },
            ),
        );

        // Machined metallic top cap with subtle conic highlight
        let cap_r = radius * 0.78_f32;
        p.circle_filled(center, cap_r, Color32::from_rgb(52, 58, 68));
        p.circle_filled(
            center + Vec2::new(-cap_r * 0.22_f32, -cap_r * 0.25_f32),
            cap_r * 0.56_f32,
            Color32::from_rgba_unmultiplied(235, 242, 255, 42),
        );
        p.circle_stroke(center, cap_r, Stroke::new(0.8_f32, Color32::from_rgb(20, 24, 30)));

        // Crisp illuminated pointer bar
        let pdir = Vec2::new(cur_ang.cos(), cur_ang.sin());
        p.line_segment(
            [center + pdir * (radius * 0.18_f32), center + pdir * (radius * 0.90_f32)],
            Stroke::new(2.1_f32, Color32::from_rgb(245, 248, 252)),
        );

        // Recessed OLED digital value pill below
        let pill = Rect::from_min_max(
            Pos2::new(rect.left() + 2.0_f32, rect.bottom() - 14.0_f32),
            Pos2::new(rect.right() - 2.0_f32, rect.bottom() - 1.0_f32),
        );
        p.rect_filled(pill, 2.0_f32, Color32::from_rgb(10, 14, 20));
        p.rect_stroke(
            pill,
            2.0_f32,
            Stroke::new(0.8_f32, Color32::from_rgb(44, 54, 68)),
            StrokeKind::Inside,
        );
        p.text(pill.center(), Align2::CENTER_CENTER, &val_text, FontId::monospace(8.8_f32), accent);
    }

    response.on_hover_text(format!(
        "{label}: {val_text}\n(Ziehen / Scrollen, Shift = Fein, Doppelklick = Reset)"
    ))
}

pub fn format_hw_value(val: f32, min: f32, max: f32, unit: &str) -> String {
    match unit {
        ":1" => format!("{val:.1}:1"),
        "Hz" => {
            if val >= 10000.0_f32 {
                format!("{:.1}k", val / 1000.0_f32)
            } else if val >= 1000.0_f32 {
                format!("{:.2}k", val / 1000.0_f32)
            } else {
                format!("{val:.0}Hz")
            }
        }
        "%" => {
            if max <= 2.5_f32 {
                format!("{:.0}%", val * 100.0_f32)
            } else {
                format!("{val:.0}%")
            }
        }
        _ => {
            let span = (max - min).abs();
            if unit.is_empty() && max <= 1.5_f32 && min >= 0.0_f32 {
                format!("{val:.2}")
            } else if span <= 10.0_f32 {
                format!("{val:.1}{unit}")
            } else {
                format!("{val:.0}{unit}")
            }
        }
    }
}

/// 3D vertical brushed-chrome 19" rack grab handle (used on Guitar Amp faceplate).
pub fn draw_rack_handle(p: &Painter, rect: Rect) {
    // Cast drop shadow onto black rack panel
    p.rect_filled(
        rect.translate(Vec2::new(3.0_f32, 3.0_f32)),
        4.0_f32,
        Color32::from_rgba_unmultiplied(0, 0, 0, 155),
    );
    // Horizontal brushed metallic cylinder shading across handle width
    let cols = 10usize;
    let cw = rect.width() / cols as f32;
    for i in 0..cols {
        let u = (i as f32 + 0.5_f32) / cols as f32;
        let shade = if u < 0.35_f32 {
            lerp_color(Color32::from_rgb(135, 140, 148), Color32::from_rgb(248, 250, 255), u / 0.35_f32)
        } else {
            lerp_color(Color32::from_rgb(248, 250, 255), Color32::from_rgb(92, 98, 108), (u - 0.35_f32) / 0.65_f32)
        };
        let r = Rect::from_min_max(
            Pos2::new(rect.left() + i as f32 * cw, rect.top() + 2.0_f32),
            Pos2::new(rect.left() + (i as f32 + 1.0_f32) * cw + 0.4_f32, rect.bottom() - 2.0_f32),
        );
        p.rect_filled(r, 0.0_f32, shade);
    }
    // Rounded end-caps & crisp dark rim
    p.rect_stroke(rect, 4.0_f32, Stroke::new(1.2_f32, Color32::from_rgb(38, 42, 48)), StrokeKind::Inside);
    p.line_segment(
        [Pos2::new(rect.left() + 2.0_f32, rect.top() + 3.0_f32), Pos2::new(rect.right() - 2.0_f32, rect.top() + 3.0_f32)],
        Stroke::new(1.4_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 160)),
    );
    p.line_segment(
        [Pos2::new(rect.left() + 2.0_f32, rect.bottom() - 3.0_f32), Pos2::new(rect.right() - 2.0_f32, rect.bottom() - 3.0_f32)],
        Stroke::new(1.4_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 120)),
    );
}

/// Sleek black glossy hardware knob with crisp radial dashed tick ring and white pointer line
/// (used on Stereo Enhancer and Guitar Amp).
#[allow(clippy::too_many_arguments)]
pub fn hw_smooth_tick_knob_at(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    center: Pos2,
    knob_radius: f32,
    value: &mut f32,
    min: f32,
    max: f32,
    default: f32,
    step: f32,
    min_label: &str,
    max_label: &str,
    dark_ticks: bool,
    hud_fmt: impl Fn(f32) -> String,
    tooltip: &str,
) -> Response {
    let hit_r = knob_radius + 11.0_f32;
    let hit_rect = Rect::from_center_size(center, Vec2::splat(hit_r * 2.0_f32));
    let mut response = ui.interact(hit_rect, ui.make_persistent_id(&id_salt), Sense::click_and_drag());
    let mut raw = *value;
    let _ = handle_knob_interaction(ui, &mut response, &mut raw, min, max, default, false);
    if response.changed() {
        if step > 0.0_f32 {
            raw = ((raw - min) / step).round() * step + min;
        }
        *value = raw.clamp(min, max);
    }
    let t = val_to_norm(*value, min, max, false);
    let hud_text = hud_fmt(*value);

    if ui.is_rect_visible(hit_rect) {
        let p = ui.painter();
        let start_ang = 0.74_f32 * PI;
        let sweep = 1.52_f32 * PI;
        let tick_col = if dark_ticks {
            Color32::from_rgb(36, 34, 28)
        } else {
            Color32::from_rgb(238, 240, 244)
        };

        // 19 crisp radial ticks around the perimeter
        for i in 0..=18 {
            let a = start_ang + (i as f32 / 18.0_f32) * sweep;
            let dir = Vec2::new(a.cos(), a.sin());
            let major = i == 0 || i == 9 || i == 18;
            let r0 = knob_radius + 2.2_f32;
            let r1 = knob_radius + if major { 7.8_f32 } else { 5.8_f32 };
            p.line_segment(
                [center + dir * r0, center + dir * r1],
                Stroke::new(if major { 1.8_f32 } else { 1.25_f32 }, tick_col),
            );
        }

        // Min & Max labels below ends of arc
        let lbl_sz = (knob_radius * 0.44_f32).clamp(7.2_f32, 9.5_f32);
        let ly = center.y + knob_radius + 9.5_f32;
        if !min_label.is_empty() {
            p.text(Pos2::new(center.x - knob_radius * 0.92_f32, ly), Align2::CENTER_CENTER, min_label, FontId::proportional(lbl_sz), tick_col);
        }
        if !max_label.is_empty() {
            p.text(Pos2::new(center.x + knob_radius * 0.92_f32, ly), Align2::CENTER_CENTER, max_label, FontId::proportional(lbl_sz), tick_col);
        }

        // Drop shadow
        p.circle_filled(
            center + Vec2::new(1.5_f32, 2.5_f32),
            knob_radius + 1.0_f32,
            Color32::from_rgba_unmultiplied(0, 0, 0, 125),
        );

        // Smooth glossy black cylindrical knob body
        p.circle_filled(center, knob_radius, Color32::from_rgb(24, 26, 30));
        // Subtle metallic upper-left reflection
        p.circle_filled(
            center + Vec2::new(-knob_radius * 0.20_f32, -knob_radius * 0.22_f32),
            knob_radius * 0.65_f32,
            Color32::from_rgba_unmultiplied(210, 218, 228, 52),
        );
        p.circle_filled(
            center + Vec2::new(knob_radius * 0.08_f32, knob_radius * 0.10_f32),
            knob_radius * 0.62_f32,
            Color32::from_rgb(20, 22, 26),
        );
        p.circle_stroke(
            center,
            knob_radius,
            Stroke::new(
                1.2_f32,
                if response.hovered() || response.dragged() {
                    Color32::from_rgb(255, 200, 65)
                } else {
                    Color32::from_rgb(66, 70, 78)
                },
            ),
        );

        // Crisp white pointer bar
        let cur_ang = start_ang + t * sweep;
        let dir = Vec2::new(cur_ang.cos(), cur_ang.sin());
        p.line_segment(
            [center + dir * (knob_radius * 0.28_f32), center + dir * (knob_radius * 0.92_f32)],
            Stroke::new(2.2_f32, Color32::from_rgb(244, 246, 250)),
        );
    }

    if response.dragged() || response.hovered() {
        draw_knob_hud(
            ui,
            Pos2::new(center.x, center.y - knob_radius - 11.0_f32),
            &hud_text,
            Color32::from_rgb(245, 195, 65),
        );
    }

    response.on_hover_text(format!(
        "{tooltip}\nAktuell: {hud_text}\n(Ziehen / Mausrad, Doppelklick = Reset)"
    ))
}

/// Vintage black bar / chicken-head discrete rotary selector switch
/// (used on XTEC-EQ5 `LO FREQ`, `MID FREQ`, `HI FREQ` and Fair Compressor `TIME 1..6`).
#[allow(clippy::too_many_arguments)]
pub fn hw_chicken_head_switch_at(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    center: Pos2,
    radius: f32,
    index: &mut usize,
    labels: &[&str],
    start_ang: f32,
    sweep: f32,
    text_col: Color32,
    tooltip: &str,
) -> Response {
    let count = labels.len().max(2);
    *index = (*index).min(count - 1);
    let hit_r = radius + 16.0_f32;
    let hit_rect = Rect::from_center_size(center, Vec2::splat(hit_r * 2.0_f32));
    let mut response = ui.interact(hit_rect, ui.make_persistent_id(&id_salt), Sense::click_and_drag());

    if response.clicked() {
        *index = (*index + 1) % count;
        response.mark_changed();
    } else if response.dragged() {
        let dy = -response.drag_delta().y;
        let acc_id = ui.make_persistent_id((&id_salt, "acc"));
        let mut acc = ui.data_mut(|d| d.get_temp::<f32>(acc_id).unwrap_or(0.0_f32)) + dy;
        let step_px = 14.0_f32;
        if acc.abs() >= step_px {
            let steps = (acc / step_px).trunc() as isize;
            acc -= steps as f32 * step_px;
            let next = (*index as isize + steps).clamp(0, (count - 1) as isize) as usize;
            if next != *index {
                *index = next;
                response.mark_changed();
            }
        }
        ui.data_mut(|d| d.insert_temp(acc_id, acc));
    } else if response.hovered() {
        let scale = crate::widgets::scroll_step_scale(ui.input(|i| i.raw_scroll_delta.y));
        if scale != 0.0_f32 {
            let next = (*index as isize + if scale > 0.0_f32 { 1 } else { -1 }).clamp(0, (count - 1) as isize) as usize;
            if next != *index {
                *index = next;
                response.mark_changed();
            }
        }
    }

    if ui.is_rect_visible(hit_rect) {
        let p = ui.painter();
        let lbl_sz = (radius * 0.42_f32).clamp(7.0_f32, 9.2_f32);
        for (i, &lbl) in labels.iter().enumerate() {
            let frac = i as f32 / (count - 1) as f32;
            let a = start_ang + frac * sweep;
            let dir = Vec2::new(a.cos(), a.sin());
            let active = i == *index;
            p.text(
                center + dir * (radius + 12.5_f32),
                Align2::CENTER_CENTER,
                lbl,
                FontId::proportional(lbl_sz),
                if active { Color32::WHITE } else { text_col },
            );
        }

        // Base mounting hub shadow + body
        p.circle_filled(center + Vec2::new(1.5_f32, 2.5_f32), radius * 0.72_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 125));
        p.circle_filled(center, radius * 0.68_f32, Color32::from_rgb(26, 28, 32));
        p.circle_stroke(
            center,
            radius * 0.68_f32,
            Stroke::new(
                1.1_f32,
                if response.hovered() || response.dragged() {
                    Color32::from_rgb(245, 195, 70)
                } else {
                    Color32::from_rgb(76, 82, 92)
                },
            ),
        );

        // Thick sculpted black bar pointer extending across hub toward active position
        let cur_ang = start_ang + (*index as f32 / (count - 1) as f32) * sweep;
        let dir = Vec2::new(cur_ang.cos(), cur_ang.sin());
        let tail = center - dir * (radius * 0.68_f32);
        let tip = center + dir * (radius * 1.02_f32);
        // Bar drop shadow
        p.line_segment(
            [tail + Vec2::new(2.0_f32, 2.5_f32), tip + Vec2::new(2.0_f32, 2.5_f32)],
            Stroke::new(radius * 0.48_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 110)),
        );
        // Molded bar handle
        p.line_segment([tail, tip], Stroke::new(radius * 0.46_f32, Color32::from_rgb(18, 20, 24)));
        // Top highlight spine along bar
        p.line_segment([tail, tip], Stroke::new(radius * 0.16_f32, Color32::from_rgb(78, 84, 94)));
        // Crisp ivory pointer notch at tip end
        p.line_segment(
            [center + dir * (radius * 0.45_f32), center + dir * (radius * 0.96_f32)],
            Stroke::new(2.0_f32, Color32::from_rgb(245, 242, 224)),
        );
    }

    let cur_lbl = labels.get(*index).copied().unwrap_or("");
    if response.dragged() || response.hovered() {
        draw_knob_hud(
            ui,
            Pos2::new(center.x, center.y - radius - 14.0_f32),
            cur_lbl,
            Color32::from_rgb(245, 195, 70),
        );
    }

    response.on_hover_text(format!("{tooltip}\nPosition: {cur_lbl} (Klick / Ziehen / Mausrad)"))
}

/// Recessed silver slotted screwdriver trimmer pot (Fair Compressor `BIAS` & `BALANCE`).
#[allow(clippy::too_many_arguments)]
pub fn hw_trimmer_pot_at(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    center: Pos2,
    radius: f32,
    value: &mut f32,
    min: f32,
    max: f32,
    default: f32,
    step: f32,
    label: &str,
    hud_fmt: impl Fn(f32) -> String,
    tooltip: &str,
) -> Response {
    let hit_rect = Rect::from_center_size(center, Vec2::splat((radius + 10.0_f32) * 2.0_f32));
    let mut response = ui.interact(hit_rect, ui.make_persistent_id(&id_salt), Sense::click_and_drag());
    let mut raw = *value;
    let _ = handle_knob_interaction(ui, &mut response, &mut raw, min, max, default, false);
    if response.changed() {
        if step > 0.0_f32 {
            raw = ((raw - min) / step).round() * step + min;
        }
        *value = raw.clamp(min, max);
    }
    let t = val_to_norm(*value, min, max, false);
    let hud_text = hud_fmt(*value);

    if ui.is_rect_visible(hit_rect) {
        let p = ui.painter();
        // Dark recessed bushing
        p.circle_filled(center, radius + 2.0_f32, Color32::from_rgb(16, 18, 22));
        // Machined silver trimmer screw head
        p.circle_filled(center, radius, Color32::from_rgb(192, 198, 206));
        p.circle_filled(
            center + Vec2::new(-radius * 0.25_f32, -radius * 0.25_f32),
            radius * 0.45_f32,
            Color32::from_rgba_unmultiplied(255, 255, 255, 165),
        );
        p.circle_stroke(
            center,
            radius,
            Stroke::new(
                1.0_f32,
                if response.hovered() || response.dragged() {
                    Color32::from_rgb(245, 195, 70)
                } else {
                    Color32::from_rgb(56, 62, 70)
                },
            ),
        );

        // Rotating flathead screwdriver slot (12 o'clock at 50%)
        let ang = 0.75_f32 * PI + t * 1.50_f32 * PI;
        let dir = Vec2::new(ang.cos(), ang.sin());
        p.line_segment(
            [center - dir * (radius * 0.82_f32), center + dir * (radius * 0.82_f32)],
            Stroke::new(2.2_f32, Color32::from_rgb(22, 24, 28)),
        );

        // `-` and `+` markings + label below
        let ink = Color32::from_rgb(205, 212, 218);
        p.text(Pos2::new(center.x - radius - 6.0_f32, center.y + radius * 0.65_f32), Align2::CENTER_CENTER, "-", FontId::proportional(9.0_f32), ink);
        p.text(Pos2::new(center.x + radius + 6.0_f32, center.y + radius * 0.65_f32), Align2::CENTER_CENTER, "+", FontId::proportional(9.0_f32), ink);
        p.text(Pos2::new(center.x, center.y + radius + 12.0_f32), Align2::CENTER_CENTER, label, FontId::proportional(8.8_f32), ink);
    }

    if response.dragged() || response.hovered() {
        draw_knob_hud(ui, Pos2::new(center.x, center.y - radius - 9.0_f32), &hud_text, Color32::from_rgb(245, 195, 70));
    }
    response.on_hover_text(format!("{tooltip}\nAktuell: {hud_text}\n(Ziehen / Mausrad, Doppelklick = 50%)"))
}

/// Square translucent illuminated hardware push-button (Stereo Enhancer `Solo Mode`).
#[allow(clippy::too_many_arguments)]
pub fn hw_square_illuminated_button_at(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    center: Pos2,
    size: f32,
    active: &mut bool,
    lit_color: Color32,
    label_line1: &str,
    label_line2: &str,
    ink: Color32,
    tooltip: &str,
) -> Response {
    let rect = Rect::from_center_size(center, Vec2::splat(size));
    let mut response = ui.interact(rect.expand(4.0_f32), ui.make_persistent_id(id_salt), Sense::click());
    if response.clicked() {
        *active = !*active;
        response.mark_changed();
    }

    if ui.is_rect_visible(rect.expand(24.0_f32)) {
        let p = ui.painter();
        // Outer recessed bezel
        p.rect_filled(rect.expand(2.0_f32), 3.0_f32, Color32::from_rgb(65, 62, 54));
        if *active {
            p.rect_filled(
                rect.expand(4.5_f32),
                5.0_f32,
                Color32::from_rgba_unmultiplied(lit_color.r(), lit_color.g(), lit_color.b(), 65),
            );
            p.rect_filled(rect, 2.0_f32, lit_color);
            p.rect_filled(rect.shrink(3.5_f32), 1.5_f32, lerp_color(lit_color, Color32::WHITE, 0.45_f32));
        } else {
            p.rect_filled(rect, 2.0_f32, Color32::from_rgb(218, 220, 224));
            p.rect_filled(rect.shrink(3.0_f32), 1.5_f32, Color32::from_rgb(196, 198, 204));
        }
        p.rect_stroke(
            rect,
            2.0_f32,
            Stroke::new(
                1.1_f32,
                if response.hovered() { Color32::from_rgb(235, 145, 25) } else { Color32::from_rgb(95, 96, 102) },
            ),
            StrokeKind::Inside,
        );
        if !label_line1.is_empty() {
            p.text(Pos2::new(center.x, center.y + size * 0.5_f32 + 11.0_f32), Align2::CENTER_CENTER, label_line1, FontId::proportional(9.5_f32), ink);
        }
        if !label_line2.is_empty() {
            p.text(Pos2::new(center.x, center.y + size * 0.5_f32 + 21.5_f32), Align2::CENTER_CENTER, label_line2, FontId::proportional(9.5_f32), ink);
        }
    }
    response.on_hover_text(tooltip)
}

/// Vintage round rotary ON/OFF pointer switch (XTEC-EQ5 `TRANSF ON/OFF`).
#[allow(clippy::too_many_arguments)]
pub fn hw_rotary_toggle_at(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    center: Pos2,
    radius: f32,
    is_on: &mut bool,
    bottom_label: &str,
    ink: Color32,
    tooltip: &str,
) -> Response {
    let hit_rect = Rect::from_center_size(center, Vec2::splat((radius + 14.0_f32) * 2.0_f32));
    let mut response = ui.interact(hit_rect, ui.make_persistent_id(id_salt), Sense::click());
    if response.clicked() {
        *is_on = !*is_on;
        response.mark_changed();
    }

    if ui.is_rect_visible(hit_rect) {
        let p = ui.painter();
        p.text(Pos2::new(center.x, center.y - radius - 10.0_f32), Align2::CENTER_CENTER, "ON", FontId::proportional(8.8_f32), if *is_on { Color32::WHITE } else { ink });
        p.text(Pos2::new(center.x + radius + 14.0_f32, center.y), Align2::CENTER_CENTER, "OFF", FontId::proportional(8.8_f32), if !*is_on { Color32::WHITE } else { ink });
        p.text(Pos2::new(center.x, center.y + radius + 13.0_f32), Align2::CENTER_CENTER, bottom_label, FontId::proportional(9.0_f32), ink);

        // Pointer ear sticking out either UP (ON) or RIGHT (OFF)
        let ang = if *is_on { -0.5_f32 * PI } else { 0.0_f32 };
        let dir = Vec2::new(ang.cos(), ang.sin());
        p.circle_filled(center + Vec2::new(1.5_f32, 2.2_f32), radius + 1.0_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 125));
        p.line_segment([center, center + dir * (radius + 5.5_f32)], Stroke::new(5.5_f32, Color32::from_rgb(18, 20, 24)));
        p.circle_filled(center, radius, Color32::from_rgb(16, 18, 22));
        p.circle_filled(
            center + Vec2::new(-radius * 0.22_f32, -radius * 0.25_f32),
            radius * 0.50_f32,
            Color32::from_rgba_unmultiplied(235, 240, 248, 65),
        );
        p.circle_stroke(
            center,
            radius,
            Stroke::new(
                1.2_f32,
                if response.hovered() { Color32::from_rgb(245, 195, 70) } else { Color32::from_rgb(66, 72, 80) },
            ),
        );
    }
    response.on_hover_text(tooltip)
}

/// Vertical hardware fader inside a recessed dark rounded slot with brushed-chrome concave cap
/// (modeled directly on the Behringer X32 Precision Limiter).
#[allow(clippy::too_many_arguments)]
pub fn hw_v_fader_at(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    track_rect: Rect,
    value: &mut f32,
    min: f32,
    max: f32,
    default: f32,
    step: f32,
    logarithmic: bool,
    bottom_label: &str,
    label_color: Color32,
    hud_fmt: impl Fn(f32) -> String,
    tooltip: &str,
) -> Response {
    let hit_rect = track_rect.expand2(Vec2::new(6.0_f32, 8.0_f32));
    let mut response = ui.interact(hit_rect, ui.make_persistent_id(&id_salt), Sense::click_and_drag());

    let travel_pad = 16.0_f32;
    let y_top = track_rect.top() + travel_pad;
    let y_bot = track_rect.bottom() - travel_pad;
    let travel_h = (y_bot - y_top).max(16.0_f32);

    if response.double_clicked() {
        *value = default.clamp(min, max);
        response.mark_changed();
    } else if response.dragged() {
        let dy = -response.drag_delta().y;
        let fine = if ui.input(|i| i.modifiers.shift) { 0.2_f32 } else { 1.0_f32 };
        let dt = (dy / travel_h) * fine;
        if dt.abs() > 0.0_f32 {
            let t = (val_to_norm(*value, min, max, logarithmic) + dt).clamp(0.0_f32, 1.0_f32);
            let mut next = norm_to_val(t, min, max, logarithmic);
            if step > 0.0_f32 && !logarithmic {
                next = ((next - min) / step).round() * step + min;
            }
            *value = next.clamp(min, max);
            response.mark_changed();
        }
    } else if response.hovered() {
        let scale = crate::widgets::scroll_step_scale(ui.input(|i| i.raw_scroll_delta.y));
        if scale != 0.0_f32 {
            let fine = if ui.input(|i| i.modifiers.shift) { 0.25_f32 } else { 1.0_f32 };
            let t = (val_to_norm(*value, min, max, logarithmic) + scale * 0.03_f32 * fine).clamp(0.0_f32, 1.0_f32);
            let mut next = norm_to_val(t, min, max, logarithmic);
            if step > 0.0_f32 && !logarithmic {
                next = ((next - min) / step).round() * step + min;
            }
            *value = next.clamp(min, max);
            response.mark_changed();
        }
    }

    let t = val_to_norm(*value, min, max, logarithmic);
    let hud_text = hud_fmt(*value);

    if ui.is_rect_visible(hit_rect.expand(18.0_f32)) {
        let p = ui.painter();
        // Recessed dark charcoal rounded housing
        p.rect_filled(track_rect, 4.0_f32, Color32::from_rgb(122, 126, 132));
        p.rect_filled(track_rect.shrink(1.5_f32), 3.5_f32, Color32::from_rgb(108, 112, 118));
        p.rect_stroke(
            track_rect,
            4.0_f32,
            Stroke::new(
                1.3_f32,
                if response.hovered() || response.dragged() {
                    Color32::from_rgb(45, 220, 120)
                } else {
                    Color32::from_rgb(28, 30, 34)
                },
            ),
            StrokeKind::Inside,
        );

        // Center black track slot
        let cx = track_rect.center().x;
        let slot_r = Rect::from_min_max(
            Pos2::new(cx - 2.0_f32, y_top - 6.0_f32),
            Pos2::new(cx + 2.0_f32, y_bot + 6.0_f32),
        );
        p.rect_filled(slot_r, 1.5_f32, Color32::from_rgb(10, 12, 14));

        // Metallic brushed-chrome concave fader cap
        let cap_y = y_bot - t * travel_h;
        let cap_w = (track_rect.width() * 0.56_f32).clamp(14.0_f32, 22.0_f32);
        let cap_h = 24.0_f32;
        let cap_r = Rect::from_center_size(Pos2::new(cx, cap_y), Vec2::new(cap_w, cap_h));
        // Drop shadow
        p.rect_filled(
            cap_r.translate(Vec2::new(2.0_f32, 3.0_f32)),
            2.0_f32,
            Color32::from_rgba_unmultiplied(0, 0, 0, 130),
        );
        // Vertical chrome gradient matching real X32 Precision Limiter silver fader caps
        draw_v_gradient(
            p,
            cap_r,
            Color32::from_rgb(132, 138, 146),
            Color32::from_rgb(248, 250, 254),
            Color32::from_rgb(118, 124, 132),
            2.0_f32,
        );
        // Inner dark center crease
        p.line_segment(
            [Pos2::new(cap_r.left() + 1.5_f32, cap_y), Pos2::new(cap_r.right() - 1.5_f32, cap_y)],
            Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(52, 56, 64, 160)),
        );
        p.rect_stroke(
            cap_r,
            2.0_f32,
            Stroke::new(1.1_f32, Color32::from_rgb(32, 36, 42)),
            StrokeKind::Inside,
        );

        if !bottom_label.is_empty() {
            p.text(
                Pos2::new(cx, track_rect.bottom() + 11.0_f32),
                Align2::CENTER_CENTER,
                bottom_label,
                FontId::proportional(9.2_f32),
                label_color,
            );
        }
    }

    if response.dragged() || response.hovered() {
        draw_knob_hud(
            ui,
            Pos2::new(track_rect.center().x, track_rect.top() - 2.0_f32),
            &hud_text,
            Color32::from_rgb(90, 240, 130),
        );
    }

    response.on_hover_text(format!(
        "{tooltip}\nAktuell: {hud_text}\n(Ziehen / Mausrad, Shift = Fein, Doppelklick = Reset)"
    ))
}

/// Vertical 3-position black ridged slide switch (`LO` = 0, `MID` = 1, `HI` = 2)
/// with printed labels on the left (modeled on the Behringer X32 Sub Octaver `RANGE` switch).
#[allow(clippy::too_many_arguments)]
pub fn hw_3pos_slide_switch_at(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    center: Pos2,
    size: Vec2,
    pos_idx: &mut u8,
    labels: [&str; 3], // [bottom (0), mid (1), top (2)]
    title: &str,
    tooltip: &str,
) -> Response {
    *pos_idx = (*pos_idx).min(2);
    let rect = Rect::from_center_size(center, size);
    let mut response = ui.interact(rect.expand(6.0_f32), ui.make_persistent_id(&id_salt), Sense::click_and_drag());

    if response.clicked() {
        *pos_idx = (*pos_idx + 1) % 3;
        response.mark_changed();
    } else if response.dragged() {
        if let Some(p) = response.interact_pointer_pos() {
            let frac = ((rect.bottom() - p.y) / rect.height()).clamp(0.0_f32, 1.0_f32);
            let next = if frac < 0.33_f32 {
                0_u8
            } else if frac < 0.66_f32 {
                1_u8
            } else {
                2_u8
            };
            if next != *pos_idx {
                *pos_idx = next;
                response.mark_changed();
            }
        }
    } else if response.hovered() {
        let scale = crate::widgets::scroll_step_scale(ui.input(|i| i.raw_scroll_delta.y));
        if scale != 0.0_f32 {
            let next = (*pos_idx as i32 + if scale > 0.0_f32 { 1 } else { -1 }).clamp(0, 2) as u8;
            if next != *pos_idx {
                *pos_idx = next;
                response.mark_changed();
            }
        }
    }

    if ui.is_rect_visible(rect.expand(26.0_f32)) {
        let p = ui.painter();
        let ink = Color32::from_rgb(238, 240, 244);

        p.text(
            Pos2::new(center.x, rect.top() - 12.0_f32),
            Align2::CENTER_CENTER,
            title,
            FontId::proportional(9.0_f32),
            ink,
        );

        // Labels on the left: top = labels[2], mid = labels[1], bottom = labels[0]
        let y_top = rect.top() + rect.height() * 0.18_f32;
        let y_mid = rect.center().y;
        let y_bot = rect.bottom() - rect.height() * 0.18_f32;
        for (idx, (lbl, y)) in [(2_u8, (labels[2], y_top)), (1_u8, (labels[1], y_mid)), (0_u8, (labels[0], y_bot))] {
            let active = *pos_idx == idx;
            p.text(
                Pos2::new(rect.left() - 5.0_f32, y),
                Align2::RIGHT_CENTER,
                lbl,
                FontId::proportional(if active { 8.8_f32 } else { 8.0_f32 }),
                if active { Color32::WHITE } else { Color32::from_rgb(190, 194, 200) },
            );
        }

        // Recessed dark switch housing
        p.rect_filled(rect, 2.0_f32, Color32::from_rgb(12, 14, 16));
        p.rect_stroke(
            rect,
            2.0_f32,
            Stroke::new(
                1.1_f32,
                if response.hovered() {
                    Color32::from_rgb(110, 195, 255)
                } else {
                    Color32::from_rgb(175, 180, 188)
                },
            ),
            StrokeKind::Inside,
        );

        // Ridged black thumb actuator
        let thumb_y = match *pos_idx {
            0 => y_bot,
            1 => y_mid,
            _ => y_top,
        };
        let thumb_r = Rect::from_center_size(
            Pos2::new(center.x, thumb_y),
            Vec2::new(rect.width() - 3.0_f32, (rect.height() * 0.34_f32).clamp(11.0_f32, 16.0_f32)),
        );
        p.rect_filled(thumb_r, 1.5_f32, Color32::from_rgb(42, 46, 52));
        p.rect_stroke(thumb_r, 1.5_f32, Stroke::new(0.8_f32, Color32::from_rgb(145, 150, 160)), StrokeKind::Inside);
        for k in 0..3 {
            let ry = thumb_r.top() + (k as f32 + 1.0_f32) * (thumb_r.height() / 4.0_f32);
            p.line_segment(
                [Pos2::new(thumb_r.left() + 2.0_f32, ry), Pos2::new(thumb_r.right() - 2.0_f32, ry)],
                Stroke::new(0.9_f32, Color32::from_rgb(16, 18, 22)),
            );
        }
    }

    let cur_lbl = labels[(*pos_idx as usize).min(2)];
    response.on_hover_text(format!("{tooltip}\nPosition: {cur_lbl} (Klick / Ziehen / Mausrad)"))
}

/// Recessed Quantec-style red 7-segment LED display parameter box (Vintage Room).
/// Returns `(drag_px, scroll_ticks, clicked_to_select, double_clicked)`.
#[allow(clippy::too_many_arguments)]
pub fn hw_7seg_display_at(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    rect: Rect,
    display_text: &str,
    unit_text: &str,
    bottom_label: &str,
    selected: bool,
    tooltip: &str,
) -> (f32, f32, bool, bool) {
    let response = ui.interact(rect, ui.make_persistent_id(&id_salt), Sense::click_and_drag());
    let mut drag_px = 0.0_f32;
    let mut scroll_ticks = 0.0_f32;
    let clicked = response.clicked();
    let double_clicked = response.double_clicked();

    if response.dragged() {
        let d = response.drag_delta();
        let fine = if ui.input(|i| i.modifiers.shift) { 0.30_f32 } else { 1.0_f32 };
        let move_px = if d.x.abs() > d.y.abs() { d.x } else { -d.y };
        drag_px = move_px * fine;
    } else if response.hovered() {
        let scale = crate::widgets::scroll_step_scale(ui.input(|i| i.raw_scroll_delta.y));
        if scale != 0.0_f32 {
            scroll_ticks = scale;
        }
    }

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        // Outer rounded dark bezel cell
        p.rect_filled(rect, 3.0_f32, Color32::from_rgb(76, 80, 86));
        p.rect_stroke(
            rect,
            3.0_f32,
            Stroke::new(
                if selected { 1.8_f32 } else { 1.0_f32 },
                if selected {
                    Color32::from_rgb(255, 115, 95)
                } else if response.hovered() {
                    Color32::from_rgb(215, 220, 228)
                } else {
                    Color32::from_rgb(138, 144, 152)
                },
            ),
            StrokeKind::Inside,
        );

        let label_h = 11.5_f32;
        let led_rect = Rect::from_min_max(
            Pos2::new(rect.left() + 3.0_f32, rect.top() + 3.0_f32),
            Pos2::new(rect.right() - 3.0_f32, rect.bottom() - label_h),
        );
        p.rect_filled(led_rect, 2.0_f32, Color32::from_rgb(14, 10, 10));
        p.rect_stroke(led_rect, 2.0_f32, Stroke::new(0.8_f32, Color32::from_rgb(38, 22, 22)), StrokeKind::Inside);

        let font_sz = (led_rect.height() * 0.68_f32).clamp(11.0_f32, 18.0_f32);
        let unit_w = if unit_text.is_empty() { 4.0_f32 } else { (unit_text.len() as f32 * 6.5_f32 + 6.0_f32).max(20.0_f32) };
        let val_anchor = Pos2::new(led_rect.right() - unit_w, led_rect.center().y);

        // Ghost dim "8888" segments for authentic LED readout feel
        p.text(
            val_anchor,
            Align2::RIGHT_CENTER,
            "8888",
            FontId::monospace(font_sz),
            Color32::from_rgba_unmultiplied(120, 22, 18, 46),
        );
        // Glowing red active digits
        p.text(
            val_anchor,
            Align2::RIGHT_CENTER,
            display_text,
            FontId::monospace(font_sz),
            Color32::from_rgb(255, 58, 48),
        );

        if !unit_text.is_empty() {
            p.text(
                Pos2::new(led_rect.right() - 3.5_f32, led_rect.bottom() - led_rect.height() * 0.34_f32),
                Align2::RIGHT_CENTER,
                unit_text,
                FontId::proportional((led_rect.height() * 0.36_f32).clamp(7.5_f32, 10.5_f32)),
                Color32::from_rgb(235, 62, 52),
            );
        }

        // White silkscreen parameter label below LED window
        p.text(
            Pos2::new(rect.center().x, rect.bottom() - label_h * 0.50_f32),
            Align2::CENTER_CENTER,
            bottom_label,
            FontId::proportional(7.8_f32),
            if selected { Color32::from_rgb(255, 225, 195) } else { Color32::from_rgb(240, 242, 246) },
        );
    }

    let _ = response.on_hover_text(format!(
        "{tooltip}\nAktuell: {display_text} {unit_text}\n(Klick = Auswahl | Ziehen / Mausrad, Shift = Fein, Doppelklick = Reset)"
    ));

    (drag_px, scroll_ticks, clicked, double_clicked)
}

/// Large spun-silver brushed-aluminum rotary encoder dial (`-` / `+`) used in the Vintage Room center panel.
/// Returns `(drag_px, scroll_ticks, double_clicked)`.
#[allow(clippy::too_many_arguments)]
pub fn hw_metal_encoder_at(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    center: Pos2,
    radius: f32,
    tooltip: &str,
) -> (f32, f32, bool) {
    let hit_rect = Rect::from_center_size(center, Vec2::splat((radius + 10.0_f32) * 2.0_f32));
    let response = ui.interact(hit_rect, ui.make_persistent_id(&id_salt), Sense::click_and_drag());
    let mut drag_px = 0.0_f32;
    let mut scroll_ticks = 0.0_f32;
    let double_clicked = response.double_clicked();
    let angle_id = ui.make_persistent_id((&id_salt, "angle"));
    let mut ang = ui.data_mut(|d| d.get_temp::<f32>(angle_id).unwrap_or(-0.6_f32));

    if response.dragged() {
        let d = response.drag_delta();
        let fine = if ui.input(|i| i.modifiers.shift) { 0.30_f32 } else { 1.0_f32 };
        // Support both horizontal (-/+) and vertical (up/down) dragging smoothly
        let move_px = if d.x.abs() > d.y.abs() { d.x } else { -d.y };
        drag_px = move_px * fine;
        ang += drag_px * 0.032_f32;
        ui.data_mut(|d| d.insert_temp(angle_id, ang));
    } else if response.hovered() {
        let scale = crate::widgets::scroll_step_scale(ui.input(|i| i.raw_scroll_delta.y));
        if scale != 0.0_f32 {
            scroll_ticks = scale;
            ang += scroll_ticks * 0.16_f32;
            ui.data_mut(|d| d.insert_temp(angle_id, ang));
        }
    }

    if ui.is_rect_visible(hit_rect.expand(18.0_f32)) {
        let p = ui.painter();
        // "-" and "+" silkscreen above dial
        p.text(
            Pos2::new(center.x - radius * 0.85_f32, center.y - radius - 10.0_f32),
            Align2::CENTER_CENTER,
            "-",
            FontId::proportional(14.0_f32),
            Color32::from_rgb(245, 245, 248),
        );
        p.text(
            Pos2::new(center.x + radius * 0.85_f32, center.y - radius - 10.0_f32),
            Align2::CENTER_CENTER,
            "+",
            FontId::proportional(14.0_f32),
            Color32::from_rgb(245, 245, 248),
        );

        // Deep drop shadow onto charcoal center bay
        p.circle_filled(
            center + Vec2::new(3.0_f32, 4.5_f32),
            radius + 2.0_f32,
            Color32::from_rgba_unmultiplied(0, 0, 0, 140),
        );

        // Outer metallic ring
        p.circle_filled(center, radius, Color32::from_rgb(172, 176, 182));
        // Diagonal spun-silver sheen wedges
        p.circle_filled(
            center + Vec2::new(-radius * 0.20_f32, -radius * 0.22_f32),
            radius * 0.72_f32,
            Color32::from_rgba_unmultiplied(245, 248, 252, 120),
        );
        p.circle_filled(
            center + Vec2::new(radius * 0.22_f32, radius * 0.20_f32),
            radius * 0.68_f32,
            Color32::from_rgba_unmultiplied(110, 114, 120, 110),
        );
        // Subtle radial brushed lines rotating with encoder angle
        let segs = 12usize;
        for i in 0..segs {
            let a = ang + (i as f32 / segs as f32) * 2.0_f32 * PI;
            let dir = Vec2::new(a.cos(), a.sin());
            p.line_segment(
                [center + dir * (radius * 0.14_f32), center + dir * (radius * 0.96_f32)],
                Stroke::new(
                    0.9_f32,
                    if i % 2 == 0 {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 36)
                    } else {
                        Color32::from_rgba_unmultiplied(40, 44, 50, 32)
                    },
                ),
            );
        }
        p.circle_stroke(
            center,
            radius,
            Stroke::new(
                1.4_f32,
                if response.hovered() || response.dragged() {
                    Color32::from_rgb(255, 95, 80)
                } else {
                    Color32::from_rgb(225, 228, 234)
                },
            ),
        );
        // Small recessed finger dimple
        let dimple = center + Vec2::new(ang.cos(), ang.sin()) * (radius * 0.62_f32);
        p.circle_filled(dimple, (radius * 0.16_f32).clamp(3.0_f32, 6.0_f32), Color32::from_rgba_unmultiplied(120, 124, 130, 140));
    }

    let _ = response.on_hover_text(tooltip);
    (drag_px, scroll_ticks, double_clicked)
}

/// Glossy black hardware knob with 7 white perimeter dots, crisp white pointer line, and
/// `MIN`/`MAX` labels (modeled on the Behringer X32 Sub Octaver).
#[allow(clippy::too_many_arguments)]
pub fn hw_dot_black_knob_at(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    center: Pos2,
    knob_radius: f32,
    value: &mut f32,
    min: f32,
    max: f32,
    default: f32,
    step: f32,
    top_title: &str,
    min_label: &str,
    max_label: &str,
    hud_fmt: impl Fn(f32) -> String,
    tooltip: &str,
) -> Response {
    let hit_r = knob_radius + 14.0_f32;
    let hit_rect = Rect::from_center_size(center, Vec2::splat(hit_r * 2.0_f32));
    let mut response = ui.interact(hit_rect, ui.make_persistent_id(&id_salt), Sense::click_and_drag());
    let mut raw = *value;
    let _ = handle_knob_interaction(ui, &mut response, &mut raw, min, max, default, false);
    if response.changed() {
        if step > 0.0_f32 {
            raw = ((raw - min) / step).round() * step + min;
        }
        *value = raw.clamp(min, max);
    }
    let t = val_to_norm(*value, min, max, false);
    let hud_text = hud_fmt(*value);

    if ui.is_rect_visible(hit_rect.expand(18.0_f32)) {
        let p = ui.painter();
        let start_ang = 0.74_f32 * PI;
        let sweep = 1.52_f32 * PI;
        let ink = Color32::from_rgb(240, 242, 246);

        if !top_title.is_empty() {
            p.text(
                Pos2::new(center.x, center.y - knob_radius - 17.0_f32),
                Align2::CENTER_CENTER,
                top_title,
                FontId::proportional(9.2_f32),
                ink,
            );
        }

        // 7 crisp white dots around perimeter
        let dot_r = knob_radius + 8.0_f32;
        for i in 0..7 {
            let a = start_ang + (i as f32 / 6.0_f32) * sweep;
            let pos = center + Vec2::new(a.cos(), a.sin()) * dot_r;
            let dr = if i == 0 || i == 3 || i == 6 { 2.0_f32 } else { 1.4_f32 };
            p.circle_filled(pos, dr, ink);
        }

        // MIN / MAX labels
        let ly = center.y + knob_radius + 13.0_f32;
        p.text(Pos2::new(center.x - (knob_radius + 3.0_f32), ly), Align2::CENTER_CENTER, min_label, FontId::proportional(7.5_f32), ink);
        p.text(Pos2::new(center.x + (knob_radius + 3.0_f32), ly), Align2::CENTER_CENTER, max_label, FontId::proportional(7.5_f32), ink);

        // Drop shadow + glossy black cylindrical body
        p.circle_filled(
            center + Vec2::new(1.6_f32, 2.8_f32),
            knob_radius + 1.0_f32,
            Color32::from_rgba_unmultiplied(0, 0, 0, 145),
        );
        p.circle_filled(center, knob_radius, Color32::from_rgb(20, 22, 26));
        p.circle_filled(
            center + Vec2::new(-knob_radius * 0.22_f32, -knob_radius * 0.24_f32),
            knob_radius * 0.62_f32,
            Color32::from_rgba_unmultiplied(215, 222, 232, 50),
        );
        p.circle_filled(
            center + Vec2::new(knob_radius * 0.08_f32, knob_radius * 0.10_f32),
            knob_radius * 0.58_f32,
            Color32::from_rgb(16, 18, 22),
        );
        p.circle_stroke(
            center,
            knob_radius,
            Stroke::new(
                1.2_f32,
                if response.hovered() || response.dragged() {
                    Color32::from_rgb(110, 195, 255)
                } else {
                    Color32::from_rgb(66, 70, 78)
                },
            ),
        );

        let cur_ang = start_ang + t * sweep;
        let dir = Vec2::new(cur_ang.cos(), cur_ang.sin());
        p.line_segment(
            [center + dir * (knob_radius * 0.26_f32), center + dir * (knob_radius * 0.92_f32)],
            Stroke::new(2.4_f32, Color32::from_rgb(248, 248, 252)),
        );
    }

    if response.dragged() || response.hovered() {
        draw_knob_hud(
            ui,
            Pos2::new(center.x, center.y - knob_radius - 13.0_f32),
            &hud_text,
            Color32::from_rgb(110, 195, 255),
        );
    }

    response.on_hover_text(format!(
        "{tooltip}\nAktuell: {hud_text}\n(Ziehen / Mausrad, Shift = Fein, Doppelklick = Reset)"
    ))
}

/// Glossy black hardware knob with custom-colored radial tick ring (Dual Tube Stage crimson ticks),
/// optional logarithmic scaling, step quantization, and top title.
#[allow(clippy::too_many_arguments)]
pub fn hw_colored_tick_knob_at(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    center: Pos2,
    knob_radius: f32,
    value: &mut f32,
    min: f32,
    max: f32,
    default: f32,
    step: f32,
    logarithmic: bool,
    tick_color: Color32,
    top_title: &str,
    min_label: &str,
    mid_label: &str,
    max_label: &str,
    hud_fmt: impl Fn(f32) -> String,
    tooltip: &str,
) -> Response {
    let hit_r = knob_radius + 11.0_f32;
    let hit_rect = Rect::from_center_size(center, Vec2::splat(hit_r * 2.0_f32));
    let mut response = ui.interact(hit_rect, ui.make_persistent_id(&id_salt), Sense::click_and_drag());
    let mut raw = *value;
    let _ = handle_knob_interaction(ui, &mut response, &mut raw, min, max, default, logarithmic);
    if response.changed() {
        if step > 0.0_f32 && !logarithmic {
            raw = ((raw - min) / step).round() * step + min;
        }
        *value = raw.clamp(min, max);
    }
    let t = val_to_norm(*value, min, max, logarithmic);
    let hud_text = hud_fmt(*value);

    if ui.is_rect_visible(hit_rect.expand(20.0_f32)) {
        let p = ui.painter();
        let start_ang = 0.74_f32 * PI;
        let sweep = 1.52_f32 * PI;

        if !top_title.is_empty() {
            p.text(
                Pos2::new(center.x, center.y - knob_radius - 15.0_f32),
                Align2::CENTER_CENTER,
                top_title,
                FontId::proportional(8.8_f32),
                tick_color,
            );
        }

        // 19 crisp crimson radial ticks around perimeter
        for i in 0..=18 {
            let a = start_ang + (i as f32 / 18.0_f32) * sweep;
            let dir = Vec2::new(a.cos(), a.sin());
            let major = i == 0 || i == 9 || i == 18;
            let r0 = knob_radius + 2.0_f32;
            let r1 = knob_radius + if major { 7.5_f32 } else { 5.5_f32 };
            p.line_segment(
                [center + dir * r0, center + dir * r1],
                Stroke::new(if major { 2.0_f32 } else { 1.3_f32 }, tick_color),
            );
        }

        let lbl_sz = (knob_radius * 0.42_f32).clamp(7.0_f32, 8.8_f32);
        let ly = center.y + knob_radius + 11.0_f32;
        if !min_label.is_empty() {
            p.text(Pos2::new(center.x - knob_radius * 0.96_f32, ly), Align2::CENTER_CENTER, min_label, FontId::proportional(lbl_sz), tick_color);
        }
        if !mid_label.is_empty() {
            p.text(Pos2::new(center.x, ly), Align2::CENTER_CENTER, mid_label, FontId::proportional(lbl_sz), tick_color);
        }
        if !max_label.is_empty() {
            p.text(Pos2::new(center.x + knob_radius * 0.96_f32, ly), Align2::CENTER_CENTER, max_label, FontId::proportional(lbl_sz), tick_color);
        }

        // Drop shadow + glossy black knob body
        p.circle_filled(
            center + Vec2::new(1.5_f32, 2.5_f32),
            knob_radius + 1.0_f32,
            Color32::from_rgba_unmultiplied(0, 0, 0, 120),
        );
        p.circle_filled(center, knob_radius, Color32::from_rgb(24, 26, 30));
        p.circle_filled(
            center + Vec2::new(-knob_radius * 0.20_f32, -knob_radius * 0.22_f32),
            knob_radius * 0.64_f32,
            Color32::from_rgba_unmultiplied(215, 222, 232, 52),
        );
        p.circle_filled(
            center + Vec2::new(knob_radius * 0.08_f32, knob_radius * 0.10_f32),
            knob_radius * 0.60_f32,
            Color32::from_rgb(18, 20, 24),
        );
        p.circle_stroke(
            center,
            knob_radius,
            Stroke::new(
                1.2_f32,
                if response.hovered() || response.dragged() {
                    Color32::from_rgb(220, 60, 50)
                } else {
                    Color32::from_rgb(66, 70, 78)
                },
            ),
        );

        let cur_ang = start_ang + t * sweep;
        let dir = Vec2::new(cur_ang.cos(), cur_ang.sin());
        p.line_segment(
            [center + dir * (knob_radius * 0.28_f32), center + dir * (knob_radius * 0.92_f32)],
            Stroke::new(2.2_f32, Color32::from_rgb(244, 246, 250)),
        );
    }

    if response.dragged() || response.hovered() {
        draw_knob_hud(
            ui,
            Pos2::new(center.x, center.y - knob_radius - 13.0_f32),
            &hud_text,
            Color32::from_rgb(240, 85, 75),
        );
    }

    response.on_hover_text(format!(
        "{tooltip}\nAktuell: {hud_text}\n(Ziehen / Mausrad, Shift = Fein, Doppelklick = Reset)"
    ))
}
