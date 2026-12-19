use std::f32::consts::PI;

use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, Vec2};
use x32_core::{EqBand, EqMode, FxSlot, FxType};
use x32_dsp::{Biquad, SAMPLE_RATE};

use crate::views::fx_help::{fx_overview_tooltip, fx_param_tooltip};
use crate::views::fx_hw_widgets::{
    draw_brushed_metal_plate, draw_jewel_led, draw_knob_hud, draw_phillips_screw, draw_rack_handle,
    draw_v_gradient, draw_vintage_vu_meter, hw_3pos_slide_switch_at, hw_7seg_display_at,
    hw_bakelite_knob_at, hw_chicken_head_switch_at, hw_colored_tick_knob_at,
    hw_dot_black_knob_at, hw_led_pushbutton_at, hw_metal_encoder_at, hw_rotary_toggle_at,
    hw_silver_dot_knob_at, hw_smooth_tick_knob_at, hw_square_illuminated_button_at,
    hw_toggle_switch_at, hw_trimmer_pot_at, hw_v_fader_at, norm_to_val, val_to_norm,
};

/// Draws subtle compact vertical stereo IN/OUT level bars inside a small corner cutout.
fn draw_corner_io_leds(p: &egui::Painter, rect: Rect, in_db: [f32; 2], out_db: [f32; 2]) {
    p.rect_filled(rect, 2.0_f32, Color32::from_rgba_unmultiplied(10, 12, 16, 210));
    p.rect_stroke(
        rect,
        2.0_f32,
        Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 40)),
        StrokeKind::Inside,
    );
    let bar_top = rect.top() + 3.0_f32;
    let bar_bot = rect.bottom() - 3.0_f32;
    let bars = [
        (in_db[0], Color32::from_rgb(80, 225, 130)),
        (in_db[1], Color32::from_rgb(80, 225, 130)),
        (out_db[0], Color32::from_rgb(85, 195, 250)),
        (out_db[1], Color32::from_rgb(85, 195, 250)),
    ];
    let bw = ((rect.width() - 8.0_f32) / 4.0_f32).max(2.0_f32);
    for (i, (db, col)) in bars.iter().enumerate() {
        let x0 = rect.left() + 3.0_f32 + i as f32 * (bw + 0.7_f32);
        let br = Rect::from_min_max(Pos2::new(x0, bar_top), Pos2::new(x0 + bw, bar_bot));
        p.rect_filled(br, 0.5_f32, Color32::from_rgb(20, 24, 30));
        let norm = ((*db + 60.0_f32) / 60.0_f32).clamp(0.0_f32, 1.0_f32);
        if norm > 0.02_f32 {
            let fh = br.height() * norm;
            let c = if *db > -3.0_f32 {
                Color32::from_rgb(245, 70, 70)
            } else if *db > -12.0_f32 {
                Color32::from_rgb(245, 195, 50)
            } else {
                *col
            };
            p.rect_filled(
                Rect::from_min_max(Pos2::new(br.left(), br.bottom() - fh), br.max),
                0.5_f32,
                c,
            );
        }
    }
}

/// Renders bespoke 19" skeuomorphic hardware faceplates for iconic X32 rack units.
/// Returns `Some(changed)` if a bespoke faceplate was rendered, or `None` to fall back
/// to the upgraded standard rack chassis.
pub fn try_render_bespoke_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    gr_db: f32,
    band_gr: [f32; 5],
    avail_w: f32,
) -> Option<bool> {
    match slot.fx_type {
        FxType::LeisureComp => Some(render_leisure_comp_faceplate(ui, slot, in_db, out_db, gr_db, avail_w)),
        FxType::SoundMaxer => Some(render_sound_maxer_faceplate(ui, slot, in_db, out_db, avail_w)),
        FxType::StereoEnhancer => Some(render_stereo_enhancer_faceplate(ui, slot, in_db, out_db, avail_w)),
        FxType::GuitarAmp => Some(render_guitar_amp_faceplate(ui, slot, in_db, out_db, avail_w)),
        FxType::UltimoComp => Some(render_ultimo_1176_faceplate(ui, slot, in_db, out_db, gr_db, avail_w)),
        FxType::FairComp => Some(render_fair_670_faceplate(ui, slot, in_db, out_db, gr_db, avail_w)),
        FxType::XtecEq1 => Some(render_xtec_eq1_faceplate(ui, slot, in_db, out_db, avail_w)),
        FxType::XtecEq5 => Some(render_xtec_eq5_faceplate(ui, slot, in_db, out_db, avail_w)),
        FxType::SubOctaver => Some(render_sub_octaver_faceplate(ui, slot, in_db, out_db, avail_w)),
        FxType::VintageRoom => Some(render_vintage_room_faceplate(ui, slot, in_db, out_db, avail_w)),
        FxType::VintageReverb => Some(render_vintage_reverb_faceplate(ui, slot, in_db, out_db, avail_w)),
        FxType::Combinator => Some(render_combinator_faceplate(ui, slot, in_db, out_db, band_gr, avail_w)),
        FxType::WaveDesigner => Some(render_wave_designer_faceplate(ui, slot, in_db, out_db, avail_w)),
        FxType::TubeStage => Some(render_tube_stage_faceplate(ui, slot, in_db, out_db, avail_w)),
        FxType::PrecisionLimiter => Some(render_precision_limiter_faceplate(ui, slot, in_db, out_db, gr_db, avail_w)),
        _ => crate::views::fx_faceplates_ext::try_render_extended_faceplate(
            ui, slot, in_db, out_db, gr_db, avail_w,
        ),
    }
}

/// Teletronix LA-2A / Behringer X32 Leisure Compressor bespoke 19" faceplate.
fn render_leisure_comp_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    gr_db: f32,
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let w = avail_w.max(320.0_f32);
    let h = (w * 0.275_f32).clamp(168.0_f32, 224.0_f32);
    let (rect, _bg_resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());

    let ear_w = (w * 0.052_f32).clamp(20.0_f32, 34.0_f32);
    let face_rect = Rect::from_min_max(
        Pos2::new(rect.left() + ear_w, rect.top()),
        Pos2::new(rect.right() - ear_w, rect.bottom()),
    );
    let hinge_h = 9.0_f32;

    if ui.is_rect_visible(rect) {
        let p = ui.painter();

        // Outer rack ears (brushed medium-dark aluminum with vertical seam bevels)
        let ear_l = Rect::from_min_max(rect.min, Pos2::new(face_rect.left(), rect.bottom()));
        let ear_r = Rect::from_min_max(Pos2::new(face_rect.right(), rect.top()), rect.max);
        draw_brushed_metal_plate(
            p,
            ear_l,
            Color32::from_rgb(138, 142, 148),
            Color32::from_rgb(154, 158, 162),
            Color32::from_rgb(122, 126, 132),
            10,
            false,
        );
        draw_brushed_metal_plate(
            p,
            ear_r,
            Color32::from_rgb(138, 142, 148),
            Color32::from_rgb(154, 158, 162),
            Color32::from_rgb(122, 126, 132),
            10,
            false,
        );

        // Main weathered brushed-aluminum LA-2A chassis
        let plate_rect = Rect::from_min_max(
            face_rect.min,
            Pos2::new(face_rect.right(), face_rect.bottom() - hinge_h),
        );
        draw_brushed_metal_plate(
            p,
            plate_rect,
            Color32::from_rgb(162, 166, 170),
            Color32::from_rgb(184, 188, 190),
            Color32::from_rgb(150, 154, 158),
            11,
            true,
        );

        // Dark vertical rack-ear crease lines & bevel highlights
        p.line_segment(
            [Pos2::new(face_rect.left(), rect.top()), Pos2::new(face_rect.left(), rect.bottom())],
            Stroke::new(2.0_f32, Color32::from_rgb(48, 52, 56)),
        );
        p.line_segment(
            [Pos2::new(face_rect.left() + 1.5_f32, rect.top()), Pos2::new(face_rect.left() + 1.5_f32, rect.bottom())],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 95)),
        );
        p.line_segment(
            [Pos2::new(face_rect.right(), rect.top()), Pos2::new(face_rect.right(), rect.bottom())],
            Stroke::new(2.0_f32, Color32::from_rgb(48, 52, 56)),
        );
        p.line_segment(
            [Pos2::new(face_rect.right() - 1.5_f32, rect.top()), Pos2::new(face_rect.right() - 1.5_f32, rect.bottom())],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 95)),
        );

        // 4 Black Phillips rack-mounting screws on ears
        let screw_r = (ear_w * 0.28_f32).clamp(4.5_f32, 7.0_f32);
        for &fy in &[0.28_f32, 0.72_f32] {
            let y = rect.top() + h * fy;
            draw_phillips_screw(p, Pos2::new(ear_l.left() + ear_w * 0.36_f32, y), screw_r, true);
            draw_phillips_screw(p, Pos2::new(ear_r.right() - ear_w * 0.36_f32, y), screw_r, true);
        }

        // 6 Small silver Phillips faceplate screws (2 top corners + 4 along bottom)
        let small_sr = 4.2_f32;
        draw_phillips_screw(p, Pos2::new(face_rect.left() + 16.0_f32, face_rect.top() + 11.0_f32), small_sr, false);
        draw_phillips_screw(p, Pos2::new(face_rect.right() - 16.0_f32, face_rect.top() + 11.0_f32), small_sr, false);
        for &fx in &[0.032_f32, 0.345_f32, 0.655_f32, 0.968_f32] {
            draw_phillips_screw(
                p,
                Pos2::new(face_rect.left() + face_rect.width() * fx, plate_rect.bottom() - 8.5_f32),
                small_sr,
                false,
            );
        }

        // Iconic LA-2A segmented piano-hinge strip along bottom edge
        let hinge_rect = Rect::from_min_max(
            Pos2::new(face_rect.left() + 1.0_f32, plate_rect.bottom()),
            Pos2::new(face_rect.right() - 1.0_f32, face_rect.bottom()),
        );
        draw_v_gradient(
            p,
            hinge_rect,
            Color32::from_rgb(198, 202, 206),
            Color32::from_rgb(232, 236, 240),
            Color32::from_rgb(108, 112, 118),
            0.0_f32,
        );
        let seg_count = ((hinge_rect.width() / 24.0_f32).round() as usize).max(12);
        let seg_w = hinge_rect.width() / seg_count as f32;
        for s in 1..seg_count {
            let x = hinge_rect.left() + s as f32 * seg_w;
            p.line_segment(
                [Pos2::new(x, hinge_rect.top()), Pos2::new(x, hinge_rect.bottom())],
                Stroke::new(1.1_f32, Color32::from_rgb(76, 80, 86)),
            );
        }

        // Top-left iconic red "ELECTRONIC" + angled red underline + "LEISURE COMPRESSOR" + bold "A"
        let logo_x = face_rect.left() + face_rect.width() * 0.045_f32;
        let logo_y = face_rect.top() + h * 0.19_f32;
        let red_logo = Color32::from_rgb(198, 20, 18);
        let elec_sz = (h * 0.125_f32).clamp(15.0_f32, 24.0_f32);
        p.text(
            Pos2::new(logo_x, logo_y),
            Align2::LEFT_CENTER,
            "ELECTRONIC",
            FontId::proportional(elec_sz),
            red_logo,
        );
        let rule_y_bot = logo_y + elec_sz * 0.62_f32;
        let rule_y_top = logo_y - elec_sz * 0.42_f32;
        let rule_mid_x = logo_x + elec_sz * 5.35_f32;
        let rule_knee_x = rule_mid_x + 14.0_f32;
        let rule_end_x = (rule_knee_x + face_rect.width() * 0.135_f32).min(face_rect.center().x - face_rect.width() * 0.14_f32);
        p.add(Shape::line(
            vec![
                Pos2::new(logo_x, rule_y_bot),
                Pos2::new(rule_mid_x, rule_y_bot),
                Pos2::new(rule_knee_x, rule_y_top),
                Pos2::new(rule_end_x, rule_y_top),
            ],
            Stroke::new(2.2_f32, red_logo),
        ));
        p.text(
            Pos2::new(rule_knee_x + 3.0_f32, logo_y - 1.0_f32),
            Align2::LEFT_CENTER,
            "LEISURE COMPRESSOR",
            FontId::proportional((h * 0.052_f32).clamp(7.5_f32, 10.5_f32)),
            Color32::from_rgb(34, 36, 40),
        );
        p.text(
            Pos2::new(logo_x + 4.0_f32, rule_y_bot + h * 0.095_f32),
            Align2::LEFT_CENTER,
            "A",
            FontId::proportional((h * 0.13_f32).clamp(16.0_f32, 24.0_f32)),
            Color32::from_rgb(14, 16, 18),
        );

        // Center golden backlit VU meter
        let vu_w = (face_rect.width() * 0.24_f32).clamp(112.0_f32, 185.0_f32);
        let vu_h = (h * 0.46_f32).clamp(76.0_f32, 104.0_f32);
        let vu_rect = Rect::from_center_size(
            Pos2::new(face_rect.center().x, face_rect.top() + h * 0.40_f32),
            Vec2::new(vu_w, vu_h),
        );
        let disp_gr = if slot.fx_active { gr_db } else { 0.0_f32 };
        draw_vintage_vu_meter(p, vu_rect, disp_gr, true, true, "VU LEVEL INDICATOR", "ELECTRONIC");

        // Compact live I/O meter bar neatly tucked at bottom center under the VU meter
        let io_rect = Rect::from_center_size(
            Pos2::new(face_rect.center().x, plate_rect.bottom() - 22.0_f32),
            Vec2::new(34.0_f32, 24.0_f32),
        );
        draw_corner_io_leds(p, io_rect, in_db, out_db);

        // Outer chassis border
        p.rect_stroke(rect, 2.0_f32, Stroke::new(1.4_f32, Color32::from_rgb(20, 22, 26)), StrokeKind::Inside);
    }

    // --- Interactive Controls directly on the LA-2A Faceplate ---
    let fw = face_rect.width();
    let big_knob_r = (h * 0.142_f32).min(fw * 0.048_f32).clamp(18.0_f32, 30.0_f32);
    let small_knob_r = (big_knob_r * 0.78_f32).clamp(14.0_f32, 23.0_f32);
    let knob_y = face_rect.top() + h * 0.61_f32;
    let sw_y = face_rect.top() + h * 0.68_f32;

    // 1. ON Chrome Toggle Switch (left)
    let on_pos = Pos2::new(face_rect.left() + fw * 0.10_f32, sw_y);
    let on_bottom_lbl = if slot.fx_active { "" } else { "OFF" };
    let on_resp = hw_toggle_switch_at(
        ui,
        ("la2a_on", slot.index),
        on_pos,
        &mut slot.fx_active,
        "ON",
        on_bottom_lbl,
        true,
        "Aktiviert / umgeht (Bypass) den Leisure Compressor (LA-2A)",
    );
    if on_resp.changed() {
        changed = true;
    }

    // 2. GAIN Large Fluted Bakelite Knob (0..100 -> dyn_input_db -12..+24 dB)
    let gain_pos = Pos2::new(face_rect.left() + fw * 0.255_f32, knob_y);
    let mut gain_dial = ((slot.dyn_input_db + 12.0_f32) / 36.0_f32 * 100.0_f32).clamp(0.0_f32, 100.0_f32);
    const LA2A_SCALE: [&str; 11] = ["0", "10", "20", "30", "40", "50", "60", "70", "80", "90", "100"];
    let gain_resp = hw_bakelite_knob_at(
        ui,
        ("la2a_gain", slot.index),
        gain_pos,
        big_knob_r,
        &mut gain_dial,
        0.0_f32,
        100.0_f32,
        44.4_f32,
        false,
        &LA2A_SCALE,
        1,
        true,
        |v| format!("GAIN {:.0} ({:+.1} dB)", v, (v / 100.0_f32) * 36.0_f32 - 12.0_f32),
        fx_param_tooltip(FxType::LeisureComp, "GAIN"),
    );
    if gain_resp.changed() {
        slot.dyn_input_db = (gain_dial / 100.0_f32) * 36.0_f32 - 12.0_f32;
        changed = true;
    }
    ui.painter().text(
        Pos2::new(gain_pos.x, gain_pos.y + big_knob_r + 22.0_f32),
        Align2::CENTER_CENTER,
        "GAIN",
        FontId::proportional((h * 0.056_f32).clamp(8.5_f32, 11.0_f32)),
        Color32::from_rgb(22, 24, 28),
    );

    // 3. PEAK REDUCTION Large Fluted Bakelite Knob (0..100 -> dyn_threshold_db 0..-36 dB)
    let pr_pos = Pos2::new(face_rect.left() + fw * 0.74_f32, knob_y);
    let mut peak_red = (-slot.dyn_threshold_db / 36.0_f32 * 100.0_f32).clamp(0.0_f32, 100.0_f32);
    let pr_resp = hw_bakelite_knob_at(
        ui,
        ("la2a_peak_red", slot.index),
        pr_pos,
        big_knob_r,
        &mut peak_red,
        0.0_f32,
        100.0_f32,
        33.3_f32,
        false,
        &LA2A_SCALE,
        1,
        true,
        |v| format!("PEAK RED {:.0} (Thr {:.1} dB)", v, -(v / 100.0_f32) * 36.0_f32),
        fx_param_tooltip(FxType::LeisureComp, "PEAK RED"),
    );
    if pr_resp.changed() {
        slot.dyn_threshold_db = -(peak_red / 100.0_f32) * 36.0_f32;
        changed = true;
    }
    ui.painter().text(
        Pos2::new(pr_pos.x, pr_pos.y + big_knob_r + 22.0_f32),
        Align2::CENTER_CENTER,
        "PEAK REDUCTION",
        FontId::proportional((h * 0.056_f32).clamp(8.5_f32, 11.0_f32)),
        Color32::from_rgb(22, 24, 28),
    );

    // 4. OUTPUT GAIN Smaller Bakelite Knob (top-right, -18..+6 dB)
    let out_pos = Pos2::new(face_rect.left() + fw * 0.875_f32, face_rect.top() + h * 0.305_f32);
    const OUT_SCALE: [&str; 4] = ["-18", "-12", "0", "+6"];
    let mut out_db_val = slot.dyn_output_db.clamp(-18.0_f32, 6.0_f32);
    let out_resp = hw_bakelite_knob_at(
        ui,
        ("la2a_out_gain", slot.index),
        out_pos,
        small_knob_r,
        &mut out_db_val,
        -18.0_f32,
        6.0_f32,
        0.0_f32,
        false,
        &OUT_SCALE,
        2,
        true,
        |v| format!("OUT {:+.1} dB", v),
        fx_param_tooltip(FxType::LeisureComp, "OUTPUT"),
    );
    if out_resp.changed() {
        slot.dyn_output_db = out_db_val;
        changed = true;
    }
    ui.painter().text(
        Pos2::new(out_pos.x, out_pos.y - small_knob_r - 17.0_f32),
        Align2::CENTER_CENTER,
        "OUTPUT GAIN",
        FontId::proportional((h * 0.052_f32).clamp(8.0_f32, 10.2_f32)),
        Color32::from_rgb(22, 24, 28),
    );

    // 5. LIMIT / COMP Chrome Toggle Switch (bottom-right)
    let mode_pos = Pos2::new(face_rect.left() + fw * 0.915_f32, sw_y);
    let mut is_limit = slot.dyn_knee_or_bias >= 0.5_f32;
    let mode_resp = hw_toggle_switch_at(
        ui,
        ("la2a_limit_comp", slot.index),
        mode_pos,
        &mut is_limit,
        "LIMIT",
        "COMP",
        true,
        fx_param_tooltip(FxType::LeisureComp, "MODE_LIMIT"),
    );
    if mode_resp.changed() {
        slot.dyn_knee_or_bias = if is_limit { 1.0_f32 } else { 0.0_f32 };
        changed = true;
    }

    changed
}

/// Behringer X32 Sound Maxer (BBE Sonic Maximizer) bespoke 19" faceplate.
fn render_sound_maxer_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let w = avail_w.max(320.0_f32);
    let h = (w * 0.24_f32).clamp(154.0_f32, 198.0_f32);
    let (rect, _resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());

    let left_margin = (w * 0.105_f32).clamp(54.0_f32, 86.0_f32);
    let right_margin = (w * 0.075_f32).clamp(38.0_f32, 62.0_f32);
    let red_panel = Rect::from_min_max(
        Pos2::new(rect.left() + left_margin, rect.top() + h * 0.085_f32),
        Pos2::new(rect.right() - right_margin, rect.bottom() - h * 0.085_f32),
    );

    if ui.is_rect_visible(rect) {
        let p = ui.painter();

        // Full brushed-silver aluminum outer chassis
        draw_brushed_metal_plate(
            p,
            rect,
            Color32::from_rgb(174, 178, 184),
            Color32::from_rgb(216, 220, 226),
            Color32::from_rgb(164, 168, 174),
            12,
            false,
        );

        // 4 Black Phillips rack-mounting bolts at outer corners
        let sr = (h * 0.048_f32).clamp(5.0_f32, 8.0_f32);
        let sx_l = rect.left() + sr + 6.0_f32;
        let sx_r = rect.right() - sr - 6.0_f32;
        let sy_t = rect.top() + sr + 6.0_f32;
        let sy_b = rect.bottom() - sr - 6.0_f32;
        draw_phillips_screw(p, Pos2::new(sx_l, sy_t), sr, true);
        draw_phillips_screw(p, Pos2::new(sx_l, sy_b), sr, true);
        draw_phillips_screw(p, Pos2::new(sx_r, sy_t), sr, true);
        draw_phillips_screw(p, Pos2::new(sx_r, sy_b), sr, true);

        // Bold crimson "SOUND / MAXER" branding on left silver face
        let brand_x = rect.left() + left_margin * 0.54_f32;
        let brand_col = Color32::from_rgb(165, 16, 14);
        let brand_sz = (h * 0.085_f32).clamp(10.0_f32, 15.0_f32);
        p.text(
            Pos2::new(brand_x, rect.center().y - brand_sz * 0.62_f32),
            Align2::CENTER_CENTER,
            "SOUND",
            FontId::proportional(brand_sz),
            brand_col,
        );
        p.text(
            Pos2::new(brand_x, rect.center().y + brand_sz * 0.62_f32),
            Align2::CENTER_CENTER,
            "MAXER",
            FontId::proportional(brand_sz),
            brand_col,
        );

        // Compact live I/O meter bar on right silver margin
        let io_rect = Rect::from_center_size(
            Pos2::new(rect.right() - right_margin * 0.50_f32, rect.center().y),
            Vec2::new(22.0_f32, (h * 0.44_f32).clamp(54.0_f32, 80.0_f32)),
        );
        draw_corner_io_leds(p, io_rect, in_db, out_db);

        // Recessed deep crimson-red anodized inner panel
        let rr = 12.0_f32;
        // Outer metallic bevel highlight around recessed cutout
        p.rect_filled(red_panel.expand(1.5_f32), rr + 1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 125));
        p.rect_filled(red_panel, rr, Color32::from_rgb(138, 12, 10));
        // Subtle metallic vertical crimson sheen inside rounded panel
        let inner_grad = red_panel.shrink2(Vec2::new(6.0_f32, 3.0_f32));
        draw_v_gradient(
            p,
            inner_grad,
            Color32::from_rgb(122, 10, 8),
            Color32::from_rgb(154, 16, 12),
            Color32::from_rgb(112, 9, 8),
            rr * 0.5_f32,
        );
        p.rect_stroke(
            red_panel,
            rr,
            Stroke::new(2.0_f32, Color32::from_rgb(68, 8, 8)),
            StrokeKind::Inside,
        );

        // Channel A & B headers
        let ch_sz = (h * 0.11_f32).clamp(13.0_f32, 20.0_f32);
        let rw = red_panel.width();
        p.text(
            Pos2::new(red_panel.left() + rw * 0.045_f32, red_panel.top() + h * 0.11_f32),
            Align2::CENTER_CENTER,
            "A",
            FontId::proportional(ch_sz),
            Color32::from_rgb(248, 245, 242),
        );
        p.text(
            Pos2::new(red_panel.left() + rw * 0.545_f32, red_panel.top() + h * 0.11_f32),
            Align2::CENTER_CENTER,
            "B",
            FontId::proportional(ch_sz),
            Color32::from_rgb(248, 245, 242),
        );

        // Outer frame border
        p.rect_stroke(rect, 2.0_f32, Stroke::new(1.4_f32, Color32::from_rgb(24, 26, 30)), StrokeKind::Inside);
    }

    // --- Interactive Dual-Channel A & B Controls ---
    let rw = red_panel.width();
    let knob_r = (h * 0.145_f32).min(rw * 0.050_f32).clamp(16.0_f32, 28.0_f32);
    let knob_y = red_panel.center().y - h * 0.02_f32;
    let btn_y = red_panel.center().y + h * 0.08_f32;
    let led_dy = -h * 0.175_f32;

    // Channel A: IN pushbutton + Yellow LED
    let in_a_pos = Pos2::new(red_panel.left() + rw * 0.045_f32, btn_y);
    if hw_led_pushbutton_at(
        ui,
        ("maxer_in_a", slot.index),
        in_a_pos,
        led_dy,
        &mut slot.fx_active,
        Color32::from_rgb(255, 238, 35),
        "IN",
        fx_param_tooltip(FxType::SoundMaxer, "IN_A"),
    )
    .changed()
    {
        changed = true;
    }

    // Channel A Knobs: LO CONTOUR, PROCESS, GAIN
    let a_xs = [0.145_f32, 0.285_f32, 0.425_f32];
    if hw_silver_dot_knob_at(
        ui,
        ("maxer_lo_a", slot.index),
        Pos2::new(red_panel.left() + rw * a_xs[0], knob_y),
        knob_r,
        &mut slot.maxer_lo_a,
        0.0_f32,
        10.0_f32,
        2.5_f32,
        "0",
        "10",
        "LO CONTOUR",
        |v| format!("A LO {:.1}", v),
        fx_param_tooltip(FxType::SoundMaxer, "LO CONTOUR"),
    )
    .changed()
    {
        changed = true;
    }
    if hw_silver_dot_knob_at(
        ui,
        ("maxer_proc_a", slot.index),
        Pos2::new(red_panel.left() + rw * a_xs[1], knob_y),
        knob_r,
        &mut slot.maxer_proc_a,
        0.0_f32,
        10.0_f32,
        3.5_f32,
        "0",
        "10",
        "PROCESS",
        |v| format!("A PROC {:.1}", v),
        fx_param_tooltip(FxType::SoundMaxer, "PROCESS"),
    )
    .changed()
    {
        changed = true;
    }
    if hw_silver_dot_knob_at(
        ui,
        ("maxer_gain_a", slot.index),
        Pos2::new(red_panel.left() + rw * a_xs[2], knob_y),
        knob_r,
        &mut slot.maxer_gain_a,
        -12.0_f32,
        12.0_f32,
        0.0_f32,
        "-12",
        "+12",
        "GAIN",
        |v| format!("A GAIN {:+.1} dB", v),
        fx_param_tooltip(FxType::SoundMaxer, "GAIN"),
    )
    .changed()
    {
        changed = true;
    }

    // Channel B: IN pushbutton + Yellow LED
    let in_b_pos = Pos2::new(red_panel.left() + rw * 0.545_f32, btn_y);
    if hw_led_pushbutton_at(
        ui,
        ("maxer_in_b", slot.index),
        in_b_pos,
        led_dy,
        &mut slot.fx_active_b,
        Color32::from_rgb(255, 238, 35),
        "IN",
        fx_param_tooltip(FxType::SoundMaxer, "IN_B"),
    )
    .changed()
    {
        changed = true;
    }

    // Channel B Knobs: LO CONTOUR, PROCESS, GAIN
    let b_xs = [0.645_f32, 0.785_f32, 0.925_f32];
    if hw_silver_dot_knob_at(
        ui,
        ("maxer_lo_b", slot.index),
        Pos2::new(red_panel.left() + rw * b_xs[0], knob_y),
        knob_r,
        &mut slot.maxer_lo_b,
        0.0_f32,
        10.0_f32,
        2.5_f32,
        "0",
        "10",
        "LO CONTOUR",
        |v| format!("B LO {:.1}", v),
        fx_param_tooltip(FxType::SoundMaxer, "LO CONTOUR"),
    )
    .changed()
    {
        changed = true;
    }
    if hw_silver_dot_knob_at(
        ui,
        ("maxer_proc_b", slot.index),
        Pos2::new(red_panel.left() + rw * b_xs[1], knob_y),
        knob_r,
        &mut slot.maxer_proc_b,
        0.0_f32,
        10.0_f32,
        3.5_f32,
        "0",
        "10",
        "PROCESS",
        |v| format!("B PROC {:.1}", v),
        fx_param_tooltip(FxType::SoundMaxer, "PROCESS"),
    )
    .changed()
    {
        changed = true;
    }
    if hw_silver_dot_knob_at(
        ui,
        ("maxer_gain_b", slot.index),
        Pos2::new(red_panel.left() + rw * b_xs[2], knob_y),
        knob_r,
        &mut slot.maxer_gain_b,
        -12.0_f32,
        12.0_f32,
        0.0_f32,
        "-12",
        "+12",
        "GAIN",
        |v| format!("B GAIN {:+.1} dB", v),
        fx_param_tooltip(FxType::SoundMaxer, "GAIN"),
    )
    .changed()
    {
        changed = true;
    }

    changed
}

