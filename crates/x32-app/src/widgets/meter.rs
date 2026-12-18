use egui::{Align2, Color32, FontId, Pos2, Rect, Stroke, StrokeKind, Ui, Vec2};

fn update_peak_hold(ui: &Ui, id_tag: (&str, u32, u32), db: f32, now: f64) -> f32 {
    let id = ui.make_persistent_id(id_tag);
    let (mut peak_db, mut hold_until) = ui
        .ctx()
        .data(|d| d.get_temp::<(f32, f64)>(id))
        .unwrap_or((-90.0_f32, 0.0_f64));

    if db >= peak_db {
        if db > -60.0_f32 || peak_db > -60.0_f32 {
            peak_db = db;
            hold_until = now + 1.2_f64;
            ui.ctx().data_mut(|d| d.insert_temp(id, (peak_db, hold_until)));
        }
    } else if now > hold_until && peak_db > -60.0_f32 {
        peak_db = (peak_db - 0.45_f32).max(db).max(-90.0_f32);
        ui.ctx().data_mut(|d| d.insert_temp(id, (peak_db, hold_until)));
    }
    peak_db
}

/// Segmented vertical LED peak meter (-60 dBFS to 0 dBFS / Clip) with X32-style Peak-Hold ballistics.
pub fn level_meter_vertical(ui: &mut Ui, db: f32, width: f32, height: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }

    let now = ui.input(|i| i.time);
    let peak_db = update_peak_hold(
        ui,
        ("x32_meter_peak", rect.left().to_bits(), rect.top().to_bits()),
        db,
        now,
    );

    let painter = ui.painter();
    painter.rect_filled(rect, 2.0_f32, Color32::from_rgb(12, 14, 18));

    let segments = 16usize;
    let gap = 1.5_f32;
    let seg_h = ((rect.height() - gap * (segments as f32 + 1.0_f32)) / segments as f32).max(1.5_f32);
    let norm = ((db + 60.0_f32) / 60.0_f32).clamp(0.0_f32, 1.0_f32);
    let lit_count = (norm * segments as f32).round() as usize;

    let peak_norm = ((peak_db + 60.0_f32) / 60.0_f32).clamp(0.0_f32, 1.0_f32);
    let peak_idx = if peak_db > -58.0_f32 {
        Some(((peak_norm * segments as f32).round() as usize).clamp(1, segments) - 1)
    } else {
        None
    };

    for i in 0..segments {
        let y_bottom = rect.bottom() - gap - (i as f32) * (seg_h + gap);
        let seg_rect = Rect::from_min_max(
            Pos2::new(rect.left() + 1.5_f32, y_bottom - seg_h),
            Pos2::new(rect.right() - 1.5_f32, y_bottom),
        );
        let is_peak = peak_idx == Some(i);
        let lit = i < lit_count || is_peak;
        let col = if i >= 14 {
            if lit {
                Color32::from_rgb(245, 52, 52)
            } else {
                Color32::from_rgb(48, 20, 22)
            }
        } else if i >= 11 {
            if lit {
                Color32::from_rgb(245, 198, 45)
            } else {
                Color32::from_rgb(48, 42, 18)
            }
        } else if lit {
            Color32::from_rgb(45, 220, 98)
        } else {
            Color32::from_rgb(18, 42, 26)
        };
        painter.rect_filled(seg_rect, 1.0_f32, col);
    }
}

/// Vertical Gain Reduction LED meter (lights top-down in amber).
pub fn gr_meter_vertical(ui: &mut Ui, gr_db: f32, width: f32, height: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter();
    painter.rect_filled(rect, 2.0_f32, Color32::from_rgb(12, 14, 18));

    let segments = 10usize;
    let gap = 1.5_f32;
    let seg_h = ((rect.height() - gap * (segments as f32 + 1.0_f32)) / segments as f32).max(1.5_f32);
    let lit_count = ((gr_db.clamp(0.0_f32, 24.0_f32) / 24.0_f32) * segments as f32).ceil() as usize;

    for i in 0..segments {
        let y_top = rect.top() + gap + (i as f32) * (seg_h + gap);
        let seg_rect = Rect::from_min_max(
            Pos2::new(rect.left() + 1.5_f32, y_top),
            Pos2::new(rect.right() - 1.5_f32, y_top + seg_h),
        );
        let col = if i < lit_count {
            Color32::from_rgb(245, 150, 38)
        } else {
            Color32::from_rgb(44, 30, 18)
        };
        painter.rect_filled(seg_rect, 1.0_f32, col);
    }
}

