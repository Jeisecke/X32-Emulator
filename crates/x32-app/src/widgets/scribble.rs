use egui::{Align2, Color32, FontId, Pos2, Response, Sense, Stroke, StrokeKind, Ui, Vec2};
use x32_core::ScribbleStrip;

/// Authentic X32 RGB-backlit LCD Scribble Strip.
pub fn scribble_strip(
    ui: &mut Ui,
    strip: &ScribbleStrip,
    sub_label: &str,
    selected: bool,
    width: f32,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let [r, g, b] = strip.color.rgb();
        let base_col = Color32::from_rgb(r, g, b);

        let (bg, fg, sub_fg) = if strip.inverted {
            (
                Color32::from_rgb(16, 20, 26),
                base_col,
                base_col.gamma_multiply(0.85),
            )
        } else {
            (
                base_col,
                if matches!(strip.color, x32_core::ScribbleColor::Off) {
                    Color32::from_rgb(210, 215, 222)
                } else {
                    Color32::from_rgb(15, 18, 22)
                },
                if matches!(strip.color, x32_core::ScribbleColor::Off) {
                    Color32::from_rgb(150, 158, 170)
                } else {
                    Color32::from_rgb(30, 34, 40)
                },
            )
        };

        painter.rect_filled(rect, 3.0, bg);
        let stroke = if selected {
            Stroke::new(2.0, Color32::from_rgb(245, 175, 45))
        } else {
            Stroke::new(1.0, Color32::from_rgb(18, 20, 24))
        };
        painter.rect_stroke(rect, 3.0, stroke, StrokeKind::Inside);

        painter.text(
            Pos2::new(rect.center().x, rect.top() + 11.0),
            Align2::CENTER_CENTER,
            &strip.name,
            FontId::proportional(11.0),
            fg,
        );
        painter.text(
            Pos2::new(rect.center().x, rect.bottom() - 9.0),
            Align2::CENTER_CENTER,
            sub_label,
            FontId::monospace(9.5),
            sub_fg,
        );
    }
    response
}