/// UREI 1176LN Blackface / Behringer X32 Ultimo Compressor bespoke 19" faceplate.
fn render_ultimo_1176_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    gr_db: f32,
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let w = avail_w.max(320.0_f32);
    let h = (w * 0.27_f32).clamp(168.0_f32, 218.0_f32);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());

    let ear_w = (w * 0.048_f32).clamp(18.0_f32, 30.0_f32);
    let face_rect = Rect::from_min_max(
        Pos2::new(rect.left() + ear_w, rect.top()),
        Pos2::new(rect.right() - ear_w, rect.bottom()),
    );
    let trim_h = 18.0_f32;

    if ui.is_rect_visible(rect) {
        let p = ui.painter();

        // Dark anodized rack ears + matte-black brushed steel main faceplate
        draw_brushed_metal_plate(
            p,
            rect,
            Color32::from_rgb(20, 22, 26),
            Color32::from_rgb(30, 32, 38),
            Color32::from_rgb(16, 18, 22),
            8,
            false,
        );

        // Iconic brushed-silver aluminum top strip of the 1176LN
        let top_trim = Rect::from_min_max(
            Pos2::new(face_rect.left(), face_rect.top() + 3.0_f32),
            Pos2::new(face_rect.right(), face_rect.top() + 3.0_f32 + trim_h),
        );
        draw_brushed_metal_plate(
            p,
            top_trim,
            Color32::from_rgb(198, 204, 212),
            Color32::from_rgb(225, 230, 236),
            Color32::from_rgb(172, 178, 186),
            10,
            false,
        );
        p.text(
            Pos2::new(top_trim.left() + 12.0_f32, top_trim.center().y),
            Align2::LEFT_CENTER,
            "ULTIMO COMPRESSOR",
            FontId::proportional(11.5_f32),
            Color32::from_rgb(20, 22, 26),
        );
        p.text(
            Pos2::new(top_trim.right() - 12.0_f32, top_trim.center().y),
            Align2::RIGHT_CENTER,
            "1176LN CLASS-A FET LIMITER",
            FontId::monospace(8.5_f32),
            Color32::from_rgb(160, 32, 26),
        );

        // Subtle brushed-silver horizontal divider rules on blackface
        p.line_segment(
            [Pos2::new(face_rect.left(), face_rect.bottom() - 5.0_f32), Pos2::new(face_rect.right(), face_rect.bottom() - 5.0_f32)],
            Stroke::new(2.0_f32, Color32::from_rgb(168, 174, 182)),
        );

        // 4 Silver rack screws on dark ears
        let sr = (ear_w * 0.28_f32).clamp(4.0_f32, 6.5_f32);
        for &fy in &[0.24_f32, 0.76_f32] {
            draw_phillips_screw(p, Pos2::new(rect.left() + ear_w * 0.5_f32, rect.top() + h * fy), sr, false);
            draw_phillips_screw(p, Pos2::new(rect.right() - ear_w * 0.5_f32, rect.top() + h * fy), sr, false);
        }

        // Right-hand classic warm backlit VU meter
        let vu_w = (face_rect.width() * 0.22_f32).clamp(104.0_f32, 168.0_f32);
        let vu_h = (h * 0.48_f32).clamp(76.0_f32, 102.0_f32);
        let vu_rect = Rect::from_center_size(
            Pos2::new(face_rect.right() - vu_w * 0.56_f32 - 8.0_f32, face_rect.top() + trim_h + (h - trim_h) * 0.45_f32),
            Vec2::new(vu_w, vu_h),
        );
        let disp_gr = if slot.fx_active { gr_db } else { 0.0_f32 };
        draw_vintage_vu_meter(p, vu_rect, disp_gr, true, true, "GAIN REDUCTION", "1176LN");

        // Compact I/O bar below VU
        let io_rect = Rect::from_center_size(
            Pos2::new(vu_rect.center().x, face_rect.bottom() - 21.0_f32),
            Vec2::new(34.0_f32, 22.0_f32),
        );
        draw_corner_io_leds(p, io_rect, in_db, out_db);

        p.rect_stroke(rect, 2.0_f32, Stroke::new(1.4_f32, Color32::from_rgb(12, 14, 18)), StrokeKind::Inside);
    }

    // --- Interactive Controls ---
    let fw = face_rect.width();
    let body_top = face_rect.top() + trim_h + 6.0_f32;
    let body_h = face_rect.bottom() - body_top - 8.0_f32;
    let big_r = (body_h * 0.20_f32).clamp(19.0_f32, 28.0_f32);
    let sm_r = (body_h * 0.145_f32).clamp(14.0_f32, 21.0_f32);

    // ON toggle switch + red jewel pilot lamp
    let on_pos = Pos2::new(face_rect.left() + fw * 0.055_f32, body_top + body_h * 0.62_f32);
    draw_jewel_led(
        ui.painter(),
        Pos2::new(on_pos.x, body_top + body_h * 0.22_f32),
        4.5_f32,
        Color32::from_rgb(250, 75, 45),
        slot.fx_active,
    );
    if hw_toggle_switch_at(
        ui,
        ("u1176_on", slot.index),
        on_pos,
        &mut slot.fx_active,
        "ON",
        "OFF",
        false,
        "Aktiviert / umgeht den Ultimo Compressor (1176LN)",
    )
    .changed()
    {
        changed = true;
    }

    // Large INPUT & OUTPUT Bakelite knobs
    const IN_SCALE: [&str; 5] = ["-12", "-3", "+6", "+15", "+24"];
    const OUT_SCALE: [&str; 5] = ["-12", "-4", "+3", "+10", "+18"];
    const AR_SCALE: [&str; 7] = ["1", "2", "3", "4", "5", "6", "7"];
    let in_pos = Pos2::new(face_rect.left() + fw * 0.185_f32, body_top + body_h * 0.48_f32);
    if hw_bakelite_knob_at(
        ui,
        ("u1176_in", slot.index),
        in_pos,
        big_r,
        &mut slot.dyn_input_db,
        -12.0_f32,
        24.0_f32,
        0.0_f32,
        false,
        &IN_SCALE,
        1,
        false,
        |v| format!("IN {:+.1} dB", v),
        fx_param_tooltip(FxType::UltimoComp, "INPUT"),
    )
    .changed()
    {
        changed = true;
    }
    ui.painter().text(
        Pos2::new(in_pos.x, in_pos.y + big_r + 22.0_f32),
        Align2::CENTER_CENTER,
        "INPUT",
        FontId::proportional(9.5_f32),
        Color32::from_rgb(232, 236, 242),
    );

    let out_pos = Pos2::new(face_rect.left() + fw * 0.345_f32, body_top + body_h * 0.48_f32);
    if hw_bakelite_knob_at(
        ui,
        ("u1176_out", slot.index),
        out_pos,
        big_r,
        &mut slot.dyn_output_db,
        -12.0_f32,
        18.0_f32,
        0.0_f32,
        false,
        &OUT_SCALE,
        1,
        false,
        |v| format!("OUT {:+.1} dB", v),
        fx_param_tooltip(FxType::UltimoComp, "OUTPUT"),
    )
    .changed()
    {
        changed = true;
    }
    ui.painter().text(
        Pos2::new(out_pos.x, out_pos.y + big_r + 22.0_f32),
        Align2::CENTER_CENTER,
        "OUTPUT",
        FontId::proportional(9.5_f32),
        Color32::from_rgb(232, 236, 242),
    );

    // ATTACK & RELEASE knobs (middle column, stacked or side-by-side)
    let att_pos = Pos2::new(face_rect.left() + fw * 0.49_f32, body_top + body_h * 0.27_f32);
    let mut att_17 = 1.0_f32 + slot.dyn_attack.clamp(0.0_f32, 1.0_f32) * 6.0_f32;
    if hw_bakelite_knob_at(
        ui,
        ("u1176_att", slot.index),
        att_pos,
        sm_r,
        &mut att_17,
        1.0_f32,
        7.0_f32,
        4.0_f32,
        false,
        &AR_SCALE,
        0,
        false,
        |v| format!("ATTACK {:.1} (1=slow, 7=fast)", v),
        fx_param_tooltip(FxType::UltimoComp, "ATTACK"),
    )
    .changed()
    {
        slot.dyn_attack = ((att_17 - 1.0_f32) / 6.0_f32).clamp(0.0_f32, 1.0_f32);
        changed = true;
    }
    ui.painter().text(
        Pos2::new(att_pos.x, att_pos.y + sm_r + 17.0_f32),
        Align2::CENTER_CENTER,
        "ATTACK",
        FontId::proportional(8.2_f32),
        Color32::from_rgb(210, 218, 228),
    );

    let rel_pos = Pos2::new(face_rect.left() + fw * 0.49_f32, body_top + body_h * 0.74_f32);
    let mut rel_17 = 1.0_f32 + slot.dyn_release.clamp(0.0_f32, 1.0_f32) * 6.0_f32;
    if hw_bakelite_knob_at(
        ui,
        ("u1176_rel", slot.index),
        rel_pos,
        sm_r,
        &mut rel_17,
        1.0_f32,
        7.0_f32,
        4.0_f32,
        false,
        &AR_SCALE,
        0,
        false,
        |v| format!("RELEASE {:.1} (1=slow, 7=fast)", v),
        fx_param_tooltip(FxType::UltimoComp, "RELEASE"),
    )
    .changed()
    {
        slot.dyn_release = ((rel_17 - 1.0_f32) / 6.0_f32).clamp(0.0_f32, 1.0_f32);
        changed = true;
    }
    ui.painter().text(
        Pos2::new(rel_pos.x, rel_pos.y + sm_r + 17.0_f32),
        Align2::CENTER_CENTER,
        "RELEASE",
        FontId::proportional(8.2_f32),
        Color32::from_rgb(210, 218, 228),
    );

    // Classic vertical column of 5 interlocking 1176 RATIO pushbuttons (4, 8, 12, 20, ALL)
    let ratio_x = face_rect.left() + fw * 0.635_f32;
    let btn_w = (fw * 0.088_f32).clamp(38.0_f32, 56.0_f32);
    let btn_h = ((body_h - 24.0_f32) / 5.0_f32).clamp(16.0_f32, 24.0_f32);
    ui.painter().text(
        Pos2::new(ratio_x, body_top + 6.0_f32),
        Align2::CENTER_CENTER,
        "RATIO",
        FontId::proportional(8.5_f32),
        Color32::from_rgb(225, 230, 238),
    );
    let ratios = [
        ("4:1", 4.0_f32, "RATIO_4"),
        ("8:1", 8.0_f32, "RATIO_8"),
        ("12:1", 12.0_f32, "RATIO_12"),
        ("20:1", 20.0_f32, "RATIO_20"),
        ("ALL", 100.0_f32, "RATIO_ALL"),
    ];
    for (idx, &(lbl, r_val, key)) in ratios.iter().enumerate() {
        let cy = body_top + 18.0_f32 + idx as f32 * (btn_h + 2.5_f32) + btn_h * 0.5_f32;
        let br = Rect::from_center_size(Pos2::new(ratio_x, cy), Vec2::new(btn_w, btn_h));
        let active = (slot.dyn_ratio - r_val).abs() < 1.5_f32;
        let resp = ui.interact(br, ui.make_persistent_id(("u1176_ratio", slot.index, idx)), Sense::click());
        if resp.clicked() {
            slot.dyn_ratio = r_val;
            changed = true;
        }
        let p = ui.painter();
        p.rect_filled(br, 2.0_f32, Color32::from_rgb(10, 12, 16));
        let cap = if active { br.shrink(1.8_f32) } else { br.shrink(0.8_f32) };
        let fill = if active {
            if r_val >= 50.0_f32 {
                Color32::from_rgb(225, 80, 45)
            } else {
                Color32::from_rgb(235, 175, 55)
            }
        } else {
            Color32::from_rgb(76, 80, 88)
        };
        p.rect_filled(cap, 1.5_f32, fill);
        p.rect_stroke(
            cap,
            1.5_f32,
            Stroke::new(0.9_f32, if resp.hovered() { Color32::WHITE } else { Color32::from_rgb(30, 34, 40) }),
            StrokeKind::Inside,
        );
        p.text(
            cap.center(),
            Align2::CENTER_CENTER,
            lbl,
            FontId::monospace(8.5_f32),
            if active { Color32::from_rgb(16, 16, 18) } else { Color32::from_rgb(235, 238, 244) },
        );
        resp.on_hover_text(fx_param_tooltip(FxType::UltimoComp, key));
    }

    changed
}

/// Fairchild 670 / Behringer X32 Stereo & M/S Fair Compressor bespoke dark-slate faceplate.
fn render_fair_670_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    gr_db: f32,
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let w = avail_w.max(320.0_f32);
    let h = (w * 0.275_f32).clamp(172.0_f32, 224.0_f32);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());

    let ear_w = (w * 0.042_f32).clamp(16.0_f32, 26.0_f32);
    let face_rect = Rect::from_min_max(
        Pos2::new(rect.left() + ear_w, rect.top()),
        Pos2::new(rect.right() - ear_w, rect.bottom()),
    );
    let ink = Color32::from_rgb(206, 214, 218);

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        // Deep dark slate/blue-charcoal brushed steel (clean hairlines, zero circles)
        draw_brushed_metal_plate(
            p,
            rect,
            Color32::from_rgb(30, 44, 50),
            Color32::from_rgb(42, 58, 64),
            Color32::from_rgb(24, 34, 38),
            8,
            true,
        );

        // 4 Black Phillips rack screws
        let sr = (ear_w * 0.30_f32).clamp(4.5_f32, 6.8_f32);
        for &fy in &[0.28_f32, 0.72_f32] {
            draw_phillips_screw(p, Pos2::new(rect.left() + ear_w * 0.5_f32, rect.top() + h * fy), sr, true);
            draw_phillips_screw(p, Pos2::new(rect.right() - ear_w * 0.5_f32, rect.top() + h * fy), sr, true);
        }

        // Optional "MIDDLE" top-left header when in M/S mode
        if slot.fair_ms_mode {
            p.text(
                Pos2::new(face_rect.left() + 14.0_f32, face_rect.top() + 16.0_f32),
                Align2::LEFT_CENTER,
                "MIDDLE",
                FontId::proportional((h * 0.082_f32).clamp(11.0_f32, 16.0_f32)),
                ink,
            );
        }

        // Left-center warm golden backlit VU meter (matches X32 Fair Compressor layout)
        let vu_w = (face_rect.width() * 0.215_f32).clamp(108.0_f32, 168.0_f32);
        let vu_h = (h * 0.50_f32).clamp(80.0_f32, 112.0_f32);
        let vu_rect = Rect::from_center_size(
            Pos2::new(face_rect.left() + face_rect.width() * 0.23_f32, face_rect.top() + h * 0.43_f32),
            Vec2::new(vu_w, vu_h),
        );
        draw_vintage_vu_meter(
            p,
            vu_rect,
            if slot.fx_active { gr_db } else { 0.0_f32 },
            true,
            true,
            "VU LEVEL INDICATOR",
            "ELECTRONIC",
        );

        // Compact I/O bar tucked far-right bottom
        let io_rect = Rect::from_min_max(
            Pos2::new(face_rect.right() - 32.0_f32, face_rect.bottom() - 30.0_f32),
            Pos2::new(face_rect.right() - 6.0_f32, face_rect.bottom() - 8.0_f32),
        );
        draw_corner_io_leds(p, io_rect, in_db, out_db);

        p.rect_stroke(rect, 2.0_f32, Stroke::new(1.4_f32, Color32::from_rgb(12, 16, 20)), StrokeKind::Inside);
    }

    // Bottom-left clickable STEREO / M/S FAIR COMPRESSOR nameplate
    let fw = face_rect.width();
    let badge_rect = Rect::from_min_max(
        Pos2::new(face_rect.left() + 8.0_f32, face_rect.bottom() - 32.0_f32),
        Pos2::new(face_rect.left() + fw * 0.38_f32, face_rect.bottom() - 6.0_f32),
    );
    let ms_resp = ui.interact(badge_rect, ui.make_persistent_id(("fair_ms_mode", slot.index)), Sense::click());
    if ms_resp.clicked() {
        slot.fair_ms_mode = !slot.fair_ms_mode;
        changed = true;
    }
    let badge_txt = if slot.fair_ms_mode {
        "M/S FAIR COMPRESSOR"
    } else {
        "STEREO FAIR COMPRESSOR"
    };
    ui.painter().text(
        Pos2::new(badge_rect.left() + 4.0_f32, badge_rect.center().y),
        Align2::LEFT_CENTER,
        badge_txt,
        FontId::proportional((h * 0.082_f32).clamp(10.5_f32, 16.0_f32)),
        if ms_resp.hovered() { Color32::WHITE } else { ink },
    );
    ms_resp.on_hover_text("Klick wechselt zwischen STEREO- und M/S-Modus (Mid/Side Fairchild 670)");

    // 1. Far-left ON chrome toggle switch
    let on_pos = Pos2::new(face_rect.left() + fw * 0.055_f32, face_rect.top() + h * 0.46_f32);
    if hw_toggle_switch_at(
        ui,
        ("fair_on", slot.index),
        on_pos,
        &mut slot.fx_active,
        "ON",
        "",
        false,
        "Aktiviert / umgeht den Fair Compressor (Fairchild 670)",
    )
    .changed()
    {
        changed = true;
    }

    let big_r = (h * 0.145_f32).min(fw * 0.052_f32).clamp(18.0_f32, 31.0_f32);
    let sm_r = (big_r * 0.72_f32).clamp(13.0_f32, 22.0_f32);
    let row_y = face_rect.top() + h * 0.46_f32;

    // 2. INPUT GAIN (+0.0 to -20.0 dB in 0.5 dB steps; scale printed 20..0 like real 670 attenuator)
    const FAIR_IN_SCALE: [&str; 11] = ["20", "18", "16", "14", "12", "10", "8", "6", "4", "2", "0"];
    let p_in = Pos2::new(face_rect.left() + fw * 0.465_f32, row_y);
    let mut in_db_val = slot.dyn_input_db.clamp(-20.0_f32, 0.0_f32);
    if hw_bakelite_knob_at(
        ui,
        ("fair_in", slot.index),
        p_in,
        big_r,
        &mut in_db_val,
        -20.0_f32,
        0.0_f32,
        0.0_f32,
        false,
        &FAIR_IN_SCALE,
        0,
        false,
        |v| format!("IN {:+.1} dB", (v * 2.0_f32).round() * 0.5_f32),
        fx_param_tooltip(FxType::FairComp, "INPUT"),
    )
    .changed()
    {
        slot.dyn_input_db = ((in_db_val * 2.0_f32).round() * 0.5_f32).clamp(-20.0_f32, 0.0_f32);
        changed = true;
    }
    ui.painter().text(
        Pos2::new(p_in.x, p_in.y - big_r - 22.0_f32),
        Align2::CENTER_CENTER,
        "INPUT GAIN",
        FontId::proportional((h * 0.056_f32).clamp(8.5_f32, 11.0_f32)),
        ink,
    );

    // 3. THRESHOLD (0.0 .. 10.0 in 0.1 steps -> maps to dyn_threshold_db 0.0..-36.0 dB)
    const FAIR_THR_SCALE: [&str; 11] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"];
    let p_thr = Pos2::new(face_rect.left() + fw * 0.645_f32, row_y);
    let mut thr_10 = (-slot.dyn_threshold_db / 3.6_f32).clamp(0.0_f32, 10.0_f32);
    if hw_bakelite_knob_at(
        ui,
        ("fair_thr", slot.index),
        p_thr,
        big_r,
        &mut thr_10,
        0.0_f32,
        10.0_f32,
        3.0_f32,
        false,
        &FAIR_THR_SCALE,
        0,
        false,
        |v| format!("THRESH {:.1}", (v * 10.0_f32).round() * 0.1_f32),
        fx_param_tooltip(FxType::FairComp, "THRESH"),
    )
    .changed()
    {
        let snapped = (thr_10 * 10.0_f32).round() * 0.1_f32;
        slot.dyn_threshold_db = -(snapped * 3.6_f32).clamp(0.0_f32, 36.0_f32);
        changed = true;
    }
    ui.painter().text(
        Pos2::new(p_thr.x, p_thr.y - big_r - 22.0_f32),
        Align2::CENTER_CENTER,
        "THRESHOLD",
        FontId::proportional((h * 0.056_f32).clamp(8.5_f32, 11.0_f32)),
        ink,
    );

    // 4. TIME (discrete 1..6 chicken-head rotary switch)
    let p_time = Pos2::new(face_rect.left() + fw * 0.795_f32, row_y - h * 0.04_f32);
    let mut tc_idx = ((slot.dyn_release.clamp(0.0_f32, 1.0_f32) * 5.0_f32).round() as usize).min(5);
    if hw_chicken_head_switch_at(
        ui,
        ("fair_time", slot.index),
        p_time,
        sm_r * 0.92_f32,
        &mut tc_idx,
        &["1", "2", "3", "4", "5", "6"],
        -0.95_f32 * PI,
        0.90_f32 * PI,
        ink,
        fx_param_tooltip(FxType::FairComp, "TIME CONST"),
    )
    .changed()
    {
        slot.dyn_release = tc_idx as f32 / 5.0_f32;
        changed = true;
    }
    ui.painter().text(
        Pos2::new(p_time.x, p_thr.y - big_r - 22.0_f32),
        Align2::CENTER_CENTER,
        "TIME",
        FontId::proportional((h * 0.056_f32).clamp(8.5_f32, 11.0_f32)),
        ink,
    );

    // 5. OUTPUT GAIN (-18 .. +6 dB in 0.5 dB steps)
    const FAIR_OUT_SCALE: [&str; 7] = ["-18", "-14", "-10", "-6", "-2", "+2", "+6"];
    let p_out = Pos2::new(face_rect.left() + fw * 0.915_f32, row_y - h * 0.03_f32);
    let mut out_val = slot.dyn_output_db.clamp(-18.0_f32, 6.0_f32);
    if hw_bakelite_knob_at(
        ui,
        ("fair_out", slot.index),
        p_out,
        sm_r,
        &mut out_val,
        -18.0_f32,
        6.0_f32,
        0.0_f32,
        false,
        &FAIR_OUT_SCALE,
        0,
        false,
        |v| format!("OUT {:+.1} dB", (v * 2.0_f32).round() * 0.5_f32),
        fx_param_tooltip(FxType::FairComp, "OUTPUT"),
    )
    .changed()
    {
        slot.dyn_output_db = ((out_val * 2.0_f32).round() * 0.5_f32).clamp(-18.0_f32, 6.0_f32);
        changed = true;
    }
    ui.painter().text(
        Pos2::new(p_out.x, p_out.y - sm_r - 26.0_f32),
        Align2::CENTER_CENTER,
        "OUTPUT",
        FontId::proportional((h * 0.050_f32).clamp(7.8_f32, 10.0_f32)),
        ink,
    );
    ui.painter().text(
        Pos2::new(p_out.x, p_out.y - sm_r - 16.0_f32),
        Align2::CENTER_CENTER,
        "GAIN",
        FontId::proportional((h * 0.050_f32).clamp(7.8_f32, 10.0_f32)),
        ink,
    );

    // 6. Recessed silver screwdriver trimmer pots: BIAS (0..100%, step 5) & BALANCE (0..100%, step 5)
    let trim_y = face_rect.bottom() - 26.0_f32;
    let trim_r = (h * 0.038_f32).clamp(6.0_f32, 8.5_f32);
    if hw_trimmer_pot_at(
        ui,
        ("fair_bias_trim", slot.index),
        Pos2::new(face_rect.left() + fw * 0.555_f32, trim_y),
        trim_r,
        &mut slot.fair_bias_pct,
        0.0_f32,
        100.0_f32,
        50.0_f32,
        5.0_f32,
        "BIAS",
        |v| format!("BIAS {:.0}%", v),
        fx_param_tooltip(FxType::FairComp, "BIAS"),
    )
    .changed()
    {
        changed = true;
    }
    if hw_trimmer_pot_at(
        ui,
        ("fair_bal_trim", slot.index),
        Pos2::new(face_rect.left() + fw * 0.735_f32, trim_y),
        trim_r,
        &mut slot.fair_balance_pct,
        0.0_f32,
        100.0_f32,
        50.0_f32,
        5.0_f32,
        "BALANCE",
        |v| format!("BALANCE {:.0}%", v),
        fx_param_tooltip(FxType::FairComp, "BALANCE"),
    )
    .changed()
    {
        changed = true;
    }

    changed
}

