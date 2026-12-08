use egui::{Color32, Pos2, Rect, Ui, Vec2};

/// Segmented vertical LED peak meter (-60 dBFS to 0 dBFS / Clip).
pub fn level_meter_vertical(ui: &mut Ui, db: f32, width: f32, height: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter();
    painter.rect_filled(rect, 2.0, Color32::from_rgb(14, 16, 20));

    let segments = 16usize;
    let gap = 1.5;
    let seg_h = ((rect.height() - gap * (segments as f32 + 1.0)) / segments as f32).max(1.5);
    let norm = ((db + 60.0) / 60.0).clamp(0.0, 1.0);
    let lit_count = (norm * segments as f32).round() as usize;

    for i in 0..segments {
        let y_bottom = rect.bottom() - gap - (i as f32) * (seg_h + gap);
        let seg_rect = Rect::from_min_max(
            Pos2::new(rect.left() + 1.5, y_bottom - seg_h),
            Pos2::new(rect.right() - 1.5, y_bottom),
        );
        let lit = i < lit_count;
        let col = if i >= 14 {
            if lit {
                Color32::from_rgb(240, 50, 50)
            } else {
                Color32::from_rgb(52, 22, 24)
            }
        } else if i >= 11 {
            if lit {
                Color32::from_rgb(245, 200, 45)
            } else {
                Color32::from_rgb(52, 46, 20)
            }
        } else if lit {
            Color32::from_rgb(45, 215, 95)
        } else {
            Color32::from_rgb(20, 46, 28)
        };
        painter.rect_filled(seg_rect, 1.0, col);
    }
}

/// Vertical Gain Reduction LED meter (lights top-down in amber).
pub fn gr_meter_vertical(ui: &mut Ui, gr_db: f32, width: f32, height: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter();
    painter.rect_filled(rect, 2.0, Color32::from_rgb(14, 16, 20));

    let segments = 10usize;
    let gap = 1.5;
    let seg_h = ((rect.height() - gap * (segments as f32 + 1.0)) / segments as f32).max(1.5);
    let lit_count = ((gr_db.clamp(0.0, 24.0) / 24.0) * segments as f32).ceil() as usize;

    for i in 0..segments {
        let y_top = rect.top() + gap + (i as f32) * (seg_h + gap);
        let seg_rect = Rect::from_min_max(
            Pos2::new(rect.left() + 1.5, y_top),
            Pos2::new(rect.right() - 1.5, y_top + seg_h),
        );
        let col = if i < lit_count {
            Color32::from_rgb(240, 145, 35)
        } else {
            Color32::from_rgb(48, 34, 20)
        };
        painter.rect_filled(seg_rect, 1.0, col);
    }
}