/// Compact 4-LED X32 channel status cluster: `SIG` (green), `GATE` (amber), `COMP` (amber), `CLIP` (red).
pub fn channel_status_leds(ui: &mut Ui, peak_db: f32, gate_gr_db: f32, comp_gr_db: f32, width: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 6.0_f32), egui::Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let p = ui.painter();
    let dots: [(&str, bool, Color32, Color32); 4] = [
        (
            "SIG",
            peak_db > -50.0_f32,
            Color32::from_rgb(55, 225, 105),
            Color32::from_rgb(22, 42, 28),
        ),
        (
            "GATE",
            gate_gr_db > 1.0_f32,
            Color32::from_rgb(245, 165, 40),
            Color32::from_rgb(42, 32, 20),
        ),
        (
            "COMP",
            comp_gr_db > 0.5_f32,
            Color32::from_rgb(245, 195, 45),
            Color32::from_rgb(42, 36, 20),
        ),
        (
            "CLIP",
            peak_db >= -0.5_f32,
            Color32::from_rgb(245, 50, 50),
            Color32::from_rgb(46, 20, 22),
        ),
    ];
    let step = width / 4.0_f32;
    let cy = rect.center().y;
    for (i, (_lbl, on, on_col, off_col)) in dots.iter().enumerate() {
        let cx = rect.left() + step * (i as f32 + 0.5_f32);
        p.circle_filled(Pos2::new(cx, cy), 2.1_f32, if *on { *on_col } else { *off_col });
        if *on {
            p.circle_stroke(
                Pos2::new(cx, cy),
                2.8_f32,
                Stroke::new(0.8_f32, on_col.linear_multiply(0.4_f32)),
            );
        }
    }
}