/// Pultec MEQ-5 / Behringer X32 XTEC-EQ5 exact 1:1 petrol-blue faceplate (with chicken-head switches & TRANSF).
fn render_xtec_eq5_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let t = FxType::XtecEq5;
    let w = avail_w.max(320.0_f32);
    let h = (w * 0.285_f32).clamp(176.0_f32, 226.0_f32);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());

    let ear_w = (w * 0.036_f32).clamp(14.0_f32, 24.0_f32);
    let face_rect = Rect::from_min_max(
        Pos2::new(rect.left() + ear_w, rect.top()),
        Pos2::new(rect.right() - ear_w, rect.bottom()),
    );
    let ink = Color32::from_rgb(208, 226, 234);

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        // Authentic XTEC-EQ5 brushed petrol/teal-blue steel (zero circles!)
        draw_brushed_metal_plate(
            p,
            rect,
            Color32::from_rgb(36, 98, 120),
            Color32::from_rgb(46, 114, 136),
            Color32::from_rgb(26, 78, 98),
            9,
            true,
        );

        // 4 Black Phillips rack bolts
        let sr = (ear_w * 0.32_f32).clamp(4.5_f32, 6.5_f32);
        for &fy in &[0.28_f32, 0.72_f32] {
            draw_phillips_screw(p, Pos2::new(rect.left() + ear_w * 0.5_f32, rect.top() + h * fy), sr, true);
            draw_phillips_screw(p, Pos2::new(rect.right() - ear_w * 0.5_f32, rect.top() + h * fy), sr, true);
        }

        // Top-left "A" & Top-right "XTEC EQ5 / MIDRANGE EQUALIZER / MUSIC GROUP RESEARCH UK"
        p.text(
            Pos2::new(face_rect.left() + 8.0_f32, face_rect.top() + 18.0_f32),
            Align2::LEFT_CENTER,
            "A",
            FontId::proportional((h * 0.11_f32).clamp(14.0_f32, 22.0_f32)),
            Color32::from_rgb(228, 238, 244),
        );
        p.text(
            Pos2::new(face_rect.right() - 10.0_f32, face_rect.top() + 14.0_f32),
            Align2::RIGHT_CENTER,
            "XTEC EQ5",
            FontId::proportional((h * 0.068_f32).clamp(9.5_f32, 13.0_f32)),
            Color32::WHITE,
        );
        p.text(
            Pos2::new(face_rect.right() - 10.0_f32, face_rect.top() + 26.0_f32),
            Align2::RIGHT_CENTER,
            "MIDRANGE EQUALIZER",
            FontId::proportional((h * 0.048_f32).clamp(7.5_f32, 9.5_f32)),
            ink,
        );
        p.text(
            Pos2::new(face_rect.right() - 10.0_f32, face_rect.top() + 36.0_f32),
            Align2::RIGHT_CENTER,
            "MUSIC GROUP RESEARCH UK",
            FontId::proportional((h * 0.042_f32).clamp(6.8_f32, 8.5_f32)),
            Color32::from_rgb(172, 204, 218),
        );

        // Compact live I/O meter bar tucked middle-right
        let io_rect = Rect::from_min_max(
            Pos2::new(face_rect.right() - 36.0_f32, face_rect.top() + 50.0_f32),
            Pos2::new(face_rect.right() - 10.0_f32, face_rect.top() + 86.0_f32),
        );
        draw_corner_io_leds(p, io_rect, in_db, out_db);

        p.rect_stroke(rect, 2.0_f32, Stroke::new(1.4_f32, Color32::from_rgb(14, 26, 34)), StrokeKind::Inside);
    }

    let fw = face_rect.width();
    let kr = (h * 0.115_f32).min(fw * 0.040_f32).clamp(15.0_f32, 23.0_f32);
    let top_y = face_rect.top() + h * 0.25_f32;
    let bot_y = face_rect.top() + h * 0.72_f32;

    // Top-left: GAIN (-12..+12 dB, 0.5 dB step)
    let gain_pos = Pos2::new(face_rect.left() + fw * 0.135_f32, top_y);
    let mut g_val = slot.xtec_gain_db.clamp(-12.0_f32, 12.0_f32);
    if hw_bakelite_knob_at(
        ui,
        ("eq5_gain", slot.index),
        gain_pos,
        kr,
        &mut g_val,
        -12.0_f32,
        12.0_f32,
        0.0_f32,
        false,
        &["-12", "", "", "", "+12"],
        0,
        false,
        |v| format!("GAIN {:+.1} dB", (v * 2.0_f32).round() * 0.5_f32),
        fx_param_tooltip(t, "GAIN"),
    )
    .changed()
    {
        slot.xtec_gain_db = ((g_val * 2.0_f32).round() * 0.5_f32).clamp(-12.0_f32, 12.0_f32);
        changed = true;
    }
    ui.painter().text(Pos2::new(gain_pos.x, gain_pos.y + kr + 20.0_f32), Align2::CENTER_CENTER, "GAIN", FontId::proportional(9.0_f32), ink);

    // Bottom-left: Large glowing red jewel lamp + Chrome IN toggle switch
    draw_jewel_led(
        ui.painter(),
        Pos2::new(face_rect.left() + fw * 0.12_f32, bot_y + 2.0_f32),
        8.5_f32,
        Color32::from_rgb(255, 55, 38),
        slot.fx_active,
    );
    if hw_toggle_switch_at(
        ui,
        ("eq5_in_sw", slot.index),
        Pos2::new(face_rect.left() + fw * 0.21_f32, bot_y + 2.0_f32),
        &mut slot.fx_active,
        "IN",
        "",
        false,
        "Aktiviert / umgeht (Bypass) den XTEC-EQ5",
    )
    .changed()
    {
        changed = true;
    }

    // Helper for drawing bell boost/cut curve glyph beneath frequency selectors
    let draw_eq_glyph = |p: &egui::Painter, cx: f32, cy: f32, is_cut: bool| {
        let mut pts = Vec::with_capacity(13);
        for i in 0..13 {
            let u = (i as f32 / 12.0_f32) * 2.0_f32 - 1.0_f32;
            let bump = (-u * u * 4.5_f32).exp() * 6.0_f32;
            let y = if is_cut { cy + bump - 2.0_f32 } else { cy - bump + 2.0_f32 };
            pts.push(Pos2::new(cx + u * 24.0_f32, y));
        }
        p.add(Shape::line(pts, Stroke::new(1.3_f32, ink)));
    };

    // 3 Top-Row Chicken-Head Discrete Frequency Selector Switches
    let cols = [0.345_f32, 0.505_f32, 0.665_f32];
    let sw_r = (kr * 0.88_f32).clamp(13.0_f32, 19.0_f32);

    // LO FREQ: 200, 300, 500, 700, 1000 Hz
    const LO_FREQS: [f32; 5] = [200.0, 300.0, 500.0, 700.0, 1000.0];
    const LO_LBLS: [&str; 5] = ["200", "300", "500", "700", "1000"];
    let mut lo_idx = LO_FREQS
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| ((**a - slot.rev_low_cut_hz).abs()).total_cmp(&((**b - slot.rev_low_cut_hz).abs())))
        .map(|(i, _)| i)
        .unwrap_or(1);
    let p_lf = Pos2::new(face_rect.left() + fw * cols[0], top_y + 4.0_f32);
    if hw_chicken_head_switch_at(
        ui, ("eq5_lf_sw", slot.index), p_lf, sw_r, &mut lo_idx, &LO_LBLS,
        -0.88_f32 * PI, 0.76_f32 * PI, ink, fx_param_tooltip(t, "LOW CUT"),
    ).changed() {
        slot.rev_low_cut_hz = LO_FREQS[lo_idx];
        changed = true;
    }
    draw_eq_glyph(ui.painter(), p_lf.x, p_lf.y + sw_r + 8.0_f32, false);
    ui.painter().text(Pos2::new(p_lf.x, p_lf.y + sw_r + 19.0_f32), Align2::CENTER_CENTER, "LO FREQ", FontId::proportional(8.8_f32), ink);

    // MID FREQ: 200, 300, 500, 700, 1k, 1.5k, 2k, 3k, 4k, 5k, 7k
    const MID_FREQS: [f32; 11] = [200.0, 300.0, 500.0, 700.0, 1000.0, 1500.0, 2000.0, 3000.0, 4000.0, 5000.0, 7000.0];
    const MID_LBLS: [&str; 11] = ["200", "300", "500", "700", "1", "1.5", "2", "3", "4", "5", "7"];
    let mut mid_idx = MID_FREQS
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| ((**a - slot.mod_tone_hz).abs()).total_cmp(&((**b - slot.mod_tone_hz).abs())))
        .map(|(i, _)| i)
        .unwrap_or(4);
    let p_mf = Pos2::new(face_rect.left() + fw * cols[1], top_y + 4.0_f32);
    if hw_chicken_head_switch_at(
        ui, ("eq5_mf_sw", slot.index), p_mf, sw_r, &mut mid_idx, &MID_LBLS,
        -1.22_f32 * PI, 1.44_f32 * PI, ink, fx_param_tooltip(t, "MID FREQ"),
    ).changed() {
        slot.mod_tone_hz = MID_FREQS[mid_idx];
        changed = true;
    }
    draw_eq_glyph(ui.painter(), p_mf.x, p_mf.y + sw_r + 8.0_f32, true);
    ui.painter().text(Pos2::new(p_mf.x, p_mf.y + sw_r + 19.0_f32), Align2::CENTER_CENTER, "MID FREQ", FontId::proportional(8.8_f32), ink);

    // HI FREQ: 1.5k, 2k, 3k, 4k, 5k
    const HI_FREQS: [f32; 5] = [1500.0, 2000.0, 3000.0, 4000.0, 5000.0];
    const HI_LBLS: [&str; 5] = ["1.5", "2", "3", "4", "5"];
    let mut hi_idx = HI_FREQS
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| ((**a - slot.rev_damp_hz).abs()).total_cmp(&((**b - slot.rev_damp_hz).abs())))
        .map(|(i, _)| i)
        .unwrap_or(2);
    let p_hf = Pos2::new(face_rect.left() + fw * cols[2], top_y + 4.0_f32);
    if hw_chicken_head_switch_at(
        ui, ("eq5_hf_sw", slot.index), p_hf, sw_r, &mut hi_idx, &HI_LBLS,
        -0.88_f32 * PI, 0.76_f32 * PI, ink, fx_param_tooltip(t, "HIGH FREQ"),
    ).changed() {
        slot.rev_damp_hz = HI_FREQS[hi_idx];
        changed = true;
    }
    draw_eq_glyph(ui.painter(), p_hf.x, p_hf.y + sw_r + 8.0_f32, false);
    ui.painter().text(Pos2::new(p_hf.x, p_hf.y + sw_r + 19.0_f32), Align2::CENTER_CENTER, "HI FREQ", FontId::proportional(8.8_f32), ink);

    // 3 Bottom-Row Bakelite Knobs (0.0..10.0 in 0.1 steps): LO BOOST, MID CUT, HI BOOST
    const DOTS_0_10: [&str; 6] = ["0", "", "", "", "", "10"];
    let p_lb = Pos2::new(face_rect.left() + fw * cols[0], bot_y);
    let mut lb = slot.dyn_input_db.clamp(0.0_f32, 10.0_f32);
    if hw_bakelite_knob_at(
        ui, ("eq5_lb", slot.index), p_lb, kr, &mut lb, 0.0_f32, 10.0_f32, 2.0_f32, false,
        &DOTS_0_10, 0, false, |v| format!("LO BOOST {:.1}", (v * 10.0_f32).round() * 0.1_f32), fx_param_tooltip(t, "INPUT"),
    ).changed() {
        slot.dyn_input_db = (lb * 10.0_f32).round() * 0.1_f32;
        changed = true;
    }
    ui.painter().text(Pos2::new(p_lb.x, p_lb.y + kr + 21.0_f32), Align2::CENTER_CENTER, "LO BOOST", FontId::proportional(8.8_f32), ink);

    let p_mc = Pos2::new(face_rect.left() + fw * cols[1], bot_y);
    let mut mc = (-slot.dyn_threshold_db).clamp(0.0_f32, 10.0_f32);
    if hw_bakelite_knob_at(
        ui, ("eq5_mc", slot.index), p_mc, kr, &mut mc, 0.0_f32, 10.0_f32, 2.5_f32, false,
        &DOTS_0_10, 0, false, |v| format!("MID CUT {:.1}", (v * 10.0_f32).round() * 0.1_f32), fx_param_tooltip(t, "MID DIP"),
    ).changed() {
        slot.dyn_threshold_db = -((mc * 10.0_f32).round() * 0.1_f32);
        changed = true;
    }
    ui.painter().text(Pos2::new(p_mc.x, p_mc.y + kr + 21.0_f32), Align2::CENTER_CENTER, "MID CUT", FontId::proportional(8.8_f32), ink);

    let p_hb = Pos2::new(face_rect.left() + fw * cols[2], bot_y);
    let mut hb = slot.dyn_output_db.clamp(0.0_f32, 10.0_f32);
    if hw_bakelite_knob_at(
        ui, ("eq5_hb", slot.index), p_hb, kr, &mut hb, 0.0_f32, 10.0_f32, 2.5_f32, false,
        &DOTS_0_10, 0, false, |v| format!("HI BOOST {:.1}", (v * 10.0_f32).round() * 0.1_f32), fx_param_tooltip(t, "OUTPUT"),
    ).changed() {
        slot.dyn_output_db = (hb * 10.0_f32).round() * 0.1_f32;
        changed = true;
    }
    ui.painter().text(Pos2::new(p_hb.x, p_hb.y + kr + 21.0_f32), Align2::CENTER_CENTER, "HI BOOST", FontId::proportional(8.8_f32), ink);

    // Bottom-right: TRANSF ON/OFF vintage rotary switch
    if hw_rotary_toggle_at(
        ui,
        ("eq5_transf", slot.index),
        Pos2::new(face_rect.left() + fw * 0.875_f32, bot_y + 4.0_f32),
        (kr * 0.72_f32).clamp(11.0_f32, 16.0_f32),
        &mut slot.xtec_transformer,
        "TRANSF",
        ink,
        "Vintage-Übertrager (Transformer) EIN/AUS — fügt analoge Röhren-/Transformator-Sättigung hinzu",
    )
    .changed()
    {
        changed = true;
    }

    changed
}

/// Behringer X32 Stereo Enhancer bespoke champagne-gold 19" faceplate (exact 1:1 layout).
fn render_stereo_enhancer_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let t = FxType::StereoEnhancer;
    let w = avail_w.max(320.0_f32);
    let h = (w * 0.225_f32).clamp(146.0_f32, 188.0_f32);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());

    let ink = Color32::from_rgb(20, 18, 14);
    let left_pad = (w * 0.085_f32).clamp(36.0_f32, 62.0_f32);
    let right_pad = (w * 0.085_f32).clamp(36.0_f32, 62.0_f32);
    let inner_w = (w - left_pad - right_pad).max(200.0_f32);

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        // Warm pale champagne-gold brushed aluminum faceplate
        draw_brushed_metal_plate(
            p,
            rect,
            Color32::from_rgb(228, 220, 148),
            Color32::from_rgb(242, 234, 164),
            Color32::from_rgb(208, 198, 126),
            9,
            false,
        );

        // 4 outer + 4 inner black Phillips mounting screws (just like X32 Stereo Enhancer!)
        let sr = (h * 0.044_f32).clamp(4.2_f32, 6.8_f32);
        let sx0 = rect.left() + sr + 5.0_f32;
        let sx1 = rect.left() + left_pad * 0.72_f32;
        let sx2 = rect.right() - right_pad * 0.72_f32;
        let sx3 = rect.right() - sr - 5.0_f32;
        draw_phillips_screw(p, Pos2::new(sx0, rect.top() + sr + 5.0_f32), sr, true);
        draw_phillips_screw(p, Pos2::new(sx0, rect.bottom() - sr - 5.0_f32), sr, true);
        draw_phillips_screw(p, Pos2::new(sx1, rect.top() + h * 0.28_f32), sr * 0.82_f32, true);
        draw_phillips_screw(p, Pos2::new(sx1, rect.bottom() - h * 0.28_f32), sr * 0.82_f32, true);
        draw_phillips_screw(p, Pos2::new(sx2, rect.top() + h * 0.28_f32), sr * 0.82_f32, true);
        draw_phillips_screw(p, Pos2::new(sx2, rect.bottom() - h * 0.28_f32), sr * 0.82_f32, true);
        draw_phillips_screw(p, Pos2::new(sx3, rect.top() + sr + 5.0_f32), sr, true);
        draw_phillips_screw(p, Pos2::new(sx3, rect.bottom() - sr - 5.0_f32), sr, true);

        // Bold top-left "Stereo Enhancer" title
        p.text(
            Pos2::new(rect.left() + left_pad + 4.0_f32, rect.top() + h * 0.15_f32),
            Align2::LEFT_CENTER,
            "Stereo Enhancer",
            FontId::proportional((h * 0.135_f32).clamp(15.0_f32, 24.0_f32)),
            ink,
        );

        // Compact live I/O meter bar on top-right
        let io_rect = Rect::from_min_max(
            Pos2::new(rect.right() - right_pad - 30.0_f32, rect.top() + 8.0_f32),
            Pos2::new(rect.right() - right_pad - 4.0_f32, rect.top() + 30.0_f32),
        );
        draw_corner_io_leds(p, io_rect, in_db, out_db);

        p.rect_stroke(rect, 2.0_f32, Stroke::new(1.4_f32, Color32::from_rgb(56, 52, 34)), StrokeKind::Inside);
    }

    // Horizontal slot layout: Solo button + 8 knobs across inner_w
    let base_x = rect.left() + left_pad;
    let solo_x = base_x + inner_w * 0.055_f32;
    let knob_xs = [
        base_x + inner_w * 0.165_f32, // Out Gain
        base_x + inner_w * 0.275_f32, // Spread
        base_x + inner_w * 0.395_f32, // Bass Gain
        base_x + inner_w * 0.505_f32, // Bass Freq
        base_x + inner_w * 0.630_f32, // Mid Gain
        base_x + inner_w * 0.740_f32, // Mid Q
        base_x + inner_w * 0.865_f32, // Hi Gain
        base_x + inner_w * 0.965_f32, // Hi Freq
    ];
    let knob_r = (h * 0.145_f32).min(inner_w * 0.036_f32).clamp(13.0_f32, 23.0_f32);
    let knob_y = rect.top() + h * 0.51_f32;
    let lbl_y = knob_y + knob_r + 22.0_f32;
    let brk_y = lbl_y + 9.0_f32;
    let lbl_sz = (h * 0.058_f32).clamp(7.5_f32, 10.2_f32);

    // Draw underside grouping brackets matching Image 1
    {
        let p = ui.painter();
        let draw_bracket = |x0: f32, x1: f32| {
            p.add(Shape::line(
                vec![
                    Pos2::new(x0, brk_y - 4.0_f32),
                    Pos2::new(x0, brk_y),
                    Pos2::new(x1, brk_y),
                    Pos2::new(x1, brk_y - 4.0_f32),
                ],
                Stroke::new(1.8_f32, ink),
            ));
        };
        let hw = knob_r * 1.15_f32;
        draw_bracket(knob_xs[0] - hw, knob_xs[0] + hw);
        draw_bracket(knob_xs[1] - hw, knob_xs[1] + hw);
        draw_bracket(knob_xs[2] - hw, knob_xs[3] + hw);
        draw_bracket(knob_xs[4] - hw, knob_xs[5] + hw);
        draw_bracket(knob_xs[6] - hw, knob_xs[7] + hw);
    }

    // Solo Mode square pushbutton
    if hw_square_illuminated_button_at(
        ui,
        ("enh_solo_btn", slot.index),
        Pos2::new(solo_x, knob_y - 2.0_f32),
        (knob_r * 1.15_f32).clamp(16.0_f32, 24.0_f32),
        &mut slot.enh_solo,
        Color32::from_rgb(255, 195, 45),
        "Solo",
        "Mode",
        ink,
        fx_param_tooltip(t, "SOLO"),
    )
    .changed()
    {
        changed = true;
    }

    // 8 interactive knobs
    if hw_smooth_tick_knob_at(
        ui, ("enh_out", slot.index), Pos2::new(knob_xs[0], knob_y), knob_r,
        &mut slot.enh_out_gain_db, -12.0_f32, 12.0_f32, 0.0_f32, 0.5_f32, "-12", "12", true,
        |v| format!("OUT {:+.1} dB", v), fx_param_tooltip(t, "OUTPUT"),
    ).changed() { changed = true; }
    ui.painter().text(Pos2::new(knob_xs[0], knob_y + knob_r + 10.5_f32), Align2::CENTER_CENTER, "dB", FontId::proportional(lbl_sz * 0.85_f32), ink);
    ui.painter().text(Pos2::new(knob_xs[0], lbl_y), Align2::CENTER_CENTER, "Out Gain", FontId::proportional(lbl_sz), ink);

    if hw_smooth_tick_knob_at(
        ui, ("enh_spread", slot.index), Pos2::new(knob_xs[1], knob_y), knob_r,
        &mut slot.enh_spread, 0.0_f32, 100.0_f32, 50.0_f32, 2.0_f32, "0", "100", true,
        |v| format!("SPREAD {:.0}%", v), fx_param_tooltip(t, "SPREAD"),
    ).changed() { changed = true; }
    ui.painter().text(Pos2::new(knob_xs[1], lbl_y), Align2::CENTER_CENTER, "Spread", FontId::proportional(lbl_sz), ink);

    if hw_smooth_tick_knob_at(
        ui, ("enh_bg", slot.index), Pos2::new(knob_xs[2], knob_y), knob_r,
        &mut slot.enh_bass_gain, 0.0_f32, 100.0_f32, 30.0_f32, 2.0_f32, "0", "100", true,
        |v| format!("BASS {:.0}%", v), fx_param_tooltip(t, "BASS GAIN"),
    ).changed() { changed = true; }
    ui.painter().text(Pos2::new(knob_xs[2], lbl_y), Align2::CENTER_CENTER, "Bass Gain", FontId::proportional(lbl_sz), ink);

    if hw_smooth_tick_knob_at(
        ui, ("enh_bf", slot.index), Pos2::new(knob_xs[3], knob_y), knob_r,
        &mut slot.enh_bass_freq, 1.0_f32, 50.0_f32, 25.0_f32, 1.0_f32, "1", "50", true,
        |v| format!("BASS FRQ {:.0}", v), fx_param_tooltip(t, "BASS FREQ"),
    ).changed() { changed = true; }
    ui.painter().text(Pos2::new(knob_xs[3], lbl_y), Align2::CENTER_CENTER, "Bass Freq", FontId::proportional(lbl_sz), ink);

    if hw_smooth_tick_knob_at(
        ui, ("enh_mg", slot.index), Pos2::new(knob_xs[4], knob_y), knob_r,
        &mut slot.enh_mid_gain, 0.0_f32, 100.0_f32, 20.0_f32, 2.0_f32, "0", "100", true,
        |v| format!("MID {:.0}%", v), fx_param_tooltip(t, "MID GAIN"),
    ).changed() { changed = true; }
    ui.painter().text(Pos2::new(knob_xs[4], lbl_y), Align2::CENTER_CENTER, "Mid Gain", FontId::proportional(lbl_sz), ink);

    if hw_smooth_tick_knob_at(
        ui, ("enh_mq", slot.index), Pos2::new(knob_xs[5], knob_y), knob_r,
        &mut slot.enh_mid_q, 1.0_f32, 50.0_f32, 25.0_f32, 1.0_f32, "1", "50", true,
        |v| format!("MID Q {:.0}", v), fx_param_tooltip(t, "MID Q"),
    ).changed() { changed = true; }
    ui.painter().text(Pos2::new(knob_xs[5], lbl_y), Align2::CENTER_CENTER, "Mid Q", FontId::proportional(lbl_sz), ink);

    if hw_smooth_tick_knob_at(
        ui, ("enh_hg", slot.index), Pos2::new(knob_xs[6], knob_y), knob_r,
        &mut slot.enh_hi_gain, 0.0_f32, 100.0_f32, 30.0_f32, 2.0_f32, "0", "100", true,
        |v| format!("HI {:.0}%", v), fx_param_tooltip(t, "HI GAIN"),
    ).changed() { changed = true; }
    ui.painter().text(Pos2::new(knob_xs[6], lbl_y), Align2::CENTER_CENTER, "Hi Gain", FontId::proportional(lbl_sz), ink);

    if hw_smooth_tick_knob_at(
        ui, ("enh_hf", slot.index), Pos2::new(knob_xs[7], knob_y), knob_r,
        &mut slot.enh_hi_freq, 1.0_f32, 50.0_f32, 25.0_f32, 1.0_f32, "1", "50", true,
        |v| format!("HI FRQ {:.0}", v), fx_param_tooltip(t, "HI FREQ"),
    ).changed() { changed = true; }
    ui.painter().text(Pos2::new(knob_xs[7], lbl_y), Align2::CENTER_CENTER, "Hi Freq", FontId::proportional(lbl_sz), ink);

    changed
}

/// Behringer X32 Guitar Amp (Tube Amp + 4x12 Cabinet Sim) bespoke 19" rack faceplate (Image 5).
fn render_guitar_amp_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let t = FxType::GuitarAmp;
    let w = avail_w.max(320.0_f32);
    let h = (w * 0.22_f32).clamp(146.0_f32, 184.0_f32);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());

    let side_w = (w * 0.088_f32).clamp(38.0_f32, 64.0_f32);
    let inner_panel = Rect::from_min_max(
        Pos2::new(rect.left() + side_w, rect.top() + h * 0.105_f32),
        Pos2::new(rect.right() - side_w, rect.bottom() - h * 0.105_f32),
    );

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        // Glossy black brushed rack chassis
        draw_brushed_metal_plate(
            p,
            rect,
            Color32::from_rgb(56, 58, 64),
            Color32::from_rgb(24, 26, 30),
            Color32::from_rgb(12, 14, 16),
            7,
            false,
        );

        // 4 Black Phillips rack bolts in outer corners
        let sr = (h * 0.045_f32).clamp(4.5_f32, 7.0_f32);
        draw_phillips_screw(p, Pos2::new(rect.left() + sr + 5.0_f32, rect.top() + sr + 5.0_f32), sr, true);
        draw_phillips_screw(p, Pos2::new(rect.left() + sr + 5.0_f32, rect.bottom() - sr - 5.0_f32), sr, true);
        draw_phillips_screw(p, Pos2::new(rect.right() - sr - 5.0_f32, rect.top() + sr + 5.0_f32), sr, true);
        draw_phillips_screw(p, Pos2::new(rect.right() - sr - 5.0_f32, rect.bottom() - sr - 5.0_f32), sr, true);

        // Left & Right 3D brushed-chrome 19" rack handles
        let hw = (side_w * 0.36_f32).clamp(12.0_f32, 22.0_f32);
        let hh = h * 0.56_f32;
        draw_rack_handle(
            p,
            Rect::from_center_size(Pos2::new(rect.left() + side_w * 0.56_f32, rect.center().y), Vec2::new(hw, hh)),
        );
        draw_rack_handle(
            p,
            Rect::from_center_size(Pos2::new(rect.right() - side_w * 0.56_f32, rect.center().y), Vec2::new(hw, hh)),
        );

        // Dark charcoal rounded inner panel with crisp white outline border
        p.rect_filled(inner_panel, 9.0_f32, Color32::from_rgb(66, 68, 72));
        draw_v_gradient(
            p,
            inner_panel.shrink(2.0_f32),
            Color32::from_rgb(76, 78, 82),
            Color32::from_rgb(64, 66, 70),
            Color32::from_rgb(52, 54, 58),
            7.0_f32,
        );
        p.rect_stroke(
            inner_panel,
            9.0_f32,
            Stroke::new(1.6_f32, Color32::from_rgb(232, 236, 240)),
            StrokeKind::Inside,
        );

        // Bold white "GUITAR AMP" badge bottom-right inside panel
        p.text(
            Pos2::new(inner_panel.right() - 14.0_f32, inner_panel.bottom() - 16.0_f32),
            Align2::RIGHT_CENTER,
            "GUITAR AMP",
            FontId::proportional((h * 0.115_f32).clamp(12.0_f32, 19.0_f32)),
            Color32::WHITE,
        );

        // Compact live I/O meter bar top-right inside panel
        let io_rect = Rect::from_min_max(
            Pos2::new(inner_panel.right() - 34.0_f32, inner_panel.top() + 8.0_f32),
            Pos2::new(inner_panel.right() - 10.0_f32, inner_panel.top() + 28.0_f32),
        );
        draw_corner_io_leds(p, io_rect, in_db, out_db);

        p.rect_stroke(rect, 2.0_f32, Stroke::new(1.4_f32, Color32::from_rgb(10, 12, 14)), StrokeKind::Inside);
    }

    // 8 white-tick black knobs across the left 79% of inner_panel
    let pw = inner_panel.width();
    let knob_r = (h * 0.140_f32).min(pw * 0.036_f32).clamp(12.5_f32, 22.0_f32);
    let knob_y = inner_panel.center().y + 5.0_f32;
    let lbl_y = inner_panel.top() + 16.0_f32;
    let lbl_sz = (h * 0.056_f32).clamp(7.2_f32, 10.0_f32);

    let names = ["PREAMP", "BUZZ", "PUNCH", "CRUNCH", "DRIVE", "LEVEL", "LOW", "HIGH"];
    let defaults = [6.5_f32, 4.5, 5.5, 5.5, 5.0, 5.0, 5.0, 5.0];
    let step_x = (pw * 0.77_f32) / 8.0_f32;
    let start_x = inner_panel.left() + step_x * 0.56_f32 + 6.0_f32;

    for idx in 0..8 {
        let cx = start_x + idx as f32 * step_x;
        let val_ref = match idx {
            0 => &mut slot.amp_preamp,
            1 => &mut slot.amp_buzz,
            2 => &mut slot.amp_punch,
            3 => &mut slot.amp_crunch,
            4 => &mut slot.amp_drive,
            5 => &mut slot.amp_level,
            6 => &mut slot.amp_low,
            _ => &mut slot.amp_high,
        };
        let nm = names[idx];
        if hw_smooth_tick_knob_at(
            ui,
            ("amp_k", slot.index, idx),
            Pos2::new(cx, knob_y),
            knob_r,
            val_ref,
            0.0_f32,
            10.0_f32,
            defaults[idx],
            0.1_f32,
            "0",
            "10",
            false,
            |v| format!("{nm} {v:.1}"),
            fx_param_tooltip(t, nm),
        )
        .changed()
        {
            changed = true;
        }
        ui.painter().text(
            Pos2::new(cx, lbl_y),
            Align2::CENTER_CENTER,
            nm,
            FontId::proportional(lbl_sz),
            Color32::from_rgb(245, 246, 248),
        );
    }

    // Glowing green CABINET jewel lamp + clickable label on right side of inner_panel
    let cab_x = inner_panel.left() + pw * 0.845_f32;
    let cab_y = inner_panel.center().y - 4.0_f32;
    let cab_hit = Rect::from_min_max(
        Pos2::new(cab_x - 16.0_f32, cab_y - 16.0_f32),
        Pos2::new(inner_panel.right() - 8.0_f32, cab_y + 16.0_f32),
    );
    let cab_resp = ui.interact(cab_hit, ui.make_persistent_id(("amp_cab_btn", slot.index)), Sense::click());
    if cab_resp.clicked() {
        slot.amp_cabinet = !slot.amp_cabinet;
        changed = true;
    }
    draw_jewel_led(
        ui.painter(),
        Pos2::new(cab_x, cab_y),
        (h * 0.056_f32).clamp(6.5_f32, 9.5_f32),
        Color32::from_rgb(55, 245, 55),
        slot.amp_cabinet,
    );
    ui.painter().text(
        Pos2::new(cab_x + 15.0_f32, cab_y),
        Align2::LEFT_CENTER,
        "CABINET",
        FontId::proportional((h * 0.058_f32).clamp(8.0_f32, 10.5_f32)),
        if cab_resp.hovered() { Color32::from_rgb(130, 255, 130) } else { Color32::WHITE },
    );
    cab_resp.on_hover_text(fx_param_tooltip(t, "CABINET"));

    changed
}

