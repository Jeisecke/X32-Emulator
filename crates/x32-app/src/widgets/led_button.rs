use egui::{Align2, Color32, FontId, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LedColor {
    Amber,
    Yellow,
    Red,
    Green,
    Cyan,
    Blue,
}

impl LedColor {
    fn active_bg(self) -> Color32 {
        match self {
            Self::Amber => Color32::from_rgb(235, 145, 30),
            Self::Yellow => Color32::from_rgb(235, 200, 45),
            Self::Red => Color32::from_rgb(215, 50, 50),
            Self::Green => Color32::from_rgb(45, 195, 90),
            Self::Cyan => Color32::from_rgb(45, 195, 220),
            Self::Blue => Color32::from_rgb(60, 130, 235),
        }
    }

    fn text_when_active(self) -> Color32 {
        match self {
            Self::Red | Self::Blue => Color32::WHITE,
            _ => Color32::from_rgb(18, 20, 24),
        }
    }
}

/// Hardware-style backlit X32 rubber/translucent button.
pub fn led_button(
    ui: &mut Ui,
    label: &str,
    active: bool,
    color: LedColor,
    size: Vec2,
    blink: bool,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let mut lit = active;
        if blink && active {
            let t = ui.input(|i| i.time);
            lit = (t * 2.5).sin() > -0.2;
            ui.ctx().request_repaint();
        }

        let bg = if lit {
            color.active_bg()
        } else if response.hovered() {
            Color32::from_rgb(66, 72, 82)
        } else {
            Color32::from_rgb(44, 48, 56)
        };

        let border = if lit {
            color.active_bg().gamma_multiply(1.15)
        } else {
            Color32::from_rgb(24, 26, 30)
        };

        painter.rect_filled(rect, 3.0, bg);
        painter.rect_stroke(rect, 3.0, Stroke::new(1.1, border), StrokeKind::Inside);

        let text_col = if lit {
            color.text_when_active()
        } else {
            Color32::from_rgb(198, 205, 215)
        };

        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(if size.x < 40.0 { 9.5 } else { 10.5 }),
            text_col,
        );
    }

    response
}
