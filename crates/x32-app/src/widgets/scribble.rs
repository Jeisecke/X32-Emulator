use egui::{Align2, Color32, FontId, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};
use x32_core::ScribbleStrip;

fn infer_channel_glyph(name: &str, sub_label: &str) -> &'static str {
    let lower = name.to_ascii_lowercase();
    if lower.contains("kick") || lower.contains("bd") {
        "KD"
    } else if lower.contains("snare") || lower.contains("snr") {
        "SD"
    } else if lower.contains("hat") || lower.contains("oh") || lower.contains("tom") || lower.contains("drum") {
        "DR"
    } else if lower.contains("bass") {
        "BS"
    } else if lower.contains("gtr") || lower.contains("git") || lower.contains("acou") {
        "GT"
    } else if lower.contains("key") || lower.contains("piano") || lower.contains("synth") {
        "KY"
    } else if lower.contains("vox") || lower.contains("voc") || lower.contains("mic") || lower.contains("sing") {
        "VX"
    } else if lower.contains("fx") || sub_label.starts_with("FX") {
        "FX"
    } else if sub_label.contains("MASTER") || lower.contains("main") {
        "LR"
    } else if sub_label.starts_with("DCA") {
        "DC"
    } else if sub_label.starts_with("Bus") || sub_label.starts_with("->B") {
        "BS"
    } else if sub_label.starts_with("Mtx") {
        "MX"
    } else {
        "IN"
    }
}

/// Authentic X32 RGB-backlit LCD Scribble Strip (standard helper).
#[allow(dead_code)]
pub fn scribble_strip(
    ui: &mut Ui,
    strip: &ScribbleStrip,
    sub_label: &str,
    selected: bool,
    width: f32,
) -> Response {
    scribble_strip_ex(ui, strip, sub_label, 0, 0, selected, width)
}

/// Authentic X32 RGB-backlit LCD Scribble Strip with channel glyph and DCA/Mute-Group badges.
pub fn scribble_strip_ex(
    ui: &mut Ui,
    strip: &ScribbleStrip,
    sub_label: &str,
    dca_mask: u8,
    mute_group_mask: u8,
    selected: bool,
    width: f32,
) -> Response {
    scribble_strip_ex_link(ui, strip, sub_label, dca_mask, mute_group_mask, selected, false, width)
}