/// Pultec EQP-1A (XTEC-EQ1) bespoke vintage steel-blue faceplate!
#[allow(dead_code)]
fn render_pultec_xtec_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let t = slot.fx_type;
    let is_eq1 = t == FxType::XtecEq1;
    let w = avail_w.max(320.0_f32);
    let h = (w * 0.285_f32).clamp(174.0_f32, 224.0_f32);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());

    let ear_w = (w * 0.045_f32).clamp(16.0_f32, 28.0_f32);
    let face_rect = Rect::from_min_max(
        Pos2::new(rect.left() + ear_w, rect.top()),
        Pos2::new(rect.right() - ear_w, rect.bottom()),
    );
    let ivory = Color32::from_rgb(238, 240, 232);

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        // Iconic Pultec vintage steel-blue brushed rack panel
        let (c_top, c_mid, c_bot) = if is_eq1 {
            (
                Color32::from_rgb(44, 72, 102),
                Color32::from_rgb(56, 88, 122),
                Color32::from_rgb(36, 58, 84),
            )
        } else {
            (
                Color32::from_rgb(48, 76, 88),
                Color32::from_rgb(62, 96, 108),
                Color32::from_rgb(38, 62, 72),
            )
        };
        draw_brushed_metal_plate(p, rect, c_top, c_mid, c_bot, 9, true);

        // Silver rack mounting screws
        let sr = (ear_w * 0.28_f32).clamp(4.0_f32, 6.2_f32);
        for &fy in &[0.24_f32, 0.76_f32] {
            draw_phillips_screw(p, Pos2::new(rect.left() + ear_w * 0.5_f32, rect.top() + h * fy), sr, false);
            draw_phillips_screw(p, Pos2::new(rect.right() - ear_w * 0.5_f32, rect.top() + h * fy), sr, false);
        }

        // Silkscreen header + title
        p.text(
            Pos2::new(face_rect.left() + 14.0_f32, face_rect.top() + 15.0_f32),
            Align2::LEFT_CENTER,
            if is_eq1 { "XTEC-EQ1" } else { "XTEC-EQ5" },
            FontId::proportional(13.5_f32),
            ivory,
        );
        p.text(
            Pos2::new(face_rect.left() + 102.0_f32, face_rect.top() + 15.0_f32),
            Align2::LEFT_CENTER,
            if is_eq1 {
                "PASSIVE PROGRAM EQUALIZER • TUBE STAGE"
            } else {
                "PASSIVE MIDRANGE EQUALIZER • TUBE STAGE"
            },
            FontId::monospace(8.0_f32),
            Color32::from_rgb(198, 216, 232),
        );

        // Sleek recessed glass mini-scope in top-right showing real-time Pultec EQ curve!
        let scope_w = (face_rect.width() * 0.28_f32).clamp(110.0_f32, 185.0_f32);
        let scope_rect = Rect::from_min_max(
            Pos2::new(face_rect.right() - scope_w - 44.0_f32, face_rect.top() + 6.0_f32),
            Pos2::new(face_rect.right() - 44.0_f32, face_rect.top() + 42.0_f32),
        );
        p.rect_filled(scope_rect, 3.0_f32, Color32::from_rgb(10, 18, 28));
        p.rect_stroke(scope_rect, 3.0_f32, Stroke::new(1.0_f32, Color32::from_rgb(120, 150, 178)), StrokeKind::Inside);
        let plot = scope_rect.shrink2(Vec2::new(5.0_f32, 4.0_f32));
        p.line_segment(
            [Pos2::new(plot.left(), plot.center().y), Pos2::new(plot.right(), plot.center().y)],
            Stroke::new(0.7_f32, Color32::from_rgb(55, 82, 110)),
        );
        let bands: Vec<EqBand> = if is_eq1 {
            let low_f = slot.rev_low_cut_hz.clamp(20.0_f32, 120.0_f32);
            let low_b = slot.dyn_input_db.clamp(0.0_f32, 12.0_f32);
            let low_a = -slot.dyn_extra.clamp(0.0_f32, 1.0_f32) * 12.0_f32;
            let hi_f = slot.mod_tone_hz.clamp(3000.0_f32, 16000.0_f32);
            let hi_b = slot.dyn_output_db.clamp(0.0_f32, 12.0_f32);
            let hi_a = -slot.dyn_knee_or_bias.clamp(0.0_f32, 1.0_f32) * 12.0_f32;
            let bw_q = (0.5_f32 + (1.0_f32 - slot.dyn_attack.clamp(0.0_f32, 1.0_f32)) * 2.2_f32).clamp(0.5_f32, 2.7_f32);
            vec![
                EqBand { mode: EqMode::LShv, freq: low_f, gain_db: low_b, q: 0.707_f32 },
                EqBand { mode: EqMode::LShv, freq: low_f * 1.65_f32, gain_db: low_a, q: 0.707_f32 },
                EqBand { mode: EqMode::PEQ, freq: hi_f, gain_db: hi_b, q: bw_q },
                EqBand { mode: EqMode::HShv, freq: 10000.0_f32, gain_db: hi_a, q: 0.707_f32 },
            ]
        } else {
            vec![
                EqBand { mode: EqMode::PEQ, freq: slot.rev_low_cut_hz.clamp(200.0_f32, 1000.0_f32), gain_db: slot.dyn_input_db.clamp(0.0_f32, 10.0_f32), q: 0.9_f32 },
                EqBand { mode: EqMode::PEQ, freq: slot.mod_tone_hz.clamp(200.0_f32, 7000.0_f32), gain_db: slot.dyn_threshold_db.clamp(-10.0_f32, 0.0_f32), q: 1.1_f32 },
                EqBand { mode: EqMode::PEQ, freq: slot.rev_damp_hz.clamp(1500.0_f32, 5000.0_f32), gain_db: slot.dyn_output_db.clamp(0.0_f32, 10.0_f32), q: 0.9_f32 },
            ]
        };
        let mut pts = Vec::with_capacity(48);
        for i in 0..48 {
            let u = i as f32 / 47.0_f32;
            let f = 20.0_f32 * (1000.0_f32).powf(u);
            let db: f32 = bands.iter().map(|b| Biquad::magnitude_db_at(b, f, SAMPLE_RATE)).sum();
            let ny = ((db.clamp(-14.0_f32, 14.0_f32) + 14.0_f32) / 28.0_f32).clamp(0.0_f32, 1.0_f32);
            pts.push(Pos2::new(plot.left() + u * plot.width(), plot.bottom() - ny * plot.height()));
        }
        p.add(Shape::line(pts, Stroke::new(1.8_f32, Color32::from_rgb(248, 212, 95))));

        // Compact I/O meter bar on top right
        let io_rect = Rect::from_min_max(
            Pos2::new(face_rect.right() - 36.0_f32, face_rect.top() + 6.0_f32),
            Pos2::new(face_rect.right() - 8.0_f32, face_rect.top() + 42.0_f32),
        );
        draw_corner_io_leds(p, io_rect, in_db, out_db);

        // Horizontal silkscreen separator under header
        p.line_segment(
            [Pos2::new(face_rect.left() + 8.0_f32, face_rect.top() + 46.0_f32), Pos2::new(face_rect.right() - 8.0_f32, face_rect.top() + 46.0_f32)],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(238, 240, 232, 90)),
        );

        p.rect_stroke(rect, 2.0_f32, Stroke::new(1.4_f32, Color32::from_rgb(16, 22, 30)), StrokeKind::Inside);
    }

    let fw = face_rect.width();
    let row_y = face_rect.top() + h * 0.62_f32;
    let kr = (h * 0.125_f32).clamp(15.0_f32, 23.0_f32);

    // Chrome IN toggle switch + glowing red pilot jewel on far right
    let in_pos = Pos2::new(face_rect.right() - fw * 0.055_f32, face_rect.top() + h * 0.72_f32);
    draw_jewel_led(
        ui.painter(),
        Pos2::new(in_pos.x, face_rect.top() + h * 0.42_f32),
        5.0_f32,
        Color32::from_rgb(255, 65, 45),
        slot.fx_active,
    );
    if hw_toggle_switch_at(
        ui,
        ("xtec_in", slot.index),
        in_pos,
        &mut slot.fx_active,
        "IN",
        "OUT",
        false,
        &fx_overview_tooltip(t),
    )
    .changed()
    {
        changed = true;
    }

    const S_0_10: [&str; 6] = ["0", "2", "4", "6", "8", "10"];
    if is_eq1 {
        let xs = [0.08_f32, 0.21_f32, 0.34_f32, 0.47_f32, 0.60_f32, 0.73_f32, 0.855_f32];
        // LO FREQ
        if hw_bakelite_knob_at(
            ui, ("eq1_lf", slot.index), Pos2::new(face_rect.left() + fw * xs[0], row_y), kr * 0.92_f32,
            &mut slot.rev_low_cut_hz, 20.0_f32, 120.0_f32, 60.0_f32, true,
            &["20", "30", "60", "100"], 0, false,
            |v| format!("LO {:.0} Hz", v), fx_param_tooltip(t, "LOW CUT"),
        ).changed() { changed = true; }
        ui.painter().text(Pos2::new(face_rect.left() + fw * xs[0], row_y + kr + 21.0_f32), Align2::CENTER_CENTER, "LO FREQ", FontId::proportional(8.2_f32), ivory);

        // LO BOOST
        if hw_bakelite_knob_at(
            ui, ("eq1_lb", slot.index), Pos2::new(face_rect.left() + fw * xs[1], row_y), kr,
            &mut slot.dyn_input_db, 0.0_f32, 12.0_f32, 3.0_f32, false,
            &S_0_10, 0, false,
            |v| format!("LO BOOST +{:.1} dB", v), fx_param_tooltip(t, "INPUT"),
        ).changed() { changed = true; }
        ui.painter().text(Pos2::new(face_rect.left() + fw * xs[1], row_y + kr + 21.0_f32), Align2::CENTER_CENTER, "LO BOOST", FontId::proportional(8.2_f32), ivory);

        // LO ATTEN
        let mut la10 = slot.dyn_extra.clamp(0.0_f32, 1.0_f32) * 10.0_f32;
        if hw_bakelite_knob_at(
            ui, ("eq1_la", slot.index), Pos2::new(face_rect.left() + fw * xs[2], row_y), kr,
            &mut la10, 0.0_f32, 10.0_f32, 2.5_f32, false,
            &S_0_10, 0, false,
            |v| format!("LO ATTEN {:.1}", v), fx_param_tooltip(t, "LO ATTEN"),
        ).changed() { slot.dyn_extra = (la10 / 10.0_f32).clamp(0.0_f32, 1.0_f32); changed = true; }
        ui.painter().text(Pos2::new(face_rect.left() + fw * xs[2], row_y + kr + 21.0_f32), Align2::CENTER_CENTER, "LO ATTEN", FontId::proportional(8.2_f32), ivory);

        // BANDWIDTH
        let mut bw10 = slot.dyn_attack.clamp(0.0_f32, 1.0_f32) * 10.0_f32;
        if hw_bakelite_knob_at(
            ui, ("eq1_bw", slot.index), Pos2::new(face_rect.left() + fw * xs[3], row_y), kr * 0.92_f32,
            &mut bw10, 0.0_f32, 10.0_f32, 5.0_f32, false,
            &["SHARP", "", "BROAD"], 1, false,
            |v| format!("BANDW {:.1}", v), fx_param_tooltip(t, "BANDWIDTH"),
        ).changed() { slot.dyn_attack = (bw10 / 10.0_f32).clamp(0.0_f32, 1.0_f32); changed = true; }
        ui.painter().text(Pos2::new(face_rect.left() + fw * xs[3], row_y + kr + 21.0_f32), Align2::CENTER_CENTER, "BANDWIDTH", FontId::proportional(8.2_f32), ivory);

        // HI FREQ
        if hw_bakelite_knob_at(
            ui, ("eq1_hf", slot.index), Pos2::new(face_rect.left() + fw * xs[4], row_y), kr * 0.92_f32,
            &mut slot.mod_tone_hz, 3000.0_f32, 16000.0_f32, 10000.0_f32, true,
            &["3k", "5k", "10k", "16k"], 0, false,
            |v| format!("HI {:.1} kHz", v / 1000.0_f32), fx_param_tooltip(t, "HIGH FREQ"),
        ).changed() { changed = true; }
        ui.painter().text(Pos2::new(face_rect.left() + fw * xs[4], row_y + kr + 21.0_f32), Align2::CENTER_CENTER, "HI FREQ", FontId::proportional(8.2_f32), ivory);

        // HI BOOST
        if hw_bakelite_knob_at(
            ui, ("eq1_hb", slot.index), Pos2::new(face_rect.left() + fw * xs[5], row_y), kr,
            &mut slot.dyn_output_db, 0.0_f32, 12.0_f32, 2.5_f32, false,
            &S_0_10, 0, false,
            |v| format!("HI BOOST +{:.1} dB", v), fx_param_tooltip(t, "OUTPUT"),
        ).changed() { changed = true; }
        ui.painter().text(Pos2::new(face_rect.left() + fw * xs[5], row_y + kr + 21.0_f32), Align2::CENTER_CENTER, "HI BOOST", FontId::proportional(8.2_f32), ivory);

        // HI ATTEN
        let mut ha10 = slot.dyn_knee_or_bias.clamp(0.0_f32, 1.0_f32) * 10.0_f32;
        if hw_bakelite_knob_at(
            ui, ("eq1_ha", slot.index), Pos2::new(face_rect.left() + fw * xs[6], row_y), kr,
            &mut ha10, 0.0_f32, 10.0_f32, 1.0_f32, false,
            &S_0_10, 0, false,
            |v| format!("HI ATTEN {:.1}", v), fx_param_tooltip(t, "HI ATTEN"),
        ).changed() { slot.dyn_knee_or_bias = (ha10 / 10.0_f32).clamp(0.0_f32, 1.0_f32); changed = true; }
        ui.painter().text(Pos2::new(face_rect.left() + fw * xs[6], row_y + kr + 21.0_f32), Align2::CENTER_CENTER, "HI ATTEN", FontId::proportional(8.2_f32), ivory);
    } else {
        let xs = [0.09_f32, 0.23_f32, 0.38_f32, 0.52_f32, 0.67_f32, 0.81_f32];
        if hw_bakelite_knob_at(
            ui, ("eq5_lf", slot.index), Pos2::new(face_rect.left() + fw * xs[0], row_y), kr,
            &mut slot.rev_low_cut_hz, 200.0_f32, 1000.0_f32, 300.0_f32, true,
            &["200", "300", "500", "1k"], 0, false,
            |v| format!("LO {:.0} Hz", v), fx_param_tooltip(t, "LOW CUT"),
        ).changed() { changed = true; }
        ui.painter().text(Pos2::new(face_rect.left() + fw * xs[0], row_y + kr + 21.0_f32), Align2::CENTER_CENTER, "LO FREQ", FontId::proportional(8.2_f32), ivory);

        if hw_bakelite_knob_at(
            ui, ("eq5_lp", slot.index), Pos2::new(face_rect.left() + fw * xs[1], row_y), kr,
            &mut slot.dyn_input_db, 0.0_f32, 10.0_f32, 2.0_f32, false,
            &S_0_10, 0, false,
            |v| format!("LO PEAK +{:.1} dB", v), fx_param_tooltip(t, "INPUT"),
        ).changed() { changed = true; }
        ui.painter().text(Pos2::new(face_rect.left() + fw * xs[1], row_y + kr + 21.0_f32), Align2::CENTER_CENTER, "LO PEAK", FontId::proportional(8.2_f32), ivory);

        if hw_bakelite_knob_at(
            ui, ("eq5_mf", slot.index), Pos2::new(face_rect.left() + fw * xs[2], row_y), kr,
            &mut slot.mod_tone_hz, 200.0_f32, 7000.0_f32, 1000.0_f32, true,
            &["200", "1k", "3k", "7k"], 0, false,
            |v| format!("MID {:.0} Hz", v), fx_param_tooltip(t, "MID FREQ"),
        ).changed() { changed = true; }
        ui.painter().text(Pos2::new(face_rect.left() + fw * xs[2], row_y + kr + 21.0_f32), Align2::CENTER_CENTER, "MID FREQ", FontId::proportional(8.2_f32), ivory);

        let mut dip = (-slot.dyn_threshold_db).clamp(0.0_f32, 10.0_f32);
        if hw_bakelite_knob_at(
            ui, ("eq5_md", slot.index), Pos2::new(face_rect.left() + fw * xs[3], row_y), kr,
            &mut dip, 0.0_f32, 10.0_f32, 2.5_f32, false,
            &S_0_10, 0, false,
            |v| format!("MID DIP -{:.1} dB", v), fx_param_tooltip(t, "MID DIP"),
        ).changed() { slot.dyn_threshold_db = -dip; changed = true; }
        ui.painter().text(Pos2::new(face_rect.left() + fw * xs[3], row_y + kr + 21.0_f32), Align2::CENTER_CENTER, "MID DIP", FontId::proportional(8.2_f32), ivory);

        if hw_bakelite_knob_at(
            ui, ("eq5_hf", slot.index), Pos2::new(face_rect.left() + fw * xs[4], row_y), kr,
            &mut slot.rev_damp_hz, 1500.0_f32, 5000.0_f32, 3000.0_f32, true,
            &["1.5k", "2k", "3k", "5k"], 0, false,
            |v| format!("HI {:.1} kHz", v / 1000.0_f32), fx_param_tooltip(t, "HIGH FREQ"),
        ).changed() { changed = true; }
        ui.painter().text(Pos2::new(face_rect.left() + fw * xs[4], row_y + kr + 21.0_f32), Align2::CENTER_CENTER, "HI FREQ", FontId::proportional(8.2_f32), ivory);

        if hw_bakelite_knob_at(
            ui, ("eq5_hp", slot.index), Pos2::new(face_rect.left() + fw * xs[5], row_y), kr,
            &mut slot.dyn_output_db, 0.0_f32, 10.0_f32, 2.5_f32, false,
            &S_0_10, 0, false,
            |v| format!("HI PEAK +{:.1} dB", v), fx_param_tooltip(t, "OUTPUT"),
        ).changed() { changed = true; }
        ui.painter().text(Pos2::new(face_rect.left() + fw * xs[5], row_y + kr + 21.0_f32), Align2::CENTER_CENTER, "HI PEAK", FontId::proportional(8.2_f32), ivory);
    }

    changed
}

/// Behringer X32 Sub Octaver bespoke 19" dual-channel copper-bronze faceplate.
fn render_sub_octaver_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let w = avail_w.max(360.0_f32);
    let h = (w * 0.28_f32).clamp(174.0_f32, 224.0_f32);
    let (rect, _bg_resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());

    let ear_w = (w * 0.175_f32).clamp(96.0_f32, 148.0_f32);
    let panel = Rect::from_min_max(
        Pos2::new(rect.left() + ear_w, rect.top() + h * 0.06_f32),
        Pos2::new(rect.right() - ear_w, rect.bottom() - h * 0.06_f32),
    );

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        // Rich copper-bronze glossy metallic chassis
        draw_brushed_metal_plate(
            p,
            rect,
            Color32::from_rgb(138, 86, 78),
            Color32::from_rgb(98, 56, 52),
            Color32::from_rgb(66, 38, 36),
            8,
            false,
        );

        // Subtle diagonal glossy reflection band
        p.rect_filled(
            Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.top() + h * 0.16_f32)),
            0.0_f32,
            Color32::from_rgba_unmultiplied(255, 225, 215, 26),
        );

        // 4 Black Phillips mounting screws on outer corners
        let sr = (h * 0.042_f32).clamp(5.0_f32, 7.5_f32);
        for &fy in &[0.26_f32, 0.72_f32] {
            draw_phillips_screw(p, Pos2::new(rect.left() + 12.0_f32, rect.top() + h * fy), sr, true);
            draw_phillips_screw(p, Pos2::new(rect.right() - 12.0_f32, rect.top() + h * fy), sr, true);
        }

        // Left branding: "Sub / Octaver" + horizontal black vent bars
        let logo_x = rect.left() + 12.0_f32;
        let logo_sz = (h * 0.105_f32).clamp(13.0_f32, 20.0_f32);
        p.text(
            Pos2::new(logo_x, rect.center().y - logo_sz * 0.55_f32),
            Align2::LEFT_CENTER,
            "Sub",
            FontId::monospace(logo_sz),
            Color32::from_rgb(12, 10, 10),
        );
        p.text(
            Pos2::new(logo_x, rect.center().y + logo_sz * 0.55_f32),
            Align2::LEFT_CENTER,
            "Octaver",
            FontId::monospace(logo_sz),
            Color32::from_rgb(12, 10, 10),
        );
        let vent_l_x0 = (logo_x + logo_sz * 4.1_f32).min(panel.left() - 28.0_f32);
        let vent_l_x1 = panel.left() - 6.0_f32;
        if vent_l_x1 > vent_l_x0 + 8.0_f32 {
            for k in 0..5 {
                let vy = rect.center().y - 12.0_f32 + k as f32 * 6.0_f32;
                let thickness = if k == 0 { 5.0_f32 } else { 2.6_f32 };
                p.line_segment(
                    [Pos2::new(vent_l_x0, vy), Pos2::new(vent_l_x1, vy)],
                    Stroke::new(thickness, Color32::from_rgb(8, 8, 10)),
                );
            }
        }
        // Right horizontal vent bars + compact I/O bar
        let vent_r_x0 = panel.right() + 6.0_f32;
        let vent_r_x1 = rect.right() - 48.0_f32;
        if vent_r_x1 > vent_r_x0 + 12.0_f32 {
            for k in 0..5 {
                let vy = rect.center().y - 12.0_f32 + k as f32 * 6.0_f32;
                let thickness = if k == 0 { 5.0_f32 } else { 2.6_f32 };
                p.line_segment(
                    [Pos2::new(vent_r_x0, vy), Pos2::new(vent_r_x1, vy)],
                    Stroke::new(thickness, Color32::from_rgb(8, 8, 10)),
                );
            }
        }
        let io_rect = Rect::from_center_size(
            Pos2::new(rect.right() - 29.0_f32, rect.center().y),
            Vec2::new(22.0_f32, (h * 0.34_f32).clamp(48.0_f32, 70.0_f32)),
        );
        draw_corner_io_leds(p, io_rect, in_db, out_db);

        // Recessed dark charcoal rounded inner panel
        let rr = 16.0_f32;
        p.rect_filled(panel.expand(2.0_f32), rr + 1.0_f32, Color32::from_rgba_unmultiplied(20, 10, 8, 140));
        draw_v_gradient(
            p,
            panel,
            Color32::from_rgb(74, 76, 78),
            Color32::from_rgb(56, 58, 60),
            Color32::from_rgb(44, 46, 48),
            rr,
        );
        p.rect_stroke(panel, rr, Stroke::new(1.5_f32, Color32::from_rgb(24, 24, 28)), StrokeKind::Inside);

        // Subtle horizontal divider rule between Channel A and Channel B
        p.line_segment(
            [Pos2::new(panel.left() + 18.0_f32, panel.center().y), Pos2::new(panel.right() - 18.0_f32, panel.center().y)],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 20)),
        );

        // Bold "A" and "B" channel markers
        let pw = panel.width();
        p.text(
            Pos2::new(panel.left() + pw * 0.14_f32, panel.top() + panel.height() * 0.25_f32),
            Align2::CENTER_CENTER,
            "A",
            FontId::proportional((h * 0.105_f32).clamp(14.0_f32, 20.0_f32)),
            Color32::from_rgb(242, 244, 248),
        );
        p.text(
            Pos2::new(panel.left() + pw * 0.14_f32, panel.top() + panel.height() * 0.75_f32),
            Align2::CENTER_CENTER,
            "B",
            FontId::proportional((h * 0.105_f32).clamp(14.0_f32, 20.0_f32)),
            Color32::from_rgb(242, 244, 248),
        );

        // Crisp white connector dashes from RANGE switches to OCT1
        for &fy in &[0.27_f32, 0.77_f32] {
            let cy = panel.top() + panel.height() * fy;
            p.line_segment(
                [Pos2::new(panel.left() + pw * 0.49_f32, cy), Pos2::new(panel.left() + pw * 0.54_f32, cy)],
                Stroke::new(1.8_f32, Color32::from_rgb(235, 238, 242)),
            );
        }

        p.rect_stroke(rect, 2.0_f32, Stroke::new(1.4_f32, Color32::from_rgb(18, 12, 12)), StrokeKind::Inside);
    }

    let pw = panel.width();
    let kr = (panel.height() * 0.115_f32).min(pw * 0.044_f32).clamp(13.0_f32, 20.0_f32);
    let sw_size = Vec2::new((pw * 0.048_f32).clamp(18.0_f32, 26.0_f32), (panel.height() * 0.24_f32).clamp(32.0_f32, 42.0_f32));
    let btn_sz = (panel.height() * 0.105_f32).clamp(14.0_f32, 18.0_f32);

    // Channel A (Top Row)
    let ya = panel.top() + panel.height() * 0.27_f32;
    if hw_square_illuminated_button_at(
        ui,
        ("sub_act_a", slot.index),
        Pos2::new(panel.left() + pw * 0.075_f32, ya),
        btn_sz,
        &mut slot.fx_active,
        Color32::from_rgb(75, 165, 255),
        "",
        "",
        Color32::WHITE,
        fx_param_tooltip(FxType::SubOctaver, "ACTIVE"),
    )
    .changed()
    {
        changed = true;
    }
    if hw_dot_black_knob_at(
        ui,
        ("sub_dry_a", slot.index),
        Pos2::new(panel.left() + pw * 0.28_f32, ya),
        kr,
        &mut slot.sub_dry_a,
        0.0_f32,
        100.0_f32,
        100.0_f32,
        2.0_f32,
        "DIRECT",
        "MIN",
        "MAX",
        |v| format!("A DRY {:.0}%", v),
        fx_param_tooltip(FxType::SubOctaver, "SUB_DIRECT"),
    )
    .changed()
    {
        changed = true;
    }
    if hw_3pos_slide_switch_at(
        ui,
        ("sub_rng_a", slot.index),
        Pos2::new(panel.left() + pw * 0.46_f32, ya),
        sw_size,
        &mut slot.sub_range_a,
        ["LO", "MID", "HI"],
        "RANGE",
        fx_param_tooltip(FxType::SubOctaver, "SUB_RANGE"),
    )
    .changed()
    {
        changed = true;
    }
    if hw_dot_black_knob_at(
        ui,
        ("sub_o1_a", slot.index),
        Pos2::new(panel.left() + pw * 0.62_f32, ya),
        kr,
        &mut slot.sub_oct1_a,
        0.0_f32,
        100.0_f32,
        30.0_f32,
        2.0_f32,
        "OCT1",
        "MIN",
        "MAX",
        |v| format!("A OCT-1 {:.0}%", v),
        fx_param_tooltip(FxType::SubOctaver, "SUB_OCT1"),
    )
    .changed()
    {
        changed = true;
    }
    if hw_dot_black_knob_at(
        ui,
        ("sub_o2_a", slot.index),
        Pos2::new(panel.left() + pw * 0.80_f32, ya),
        kr,
        &mut slot.sub_oct2_a,
        0.0_f32,
        100.0_f32,
        10.0_f32,
        2.0_f32,
        "OCT2",
        "MIN",
        "MAX",
        |v| format!("A OCT-2 {:.0}%", v),
        fx_param_tooltip(FxType::SubOctaver, "SUB_OCT2"),
    )
    .changed()
    {
        changed = true;
    }

    // Channel B (Bottom Row)
    let yb = panel.top() + panel.height() * 0.77_f32;
    if hw_square_illuminated_button_at(
        ui,
        ("sub_act_b", slot.index),
        Pos2::new(panel.left() + pw * 0.075_f32, yb),
        btn_sz,
        &mut slot.fx_active_b,
        Color32::from_rgb(75, 165, 255),
        "",
        "",
        Color32::WHITE,
        fx_param_tooltip(FxType::SubOctaver, "ACTIVE"),
    )
    .changed()
    {
        changed = true;
    }
    if hw_dot_black_knob_at(
        ui,
        ("sub_dry_b", slot.index),
        Pos2::new(panel.left() + pw * 0.28_f32, yb),
        kr,
        &mut slot.sub_dry_b,
        0.0_f32,
        100.0_f32,
        100.0_f32,
        2.0_f32,
        "DIRECT",
        "MIN",
        "MAX",
        |v| format!("B DRY {:.0}%", v),
        fx_param_tooltip(FxType::SubOctaver, "SUB_DIRECT"),
    )
    .changed()
    {
        changed = true;
    }
    if hw_3pos_slide_switch_at(
        ui,
        ("sub_rng_b", slot.index),
        Pos2::new(panel.left() + pw * 0.46_f32, yb),
        sw_size,
        &mut slot.sub_range_b,
        ["LO", "MID", "HI"],
        "RANGE",
        fx_param_tooltip(FxType::SubOctaver, "SUB_RANGE"),
    )
    .changed()
    {
        changed = true;
    }
    if hw_dot_black_knob_at(
        ui,
        ("sub_o1_b", slot.index),
        Pos2::new(panel.left() + pw * 0.62_f32, yb),
        kr,
        &mut slot.sub_oct1_b,
        0.0_f32,
        100.0_f32,
        30.0_f32,
        2.0_f32,
        "OCT1",
        "MIN",
        "MAX",
        |v| format!("B OCT-1 {:.0}%", v),
        fx_param_tooltip(FxType::SubOctaver, "SUB_OCT1"),
    )
    .changed()
    {
        changed = true;
    }
    if hw_dot_black_knob_at(
        ui,
        ("sub_o2_b", slot.index),
        Pos2::new(panel.left() + pw * 0.80_f32, yb),
        kr,
        &mut slot.sub_oct2_b,
        0.0_f32,
        100.0_f32,
        10.0_f32,
        2.0_f32,
        "OCT2",
        "MIN",
        "MAX",
        |v| format!("B OCT-2 {:.0}%", v),
        fx_param_tooltip(FxType::SubOctaver, "SUB_OCT2"),
    )
    .changed()
    {
        changed = true;
    }

    changed
}

