use egui::{Align2, Color32, FontId, Pos2, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LedColor {
    Amber,
    Yellow,
    Red,
    Green,
    Cyan,
    Blue,
    White,
}

impl LedColor {
    fn active_bg(self) -> Color32 {
        match self {
            Self::Amber => Color32::from_rgb(248, 196, 62),
            Self::Yellow => Color32::from_rgb(252, 222, 68),
            Self::Red => Color32::from_rgb(232, 74, 68),
            Self::Green => Color32::from_rgb(56, 224, 108),
            Self::Cyan => Color32::from_rgb(48, 198, 224),
            Self::Blue => Color32::from_rgb(64, 134, 240),
            Self::White => Color32::from_rgb(226, 232, 240),
        }
    }

    fn text_when_active(self) -> Color32 {
        match self {
            Self::Red | Self::Blue => Color32::WHITE,
            _ => Color32::from_rgb(16, 18, 22),
        }
    }
}

/// Hardware-style backlit X32 rubber/translucent button with bezel, LED glow, and tactile press inset.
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
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(120));
        }

        let pressed = response.is_pointer_button_down_on();
        let cap_rect = if pressed {
            rect.shrink(0.8_f32).translate(Vec2::new(0.0_f32, 0.6_f32))
        } else {
            rect
        };

        // Subtle outer LED glow when illuminated
        if lit {
            let glow_col = color.active_bg().linear_multiply(0.22);
            painter.rect_filled(rect.expand(1.6_f32), 4.0_f32, glow_col);
        } else {
            // Recessed dark housing bezel
            painter.rect_filled(
                rect.expand(0.6_f32),
                3.5_f32,
                Color32::from_rgb(16, 18, 22),
            );
        }

        let base_bg = if lit {
            color.active_bg()
        } else if response.hovered() {
            Color32::from_rgb(66, 70, 78)
        } else {
            Color32::from_rgb(48, 51, 56)
        };
        let bg = if pressed {
            base_bg.gamma_multiply(0.88)
        } else {
            base_bg
        };

        let border = if lit {
            color.active_bg().gamma_multiply(1.18)
        } else {
            Color32::from_rgb(22, 24, 28)
        };

        painter.rect_filled(cap_rect, 3.0_f32, bg);
        painter.rect_stroke(cap_rect, 3.0_f32, Stroke::new(1.1_f32, border), StrokeKind::Inside);

        // Top specular bevel edge for tactile rubber keycap feel
        if !pressed {
            let top_hl = if lit {
                Color32::from_rgba_unmultiplied(255, 255, 255, 70)
            } else {
                Color32::from_rgba_unmultiplied(255, 255, 255, 24)
            };
            painter.line_segment(
                [
                    Pos2::new(cap_rect.left() + 2.5_f32, cap_rect.top() + 1.0_f32),
                    Pos2::new(cap_rect.right() - 2.5_f32, cap_rect.top() + 1.0_f32),
                ],
                Stroke::new(1.0_f32, top_hl),
            );
        }

        let text_col = if lit {
            color.text_when_active()
        } else {
            Color32::from_rgb(198, 206, 218)
        };

        let font_sz = if size.x < 34.0 {
            8.5_f32
        } else if size.x < 44.0 {
            9.5_f32
        } else {
            10.5_f32
        };

        painter.text(
            cap_rect.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(font_sz),
            text_col,
        );
    }

    response
}