/// Authentic X32 RGB-backlit LCD Scribble Strip with icon badge, DCA/Mute-Group badges, and Stereo-Link badge.
#[allow(clippy::too_many_arguments)]
pub fn scribble_strip_ex_link(
    ui: &mut Ui,
    strip: &ScribbleStrip,
    sub_label: &str,
    dca_mask: u8,
    mute_group_mask: u8,
    selected: bool,
    stereo_link: bool,
    width: f32,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 38.0_f32), Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let [r, g, b] = strip.color.rgb();
        let base_col = Color32::from_rgb(r, g, b);

        let (bg, fg, sub_fg, badge_bg) = if strip.inverted {
            (
                Color32::from_rgb(14, 18, 24),
                base_col,
                base_col.gamma_multiply(0.85_f32),
                base_col.linear_multiply(0.22_f32),
            )
        } else {
            (
                base_col,
                if matches!(strip.color, x32_core::ScribbleColor::Off) {
                    Color32::from_rgb(212, 218, 226)
                } else {
                    Color32::from_rgb(14, 16, 20)
                },
                if matches!(strip.color, x32_core::ScribbleColor::Off) {
                    Color32::from_rgb(152, 160, 174)
                } else {
                    Color32::from_rgb(28, 32, 38)
                },
                Color32::from_rgba_unmultiplied(0, 0, 0, 42),
            )
        };

        // Dark plastic LCD bezel
        painter.rect_filled(rect.expand(0.7_f32), 3.5_f32, Color32::from_rgb(10, 11, 14));
        painter.rect_filled(rect, 3.0_f32, bg);

        // Subtle inner top LCD backlight gradient
        let top_glow = Rect::from_min_max(
            rect.min,
            Pos2::new(rect.right(), rect.top() + 14.0_f32),
        );
        painter.rect_filled(
            top_glow,
            2.0_f32,
            Color32::from_rgba_unmultiplied(255, 255, 255, if strip.inverted { 14 } else { 42 }),
        );

        let stroke = if selected {
            Stroke::new(2.0_f32, Color32::from_rgb(245, 178, 45))
        } else {
            Stroke::new(1.0_f32, Color32::from_rgb(18, 20, 24))
        };
        painter.rect_stroke(rect, 3.0_f32, stroke, StrokeKind::Inside);

        // Optional compact glyph badge on wider strips (prefers explicit ScribbleIcon badge)
        if width >= 54.0_f32 {
            let glyph = strip
                .icon
                .badge()
                .unwrap_or_else(|| infer_channel_glyph(&strip.name, sub_label));
            let glyph_rect = Rect::from_min_size(
                Pos2::new(rect.left() + 3.0_f32, rect.top() + 3.0_f32),
                Vec2::new(19.0_f32, 11.0_f32),
            );
            painter.rect_filled(glyph_rect, 2.0_f32, badge_bg);
            painter.text(
                glyph_rect.center(),
                Align2::CENTER_CENTER,
                glyph,
                FontId::monospace(7.0_f32),
                fg,
            );
        }

        if stereo_link && width >= 44.0_f32 {
            let lk_rect = Rect::from_min_size(
                Pos2::new(rect.right() - 18.0_f32, rect.top() + 2.5_f32),
                Vec2::new(15.5_f32, 9.5_f32),
            );
            painter.rect_filled(lk_rect, 2.0_f32, Color32::from_rgb(20, 145, 195));
            painter.text(
                lk_rect.center(),
                Align2::CENTER_CENTER,
                "LK",
                FontId::monospace(6.8_f32),
                Color32::WHITE,
            );
        }

        let left_pad = if width >= 54.0_f32 { 23.0_f32 } else { 3.0_f32 };
        let right_pad = if stereo_link && width >= 44.0_f32 { 19.0_f32 } else { 3.0_f32 };
        let name_rect = Rect::from_min_max(
            Pos2::new(rect.left() + left_pad, rect.top() + 2.0_f32),
            Pos2::new((rect.right() - right_pad).max(rect.left() + left_pad + 4.0_f32), rect.top() + 20.0_f32),
        );
        let name_p = painter.with_clip_rect(name_rect);
        name_p.text(
            Pos2::new(name_rect.center().x, rect.top() + 11.0_f32),
            Align2::CENTER_CENTER,
            &strip.name,
            FontId::proportional(if width < 48.0_f32 { 9.5_f32 } else { 10.0_f32 }),
            fg,
        );

        // Bottom row: channel ID + compact DCA / Mute-Group assignment badges
        let mut group_tag = String::new();
        for d in 0..8 {
            if (dca_mask & (1 << d)) != 0 {
                group_tag.push_str(&format!("D{}", d + 1));
                break;
            }
        }
        for m in 0..6 {
            if (mute_group_mask & (1 << m)) != 0 {
                if !group_tag.is_empty() {
                    group_tag.push(' ');
                }
                group_tag.push_str(&format!("M{}", m + 1));
                break;
            }
        }

        if group_tag.is_empty() || width < 46.0_f32 {
            painter.text(
                Pos2::new(rect.center().x, rect.bottom() - 9.0_f32),
                Align2::CENTER_CENTER,
                sub_label,
                FontId::monospace(9.0_f32),
                sub_fg,
            );
        } else {
            painter.text(
                Pos2::new(rect.left() + 4.0_f32, rect.bottom() - 9.0_f32),
                Align2::LEFT_CENTER,
                sub_label,
                FontId::monospace(8.5_f32),
                sub_fg,
            );
            painter.text(
                Pos2::new(rect.right() - 4.0_f32, rect.bottom() - 9.0_f32),
                Align2::RIGHT_CENTER,
                group_tag,
                FontId::monospace(8.0_f32),
                fg,
            );
        }
    }
    response
}