/// Draw a vertical Quantec-style red segmented LED bar meter.
fn draw_quantec_led_bar(p: &egui::Painter, rect: Rect, db: f32) {
    p.rect_filled(rect, 2.0_f32, Color32::from_rgb(16, 10, 10));
    let segs = 20usize;
    let gap = 1.5_f32;
    let seg_h = ((rect.height() - 4.0_f32) - gap * (segs as f32 - 1.0_f32)) / segs as f32;
    let norm = ((db + 60.0_f32) / 60.0_f32).clamp(0.0_f32, 1.0_f32);
    let lit = (norm * segs as f32).round() as usize;
    for i in 0..segs {
        let idx_from_bot = segs - 1 - i;
        let y0 = rect.top() + 2.0_f32 + i as f32 * (seg_h + gap);
        let sr = Rect::from_min_max(
            Pos2::new(rect.left() + 2.0_f32, y0),
            Pos2::new(rect.right() - 2.0_f32, y0 + seg_h),
        );
        let is_on = idx_from_bot < lit;
        let col = if is_on {
            if i < 2 {
                Color32::from_rgb(255, 62, 52)
            } else if i < 6 {
                Color32::from_rgb(255, 165, 45)
            } else {
                Color32::from_rgb(235, 48, 42)
            }
        } else {
            Color32::from_rgb(56, 20, 18)
        };
        p.rect_filled(sr, 0.5_f32, col);
    }
}

/// Behringer X32 Vintage Room (Quantec QRS) bespoke 19" dark slate 7-segment faceplate.
fn render_vintage_room_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let w = avail_w.max(400.0_f32);
    let h = (w * 0.285_f32).clamp(182.0_f32, 232.0_f32);
    let (rect, _bg_resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());

    let ear_w = (w * 0.036_f32).clamp(18.0_f32, 28.0_f32);
    let inner = Rect::from_min_max(
        Pos2::new(rect.left() + ear_w, rect.top() + 8.0_f32),
        Pos2::new(rect.right() - ear_w, rect.bottom() - 8.0_f32),
    );
    let iw = inner.width();
    let gap = 6.0_f32;
    let meter_box = Rect::from_min_max(inner.min, Pos2::new(inner.left() + iw * 0.165_f32, inner.bottom()));
    let col1_box = Rect::from_min_max(
        Pos2::new(meter_box.right() + gap, inner.top()),
        Pos2::new(meter_box.right() + gap + iw * 0.195_f32, inner.bottom()),
    );
    let dial_box = Rect::from_min_max(
        Pos2::new(col1_box.right() + gap, inner.top()),
        Pos2::new(col1_box.right() + gap + iw * 0.215_f32, inner.bottom()),
    );
    let col2_box = Rect::from_min_max(
        Pos2::new(dial_box.right() + gap, inner.top()),
        Pos2::new(dial_box.right() + gap + iw * 0.195_f32, inner.bottom()),
    );
    let col3_box = Rect::from_min_max(
        Pos2::new(col2_box.right() + gap, inner.top()),
        Pos2::new(inner.right(), inner.bottom()),
    );

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        // Dark slate Quantec QRS chassis
        draw_brushed_metal_plate(
            p,
            rect,
            Color32::from_rgb(38, 44, 52),
            Color32::from_rgb(30, 35, 42),
            Color32::from_rgb(24, 28, 34),
            6,
            false,
        );

        // 4 Black Phillips mounting screws on rack ears
        let sr = (ear_w * 0.28_f32).clamp(4.5_f32, 6.5_f32);
        for &fy in &[0.26_f32, 0.72_f32] {
            draw_phillips_screw(p, Pos2::new(rect.left() + ear_w * 0.5_f32, rect.top() + h * fy), sr, true);
            draw_phillips_screw(p, Pos2::new(rect.right() - ear_w * 0.5_f32, rect.top() + h * fy), sr, true);
        }

        // White rounded-rectangle silkscreen borders around each section
        for box_r in [meter_box, col1_box, col2_box, col3_box] {
            p.rect_filled(box_r, 6.0_f32, Color32::from_rgb(36, 40, 48));
            p.rect_stroke(box_r, 6.0_f32, Stroke::new(1.5_f32, Color32::from_rgb(232, 236, 240)), StrokeKind::Inside);
        }
        // Center metallic-gray encoder bay
        p.rect_filled(dial_box, 8.0_f32, Color32::from_rgb(102, 106, 114));
        p.rect_stroke(dial_box, 8.0_f32, Stroke::new(1.0_f32, Color32::from_rgb(68, 72, 80)), StrokeKind::Inside);

        // Dual INPUTS / OUTPUTS vertical LED meters on the left
        let m_pad = 8.0_f32;
        let m_w = (meter_box.width() - m_pad * 3.0_f32) * 0.5_f32;
        let m_top = meter_box.top() + 20.0_f32;
        let m_bot = meter_box.bottom() - 8.0_f32;
        let in_l_r = Rect::from_min_max(Pos2::new(meter_box.left() + m_pad, m_top), Pos2::new(meter_box.left() + m_pad + m_w * 0.46_f32, m_bot));
        let in_r_r = Rect::from_min_max(Pos2::new(in_l_r.right() + 2.0_f32, m_top), Pos2::new(meter_box.left() + m_pad + m_w, m_bot));
        let out_l_r = Rect::from_min_max(Pos2::new(meter_box.left() + m_pad * 2.0_f32 + m_w, m_top), Pos2::new(meter_box.left() + m_pad * 2.0_f32 + m_w * 1.46_f32, m_bot));
        let out_r_r = Rect::from_min_max(Pos2::new(out_l_r.right() + 2.0_f32, m_top), Pos2::new(meter_box.right() - m_pad, m_bot));
        p.text(Pos2::new((in_l_r.left() + in_r_r.right()) * 0.5_f32, meter_box.top() + 11.0_f32), Align2::CENTER_CENTER, "INPUTS", FontId::proportional(7.5_f32), Color32::WHITE);
        p.text(Pos2::new((out_l_r.left() + out_r_r.right()) * 0.5_f32, meter_box.top() + 11.0_f32), Align2::CENTER_CENTER, "OUTPUTS", FontId::proportional(7.5_f32), Color32::WHITE);
        draw_quantec_led_bar(p, in_l_r, in_db[0]);
        draw_quantec_led_bar(p, in_r_r, in_db[1]);
        draw_quantec_led_bar(p, out_l_r, out_db[0]);
        draw_quantec_led_bar(p, out_r_r, out_db[1]);

        p.rect_stroke(rect, 2.0_f32, Stroke::new(1.4_f32, Color32::from_rgb(14, 16, 20)), StrokeKind::Inside);
    }

    // Selected parameter index (0..11) for the center brushed-silver encoder dial
    let sel_id = ui.make_persistent_id(("vroom_sel_param", slot.index));
    let mut sel_idx = ui.data_mut(|d| d.get_temp::<usize>(sel_id).unwrap_or(1));

    // Helper for 4 stacked display rects inside a column box
    let cell_rect = |col: Rect, row: usize| -> Rect {
        let pad_x = 5.0_f32;
        let pad_y = 5.0_f32;
        let ch = (col.height() - pad_y * 5.0_f32) / 4.0_f32;
        let y0 = col.top() + pad_y + row as f32 * (ch + pad_y);
        Rect::from_min_max(Pos2::new(col.left() + pad_x, y0), Pos2::new(col.right() - pad_x, y0 + ch))
    };

    // Center brushed-silver rotary encoder + compact FREEZE pushbutton
    let enc_r = (dial_box.width() * 0.34_f32).min(dial_box.height() * 0.24_f32).clamp(24.0_f32, 38.0_f32);
    let (enc_drag_px, enc_scroll, enc_dbl) = hw_metal_encoder_at(
        ui,
        ("vroom_dial", slot.index),
        Pos2::new(dial_box.center().x, dial_box.top() + dial_box.height() * 0.44_f32),
        enc_r,
        "Drehregler (-/+): Ziehen (links/rechts oder hoch/runter) / Mausrad | Shift = Fein | Doppelklick = Reset",
    );
    if hw_square_illuminated_button_at(
        ui,
        ("vroom_freeze", slot.index),
        Pos2::new(dial_box.center().x, dial_box.bottom() - 28.0_f32),
        16.0_f32,
        &mut slot.vroom_freeze,
        Color32::from_rgb(255, 72, 62),
        "FREEZE",
        "",
        Color32::from_rgb(245, 246, 248),
        fx_param_tooltip(FxType::VintageRoom, "VROOM_FREEZE"),
    )
    .changed()
    {
        changed = true;
    }

    // Persistent fractional pixel accumulator so slow/gentle drags NEVER get lost to step rounding
    let acc_id = ui.make_persistent_id(("vroom_drag_acc", slot.index));
    let apply_input = |ui: &mut Ui, slot: &mut FxSlot, idx: usize, drag_px: f32, scroll_ticks: f32, dbl: bool| -> bool {
        if dbl {
            ui.data_mut(|d| d.insert_temp(acc_id, 0.0_f32));
            match idx {
                0 => slot.rev_pre_delay_ms = 20.0_f32,
                1 => slot.rev_decay_s = 2.16_f32,
                2 => slot.vroom_size = 24.0_f32,
                3 => slot.vroom_density = 20.0_f32,
                4 => slot.vroom_lo_mult_idx = 1,
                5 => slot.vroom_hi_mult_idx = 2,
                6 => slot.vroom_er_l_ms = 28.0_f32,
                7 => slot.vroom_er_r_ms = 34.0_f32,
                8 => slot.rev_low_cut_hz = 89.0_f32,
                9 => slot.vroom_hi_cut_hz = 14000.0_f32,
                10 => slot.vroom_er_level = 40.0_f32,
                _ => slot.vroom_level_db = 0.0_f32,
            }
            return true;
        }
        if drag_px.abs() < 1e-4_f32 && scroll_ticks.abs() < 1e-4_f32 {
            return false;
        }

        // Helper for stepped parameters: accumulates sub-step drag pixels cleanly
        let take_steps = |ui: &mut Ui, px_per_step: f32| -> f32 {
            let mut steps = scroll_ticks;
            if drag_px.abs() > 0.0_f32 {
                let mut acc = ui.data_mut(|d| d.get_temp::<f32>(acc_id).unwrap_or(0.0_f32)) + drag_px;
                let s = (acc / px_per_step).trunc();
                if s.abs() >= 1.0_f32 {
                    acc -= s * px_per_step;
                    steps += s;
                }
                ui.data_mut(|d| d.insert_temp(acc_id, acc));
            }
            steps
        };

        // Helper for continuous logarithmic parameters
        let norm_delta = drag_px / 180.0_f32 + scroll_ticks * 0.025_f32;

        match idx {
            0 => {
                let s = take_steps(ui, 2.5_f32);
                if s != 0.0_f32 {
                    slot.rev_pre_delay_ms = ((slot.rev_pre_delay_ms + s * 2.0_f32) / 2.0_f32).round() * 2.0_f32;
                    slot.rev_pre_delay_ms = slot.rev_pre_delay_ms.clamp(0.0_f32, 200.0_f32);
                    return true;
                }
            }
            1 => {
                let t = (val_to_norm(slot.rev_decay_s, 0.1_f32, 20.0_f32, true) + norm_delta).clamp(0.0_f32, 1.0_f32);
                slot.rev_decay_s = norm_to_val(t, 0.1_f32, 20.0_f32, true);
                return true;
            }
            2 => {
                let s = take_steps(ui, 3.5_f32);
                if s != 0.0_f32 {
                    slot.vroom_size = ((slot.vroom_size + s * 2.0_f32) / 2.0_f32).round() * 2.0_f32;
                    slot.vroom_size = slot.vroom_size.clamp(2.0_f32, 100.0_f32);
                    return true;
                }
            }
            3 => {
                let s = take_steps(ui, 5.5_f32);
                if s != 0.0_f32 {
                    slot.vroom_density = (slot.vroom_density + s).round().clamp(1.0_f32, 30.0_f32);
                    return true;
                }
            }
            4 => {
                let s = take_steps(ui, 22.0_f32);
                if s != 0.0_f32 {
                    let next = (slot.vroom_lo_mult_idx as i32 + s.round() as i32).clamp(0, 3) as u8;
                    if next != slot.vroom_lo_mult_idx {
                        slot.vroom_lo_mult_idx = next;
                        return true;
                    }
                }
            }
            5 => {
                let s = take_steps(ui, 22.0_f32);
                if s != 0.0_f32 {
                    let next = (slot.vroom_hi_mult_idx as i32 + s.round() as i32).clamp(0, 3) as u8;
                    if next != slot.vroom_hi_mult_idx {
                        slot.vroom_hi_mult_idx = next;
                        return true;
                    }
                }
            }
            6 => {
                let s = take_steps(ui, 2.5_f32);
                if s != 0.0_f32 {
                    slot.vroom_er_l_ms = ((slot.vroom_er_l_ms + s * 2.0_f32) / 2.0_f32).round() * 2.0_f32;
                    slot.vroom_er_l_ms = slot.vroom_er_l_ms.clamp(0.0_f32, 200.0_f32);
                    return true;
                }
            }
            7 => {
                let s = take_steps(ui, 2.5_f32);
                if s != 0.0_f32 {
                    slot.vroom_er_r_ms = ((slot.vroom_er_r_ms + s * 2.0_f32) / 2.0_f32).round() * 2.0_f32;
                    slot.vroom_er_r_ms = slot.vroom_er_r_ms.clamp(0.0_f32, 200.0_f32);
                    return true;
                }
            }
            8 => {
                let t = (val_to_norm(slot.rev_low_cut_hz, 10.0_f32, 500.0_f32, true) + norm_delta).clamp(0.0_f32, 1.0_f32);
                slot.rev_low_cut_hz = norm_to_val(t, 10.0_f32, 500.0_f32, true);
                return true;
            }
            9 => {
                let t = (val_to_norm(slot.vroom_hi_cut_hz, 10000.0_f32, 20000.0_f32, true) + norm_delta).clamp(0.0_f32, 1.0_f32);
                slot.vroom_hi_cut_hz = norm_to_val(t, 10000.0_f32, 20000.0_f32, true);
                return true;
            }
            10 => {
                let s = take_steps(ui, 3.5_f32);
                if s != 0.0_f32 {
                    slot.vroom_er_level = ((slot.vroom_er_level + s * 2.0_f32) / 2.0_f32).round() * 2.0_f32;
                    slot.vroom_er_level = slot.vroom_er_level.clamp(0.0_f32, 100.0_f32);
                    return true;
                }
            }
            _ => {
                let s = take_steps(ui, 3.5_f32);
                if s != 0.0_f32 {
                    slot.vroom_level_db = ((slot.vroom_level_db + s * 0.5_f32) / 0.5_f32).round() * 0.5_f32;
                    slot.vroom_level_db = slot.vroom_level_db.clamp(-12.0_f32, 12.0_f32);
                    return true;
                }
            }
        }
        false
    };

    if enc_drag_px.abs() > 0.0_f32 || enc_scroll.abs() > 0.0_f32 || enc_dbl {
        changed |= apply_input(ui, slot, sel_idx, enc_drag_px, enc_scroll, enc_dbl);
    }

    const LO_LBLS: [&str; 4] = ["0.50", "1.00", "1.50", "2.00"];
    const HI_LBLS: [&str; 4] = ["0.25", "0.33", "0.50", "MAX"];

    let entries: [(usize, Rect, String, &str, &str, &str); 12] = [
        (0, cell_rect(col1_box, 0), format!("{:.0}", slot.rev_pre_delay_ms), "ms", "REV DELAY", fx_param_tooltip(FxType::VintageRoom, "PRE DELAY")),
        (1, cell_rect(col1_box, 1), format!("{:.2}", slot.rev_decay_s), "s", "DECAY", fx_param_tooltip(FxType::VintageRoom, "DECAY")),
        (2, cell_rect(col1_box, 2), format!("{:.0}", slot.vroom_size), "", "ROOM SIZE", fx_param_tooltip(FxType::VintageRoom, "SIZE")),
        (3, cell_rect(col1_box, 3), format!("{:.0}", slot.vroom_density), "", "DENSITY", fx_param_tooltip(FxType::VintageRoom, "VROOM_DENSITY")),
        (4, cell_rect(col2_box, 0), LO_LBLS[(slot.vroom_lo_mult_idx as usize).min(3)].to_string(), "x", "LOW", fx_param_tooltip(FxType::VintageRoom, "VROOM_LO_MULT")),
        (5, cell_rect(col2_box, 1), HI_LBLS[(slot.vroom_hi_mult_idx as usize).min(3)].to_string(), "", "HIGH", fx_param_tooltip(FxType::VintageRoom, "VROOM_HI_MULT")),
        (6, cell_rect(col2_box, 2), format!("{:.0}", slot.vroom_er_l_ms), "ms", "ER DELAY L", fx_param_tooltip(FxType::VintageRoom, "VROOM_ER_L")),
        (7, cell_rect(col2_box, 3), format!("{:.0}", slot.vroom_er_r_ms), "ms", "ER DELAY R", fx_param_tooltip(FxType::VintageRoom, "VROOM_ER_R")),
        (8, cell_rect(col3_box, 0), format!("{:.0}", slot.rev_low_cut_hz), "Hz", "LOW CUT", fx_param_tooltip(FxType::VintageRoom, "LOW CUT")),
        (9, cell_rect(col3_box, 1), format!("{:.1}", slot.vroom_hi_cut_hz / 1000.0_f32), "kHz", "HIGH CUT", fx_param_tooltip(FxType::VintageRoom, "HI DAMP")),
        (10, cell_rect(col3_box, 2), format!("{:.0}", slot.vroom_er_level), "%", "ER LEVEL", fx_param_tooltip(FxType::VintageRoom, "VROOM_ER_LEVEL")),
        (11, cell_rect(col3_box, 3), format!("{:+.1}", slot.vroom_level_db), "dB", "LEVEL", fx_param_tooltip(FxType::VintageRoom, "OUTPUT")),
    ];

    for (idx, r, txt, unit, lbl, tip) in entries {
        let (d_px, sc_t, clk, dbl) = hw_7seg_display_at(ui, ("vroom_disp", slot.index, idx), r, &txt, unit, lbl, sel_idx == idx, tip);
        if clk && sel_idx != idx {
            sel_idx = idx;
            ui.data_mut(|data| {
                data.insert_temp(sel_id, sel_idx);
                data.insert_temp(acc_id, 0.0_f32);
            });
        }
        if d_px.abs() > 0.0_f32 || sc_t.abs() > 0.0_f32 || dbl {
            if sel_idx != idx {
                sel_idx = idx;
                ui.data_mut(|data| {
                    data.insert_temp(sel_id, sel_idx);
                    data.insert_temp(acc_id, 0.0_f32);
                });
            }
            changed |= apply_input(ui, slot, idx, d_px, sc_t, dbl);
        }
    }

    changed
}

/// Behringer X32 Dual Tube Stage / Overdrive bespoke 19" brushed-silver & crimson faceplate.
fn render_tube_stage_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let w = avail_w.max(400.0_f32);
    let h = (w * 0.285_f32).clamp(182.0_f32, 232.0_f32);
    let (rect, _bg_resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());

    let crimson = Color32::from_rgb(138, 22, 22);
    let inner_panel = Rect::from_min_max(
        Pos2::new(rect.left() + w * 0.11_f32, rect.top() + h * 0.08_f32),
        Pos2::new(rect.right() - w * 0.11_f32, rect.bottom() - h * 0.08_f32),
    );

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        // Brushed light-silver aluminum base plate
        draw_brushed_metal_plate(
            p,
            rect,
            Color32::from_rgb(208, 212, 216),
            Color32::from_rgb(228, 232, 236),
            Color32::from_rgb(190, 194, 200),
            10,
            false,
        );

        // Bold crimson spiral/stripe accents clipped to outer plate
        let cp = p.with_clip_rect(rect);
        let swirl_center = Pos2::new(rect.right() - w * 0.16_f32, rect.center().y);
        for ring in 0..4 {
            cp.circle_stroke(
                swirl_center,
                h * (0.55_f32 + ring as f32 * 0.34_f32),
                Stroke::new(h * 0.14_f32, Color32::from_rgb(154, 28, 28)),
            );
        }

        // Cream/off-white rounded inner panel with crimson border
        let rr = 14.0_f32;
        p.rect_filled(inner_panel.expand(1.5_f32), rr + 1.0_f32, crimson);
        p.rect_filled(inner_panel, rr, Color32::from_rgb(232, 230, 226));
        p.rect_stroke(inner_panel, rr, Stroke::new(1.8_f32, crimson), StrokeKind::Inside);

        // Left & right vertical chrome rack grab handles
        let hw = (w * 0.028_f32).clamp(14.0_f32, 22.0_f32);
        let hh = h * 0.44_f32;
        draw_rack_handle(p, Rect::from_center_size(Pos2::new(rect.left() + w * 0.056_f32, rect.center().y + 4.0_f32), Vec2::new(hw, hh)));
        draw_rack_handle(p, Rect::from_center_size(Pos2::new(rect.right() - w * 0.056_f32, rect.center().y + 4.0_f32), Vec2::new(hw, hh)));

        // 4 Black Phillips rack screws
        let sr = (h * 0.040_f32).clamp(4.5_f32, 6.8_f32);
        for &fy in &[0.26_f32, 0.72_f32] {
            draw_phillips_screw(p, Pos2::new(rect.left() + 14.0_f32, rect.top() + h * fy), sr, true);
            draw_phillips_screw(p, Pos2::new(rect.right() - 14.0_f32, rect.top() + h * fy), sr, true);
        }

        // Bold crimson "A" badge top-left
        p.text(
            Pos2::new(rect.left() + w * 0.062_f32, rect.top() + h * 0.16_f32),
            Align2::CENTER_CENTER,
            "A",
            FontId::proportional((h * 0.135_f32).clamp(18.0_f32, 28.0_f32)),
            crimson,
        );

        // Bottom-left stylized logo inside inner panel
        let lx = inner_panel.left() + inner_panel.width() * 0.19_f32;
        let ly = inner_panel.bottom() - inner_panel.height() * 0.25_f32;
        p.text(
            Pos2::new(lx, ly - 11.0_f32),
            Align2::CENTER_CENTER,
            "Dual Tube Stage",
            FontId::proportional((h * 0.105_f32).clamp(14.0_f32, 21.0_f32)),
            crimson,
        );
        p.text(
            Pos2::new(lx, ly + 11.0_f32),
            Align2::CENTER_CENTER,
            "/ Overdrive",
            FontId::proportional((h * 0.105_f32).clamp(14.0_f32, 21.0_f32)),
            crimson,
        );

        // Compact I/O bar tucked inside bottom-right of inner border
        let io_rect = Rect::from_center_size(
            Pos2::new(rect.right() - w * 0.095_f32, rect.bottom() - h * 0.18_f32),
            Vec2::new(22.0_f32, 34.0_f32),
        );
        draw_corner_io_leds(p, io_rect, in_db, out_db);

        p.rect_stroke(rect, 2.0_f32, Stroke::new(1.4_f32, Color32::from_rgb(24, 24, 28)), StrokeKind::Inside);
    }

    let iw = inner_panel.width();
    let kr = (inner_panel.height() * 0.135_f32).min(iw * 0.038_f32).clamp(14.0_f32, 22.0_f32);
    let y_top = inner_panel.top() + inner_panel.height() * 0.29_f32;
    let y_bot = inner_panel.top() + inner_panel.height() * 0.77_f32;

    // Layer 1 Top Row: DRIVE, EVEN, ODD, GAIN, (gap), LO CUT, HI CUT
    let top_xs = [0.095_f32, 0.23_f32, 0.365_f32, 0.50_f32, 0.755_f32, 0.895_f32];
    if hw_colored_tick_knob_at(
        ui, ("tube_drive", slot.index), Pos2::new(inner_panel.left() + iw * top_xs[0], y_top), kr,
        &mut slot.tube_drive, 0.0_f32, 100.0_f32, 35.0_f32, 2.0_f32, false, crimson,
        "DRIVE", "0", "", "100",
        |v| format!("DRIVE {:.0}%", v), fx_param_tooltip(FxType::TubeStage, "TUBE_DRIVE"),
    ).changed() { changed = true; }
    if hw_colored_tick_knob_at(
        ui, ("tube_even", slot.index), Pos2::new(inner_panel.left() + iw * top_xs[1], y_top), kr,
        &mut slot.tube_even, 0.0_f32, 100.0_f32, 30.0_f32, 2.0_f32, false, crimson,
        "EVEN", "0", "", "100",
        |v| format!("EVEN {:.0}%", v), fx_param_tooltip(FxType::TubeStage, "TUBE_EVEN"),
    ).changed() { changed = true; }
    if hw_colored_tick_knob_at(
        ui, ("tube_odd", slot.index), Pos2::new(inner_panel.left() + iw * top_xs[2], y_top), kr,
        &mut slot.tube_odd, 0.0_f32, 100.0_f32, 25.0_f32, 2.0_f32, false, crimson,
        "ODD", "0", "", "100",
        |v| format!("ODD {:.0}%", v), fx_param_tooltip(FxType::TubeStage, "TUBE_ODD"),
    ).changed() { changed = true; }
    if hw_colored_tick_knob_at(
        ui, ("tube_gain", slot.index), Pos2::new(inner_panel.left() + iw * top_xs[3], y_top), kr,
        &mut slot.tube_gain_db, -12.0_f32, 12.0_f32, 0.0_f32, 0.5_f32, false, crimson,
        "GAIN", "-12", "dB", "+12",
        |v| format!("GAIN {:+.1} dB", v), fx_param_tooltip(FxType::TubeStage, "GAIN"),
    ).changed() { changed = true; }
    if hw_colored_tick_knob_at(
        ui, ("tube_lc", slot.index), Pos2::new(inner_panel.left() + iw * top_xs[4], y_top), kr,
        &mut slot.tube_lo_cut_hz, 20.0_f32, 200.0_f32, 20.0_f32, 0.0_f32, true, crimson,
        "LO CUT", "20", "Hz", "200",
        |v| format!("LO CUT {:.0} Hz", v), fx_param_tooltip(FxType::TubeStage, "TUBE_LO_CUT"),
    ).changed() { changed = true; }
    if hw_colored_tick_knob_at(
        ui, ("tube_hc", slot.index), Pos2::new(inner_panel.left() + iw * top_xs[5], y_top), kr,
        &mut slot.tube_hi_cut_hz, 4000.0_f32, 20000.0_f32, 20000.0_f32, 0.0_f32, true, crimson,
        "HI CUT", "4", "kHz", "20",
        |v| format!("HI CUT {:.1} kHz", v / 1000.0_f32), fx_param_tooltip(FxType::TubeStage, "TUBE_HI_CUT"),
    ).changed() { changed = true; }

    // Layer 2 Bottom Row: BASS GAIN, BASS FREQ, TREBLE GAIN, TREBLE FREQ
    let bot_xs = [0.50_f32, 0.63_f32, 0.76_f32, 0.895_f32];
    if hw_colored_tick_knob_at(
        ui, ("tube_bg", slot.index), Pos2::new(inner_panel.left() + iw * bot_xs[0], y_bot), kr,
        &mut slot.tube_lo_gain_db, -12.0_f32, 12.0_f32, 0.0_f32, 0.5_f32, false, crimson,
        "BASS GAIN", "-12", "dB", "+12",
        |v| format!("LO {:+.1} dB", v), fx_param_tooltip(FxType::TubeStage, "TUBE_BASS_GAIN"),
    ).changed() { changed = true; }
    if hw_colored_tick_knob_at(
        ui, ("tube_bf", slot.index), Pos2::new(inner_panel.left() + iw * bot_xs[1], y_bot), kr,
        &mut slot.tube_lo_freq_hz, 50.0_f32, 400.0_f32, 120.0_f32, 0.0_f32, true, crimson,
        "BASS FREQ", "50", "Hz", "400",
        |v| format!("LO FREQ {:.0} Hz", v), fx_param_tooltip(FxType::TubeStage, "TUBE_BASS_FREQ"),
    ).changed() { changed = true; }
    if hw_colored_tick_knob_at(
        ui, ("tube_tg", slot.index), Pos2::new(inner_panel.left() + iw * bot_xs[2], y_bot), kr,
        &mut slot.tube_hi_gain_db, -12.0_f32, 12.0_f32, 0.0_f32, 0.5_f32, false, crimson,
        "TREBLE GAIN", "-12", "dB", "+12",
        |v| format!("HI {:+.1} dB", v), fx_param_tooltip(FxType::TubeStage, "TUBE_TREBLE_GAIN"),
    ).changed() { changed = true; }
    if hw_colored_tick_knob_at(
        ui, ("tube_tf", slot.index), Pos2::new(inner_panel.left() + iw * bot_xs[3], y_bot), kr,
        &mut slot.tube_hi_freq_hz, 1000.0_f32, 10000.0_f32, 4000.0_f32, 0.0_f32, true, crimson,
        "TREBLE FREQ", "1", "kHz", "10",
        |v| format!("HI FREQ {:.1} kHz", v / 1000.0_f32), fx_param_tooltip(FxType::TubeStage, "TUBE_TREBLE_FREQ"),
    ).changed() { changed = true; }

    changed
}