/// Iconic right-hand X32 TFT 22-segment vertical meter bridge (`M/C` + stereo `L / R`) with dB scale & `SOLO` badge.
pub fn tft_main_meter_bridge(
    ui: &mut Ui,
    main_l_db: f32,
    main_r_db: f32,
    mc_db: f32,
    solo_active: bool,
    width: f32,
    height: f32,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }

    let p = ui.painter();
    p.rect_filled(rect, 2.5_f32, Color32::from_rgb(8, 12, 18));
    p.rect_stroke(
        rect,
        2.5_f32,
        Stroke::new(1.0_f32, Color32::from_rgb(32, 46, 68)),
        StrokeKind::Inside,
    );

    let now = ui.input(|i| i.time);
    let inner = rect.shrink2(Vec2::new(3.0_f32, 4.0_f32));
    let footer_h = 16.0_f32;
    let meter_top = inner.top() + 2.0_f32;
    let meter_bot = (inner.bottom() - footer_h).max(meter_top + 40.0_f32);
    let meter_h = meter_bot - meter_top;

    // Left scale column + 3 meter bars (M/C, L, R)
    let scale_w = (inner.width() * 0.36_f32).clamp(16.0_f32, 24.0_f32);
    let bars_x = inner.left() + scale_w + 2.0_f32;
    let bars_w = (inner.width() - scale_w - 2.0_f32).max(18.0_f32);
    let bar_gap = 2.5_f32;
    let bar_w = ((bars_w - bar_gap * 2.0_f32) / 3.0_f32).max(4.5_f32);

    // dB scale ticks (CLIP down to -57 dB matching real X32 TFT)
    let ticks: [(f32, &str); 13] = [
        (0.0_f32, "CLIP"),
        (-1.0_f32, "-1"),
        (-3.0_f32, "-3"),
        (-6.0_f32, "-6"),
        (-10.0_f32, "-10"),
        (-15.0_f32, "-15"),
        (-21.0_f32, "-21"),
        (-27.0_f32, "-27"),
        (-33.0_f32, "-33"),
        (-39.0_f32, "-39"),
        (-45.0_f32, "-45"),
        (-51.0_f32, "-51"),
        (-57.0_f32, "-57"),
    ];
    for (db_mark, lbl) in ticks {
        let norm = ((db_mark + 60.0_f32) / 60.0_f32).clamp(0.0_f32, 1.0_f32);
        let y = meter_bot - norm * meter_h;
        p.text(
            Pos2::new(inner.left() + scale_w, y),
            Align2::RIGHT_CENTER,
            lbl,
            FontId::monospace(6.5_f32),
            if db_mark >= -0.5_f32 {
                Color32::from_rgb(240, 80, 75)
            } else {
                Color32::from_rgb(160, 178, 200)
            },
        );
    }

    let bars: [(&str, f32); 3] = [("mc", mc_db), ("l", main_l_db), ("r", main_r_db)];
    let segments = 22usize;
    let seg_gap = 1.3_f32;
    let seg_h = ((meter_h - seg_gap * (segments as f32 + 1.0_f32)) / segments as f32).max(1.5_f32);

    for (idx, (tag, db)) in bars.iter().enumerate() {
        let bx = bars_x + idx as f32 * (bar_w + bar_gap);
        let bar_rect = Rect::from_min_max(Pos2::new(bx, meter_top), Pos2::new(bx + bar_w, meter_bot));
        p.rect_filled(bar_rect, 1.0_f32, Color32::from_rgb(14, 18, 24));

        let peak_db = update_peak_hold(ui, ("tft_bridge_pk", idx as u32, rect.top().to_bits()), *db, now);
        let _ = tag;
        let norm = ((*db + 60.0_f32) / 60.0_f32).clamp(0.0_f32, 1.0_f32);
        let lit_count = (norm * segments as f32).round() as usize;
        let peak_norm = ((peak_db + 60.0_f32) / 60.0_f32).clamp(0.0_f32, 1.0_f32);
        let peak_idx = if peak_db > -58.0_f32 {
            Some(((peak_norm * segments as f32).round() as usize).clamp(1, segments) - 1)
        } else {
            None
        };

        for s in 0..segments {
            let y_bot = meter_bot - seg_gap - (s as f32) * (seg_h + seg_gap);
            let sr = Rect::from_min_max(
                Pos2::new(bx + 0.8_f32, y_bot - seg_h),
                Pos2::new(bx + bar_w - 0.8_f32, y_bot),
            );
            let lit = s < lit_count || peak_idx == Some(s);
            let col = if s >= 19 {
                if lit {
                    Color32::from_rgb(245, 58, 52)
                } else {
                    Color32::from_rgb(48, 20, 22)
                }
            } else if s >= 14 {
                if lit {
                    Color32::from_rgb(248, 186, 44)
                } else {
                    Color32::from_rgb(50, 38, 16)
                }
            } else if lit {
                Color32::from_rgb(56, 224, 102)
            } else {
                Color32::from_rgb(18, 42, 26)
            };
            p.rect_filled(sr, 0.8_f32, col);
        }
    }

    // Footer labels: M/C (or SOLO) | L | R
    let mc_x = bars_x + bar_w * 0.5_f32;
    let l_x = bars_x + (bar_w + bar_gap) + bar_w * 0.5_f32;
    let r_x = bars_x + 2.0_f32 * (bar_w + bar_gap) + bar_w * 0.5_f32;
    let lbl_y = meter_bot + 8.0_f32;

    if solo_active {
        let solo_badge = Rect::from_center_size(
            Pos2::new(inner.left() + scale_w * 0.55_f32, lbl_y),
            Vec2::new(scale_w.max(22.0_f32), 11.0_f32),
        );
        p.rect_filled(solo_badge, 2.0_f32, Color32::from_rgb(248, 205, 54));
        p.text(
            solo_badge.center(),
            Align2::CENTER_CENTER,
            "SOLO",
            FontId::monospace(6.5_f32),
            Color32::from_rgb(16, 18, 22),
        );
    } else {
        p.text(
            Pos2::new(mc_x, lbl_y),
            Align2::CENTER_CENTER,
            "M/C",
            FontId::monospace(7.0_f32),
            Color32::from_rgb(185, 198, 214),
        );
    }
    p.text(
        Pos2::new(l_x, lbl_y),
        Align2::CENTER_CENTER,
        "L",
        FontId::monospace(8.0_f32),
        Color32::from_rgb(220, 232, 245),
    );
    p.text(
        Pos2::new(r_x, lbl_y),
        Align2::CENTER_CENTER,
        "R",
        FontId::monospace(8.0_f32),
        Color32::from_rgb(220, 232, 245),
    );
}