/// Behringer X32 Precision Limiter bespoke 19" brushed-silver & steel-blue vertical-fader faceplate.
fn render_precision_limiter_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    gr_db: f32,
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let w = avail_w.max(400.0_f32);
    let h = (w * 0.285_f32).clamp(182.0_f32, 232.0_f32);
    let (rect, _bg_resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());

    let left_ear_w = (w * 0.11_f32).clamp(62.0_f32, 92.0_f32);
    let right_ear_w = (w * 0.068_f32).clamp(38.0_f32, 58.0_f32);
    let inner = Rect::from_min_max(
        Pos2::new(rect.left() + left_ear_w, rect.top() + h * 0.09_f32),
        Pos2::new(rect.right() - right_ear_w, rect.bottom() - h * 0.09_f32),
    );
    let iw = inner.width();
    let left_bay = Rect::from_min_max(inner.min, Pos2::new(inner.left() + iw * 0.375_f32, inner.bottom()));
    let gr_bay = Rect::from_min_max(
        Pos2::new(left_bay.right() + 3.0_f32, inner.top()),
        Pos2::new(left_bay.right() + 3.0_f32 + iw * 0.11_f32, inner.bottom()),
    );
    let right_bay = Rect::from_min_max(
        Pos2::new(gr_bay.right() + 3.0_f32, inner.top()),
        inner.max,
    );

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        // Brushed light-gray/silver outer aluminum chassis
        draw_brushed_metal_plate(
            p,
            rect,
            Color32::from_rgb(198, 202, 206),
            Color32::from_rgb(218, 222, 226),
            Color32::from_rgb(184, 188, 194),
            9,
            false,
        );

        // 4 Black Phillips mounting screws on outer ears
        let sr = (h * 0.042_f32).clamp(4.8_f32, 7.0_f32);
        for &fy in &[0.32_f32, 0.72_f32] {
            draw_phillips_screw(p, Pos2::new(rect.left() + 12.0_f32, rect.top() + h * fy), sr, true);
            draw_phillips_screw(p, Pos2::new(rect.right() - 12.0_f32, rect.top() + h * fy), sr, true);
        }

        // Left ear branding: "Precision / Limiter"
        let bx = rect.left() + left_ear_w * 0.56_f32;
        let bsz = (h * 0.072_f32).clamp(9.5_f32, 13.0_f32);
        p.text(Pos2::new(bx, rect.center().y - bsz * 0.65_f32), Align2::CENTER_CENTER, "Precision", FontId::proportional(bsz), Color32::from_rgb(16, 18, 22));
        p.text(Pos2::new(bx, rect.center().y + bsz * 0.65_f32), Align2::CENTER_CENTER, "Limiter", FontId::proportional(bsz), Color32::from_rgb(16, 18, 22));

        // Right ear compact live I/O meter bar
        let io_rect = Rect::from_center_size(
            Pos2::new(rect.right() - right_ear_w * 0.54_f32, rect.center().y),
            Vec2::new(20.0_f32, (h * 0.36_f32).clamp(50.0_f32, 72.0_f32)),
        );
        draw_corner_io_leds(p, io_rect, in_db, out_db);

        // Recessed bays: left silver-gray, center & right steel-blue
        let bay_border = Stroke::new(1.2_f32, Color32::from_rgb(104, 110, 118));
        p.rect_filled(left_bay, 6.0_f32, Color32::from_rgb(174, 178, 182));
        p.rect_stroke(left_bay, 6.0_f32, bay_border, StrokeKind::Inside);

        let steel_blue = Color32::from_rgb(154, 172, 212);
        p.rect_filled(gr_bay, 6.0_f32, steel_blue);
        p.rect_stroke(gr_bay, 6.0_f32, bay_border, StrokeKind::Inside);

        p.rect_filled(right_bay, 6.0_f32, steel_blue);
        p.rect_stroke(right_bay, 6.0_f32, bay_border, StrokeKind::Inside);

        // Center GR dual 18-segment LED bar meters (L & R, hanging from top)
        let gr_top = gr_bay.top() + 18.0_f32;
        let gr_bot = gr_bay.bottom() - 36.0_f32;
        let gr_h = (gr_bot - gr_top).max(40.0_f32);
        let col_w = (gr_bay.width() * 0.17_f32).clamp(7.0_f32, 12.0_f32);
        let bar_l = Rect::from_min_max(Pos2::new(gr_bay.left() + 8.0_f32, gr_top), Pos2::new(gr_bay.left() + 8.0_f32 + col_w, gr_bot));
        let bar_r = Rect::from_min_max(Pos2::new(gr_bay.right() - 8.0_f32 - col_w, gr_top), Pos2::new(gr_bay.right() - 8.0_f32, gr_bot));

        let gr_l = if slot.fx_active { gr_db } else { 0.0_f32 };
        let gr_r = if slot.fx_active {
            if slot.lim_stereo_link {
                gr_db
            } else {
                (gr_db + (in_db[1] - in_db[0]).clamp(-4.0_f32, 4.0_f32)).max(0.0_f32)
            }
        } else {
            0.0_f32
        };

        let segs = 18usize;
        let seg_h = (gr_h - (segs as f32 - 1.0_f32) * 1.0_f32) / segs as f32;
        for (br, gval) in [(bar_l, gr_l), (bar_r, gr_r)] {
            p.rect_filled(br, 1.0_f32, Color32::from_rgb(20, 22, 18));
            let lit = gval.clamp(0.0_f32, 18.0_f32).round() as usize;
            for i in 0..segs {
                let y0 = br.top() + i as f32 * (seg_h + 1.0_f32);
                let sr = Rect::from_min_max(Pos2::new(br.left() + 1.0_f32, y0), Pos2::new(br.right() - 1.0_f32, y0 + seg_h));
                let on = i < lit;
                let col = if on {
                    if i >= 12 {
                        Color32::from_rgb(245, 70, 50)
                    } else if i >= 6 {
                        Color32::from_rgb(250, 195, 40)
                    } else {
                        Color32::from_rgb(185, 220, 50)
                    }
                } else {
                    Color32::from_rgb(48, 48, 22)
                };
                p.rect_filled(sr, 0.5_f32, col);
            }
        }

        // Numeric GR scale 3, 6, 9, 12, 15, 18 between bars
        for mark in [3, 6, 9, 12, 15, 18] {
            let y = gr_top + (mark as f32 / 18.0_f32) * gr_h;
            p.text(Pos2::new(gr_bay.center().x, y), Align2::CENTER_CENTER, format!("{mark}"), FontId::proportional(7.5_f32), Color32::from_rgb(16, 18, 22));
        }
        p.text(Pos2::new(bar_l.center().x, gr_bot + 10.0_f32), Align2::CENTER_CENTER, "L", FontId::proportional(8.5_f32), Color32::from_rgb(16, 18, 22));
        p.text(Pos2::new(bar_r.center().x, gr_bot + 10.0_f32), Align2::CENTER_CENTER, "R", FontId::proportional(8.5_f32), Color32::from_rgb(16, 18, 22));
        p.text(Pos2::new(gr_bay.center().x, gr_bay.bottom() - 10.0_f32), Align2::CENTER_CENTER, "GR", FontId::proportional(9.2_f32), Color32::from_rgb(16, 18, 22));

        p.rect_stroke(rect, 2.0_f32, Stroke::new(1.4_f32, Color32::from_rgb(28, 30, 34)), StrokeKind::Inside);
    }

    // --- Interactive Controls ---
    let ink = Color32::from_rgb(16, 18, 22);
    let f_top = inner.top() + 10.0_f32;
    let f_bot = inner.bottom() - 22.0_f32;
    let f_w = 32.0_f32;

    // Left Bay: STEREO LINK & AUTO GAIN buttons + INPUT GAIN & OUTPUT GAIN faders
    let btn_x = left_bay.left() + left_bay.width() * 0.19_f32;
    if hw_square_illuminated_button_at(
        ui,
        ("lim_link", slot.index),
        Pos2::new(btn_x, left_bay.top() + left_bay.height() * 0.25_f32),
        22.0_f32,
        &mut slot.lim_stereo_link,
        Color32::from_rgb(110, 255, 40),
        "STEREO",
        "LINK",
        ink,
        fx_param_tooltip(FxType::PrecisionLimiter, "LIM_STEREO_LINK"),
    )
    .changed()
    {
        changed = true;
    }
    if hw_square_illuminated_button_at(
        ui,
        ("lim_auto", slot.index),
        Pos2::new(btn_x, left_bay.top() + left_bay.height() * 0.67_f32),
        22.0_f32,
        &mut slot.lim_auto_gain,
        Color32::from_rgb(120, 245, 70),
        "AUTO",
        "GAIN",
        ink,
        fx_param_tooltip(FxType::PrecisionLimiter, "LIM_AUTO_GAIN"),
    )
    .changed()
    {
        changed = true;
    }

    let in_fader_r = Rect::from_min_max(
        Pos2::new(left_bay.left() + left_bay.width() * 0.50_f32 - f_w * 0.5_f32, f_top),
        Pos2::new(left_bay.left() + left_bay.width() * 0.50_f32 + f_w * 0.5_f32, f_bot),
    );
    let out_fader_r = Rect::from_min_max(
        Pos2::new(left_bay.left() + left_bay.width() * 0.81_f32 - f_w * 0.5_f32, f_top),
        Pos2::new(left_bay.left() + left_bay.width() * 0.81_f32 + f_w * 0.5_f32, f_bot),
    );
    if hw_v_fader_at(
        ui, ("lim_in", slot.index), in_fader_r,
        &mut slot.lim_input_db, 0.0_f32, 18.0_f32, 5.0_f32, 0.5_f32, false,
        "INPUT GAIN", ink,
        |v| format!("IN +{:.1} dB", v),
        fx_param_tooltip(FxType::PrecisionLimiter, "LIM_INPUT"),
    ).changed() { changed = true; }
    if hw_v_fader_at(
        ui, ("lim_out", slot.index), out_fader_r,
        &mut slot.lim_output_db, -18.0_f32, 0.0_f32, -0.5_f32, 0.5_f32, false,
        "OUTPUT GAIN", ink,
        |v| format!("OUT {:.1} dB", v),
        fx_param_tooltip(FxType::PrecisionLimiter, "LIM_OUTPUT"),
    ).changed() { changed = true; }

    // Right Bay: SQUEEZE, KNEE, ATTACK, RELEASE faders
    let r_xs = [0.14_f32, 0.38_f32, 0.62_f32, 0.86_f32];
    let fader_rect = |fx: f32| -> Rect {
        let cx = right_bay.left() + right_bay.width() * fx;
        Rect::from_min_max(Pos2::new(cx - f_w * 0.5_f32, f_top), Pos2::new(cx + f_w * 0.5_f32, f_bot))
    };
    if hw_v_fader_at(
        ui, ("lim_sq", slot.index), fader_rect(r_xs[0]),
        &mut slot.lim_squeeze, 0.0_f32, 100.0_f32, 20.0_f32, 2.0_f32, false,
        "SQUEEZE", ink,
        |v| format!("SQ {:.0}%", v),
        fx_param_tooltip(FxType::PrecisionLimiter, "LIM_SQUEEZE"),
    ).changed() { changed = true; }
    if hw_v_fader_at(
        ui, ("lim_knee", slot.index), fader_rect(r_xs[1]),
        &mut slot.lim_knee_db, 0.0_f32, 10.0_f32, 4.0_f32, 1.0_f32, false,
        "KNEE", ink,
        |v| format!("KNEE {:.0} dB", v),
        fx_param_tooltip(FxType::PrecisionLimiter, "LIM_KNEE"),
    ).changed() { changed = true; }
    if hw_v_fader_at(
        ui, ("lim_att", slot.index), fader_rect(r_xs[2]),
        &mut slot.lim_attack_ms, 0.05_f32, 1.0_f32, 0.20_f32, 0.0_f32, true,
        "ATTACK", ink,
        |v| format!("ATT {:.2} ms", v),
        fx_param_tooltip(FxType::PrecisionLimiter, "LIM_ATTACK"),
    ).changed() { changed = true; }
    if hw_v_fader_at(
        ui, ("lim_rel", slot.index), fader_rect(r_xs[3]),
        &mut slot.lim_release_ms, 20.0_f32, 2000.0_f32, 120.0_f32, 0.0_f32, true,
        "RELEASE", ink,
        |v| format!("REL {:.0} ms", v),
        fx_param_tooltip(FxType::PrecisionLimiter, "LIM_RELEASE"),
    ).changed() { changed = true; }

    changed
}

/// Interactive EMT 250 style vertical lever slot with glossy red or silver thumb cap.
/// Returns `(drag_px, scroll_scale, double_clicked)`.
#[allow(clippy::too_many_arguments)]
fn draw_emt_lever_at(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    slot_rect: Rect,
    norm_val: f32,
    red_cap: bool,
    hud_text: &str,
    tooltip: &str,
) -> (f32, f32, bool) {
    let resp = ui.interact(slot_rect, ui.make_persistent_id(id_salt), Sense::click_and_drag());
    let mut drag_px = 0.0_f32;
    let mut scroll_scale = 0.0_f32;
    let dbl = resp.double_clicked();
    if resp.dragged() {
        let fine = if ui.input(|i| i.modifiers.shift) { 0.30_f32 } else { 1.0_f32 };
        drag_px = -resp.drag_delta().y * fine;
    } else if resp.hovered() {
        let sc = crate::widgets::scroll_step_scale(ui.input(|i| i.raw_scroll_delta.y));
        if sc != 0.0_f32 {
            let fine = if ui.input(|i| i.modifiers.shift) { 0.30_f32 } else { 1.0_f32 };
            scroll_scale = sc * fine;
        }
    }

    if ui.is_rect_visible(slot_rect.expand(6.0_f32)) {
        let p = ui.painter();
        p.rect_filled(slot_rect, 6.0_f32, Color32::from_rgb(18, 20, 22));
        p.rect_stroke(
            slot_rect,
            6.0_f32,
            Stroke::new(
                1.3_f32,
                if resp.hovered() || resp.dragged() {
                    Color32::from_rgb(245, 195, 75)
                } else {
                    Color32::from_rgb(92, 96, 102)
                },
            ),
            StrokeKind::Inside,
        );
        let pad_y = 14.0_f32;
        let y_top = slot_rect.top() + pad_y;
        let y_bot = slot_rect.bottom() - pad_y;
        let cx = slot_rect.center().x;
        p.rect_filled(
            Rect::from_min_max(Pos2::new(cx - 2.5_f32, y_top - 4.0_f32), Pos2::new(cx + 2.5_f32, y_bot + 4.0_f32)),
            2.0_f32,
            Color32::from_rgb(4, 5, 6),
        );
        p.line_segment(
            [Pos2::new(cx - 3.0_f32, y_top - 4.0_f32), Pos2::new(cx - 3.0_f32, y_bot + 4.0_f32)],
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 55)),
        );

        let cy = y_bot - norm_val.clamp(0.0_f32, 1.0_f32) * (y_bot - y_top);
        let cap_r = Rect::from_center_size(Pos2::new(cx, cy), Vec2::new((slot_rect.width() * 0.62_f32).clamp(16.0_f32, 24.0_f32), 26.0_f32));
        p.rect_filled(cap_r.translate(Vec2::new(1.5_f32, 3.0_f32)), 2.5_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 155));
        if red_cap {
            draw_v_gradient(p, cap_r, Color32::from_rgb(235, 38, 32), Color32::from_rgb(138, 14, 12), Color32::from_rgb(56, 6, 6), 2.5_f32);
        } else {
            draw_v_gradient(p, cap_r, Color32::from_rgb(238, 242, 246), Color32::from_rgb(154, 158, 166), Color32::from_rgb(68, 72, 78), 2.5_f32);
        }
        p.line_segment(
            [Pos2::new(cap_r.left() + 2.0_f32, cy), Pos2::new(cap_r.right() - 2.0_f32, cy)],
            Stroke::new(2.2_f32, Color32::WHITE),
        );
        p.rect_stroke(cap_r, 2.5_f32, Stroke::new(1.0_f32, Color32::from_rgb(24, 24, 28)), StrokeKind::Inside);
    }
    if resp.hovered() || resp.dragged() {
        draw_knob_hud(ui, Pos2::new(slot_rect.center().x, slot_rect.top() - 2.0_f32), hud_text, Color32::from_rgb(255, 95, 85));
    }
    let _ = resp.on_hover_text(format!("{tooltip}\nAktuell: {hud_text}\n(Ziehen / Mausrad, Shift = Fein, Doppelklick = Reset)"));
    (drag_px, scroll_scale, dbl)
}

/// Interactive LED ladder column for EMT 250 Layer 1 (red) / Layer 2 (green) values.
/// Strictly non-overlapping with the adjacent lever; returns `(drag_px, scroll_scale, clicked_idx, double_clicked)`.
#[allow(clippy::too_many_arguments)]
fn draw_emt_led_column_at(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    col_rect: Rect,
    labels: &[&str],
    active_idx: Option<usize>,
    labels_on_left: bool,
    green_leds: bool,
    hud_text: &str,
    tooltip: &str,
) -> (f32, f32, Option<usize>, bool) {
    let n = labels.len().max(2);
    // Keep hit area strictly inside col_rect so it never overlaps the lever next to it
    let resp = ui.interact(col_rect, ui.make_persistent_id(id_salt), Sense::click_and_drag());
    let mut drag_px = 0.0_f32;
    let mut scroll_scale = 0.0_f32;
    let mut clicked_idx = None;
    let dbl = resp.double_clicked();

    if resp.dragged() {
        let fine = if ui.input(|i| i.modifiers.shift) { 0.30_f32 } else { 1.0_f32 };
        drag_px = -resp.drag_delta().y * fine;
    } else if resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t = ((col_rect.bottom() - pos.y) / col_rect.height().max(1.0_f32)).clamp(0.0_f32, 1.0_f32);
            clicked_idx = Some((t * (n - 1) as f32).round() as usize);
        }
    } else if resp.hovered() {
        let sc = crate::widgets::scroll_step_scale(ui.input(|i| i.raw_scroll_delta.y));
        if sc != 0.0_f32 {
            let fine = if ui.input(|i| i.modifiers.shift) { 0.30_f32 } else { 1.0_f32 };
            scroll_scale = sc * fine;
        }
    }

    if ui.is_rect_visible(col_rect.expand2(Vec2::new(24.0_f32, 12.0_f32))) {
        let p = ui.painter();
        let on_col = if green_leds { Color32::from_rgb(70, 255, 65) } else { Color32::from_rgb(255, 45, 38) };
        let off_col = if green_leds { Color32::from_rgb(26, 95, 42) } else { Color32::from_rgb(138, 22, 18) };
        let lr = if n > 10 { 2.8_f32 } else { 3.5_f32 };
        let led_x = if labels_on_left { col_rect.right() - lr - 2.0_f32 } else { col_rect.left() + lr + 2.0_f32 };

        for (i, &lbl) in labels.iter().enumerate() {
            let frac = i as f32 / (n - 1) as f32;
            let y = col_rect.bottom() - frac * col_rect.height();
            let is_on = active_idx == Some(i);
            draw_jewel_led(p, Pos2::new(led_x, y), lr, if is_on { on_col } else { off_col }, is_on);
            if !lbl.is_empty() {
                let tx = if labels_on_left { led_x - lr - 5.0_f32 } else { led_x + lr + 5.0_f32 };
                let align = if labels_on_left { Align2::RIGHT_CENTER } else { Align2::LEFT_CENTER };
                p.text(
                    Pos2::new(tx, y),
                    align,
                    lbl,
                    FontId::proportional(if n > 10 { 7.8_f32 } else { 8.6_f32 }),
                    if is_on { Color32::WHITE } else { Color32::from_rgb(218, 222, 226) },
                );
            }
        }
    }
    if resp.hovered() || resp.dragged() {
        let accent = if green_leds { Color32::from_rgb(80, 245, 110) } else { Color32::from_rgb(255, 95, 85) };
        draw_knob_hud(ui, Pos2::new(col_rect.center().x, col_rect.top() - 4.0_f32), hud_text, accent);
    }
    let _ = resp.on_hover_text(format!("{tooltip}\nAktuell: {hud_text}\n(Ziehen / Mausrad, Klick = LED, Shift = Fein, Doppelklick = Reset)"));
    (drag_px, scroll_scale, clicked_idx, dbl)
}

/// Behringer X32 Vintage Reverb / Hallgerät (EMT 250) bespoke 19" matte-black & crimson-handle faceplate.
fn render_vintage_reverb_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    _out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let w = avail_w.max(420.0_f32);
    let h = (w * 0.285_f32).clamp(184.0_f32, 232.0_f32);
    let (rect, _bg_resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());

    let right_bar_w = (w * 0.088_f32).clamp(48.0_f32, 74.0_f32);
    let face = Rect::from_min_max(rect.min, Pos2::new(rect.right() - right_bar_w, rect.bottom()));
    let status_box = Rect::from_min_max(
        Pos2::new(face.left() + face.width() * 0.04_f32, face.top() + h * 0.14_f32),
        Pos2::new(face.left() + face.width() * 0.148_f32, face.top() + h * 0.65_f32),
    );

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        // Matte-black EMT 250 chassis
        draw_brushed_metal_plate(
            p,
            face,
            Color32::from_rgb(38, 40, 42),
            Color32::from_rgb(28, 30, 32),
            Color32::from_rgb(20, 22, 24),
            5,
            false,
        );
        // Right crimson vertical wing + vertical chrome grab handle
        let wing = Rect::from_min_max(Pos2::new(face.right(), rect.top()), rect.max);
        p.rect_filled(wing, 0.0_f32, Color32::from_rgb(16, 16, 18));
        p.rect_filled(
            Rect::from_min_max(wing.min, Pos2::new(wing.left() + 10.0_f32, wing.bottom())),
            0.0_f32,
            Color32::from_rgb(162, 18, 22),
        );
        p.rect_filled(
            Rect::from_min_max(wing.min, Pos2::new(wing.right(), wing.top() + 8.0_f32)),
            0.0_f32,
            Color32::from_rgb(162, 18, 22),
        );
        p.rect_filled(
            Rect::from_min_max(Pos2::new(wing.left(), wing.bottom() - 8.0_f32), wing.max),
            0.0_f32,
            Color32::from_rgb(162, 18, 22),
        );
        draw_rack_handle(
            p,
            Rect::from_center_size(Pos2::new(wing.center().x + 4.0_f32, wing.center().y), Vec2::new(10.0_f32, h * 0.78_f32)),
        );

        // Title header centered over right levers
        p.text(
            Pos2::new(face.left() + face.width() * 0.65_f32, face.top() + h * 0.095_f32),
            Align2::CENTER_CENTER,
            "Vintage Reverb / Hallgerät",
            FontId::proportional((h * 0.088_f32).clamp(13.0_f32, 19.0_f32)),
            Color32::from_rgb(242, 244, 246),
        );

        // White-outlined status box on left
        p.rect_stroke(status_box, 6.0_f32, Stroke::new(1.2_f32, Color32::from_rgb(212, 216, 220)), StrokeKind::Inside);

        // Live 0dB / -6dB / -12dB input LEDs inside status box
        let peak_db = in_db[0].max(in_db[1]);
        let mx = status_box.left() + 14.0_f32;
        for (i, (lbl, thr, col)) in [
            ("0dB", -1.5_f32, Color32::from_rgb(255, 45, 38)),
            ("-6dB", -8.0_f32, Color32::from_rgb(65, 220, 75)),
            ("-12dB", -18.0_f32, Color32::from_rgb(65, 220, 75)),
        ]
        .iter()
        .enumerate()
        {
            let ly = status_box.top() + status_box.height() * (0.40_f32 + i as f32 * 0.11_f32);
            draw_jewel_led(p, Pos2::new(mx, ly), 3.3_f32, *col, peak_db >= *thr);
            p.text(Pos2::new(status_box.right() - 10.0_f32, ly), Align2::RIGHT_CENTER, *lbl, FontId::proportional(8.2_f32), Color32::from_rgb(228, 232, 236));
        }

        // Bottom parameter captions
        let cap_y = face.bottom() - 11.0_f32;
        let f_sz = (h * 0.048_f32).clamp(8.5_f32, 10.5_f32);
        let fw = face.width();
        for (fx, txt) in [
            (0.215_f32, "Decay"), (0.31_f32, "Predelay"),
            (0.415_f32, "Lo Multi"), (0.515_f32, "Lo Cut"),
            (0.625_f32, "Hi Multi"), (0.725_f32, "Hi Cut"),
            (0.835_f32, "Modulate"), (0.945_f32, "Level"),
        ] {
            p.text(Pos2::new(face.left() + fw * fx, cap_y), Align2::CENTER_CENTER, txt, FontId::proportional(f_sz), Color32::from_rgb(240, 242, 246));
        }

        p.rect_stroke(rect, 2.0_f32, Stroke::new(1.4_f32, Color32::from_rgb(12, 12, 14)), StrokeKind::Inside);
    }

    // Status box interactive toggles: VINTAGE + Front / Rear
    let vx = status_box.left() + 14.0_f32;
    let vy = status_box.top() + status_box.height() * 0.17_f32;
    let vr = ui.interact(Rect::from_min_max(Pos2::new(status_box.left() + 4.0_f32, vy - 10.0_f32), Pos2::new(status_box.right() - 4.0_f32, vy + 10.0_f32)), ui.make_persistent_id(("vrev_vintage", slot.index)), Sense::click());
    if vr.clicked() {
        slot.vrev_vintage = !slot.vrev_vintage;
        changed = true;
    }
    draw_jewel_led(ui.painter(), Pos2::new(vx, vy), 3.6_f32, Color32::from_rgb(255, 50, 42), slot.vrev_vintage);
    ui.painter().text(Pos2::new(vx + 10.0_f32, vy), Align2::LEFT_CENTER, "VINTAGE", FontId::proportional(8.4_f32), if slot.vrev_vintage { Color32::WHITE } else { Color32::from_rgb(165, 168, 172) });
    let _ = vr.on_hover_text(fx_param_tooltip(FxType::VintageReverb, "VREV_VINTAGE"));

    let fry = status_box.top() + status_box.height() * 0.80_f32;
    let frr = ui.interact(Rect::from_min_max(Pos2::new(status_box.left() + 4.0_f32, fry - 16.0_f32), Pos2::new(status_box.right() - 4.0_f32, fry + 16.0_f32)), ui.make_persistent_id(("vrev_fr", slot.index)), Sense::click());
    if frr.clicked() {
        slot.vrev_rear = !slot.vrev_rear;
        changed = true;
    }
    draw_jewel_led(ui.painter(), Pos2::new(vx, fry - 6.0_f32), 3.3_f32, Color32::from_rgb(70, 255, 65), !slot.vrev_rear);
    ui.painter().text(Pos2::new(vx + 10.0_f32, fry - 6.0_f32), Align2::LEFT_CENTER, "Front", FontId::proportional(8.4_f32), if !slot.vrev_rear { Color32::WHITE } else { Color32::from_rgb(165, 168, 172) });
    draw_jewel_led(ui.painter(), Pos2::new(vx, fry + 8.0_f32), 3.3_f32, Color32::from_rgb(70, 255, 65), slot.vrev_rear);
    ui.painter().text(Pos2::new(vx + 10.0_f32, fry + 8.0_f32), Align2::LEFT_CENTER, "Rear", FontId::proportional(8.4_f32), if slot.vrev_rear { Color32::WHITE } else { Color32::from_rgb(165, 168, 172) });
    let _ = frr.on_hover_text(fx_param_tooltip(FxType::VintageReverb, "VREV_FRONT_REAR"));

    // Helper accumulator per lever so slow drags smoothly step discrete LEDs
    let fw = face.width();
    let lever_w = (fw * 0.045_f32).clamp(24.0_f32, 34.0_f32);
    let lever_top_1 = face.top() + h * 0.07_f32;
    let lever_top_2 = face.top() + h * 0.19_f32;
    let lever_bot = face.bottom() - 22.0_f32;

    // Calm unified accumulator folding both drag_px and scroll_scale smoothly (no trackpad jumpiness)
    let step_acc = |ui: &mut Ui, id_key: &str, drag_px: f32, scroll_s: f32, px_per_step: f32| -> i32 {
        let total = drag_px + scroll_s * 12.0_f32;
        if total.abs() < 1e-4_f32 {
            return 0;
        }
        let aid = ui.make_persistent_id(("vrev_acc", slot.index, id_key));
        let mut acc = ui.data_mut(|d| d.get_temp::<f32>(aid).unwrap_or(0.0_f32)) + total;
        let k = (acc / px_per_step).trunc();
        if k.abs() >= 1.0_f32 {
            acc -= k * px_per_step;
        }
        ui.data_mut(|d| d.insert_temp(aid, acc));
        k as i32
    };

    // 1. Decay (16 exact steps, red lever) + Predelay (13 exact 10ms steps, green LEDs)
    const DECAY_LBLS: [&str; 16] = ["0.4", "0.6", "0.8", "1.0", "1.2", "1.5", "1.8", "2.0", "2.2", "2.5", "2.8", "3.0", "3.3", "3.6", "4.0", "4.5"];
    let dec_hud = format!("DECAY {} s", DECAY_LBLS[(slot.vrev_decay_idx as usize).min(15)]);
    let l1_r = Rect::from_min_max(Pos2::new(face.left() + fw * 0.258_f32 - lever_w * 0.5_f32, lever_top_1), Pos2::new(face.left() + fw * 0.258_f32 + lever_w * 0.5_f32, lever_bot));
    let (dp1, sc1, dbl1) = draw_emt_lever_at(ui, ("vrev_dec_l", slot.index), l1_r, slot.vrev_decay_idx as f32 / 15.0_f32, true, &dec_hud, fx_param_tooltip(FxType::VintageReverb, "DECAY"));
    let (dp1_c, sc1_c, clk1, dbl1_c) = draw_emt_led_column_at(ui, ("vrev_dec_led", slot.index), Rect::from_min_max(Pos2::new(l1_r.left() - 36.0_f32, lever_top_1 + 4.0_f32), Pos2::new(l1_r.left() - 3.0_f32, lever_bot - 4.0_f32)), &DECAY_LBLS, Some(slot.vrev_decay_idx as usize), true, false, &dec_hud, fx_param_tooltip(FxType::VintageReverb, "DECAY"));
    if dbl1 || dbl1_c { slot.vrev_decay_idx = 7; changed = true; }
    else if let Some(i) = clk1 { slot.vrev_decay_idx = i as u8; changed = true; }
    else {
        let s = step_acc(ui, "dec", dp1 + dp1_c, sc1 + sc1_c, 12.0_f32);
        if s != 0 { slot.vrev_decay_idx = (slot.vrev_decay_idx as i32 + s).clamp(0, 15) as u8; changed = true; }
    }

    const PD_LBLS: [&str; 13] = ["0", "10", "20", "30", "40", "50", "60", "70", "80", "90", "100", "110", "120"];
    let pd_idx = ((slot.rev_pre_delay_ms / 10.0_f32).round() as usize).min(12);
    let pd_hud = format!("PREDELAY {:.0} ms", slot.rev_pre_delay_ms);
    let (dp_pd, sc_pd, clk_pd, dbl_pd) = draw_emt_led_column_at(ui, ("vrev_pd_led", slot.index), Rect::from_min_max(Pos2::new(l1_r.right() + 3.0_f32, lever_top_2 + 4.0_f32), Pos2::new(l1_r.right() + 36.0_f32, lever_bot - 4.0_f32)), &PD_LBLS, Some(pd_idx), false, true, &pd_hud, fx_param_tooltip(FxType::VintageReverb, "VREV_PREDELAY"));
    if dbl_pd { slot.rev_pre_delay_ms = 40.0_f32; changed = true; }
    else if let Some(i) = clk_pd { slot.rev_pre_delay_ms = i as f32 * 10.0_f32; changed = true; }
    else {
        let s = step_acc(ui, "pd", dp_pd, sc_pd, 14.0_f32);
        if s != 0 { slot.rev_pre_delay_ms = ((pd_idx as i32 + s).clamp(0, 12) as f32) * 10.0_f32; changed = true; }
    }

    // 2. Lo Multi (4 exact steps) + Lo Cut (variable 10..500 Hz logarithmic with intermediate values!)
    const LO_LBLS: [&str; 4] = ["X0.5", "X1.0", "X1.5", "X2.0"];
    let lo_hud = format!("LO MULTI {}", LO_LBLS[(slot.vrev_lo_mult_idx as usize).min(3)]);
    let l2_r = Rect::from_min_max(Pos2::new(face.left() + fw * 0.462_f32 - lever_w * 0.5_f32, lever_top_2), Pos2::new(face.left() + fw * 0.462_f32 + lever_w * 0.5_f32, lever_bot));
    let (dp2, sc2, dbl2) = draw_emt_lever_at(ui, ("vrev_lo_l", slot.index), l2_r, slot.vrev_lo_mult_idx as f32 / 3.0_f32, false, &lo_hud, fx_param_tooltip(FxType::VintageReverb, "VROOM_LO_MULT"));
    let (dp2_c, sc2_c, clk2, dbl2_c) = draw_emt_led_column_at(ui, ("vrev_lo_led", slot.index), Rect::from_min_max(Pos2::new(l2_r.left() - 42.0_f32, lever_top_2 + 12.0_f32), Pos2::new(l2_r.left() - 3.0_f32, lever_bot - 12.0_f32)), &LO_LBLS, Some(slot.vrev_lo_mult_idx as usize), true, false, &lo_hud, fx_param_tooltip(FxType::VintageReverb, "VROOM_LO_MULT"));
    if dbl2 || dbl2_c { slot.vrev_lo_mult_idx = 1; changed = true; }
    else if let Some(i) = clk2 { slot.vrev_lo_mult_idx = i as u8; changed = true; }
    else {
        let s = step_acc(ui, "lo", dp2 + dp2_c, sc2 + sc2_c, 32.0_f32);
        if s != 0 { slot.vrev_lo_mult_idx = (slot.vrev_lo_mult_idx as i32 + s).clamp(0, 3) as u8; changed = true; }
    }

    const LC_VALS: [f32; 4] = [10.0, 50.0, 200.0, 500.0];
    const LC_LBLS: [&str; 4] = ["10Hz", "50Hz", "200Hz", "500Hz"];
    let lc_idx = LC_VALS.iter().enumerate().min_by(|a, b| (a.1.ln() - slot.rev_low_cut_hz.max(10.0_f32).ln()).abs().total_cmp(&(b.1.ln() - slot.rev_low_cut_hz.max(10.0_f32).ln()).abs())).map(|x| x.0).unwrap_or(1);
    let lc_hud = format!("LO CUT {:.0} Hz", slot.rev_low_cut_hz);
    let (dp_lc, sc_lc, clk_lc, dbl_lc) = draw_emt_led_column_at(ui, ("vrev_lc_led", slot.index), Rect::from_min_max(Pos2::new(l2_r.right() + 3.0_f32, lever_top_2 + 12.0_f32), Pos2::new(l2_r.right() + 44.0_f32, lever_bot - 12.0_f32)), &LC_LBLS, Some(lc_idx), false, true, &lc_hud, fx_param_tooltip(FxType::VintageReverb, "VREV_LO_CUT"));
    if dbl_lc { slot.rev_low_cut_hz = 50.0_f32; changed = true; }
    else if let Some(i) = clk_lc { slot.rev_low_cut_hz = LC_VALS[i]; changed = true; }
    else if dp_lc.abs() > 0.0_f32 || sc_lc.abs() > 0.0_f32 {
        let dt = (dp_lc + sc_lc * 8.0_f32) / 180.0_f32;
        let t = (val_to_norm(slot.rev_low_cut_hz, 10.0_f32, 500.0_f32, true) + dt).clamp(0.0_f32, 1.0_f32);
        slot.rev_low_cut_hz = norm_to_val(t, 10.0_f32, 500.0_f32, true);
        changed = true;
    }

    // 3. Hi Multi (4 exact steps) + Hi Cut (variable 10..20 kHz logarithmic with intermediate values!)
    const HI_LBLS: [&str; 4] = ["X0.25", "X0.33", "X0.5", "max"];
    let hi_hud = format!("HI MULTI {}", HI_LBLS[(slot.vrev_hi_mult_idx as usize).min(3)]);
    let l3_r = Rect::from_min_max(Pos2::new(face.left() + fw * 0.672_f32 - lever_w * 0.5_f32, lever_top_2), Pos2::new(face.left() + fw * 0.672_f32 + lever_w * 0.5_f32, lever_bot));
    let (dp3, sc3, dbl3) = draw_emt_lever_at(ui, ("vrev_hi_l", slot.index), l3_r, slot.vrev_hi_mult_idx as f32 / 3.0_f32, false, &hi_hud, fx_param_tooltip(FxType::VintageReverb, "VROOM_HI_MULT"));
    let (dp3_c, sc3_c, clk3, dbl3_c) = draw_emt_led_column_at(ui, ("vrev_hi_led", slot.index), Rect::from_min_max(Pos2::new(l3_r.left() - 42.0_f32, lever_top_2 + 12.0_f32), Pos2::new(l3_r.left() - 3.0_f32, lever_bot - 12.0_f32)), &HI_LBLS, Some(slot.vrev_hi_mult_idx as usize), true, false, &hi_hud, fx_param_tooltip(FxType::VintageReverb, "VROOM_HI_MULT"));
    if dbl3 || dbl3_c { slot.vrev_hi_mult_idx = 2; changed = true; }
    else if let Some(i) = clk3 { slot.vrev_hi_mult_idx = i as u8; changed = true; }
    else {
        let s = step_acc(ui, "hi", dp3 + dp3_c, sc3 + sc3_c, 32.0_f32);
        if s != 0 { slot.vrev_hi_mult_idx = (slot.vrev_hi_mult_idx as i32 + s).clamp(0, 3) as u8; changed = true; }
    }

    const HC_VALS: [f32; 4] = [10000.0, 13000.0, 16000.0, 20000.0];
    const HC_LBLS: [&str; 4] = ["10kHz", "13kHz", "16kHz", "20kHz"];
    let hc_idx = HC_VALS.iter().enumerate().min_by(|a, b| (a.1 - slot.vrev_hi_cut_hz).abs().total_cmp(&(b.1 - slot.vrev_hi_cut_hz).abs())).map(|x| x.0).unwrap_or(1);
    let hc_hud = format!("HI CUT {:.1} kHz", slot.vrev_hi_cut_hz / 1000.0_f32);
    let (dp_hc, sc_hc, clk_hc, dbl_hc) = draw_emt_led_column_at(ui, ("vrev_hc_led", slot.index), Rect::from_min_max(Pos2::new(l3_r.right() + 3.0_f32, lever_top_2 + 12.0_f32), Pos2::new(l3_r.right() + 44.0_f32, lever_bot - 12.0_f32)), &HC_LBLS, Some(hc_idx), false, true, &hc_hud, fx_param_tooltip(FxType::VintageReverb, "VREV_HI_CUT"));
    if dbl_hc { slot.vrev_hi_cut_hz = 13000.0_f32; changed = true; }
    else if let Some(i) = clk_hc { slot.vrev_hi_cut_hz = HC_VALS[i]; changed = true; }
    else if dp_hc.abs() > 0.0_f32 || sc_hc.abs() > 0.0_f32 {
        let dt = (dp_hc + sc_hc * 8.0_f32) / 180.0_f32;
        let t = (val_to_norm(slot.vrev_hi_cut_hz, 10000.0_f32, 20000.0_f32, true) + dt).clamp(0.0_f32, 1.0_f32);
        slot.vrev_hi_cut_hz = norm_to_val(t, 10000.0_f32, 20000.0_f32, true);
        changed = true;
    }

    // 4. Modulate (0..100% in 2% steps, all LEDs off at 0%) + Level (-12..+12 dB in 0.5 dB steps)
    let mod_pct = (slot.rev_mod_depth * 100.0_f32).clamp(0.0_f32, 100.0_f32);
    let mod_hud = format!("MOD {:.0}%", mod_pct);
    let l4_r = Rect::from_min_max(Pos2::new(face.left() + fw * 0.892_f32 - lever_w * 0.5_f32, lever_top_2), Pos2::new(face.left() + fw * 0.892_f32 + lever_w * 0.5_f32, lever_bot));
    let (dp4, sc4, dbl4) = draw_emt_lever_at(ui, ("vrev_mod_l", slot.index), l4_r, slot.rev_mod_depth.clamp(0.0_f32, 1.0_f32), false, &mod_hud, fx_param_tooltip(FxType::VintageReverb, "MOD DEPTH"));
    const MOD_LBLS: [&str; 4] = ["25%", "50%", "75%", "100%"];
    let mod_led_idx = if mod_pct < 12.5_f32 {
        None
    } else if mod_pct < 37.5_f32 {
        Some(0)
    } else if mod_pct < 62.5_f32 {
        Some(1)
    } else if mod_pct < 87.5_f32 {
        Some(2)
    } else {
        Some(3)
    };
    let (dp4_c, sc4_c, clk4, dbl4_c) = draw_emt_led_column_at(ui, ("vrev_mod_led", slot.index), Rect::from_min_max(Pos2::new(l4_r.left() - 42.0_f32, lever_top_2 + 12.0_f32), Pos2::new(l4_r.left() - 3.0_f32, lever_bot - 12.0_f32)), &MOD_LBLS, mod_led_idx, true, false, &mod_hud, fx_param_tooltip(FxType::VintageReverb, "MOD DEPTH"));
    if dbl4 || dbl4_c { slot.rev_mod_depth = 0.25_f32; changed = true; }
    else if let Some(i) = clk4 { slot.rev_mod_depth = [0.25_f32, 0.50_f32, 0.75_f32, 1.0_f32][i]; changed = true; }
    else {
        let s = step_acc(ui, "mod", dp4 + dp4_c, sc4 + sc4_c, 3.6_f32);
        if s != 0 {
            let next_pct = (((mod_pct / 2.0_f32).round() + s as f32) * 2.0_f32).clamp(0.0_f32, 100.0_f32);
            slot.rev_mod_depth = next_pct / 100.0_f32;
            changed = true;
        }
    }

    const LVL_VALS: [f32; 4] = [-12.0, -4.0, 4.0, 12.0];
    const LVL_LBLS: [&str; 4] = ["-12dB", "-4 dB", "+4 dB", "+12dB"];
    let lvl_idx = LVL_VALS.iter().enumerate().min_by(|a, b| (a.1 - slot.vrev_level_db).abs().total_cmp(&(b.1 - slot.vrev_level_db).abs())).map(|x| x.0).unwrap_or(2);
    let lvl_hud = format!("LEVEL {:+.1} dB", slot.vrev_level_db);
    let (dp_lv, sc_lv, clk_lv, dbl_lv) = draw_emt_led_column_at(ui, ("vrev_lvl_led", slot.index), Rect::from_min_max(Pos2::new(l4_r.right() + 3.0_f32, lever_top_2 + 12.0_f32), Pos2::new(l4_r.right() + 44.0_f32, lever_bot - 12.0_f32)), &LVL_LBLS, Some(lvl_idx), false, true, &lvl_hud, fx_param_tooltip(FxType::VintageReverb, "VREV_LEVEL"));
    if dbl_lv { slot.vrev_level_db = 0.0_f32; changed = true; }
    else if let Some(i) = clk_lv { slot.vrev_level_db = LVL_VALS[i]; changed = true; }
    else {
        let s = step_acc(ui, "lvl", dp_lv, sc_lv, 3.8_f32);
        if s != 0 {
            slot.vrev_level_db = (((slot.vrev_level_db / 0.5_f32).round() + s as f32) * 0.5_f32).clamp(-12.0_f32, 12.0_f32);
            changed = true;
        }
    }

    changed
}

/// Behringer X32 Stereo Combinator (5-Band Multiband Compressor + SBC) bespoke 19" faceplate.
fn render_combinator_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    _in_db: [f32; 2],
    _out_db: [f32; 2],
    band_gr: [f32; 5],
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let w = avail_w.max(440.0_f32);
    let h = (w * 0.285_f32).clamp(186.0_f32, 236.0_f32);
    let (rect, _bg_resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());

    let ear_l = (w * 0.072_f32).clamp(48.0_f32, 68.0_f32);
    let ear_r = (w * 0.044_f32).clamp(28.0_f32, 42.0_f32);
    let inner = Rect::from_min_max(
        Pos2::new(rect.left() + ear_l, rect.top() + h * 0.065_f32),
        Pos2::new(rect.right() - ear_r, rect.bottom() - h * 0.065_f32),
    );
    let ctrl_bay = Rect::from_min_max(inner.min, Pos2::new(inner.left() + inner.width() * 0.72_f32, inner.bottom()));
    let meter_bay = Rect::from_min_max(Pos2::new(ctrl_bay.right() + 5.0_f32, inner.top()), inner.max);
    let blue_acc = Color32::from_rgb(102, 165, 240);

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        // Brushed light-silver aluminum outer frame
        draw_brushed_metal_plate(
            p,
            rect,
            Color32::from_rgb(208, 212, 216),
            Color32::from_rgb(228, 232, 236),
            Color32::from_rgb(196, 200, 206),
            8,
            false,
        );
        // 4 Black Phillips mounting screws on ears
        let sr = (h * 0.040_f32).clamp(4.5_f32, 6.8_f32);
        for &fy in &[0.27_f32, 0.73_f32] {
            draw_phillips_screw(p, Pos2::new(rect.left() + 12.0_f32, rect.top() + h * fy), sr, true);
            draw_phillips_screw(p, Pos2::new(rect.right() - 12.0_f32, rect.top() + h * fy), sr, true);
        }
        // Left ear branding
        p.text(Pos2::new(rect.left() + ear_l * 0.56_f32, rect.center().y - 6.0_f32), Align2::CENTER_CENTER, "STEREO", FontId::proportional(8.8_f32), Color32::from_rgb(24, 26, 30));
        p.text(Pos2::new(rect.left() + ear_l * 0.56_f32, rect.center().y + 6.0_f32), Align2::CENTER_CENTER, "COMBINATOR", FontId::proportional(7.5_f32), Color32::from_rgb(24, 26, 30));

        // Left dark charcoal control bay + Right black meter bay
        p.rect_filled(ctrl_bay, 10.0_f32, Color32::from_rgb(56, 58, 62));
        p.rect_stroke(ctrl_bay, 10.0_f32, Stroke::new(1.3_f32, Color32::from_rgb(28, 30, 34)), StrokeKind::Inside);
        p.rect_filled(meter_bay, 10.0_f32, Color32::from_rgb(10, 11, 13));
        p.rect_stroke(meter_bay, 10.0_f32, Stroke::new(1.3_f32, Color32::from_rgb(28, 30, 34)), StrokeKind::Inside);

        // Blue banner across middle of control bay
        p.text(
            Pos2::new(ctrl_bay.left() + ctrl_bay.width() * 0.58_f32, ctrl_bay.center().y - 1.0_f32),
            Align2::CENTER_CENTER,
            "AUTOMATIC SPECTRUM BALANCE CONTROL",
            FontId::proportional(8.4_f32),
            blue_acc,
        );

        // Right meter bay: "BAND GAIN REDUCTION" + 5 colored vertical bipolar LED columns
        p.text(Pos2::new(meter_bay.center().x, meter_bay.top() + 12.0_f32), Align2::CENTER_CENTER, "BAND GAIN REDUCTION", FontId::proportional(8.0_f32), Color32::WHITE);
        let band_cols = [
            Color32::from_rgb(240, 110, 110),
            Color32::from_rgb(245, 175, 100),
            Color32::from_rgb(225, 160, 235),
            Color32::from_rgb(155, 165, 245),
            Color32::from_rgb(65, 220, 215),
        ];
        let m_top = meter_bay.top() + 24.0_f32;
        let m_bot = meter_bay.bottom() - 32.0_f32;
        let m_h = (m_bot - m_top).max(40.0_f32);
        let col_gap = (meter_bay.width() - 18.0_f32) / 5.0_f32;
        let segs = 20usize;
        let seg_h = (m_h - (segs as f32 - 1.0_f32) * 1.0_f32) / segs as f32;
        for b in 0..5 {
            let x0 = meter_bay.left() + 10.0_f32 + b as f32 * col_gap;
            let bw = (col_gap * 0.52_f32).clamp(6.0_f32, 13.0_f32);
            let gr = band_gr[b].clamp(0.0_f32, 10.0_f32);
            let lit_down = gr.round() as usize;
            let c_on = band_cols[b];
            let c_off = Color32::from_rgb((c_on.r() as u16 / 4) as u8, (c_on.g() as u16 / 4) as u8, (c_on.b() as u16 / 4) as u8);
            for s in 0..segs {
                let y0 = m_top + s as f32 * (seg_h + 1.0_f32);
                let is_on = s >= 10 && (s - 10) < lit_down;
                p.rect_filled(Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(x0 + bw, y0 + seg_h)), 0.5_f32, if is_on { c_on } else { c_off });
            }
            // Small colored triangle arrow pointing to 0 dB center line
            let zy = m_top + m_h * 0.5_f32;
            p.add(Shape::convex_polygon(vec![Pos2::new(x0 - 5.0_f32, zy - 3.0_f32), Pos2::new(x0 - 5.0_f32, zy + 3.0_f32), Pos2::new(x0 - 1.0_f32, zy)], c_on, Stroke::NONE));
            if b < 4 {
                for (fy, lbl) in [(0.05_f32, "10"), (0.28_f32, "5"), (0.50_f32, "0"), (0.72_f32, "-5"), (0.95_f32, "-10")] {
                    p.text(Pos2::new(x0 + bw + 9.0_f32, m_top + m_h * fy), Align2::CENTER_CENTER, lbl, FontId::proportional(6.8_f32), Color32::from_rgb(225, 228, 232));
                }
            }
        }
        // Bottom 5-color spectrum bar (20..20k) shifting slightly with X-OVER
        let bar_r = Rect::from_min_max(Pos2::new(meter_bay.left() + 8.0_f32, meter_bay.bottom() - 24.0_f32), Pos2::new(meter_bay.right() - 8.0_f32, meter_bay.bottom() - 16.0_f32));
        let xo_shift = (slot.comb_xover / 50.0_f32) * 0.06_f32;
        let fracs = [0.0_f32, (0.22_f32 + xo_shift).clamp(0.10_f32, 0.35_f32), (0.44_f32 + xo_shift).clamp(0.28_f32, 0.58_f32), (0.66_f32 + xo_shift).clamp(0.50_f32, 0.78_f32), (0.84_f32 + xo_shift).clamp(0.72_f32, 0.92_f32), 1.0_f32];
        for b in 0..5 {
            let sr = Rect::from_min_max(Pos2::new(bar_r.left() + fracs[b] * bar_r.width(), bar_r.top()), Pos2::new(bar_r.left() + fracs[b + 1] * bar_r.width(), bar_r.bottom()));
            p.rect_filled(sr, 0.0_f32, band_cols[b]);
        }
        p.rect_stroke(bar_r, 1.0_f32, Stroke::new(0.8_f32, Color32::BLACK), StrokeKind::Inside);
        for (fx, lbl) in [(0.02_f32, "20"), (0.22_f32, "80"), (0.37_f32, "200"), (0.50_f32, "500"), (0.60_f32, "1k"), (0.72_f32, "2k"), (0.83_f32, "5k"), (0.91_f32, "10k"), (0.98_f32, "20k")] {
            p.text(Pos2::new(bar_r.left() + fx * bar_r.width(), meter_bay.bottom() - 8.5_f32), Align2::CENTER_CENTER, lbl, FontId::proportional(6.5_f32), Color32::WHITE);
        }

        p.rect_stroke(rect, 2.0_f32, Stroke::new(1.4_f32, Color32::from_rgb(24, 26, 30)), StrokeKind::Inside);
    }

    // --- Interactive Controls inside ctrl_bay ---
    let cw = ctrl_bay.width();
    let ch = ctrl_bay.height();
    let kr = (ch * 0.105_f32).min(cw * 0.036_f32).clamp(13.0_f32, 19.0_f32);
    let y_top = ctrl_bay.top() + ch * 0.21_f32;
    let y_bot = ctrl_bay.top() + ch * 0.74_f32;
    let t_xs = [0.095_f32, 0.255_f32, 0.415_f32, 0.575_f32, 0.735_f32, 0.895_f32];

    // Top row: MIX, ATT, REL, SPEED SBC, X-OVER, GLOBAL RATIO
    let mut mix_pct = slot.fx_mix * 100.0_f32;
    if hw_dot_black_knob_at(ui, ("cb_mix", slot.index), Pos2::new(ctrl_bay.left() + cw * t_xs[0], y_top), kr, &mut mix_pct, 0.0_f32, 100.0_f32, 100.0_f32, 2.0_f32, "", "", "", |v| format!("MIX {:.0}%", v), fx_param_tooltip(FxType::Combinator, "COMB_MIX")).changed() {
        slot.fx_mix = (mix_pct / 100.0_f32).clamp(0.0_f32, 1.0_f32); changed = true;
    }
    ui.painter().text(Pos2::new(ctrl_bay.left() + cw * t_xs[0], y_top + kr + 18.0_f32), Align2::CENTER_CENTER, "MIX", FontId::proportional(8.8_f32), Color32::WHITE);

    if hw_dot_black_knob_at(ui, ("cb_att", slot.index), Pos2::new(ctrl_bay.left() + cw * t_xs[1], y_top), kr, &mut slot.comb_attack, 0.0_f32, 19.0_f32, 6.0_f32, 1.0_f32, "", "", "", |v| format!("ATT {:.0}", v), fx_param_tooltip(FxType::Combinator, "COMB_ATT")).changed() {
        changed = true;
    }
    ui.painter().text(Pos2::new(ctrl_bay.left() + cw * t_xs[1], y_top + kr + 18.0_f32), Align2::CENTER_CENTER, "ATT", FontId::proportional(8.8_f32), Color32::WHITE);

    let mut rel_norm = val_to_norm(slot.comb_release_ms, 20.0_f32, 3000.0_f32, true);
    if hw_dot_black_knob_at(ui, ("cb_rel", slot.index), Pos2::new(ctrl_bay.left() + cw * t_xs[2], y_top), kr, &mut rel_norm, 0.0_f32, 1.0_f32, val_to_norm(250.0_f32, 20.0_f32, 3000.0_f32, true), 0.0_f32, "", "0.02", "3", |v| format!("REL {:.0} ms", norm_to_val(v, 20.0_f32, 3000.0_f32, true)), fx_param_tooltip(FxType::Combinator, "COMB_REL")).changed() {
        slot.comb_release_ms = norm_to_val(rel_norm, 20.0_f32, 3000.0_f32, true); changed = true;
    }
    ui.painter().text(Pos2::new(ctrl_bay.left() + cw * t_xs[2], y_top + kr + 18.0_f32), Align2::CENTER_CENTER, "REL", FontId::proportional(8.8_f32), Color32::WHITE);
    // AUTO release LED next to REL
    let auto_pos = Pos2::new(ctrl_bay.left() + cw * t_xs[2] + kr + 15.0_f32, y_top + kr + 11.0_f32);
    let ar = ui.interact(Rect::from_center_size(auto_pos, Vec2::new(26.0_f32, 18.0_f32)), ui.make_persistent_id(("cb_auto", slot.index)), Sense::click());
    if ar.clicked() { slot.comb_auto_rel = !slot.comb_auto_rel; changed = true; }
    draw_jewel_led(ui.painter(), auto_pos, 3.3_f32, Color32::from_rgb(255, 85, 75), slot.comb_auto_rel);
    ui.painter().text(Pos2::new(auto_pos.x, auto_pos.y + 8.5_f32), Align2::CENTER_CENTER, "AUTO", FontId::proportional(6.5_f32), Color32::WHITE);
    let _ = ar.on_hover_text(fx_param_tooltip(FxType::Combinator, "COMB_AUTO_REL"));

    if hw_dot_black_knob_at(ui, ("cb_sbc_s", slot.index), Pos2::new(ctrl_bay.left() + cw * t_xs[3], y_top), kr, &mut slot.comb_sbc_speed, 1.0_f32, 10.0_f32, 5.0_f32, 1.0_f32, "", "", "", |v| format!("SBC SPD {:.0}", v), fx_param_tooltip(FxType::Combinator, "COMB_SBC_SPEED")).changed() {
        changed = true;
    }
    ui.painter().text(Pos2::new(ctrl_bay.left() + cw * t_xs[3], y_top + kr + 18.0_f32), Align2::CENTER_CENTER, "SBC", FontId::proportional(8.8_f32), blue_acc);

    if hw_dot_black_knob_at(ui, ("cb_xo", slot.index), Pos2::new(ctrl_bay.left() + cw * t_xs[4], y_top), kr, &mut slot.comb_xover, -50.0_f32, 50.0_f32, 0.0_f32, 2.0_f32, "", "", "", |v| format!("X-OVER {:+.0}", v), fx_param_tooltip(FxType::Combinator, "COMB_XOVER")).changed() {
        changed = true;
    }
    ui.painter().text(Pos2::new(ctrl_bay.left() + cw * t_xs[4], y_top + kr + 18.0_f32), Align2::CENTER_CENTER, "X-OVER", FontId::proportional(8.6_f32), Color32::WHITE);

    const RATIO_LBLS: [&str; 14] = ["1.1:1", "1.2:1", "1.3:1", "1.5:1", "1.7:1", "2:1", "2.5:1", "3:1", "3.5:1", "4:1", "5:1", "7:1", "10:1", "LIM"];
    let mut r_idx_f = slot.comb_ratio_idx as f32;
    if hw_dot_black_knob_at(ui, ("cb_rat", slot.index), Pos2::new(ctrl_bay.left() + cw * t_xs[5], y_top), kr, &mut r_idx_f, 0.0_f32, 13.0_f32, 6.0_f32, 1.0_f32, "", "", "", |v| RATIO_LBLS[(v.round() as usize).min(13)].to_string(), fx_param_tooltip(FxType::Combinator, "COMB_RATIO")).changed() {
        slot.comb_ratio_idx = (r_idx_f.round() as u8).min(13); changed = true;
    }
    ui.painter().text(Pos2::new(ctrl_bay.left() + cw * t_xs[5], y_top + kr + 18.0_f32), Align2::CENTER_CENTER, "RATIO", FontId::proportional(8.8_f32), Color32::WHITE);

    // Bottom row: TRIM THRESH, TRIM GAIN, 4 rectangular switches, 5-band LED selector, BAND THRESH, BAND GAIN
    if hw_dot_black_knob_at(ui, ("cb_thr", slot.index), Pos2::new(ctrl_bay.left() + cw * t_xs[0], y_bot), kr, &mut slot.dyn_threshold_db, -40.0_f32, 0.0_f32, -6.0_f32, 0.5_f32, "", "-40", "0", |v| format!("THR {:.1} dB", v), fx_param_tooltip(FxType::Combinator, "COMB_THRESH")).changed() {
        changed = true;
    }
    ui.painter().text(Pos2::new(ctrl_bay.left() + cw * t_xs[0], y_bot + kr + 21.0_f32), Align2::CENTER_CENTER, "THRESH", FontId::proportional(8.6_f32), Color32::WHITE);

    if hw_dot_black_knob_at(ui, ("cb_gn", slot.index), Pos2::new(ctrl_bay.left() + cw * t_xs[1], y_bot), kr, &mut slot.dyn_output_db, -10.0_f32, 10.0_f32, 0.0_f32, 0.5_f32, "", "-10", "10", |v| format!("GAIN {:+.1} dB", v), fx_param_tooltip(FxType::Combinator, "COMB_GAIN")).changed() {
        changed = true;
    }
    ui.painter().text(Pos2::new(ctrl_bay.left() + cw * t_xs[1], y_bot + kr + 21.0_f32), Align2::CENTER_CENTER, "GAIN", FontId::proportional(8.6_f32), Color32::WHITE);

    // 4 stacked illuminated rectangular switches (SBC, 48 dB, SOLO, BYP)
    let sw_x = ctrl_bay.left() + cw * 0.365_f32;
    let mut is_byp = !slot.fx_active;
    for (i, (lbl, active_ref, lit_col, tip)) in [
        ("SBC", &mut slot.comb_sbc_on, Color32::from_rgb(0, 235, 255), fx_param_tooltip(FxType::Combinator, "COMB_SBC_ON")),
        ("48 dB", &mut slot.comb_slope_48db, Color32::from_rgb(255, 165, 25), fx_param_tooltip(FxType::Combinator, "COMB_SLOPE")),
        ("SOLO", &mut slot.comb_band_solo, Color32::from_rgb(255, 55, 45), fx_param_tooltip(FxType::Combinator, "COMB_SOLO")),
        ("BYP", &mut is_byp, Color32::from_rgb(255, 185, 35), fx_param_tooltip(FxType::Combinator, "COMB_BYP")),
    ]
    .into_iter()
    .enumerate()
    {
        let sy = ctrl_bay.top() + ch * (0.61_f32 + i as f32 * 0.088_f32);
        let sr_r = Rect::from_center_size(Pos2::new(sw_x, sy), Vec2::new(16.0_f32, 9.0_f32));
        let sr_resp = ui.interact(sr_r.expand2(Vec2::new(22.0_f32, 3.0_f32)), ui.make_persistent_id(("cb_sw", slot.index, i)), Sense::click());
        if sr_resp.clicked() { *active_ref = !*active_ref; changed = true; }
        ui.painter().rect_filled(sr_r, 1.5_f32, if *active_ref { lit_col } else { Color32::from_rgb(38, 40, 44) });
        ui.painter().rect_stroke(sr_r, 1.5_f32, Stroke::new(0.8_f32, Color32::from_rgb(18, 20, 22)), StrokeKind::Inside);
        ui.painter().text(Pos2::new(sr_r.right() + 6.0_f32, sy), Align2::LEFT_CENTER, lbl, FontId::proportional(7.8_f32), Color32::WHITE);
        let _ = sr_resp.on_hover_text(tip);
    }
    slot.fx_active = !is_byp;

    // Vertical 5-band clickable selector (HIGH .. LOW)
    let bsel_x = ctrl_bay.left() + cw * 0.545_f32;
    const BAND_LBLS: [&str; 5] = ["LOW", "LO-MID", "MID", "HI-MID", "HIGH"];
    for b_idx in 0..5usize {
        let rev_i = 4 - b_idx; // HIGH at top, LOW at bottom
        let by = ctrl_bay.top() + ch * (0.58_f32 + rev_i as f32 * 0.072_f32);
        let br = ui.interact(Rect::from_center_size(Pos2::new(bsel_x + 16.0_f32, by), Vec2::new(48.0_f32, 12.0_f32)), ui.make_persistent_id(("cb_bsel", slot.index, b_idx)), Sense::click());
        if br.clicked() { slot.comb_band_sel = b_idx as u8; changed = true; }
        let sel = (slot.comb_band_sel as usize).min(4) == b_idx;
        draw_jewel_led(ui.painter(), Pos2::new(bsel_x, by), 3.6_f32, if sel { Color32::from_rgb(255, 115, 105) } else { Color32::from_rgb(38, 40, 44) }, sel);
        ui.painter().text(Pos2::new(bsel_x + 9.0_f32, by), Align2::LEFT_CENTER, BAND_LBLS[b_idx], FontId::proportional(7.8_f32), if sel { Color32::WHITE } else { Color32::from_rgb(198, 202, 208) });
        let _ = br.on_hover_text(fx_param_tooltip(FxType::Combinator, "COMB_BAND_SEL"));
    }

    let sb = (slot.comb_band_sel as usize).min(4);
    if hw_dot_black_knob_at(ui, ("cb_bthr", slot.index), Pos2::new(ctrl_bay.left() + cw * 0.745_f32, y_bot), kr, &mut slot.comb_band_thr[sb], -10.0_f32, 10.0_f32, 0.0_f32, 0.5_f32, "", "-10", "10", |v| format!("{} THR {:+.1} dB", BAND_LBLS[sb], v), fx_param_tooltip(FxType::Combinator, "COMB_BAND_THR")).changed() {
        changed = true;
    }
    ui.painter().text(Pos2::new(ctrl_bay.left() + cw * 0.745_f32, y_bot + kr + 21.0_f32), Align2::CENTER_CENTER, "THRESH", FontId::proportional(8.4_f32), blue_acc);

    // OFF (Band Lock) LED between BAND THRESH and BAND GAIN
    let lock_pos = Pos2::new(ctrl_bay.left() + cw * 0.822_f32, y_bot + kr + 11.0_f32);
    let lr = ui.interact(Rect::from_center_size(lock_pos, Vec2::new(22.0_f32, 18.0_f32)), ui.make_persistent_id(("cb_lock", slot.index)), Sense::click());
    if lr.clicked() { slot.comb_band_lock[sb] = !slot.comb_band_lock[sb]; changed = true; }
    draw_jewel_led(ui.painter(), lock_pos, 3.2_f32, Color32::from_rgb(255, 160, 45), slot.comb_band_lock[sb]);
    ui.painter().text(Pos2::new(lock_pos.x, lock_pos.y + 8.5_f32), Align2::CENTER_CENTER, "OFF", FontId::proportional(6.5_f32), Color32::WHITE);
    let _ = lr.on_hover_text(fx_param_tooltip(FxType::Combinator, "COMB_BAND_LOCK"));

    if hw_dot_black_knob_at(ui, ("cb_bgain", slot.index), Pos2::new(ctrl_bay.left() + cw * 0.90_f32, y_bot), kr, &mut slot.comb_band_gain[sb], -10.0_f32, 10.0_f32, 0.0_f32, 0.5_f32, "", "-10", "10", |v| format!("{} GAIN {:+.1} dB", BAND_LBLS[sb], v), fx_param_tooltip(FxType::Combinator, "COMB_BAND_GAIN")).changed() {
        changed = true;
    }
    ui.painter().text(Pos2::new(ctrl_bay.left() + cw * 0.90_f32, y_bot + kr + 21.0_f32), Align2::CENTER_CENTER, "GAIN", FontId::proportional(8.4_f32), blue_acc);

    changed
}

/// Behringer X32 XTEC EQ1 (Pultec EQP-1A) bespoke 19" mottled teal-blue faceplate.
fn render_xtec_eq1_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let w = avail_w.max(400.0_f32);
    let h = (w * 0.285_f32).clamp(182.0_f32, 230.0_f32);
    let (rect, _bg_resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let ivory = Color32::from_rgb(232, 236, 234);

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        draw_brushed_metal_plate(
            p,
            rect,
            Color32::from_rgb(46, 98, 118),
            Color32::from_rgb(56, 112, 132),
            Color32::from_rgb(38, 82, 100),
            9,
            true,
        );
        let sr = (h * 0.036_f32).clamp(4.2_f32, 6.2_f32);
        for &fy in &[0.26_f32, 0.72_f32] {
            draw_phillips_screw(p, Pos2::new(rect.left() + 12.0_f32, rect.top() + h * fy), sr, true);
            draw_phillips_screw(p, Pos2::new(rect.right() - 12.0_f32, rect.top() + h * fy), sr, true);
        }
        p.text(Pos2::new(rect.left() + 26.0_f32, rect.top() + 20.0_f32), Align2::CENTER_CENTER, "A", FontId::proportional(20.0_f32), ivory);
        p.text(Pos2::new(rect.left() + 18.0_f32, rect.bottom() - 32.0_f32), Align2::LEFT_CENTER, "XTEC EQ1", FontId::proportional(9.5_f32), ivory);
        p.text(Pos2::new(rect.left() + 18.0_f32, rect.bottom() - 21.0_f32), Align2::LEFT_CENTER, "PROGRAM EQUALIZER", FontId::proportional(7.5_f32), Color32::from_rgb(206, 224, 230));
        p.text(Pos2::new(rect.left() + 18.0_f32, rect.bottom() - 11.0_f32), Align2::LEFT_CENTER, "MUSIC GROUP RESEARCH UK", FontId::proportional(6.8_f32), Color32::from_rgb(190, 212, 220));
        draw_corner_io_leds(p, Rect::from_center_size(Pos2::new(rect.right() - 22.0_f32, rect.center().y), Vec2::new(18.0_f32, 34.0_f32)), in_db, out_db);
        p.rect_stroke(rect, 2.0_f32, Stroke::new(1.4_f32, Color32::from_rgb(18, 28, 34)), StrokeKind::Inside);
    }

    let kr = (h * 0.105_f32).clamp(14.0_f32, 21.0_f32);
    let y_top = rect.top() + h * 0.28_f32;
    let y_bot = rect.top() + h * 0.74_f32;

    // Top row: GAIN, LO BOOST, LO ATT, HI BOOST, HI ATT, ATT SEL
    let xs_t = [0.14_f32, 0.275_f32, 0.405_f32, 0.585_f32, 0.715_f32, 0.885_f32];
    if hw_dot_black_knob_at(ui, ("x1_gn", slot.index), Pos2::new(rect.left() + w * xs_t[0], y_top), kr, &mut slot.xtec_gain_db, -12.0_f32, 12.0_f32, 0.0_f32, 0.5_f32, "", "-12", "+12", |v| format!("GAIN {:+.1} dB", v), fx_param_tooltip(FxType::XtecEq1, "GAIN")).changed() { changed = true; }
    ui.painter().text(Pos2::new(rect.left() + w * xs_t[0], y_top + kr + 21.0_f32), Align2::CENTER_CENTER, "GAIN", FontId::proportional(8.4_f32), ivory);

    if hw_dot_black_knob_at(ui, ("x1_lb", slot.index), Pos2::new(rect.left() + w * xs_t[1], y_top), kr, &mut slot.xtec1_lo_boost, 0.0_f32, 10.0_f32, 0.0_f32, 0.1_f32, "", "0", "10", |v| format!("LO BOOST {:.1}", v), fx_param_tooltip(FxType::XtecEq1, "INPUT")).changed() { changed = true; }
    ui.painter().text(Pos2::new(rect.left() + w * xs_t[1], y_top + kr + 21.0_f32), Align2::CENTER_CENTER, "LO BOOST", FontId::proportional(8.4_f32), ivory);

    if hw_dot_black_knob_at(ui, ("x1_la", slot.index), Pos2::new(rect.left() + w * xs_t[2], y_top), kr, &mut slot.xtec1_lo_att, 0.0_f32, 10.0_f32, 0.0_f32, 0.1_f32, "", "0", "10", |v| format!("LO ATT {:.1}", v), fx_param_tooltip(FxType::XtecEq1, "LO ATTEN")).changed() { changed = true; }
    ui.painter().text(Pos2::new(rect.left() + w * xs_t[2], y_top + kr + 21.0_f32), Align2::CENTER_CENTER, "LO ATT", FontId::proportional(8.4_f32), ivory);

    if hw_dot_black_knob_at(ui, ("x1_hb", slot.index), Pos2::new(rect.left() + w * xs_t[3], y_top), kr, &mut slot.xtec1_hi_boost, 0.0_f32, 10.0_f32, 0.0_f32, 0.1_f32, "", "0", "10", |v| format!("HI BOOST {:.1}", v), fx_param_tooltip(FxType::XtecEq1, "OUTPUT")).changed() { changed = true; }
    ui.painter().text(Pos2::new(rect.left() + w * xs_t[3], y_top + kr + 21.0_f32), Align2::CENTER_CENTER, "HI BOOST", FontId::proportional(8.4_f32), ivory);

    if hw_dot_black_knob_at(ui, ("x1_ha", slot.index), Pos2::new(rect.left() + w * xs_t[4], y_top), kr, &mut slot.xtec1_hi_att, 0.0_f32, 10.0_f32, 0.0_f32, 0.1_f32, "", "0", "10", |v| format!("HI ATT {:.1}", v), fx_param_tooltip(FxType::XtecEq1, "HI ATTEN")).changed() { changed = true; }
    ui.painter().text(Pos2::new(rect.left() + w * xs_t[4], y_top + kr + 21.0_f32), Align2::CENTER_CENTER, "HI ATT", FontId::proportional(8.4_f32), ivory);

    let mut att_i = slot.xtec1_att_sel_idx as usize;
    if hw_chicken_head_switch_at(ui, ("x1_attsel", slot.index), Pos2::new(rect.left() + w * xs_t[5], y_top), kr * 0.9_f32, &mut att_i, &["5", "10", "20"], -0.82_f32 * PI, 0.64_f32 * PI, ivory, fx_param_tooltip(FxType::XtecEq1, "XTEC1_ATT_SEL")).changed() {
        slot.xtec1_att_sel_idx = att_i.min(2) as u8; changed = true;
    }
    ui.painter().text(Pos2::new(rect.left() + w * xs_t[5], y_top + kr + 21.0_f32), Align2::CENTER_CENTER, "ATT SEL", FontId::proportional(8.4_f32), ivory);

    // Bottom row: red jewel lamp, IN toggle, LO FREQ, HI BANDWIDTH, HI FREQ, TRANSF
    draw_jewel_led(ui.painter(), Pos2::new(rect.left() + w * 0.14_f32, y_bot), 7.5_f32, Color32::from_rgb(255, 65, 45), slot.fx_active);
    if hw_toggle_switch_at(ui, ("x1_in", slot.index), Pos2::new(rect.left() + w * 0.23_f32, y_bot), &mut slot.fx_active, "IN", "", false, &fx_overview_tooltip(FxType::XtecEq1)).changed() { changed = true; }

    let mut lf_i = slot.xtec1_lo_freq_idx as usize;
    if hw_chicken_head_switch_at(ui, ("x1_lf", slot.index), Pos2::new(rect.left() + w * 0.34_f32, y_bot), kr * 0.9_f32, &mut lf_i, &["20", "30", "60", "100"], -0.82_f32 * PI, 0.64_f32 * PI, ivory, fx_param_tooltip(FxType::XtecEq1, "LOW FREQ")).changed() {
        slot.xtec1_lo_freq_idx = lf_i.min(3) as u8; changed = true;
    }
    ui.painter().text(Pos2::new(rect.left() + w * 0.34_f32, y_bot + kr + 21.0_f32), Align2::CENTER_CENTER, "LO FREQ", FontId::proportional(8.4_f32), ivory);

    if hw_dot_black_knob_at(ui, ("x1_bw", slot.index), Pos2::new(rect.left() + w * 0.495_f32, y_bot), kr, &mut slot.xtec1_hi_bw, 0.0_f32, 10.0_f32, 5.0_f32, 0.1_f32, "", "0", "10", |v| format!("BW {:.1}", v), fx_param_tooltip(FxType::XtecEq1, "BANDWIDTH")).changed() { changed = true; }
    ui.painter().text(Pos2::new(rect.left() + w * 0.495_f32, y_bot + kr + 21.0_f32), Align2::CENTER_CENTER, "HI BANDWIDTH", FontId::proportional(8.4_f32), ivory);

    let mut hf_i = slot.xtec1_hi_freq_idx as usize;
    if hw_chicken_head_switch_at(ui, ("x1_hf", slot.index), Pos2::new(rect.left() + w * 0.65_f32, y_bot), kr * 0.9_f32, &mut hf_i, &["3", "4", "5", "8", "10", "12", "16"], -0.92_f32 * PI, 0.84_f32 * PI, ivory, fx_param_tooltip(FxType::XtecEq1, "HIGH FREQ")).changed() {
        slot.xtec1_hi_freq_idx = hf_i.min(6) as u8; changed = true;
    }
    ui.painter().text(Pos2::new(rect.left() + w * 0.65_f32, y_bot + kr + 21.0_f32), Align2::CENTER_CENTER, "HI FREQ", FontId::proportional(8.4_f32), ivory);

    if hw_rotary_toggle_at(ui, ("x1_tr", slot.index), Pos2::new(rect.left() + w * 0.885_f32, y_bot), 15.0_f32, &mut slot.xtec_transformer, "TRANSF", ivory, "Transformer ON/OFF: Modellierte Übertrager-Sättigung und Wärme").changed() { changed = true; }

    changed
}

/// Behringer X32 Wave Designer (Dual A/B Transient Designer) bespoke 19" midnight-blue faceplate.
fn render_wave_designer_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let w = avail_w.max(380.0_f32);
    let h = (w * 0.22_f32).clamp(142.0_f32, 184.0_f32);
    let (rect, _bg_resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());

    let bay_a = Rect::from_min_max(
        Pos2::new(rect.left() + w * 0.11_f32, rect.top() + h * 0.14_f32),
        Pos2::new(rect.left() + w * 0.505_f32, rect.bottom() - h * 0.14_f32),
    );
    let bay_b = Rect::from_min_max(
        Pos2::new(rect.left() + w * 0.525_f32, rect.top() + h * 0.14_f32),
        Pos2::new(rect.right() - w * 0.048_f32, rect.bottom() - h * 0.14_f32),
    );

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        draw_v_gradient(p, rect, Color32::from_rgb(4, 6, 98), Color32::from_rgb(6, 10, 128), Color32::from_rgb(2, 4, 72), 2.0_f32);

        let sr = (h * 0.052_f32).clamp(4.5_f32, 7.0_f32);
        for &fy in &[0.22_f32, 0.78_f32] {
            draw_phillips_screw(p, Pos2::new(rect.left() + 12.0_f32, rect.top() + h * fy), sr, true);
            draw_phillips_screw(p, Pos2::new(rect.right() - 12.0_f32, rect.top() + h * fy), sr, true);
        }

        p.text(Pos2::new(rect.left() + 16.0_f32, rect.center().y - 9.0_f32), Align2::LEFT_CENTER, "Wave", FontId::proportional(14.0_f32), Color32::from_rgb(225, 232, 248));
        p.text(Pos2::new(rect.left() + 26.0_f32, rect.center().y + 7.0_f32), Align2::LEFT_CENTER, "Designer", FontId::proportional(12.5_f32), Color32::from_rgb(225, 232, 248));

        // Chamfered white-outlined bays A & B
        for (bay, letter) in [(bay_a, "A"), (bay_b, "B")] {
            let ch = 12.0_f32;
            let pts = vec![
                Pos2::new(bay.left() + ch, bay.top()),
                Pos2::new(bay.right(), bay.top()),
                Pos2::new(bay.right(), bay.bottom() - ch),
                Pos2::new(bay.right() - ch, bay.bottom()),
                Pos2::new(bay.left(), bay.bottom()),
                Pos2::new(bay.left(), bay.top() + ch),
                Pos2::new(bay.left() + ch, bay.top()),
            ];
            p.add(Shape::line(pts, Stroke::new(1.5_f32, Color32::from_rgb(238, 242, 248))));
            p.text(Pos2::new(bay.left() + 22.0_f32, bay.bottom() - 22.0_f32), Align2::CENTER_CENTER, letter, FontId::proportional(24.0_f32), Color32::WHITE);
        }

        draw_corner_io_leds(p, Rect::from_center_size(Pos2::new(rect.right() - 28.0_f32, rect.center().y), Vec2::new(16.0_f32, 34.0_f32)), in_db, out_db);
        p.rect_stroke(rect, 2.0_f32, Stroke::new(1.4_f32, Color32::from_rgb(10, 12, 30)), StrokeKind::Inside);
    }

    let kr = (bay_a.height() * 0.21_f32).min(bay_a.width() * 0.08_f32).clamp(15.0_f32, 23.0_f32);
    let ky = bay_a.top() + bay_a.height() * 0.42_f32;
    let kxs = [0.24_f32, 0.51_f32, 0.78_f32];

    for (bay, id_pref, atk, sus, gn) in [
        (bay_a, "wd_a", &mut slot.wd_attack_a, &mut slot.wd_sustain_a, &mut slot.wd_gain_a),
        (bay_b, "wd_b", &mut slot.wd_attack_b, &mut slot.wd_sustain_b, &mut slot.wd_gain_b),
    ] {
        if hw_dot_black_knob_at(ui, (id_pref, "att", slot.index), Pos2::new(bay.left() + bay.width() * kxs[0], ky), kr, atk, -100.0_f32, 100.0_f32, 0.0_f32, 2.0_f32, "", "-100", "+100", |v| format!("ATK {:+.0}%", v), fx_param_tooltip(FxType::WaveDesigner, "WD_ATTACK")).changed() { changed = true; }
        ui.painter().text(Pos2::new(bay.left() + bay.width() * kxs[0], bay.bottom() - 16.0_f32), Align2::CENTER_CENTER, "ATTACK", FontId::proportional(9.0_f32), Color32::WHITE);

        if hw_dot_black_knob_at(ui, (id_pref, "sus", slot.index), Pos2::new(bay.left() + bay.width() * kxs[1], ky), kr, sus, -100.0_f32, 100.0_f32, 0.0_f32, 2.0_f32, "", "-100", "+100", |v| format!("SUS {:+.0}%", v), fx_param_tooltip(FxType::WaveDesigner, "WD_SUSTAIN")).changed() { changed = true; }
        ui.painter().text(Pos2::new(bay.left() + bay.width() * kxs[1], bay.bottom() - 16.0_f32), Align2::CENTER_CENTER, "SUSTAIN", FontId::proportional(9.0_f32), Color32::WHITE);

        if hw_dot_black_knob_at(ui, (id_pref, "gn", slot.index), Pos2::new(bay.left() + bay.width() * kxs[2], ky), kr, gn, -24.0_f32, 24.0_f32, 0.0_f32, 0.5_f32, "", "-24", "+24", |v| format!("GAIN {:+.1} dB", v), fx_param_tooltip(FxType::WaveDesigner, "WD_GAIN")).changed() { changed = true; }
        ui.painter().text(Pos2::new(bay.left() + bay.width() * kxs[2], bay.bottom() - 16.0_f32), Align2::CENTER_CENTER, "GAIN", FontId::proportional(9.0_f32), Color32::WHITE);
    }

    changed
}
