use std::f32::consts::PI;

use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, Vec2};
use x32_core::{FxSlot, FxType, DLY_FACTOR_LABELS};

use crate::views::fx_help::fx_overview_tooltip;
use crate::views::fx_hw_widgets::{
    draw_brushed_metal_plate, draw_jewel_led, draw_phillips_screw, draw_v_gradient,
    hw_chicken_head_switch_at, hw_dot_black_knob_at, hw_led_pushbutton_at,
    hw_square_illuminated_button_at, hw_toggle_switch_at, hw_v_fader_at, lerp_color,
};

const WAVE_LABELS: [&str; 7] = ["SIN", "TRI", "SAWU", "SAWD", "SQR", "PLS", "RND"];
const FILTER_MODE_LABELS: [&str; 4] = ["LP", "HP", "BP", "NTCH"];
const DLY_MODE_LABELS: [&str; 3] = ["ST", "X", "M"];

/// Dispatches bespoke 19" skeuomorphic hardware faceplates for the 23 extended X32 Manual units.
pub fn try_render_extended_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    gr_db: f32,
    avail_w: f32,
) -> Option<bool> {
    match slot.fx_type {
        // Reverbs (5)
        FxType::HallReverb => Some(render_lex_slider_reverb(ui, slot, in_db, out_db, avail_w, false)),
        FxType::Ambience => Some(render_lex_slider_reverb(ui, slot, in_db, out_db, avail_w, true)),
        FxType::PlateReverb => Some(render_plate_pcm70_faceplate(ui, slot, in_db, out_db, avail_w)),
        FxType::GatedReverb => Some(render_480l_env_reverb(ui, slot, in_db, out_db, avail_w, false)),
        FxType::ReverseReverb => Some(render_480l_env_reverb(ui, slot, in_db, out_db, avail_w, true)),
        // Delays & Combo FX (8)
        FxType::StereoDelay => Some(render_stereo_delay_faceplate(ui, slot, in_db, out_db, avail_w)),
        FxType::ThreeTapDelay => Some(render_three_tap_delay_faceplate(ui, slot, in_db, out_db, avail_w)),
        FxType::ModulationDelay => Some(render_mod_delay_faceplate(ui, slot, in_db, out_db, avail_w)),
        FxType::DelayChamber => Some(render_combo_faceplate(ui, slot, in_db, out_db, avail_w, ComboKind::DelayChamber)),
        FxType::ChorusChamber => Some(render_combo_faceplate(ui, slot, in_db, out_db, avail_w, ComboKind::ChorusChamber)),
        FxType::FlangerChamber => Some(render_combo_faceplate(ui, slot, in_db, out_db, avail_w, ComboKind::FlangerChamber)),
        FxType::DelayChorus => Some(render_combo_faceplate(ui, slot, in_db, out_db, avail_w, ComboKind::DelayChorus)),
        FxType::DelayFlanger => Some(render_combo_faceplate(ui, slot, in_db, out_db, avail_w, ComboKind::DelayFlanger)),
        // Modulation & Pitch (7)
        FxType::VintageChorus => Some(render_chorus_flanger_faceplate(ui, slot, in_db, out_db, avail_w, false)),
        FxType::StereoFlanger => Some(render_chorus_flanger_faceplate(ui, slot, in_db, out_db, avail_w, true)),
        FxType::StereoPhaser => Some(render_phaser_faceplate(ui, slot, in_db, out_db, avail_w)),
        FxType::TremoloPanner => Some(render_tremolo_faceplate(ui, slot, in_db, out_db, avail_w)),
        FxType::StereoPitch => Some(render_pitch_faceplate(ui, slot, in_db, out_db, avail_w)),
        FxType::RotarySpeaker => Some(render_rotary_faceplate(ui, slot, in_db, out_db, avail_w)),
        FxType::MoodFilter => Some(render_mood_filter_faceplate(ui, slot, in_db, out_db, avail_w)),
        // Enhancers & Dynamics (3)
        FxType::StereoImager => Some(render_edison_imager_faceplate(ui, slot, in_db, out_db, avail_w)),
        FxType::StereoExciter => Some(render_aphex_exciter_faceplate(ui, slot, in_db, out_db, avail_w)),
        FxType::DeEsser => Some(render_dual_deesser_faceplate(ui, slot, in_db, out_db, gr_db, avail_w)),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ComboKind {
    DelayChamber,
    ChorusChamber,
    FlangerChamber,
    DelayChorus,
    DelayFlanger,
}

/// Shared 19" faceplate chassis builder with brushed metal, rack ears, Phillips screws, power LED & corner I/O bars.
fn begin_chassis(
    ui: &mut Ui,
    avail_w: f32,
    height: f32,
    base_top: Color32,
    base_mid: Color32,
    base_bot: Color32,
    ear_col: Color32,
    accent: Color32,
    title: &str,
    subtitle: &str,
    light_face: bool,
    slot_active: &mut bool,
    id_tag: &str,
    in_db: [f32; 2],
    out_db: [f32; 2],
    overview_tip: String,
) -> (Rect, bool) {
    let w = avail_w.max(320.0_f32);
    let (outer, hdr_resp) = ui.allocate_exact_size(Vec2::new(w, height), Sense::hover());
    let mut active_changed = false;
    let ear_w = 15.0_f32;

    if ui.is_rect_visible(outer) {
        let p = ui.painter();
        draw_brushed_metal_plate(p, outer, base_top, base_mid, base_bot, 7, false);
        let ear_l = Rect::from_min_max(outer.min, Pos2::new(outer.left() + ear_w, outer.bottom()));
        let ear_r = Rect::from_min_max(Pos2::new(outer.right() - ear_w, outer.top()), outer.max);
        draw_brushed_metal_plate(
            p,
            ear_l,
            lerp_color(ear_col, Color32::WHITE, 0.10_f32),
            ear_col,
            lerp_color(ear_col, Color32::BLACK, 0.22_f32),
            6,
            false,
        );
        draw_brushed_metal_plate(
            p,
            ear_r,
            lerp_color(ear_col, Color32::WHITE, 0.10_f32),
            ear_col,
            lerp_color(ear_col, Color32::BLACK, 0.22_f32),
            6,
            false,
        );
        draw_phillips_screw(p, Pos2::new(ear_l.center().x, outer.top() + 14.0_f32), 3.6_f32, false);
        draw_phillips_screw(p, Pos2::new(ear_l.center().x, outer.bottom() - 14.0_f32), 3.6_f32, false);
        draw_phillips_screw(p, Pos2::new(ear_r.center().x, outer.top() + 14.0_f32), 3.6_f32, false);
        draw_phillips_screw(p, Pos2::new(ear_r.center().x, outer.bottom() - 14.0_f32), 3.6_f32, false);

        let bar_h = 20.0_f32;
        let bar_r = Rect::from_min_max(
            Pos2::new(ear_l.right(), outer.top()),
            Pos2::new(ear_r.left(), outer.top() + bar_h),
        );
        draw_v_gradient(
            p,
            bar_r,
            lerp_color(base_top, Color32::WHITE, 0.08_f32),
            lerp_color(base_top, Color32::BLACK, 0.12_f32),
            lerp_color(base_top, Color32::BLACK, 0.26_f32),
            0.0_f32,
        );
        let ink = if light_face {
            Color32::from_rgb(20, 24, 30)
        } else {
            Color32::from_rgb(240, 245, 252)
        };
        let sub_ink = if light_face {
            Color32::from_rgb(65, 72, 82)
        } else {
            Color32::from_rgb(165, 180, 198)
        };
        p.text(
            Pos2::new(bar_r.left() + 26.0_f32, bar_r.center().y),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(11.0_f32),
            ink,
        );
        p.text(
            Pos2::new(bar_r.right() - 40.0_f32, bar_r.center().y),
            Align2::RIGHT_CENTER,
            subtitle,
            FontId::monospace(8.2_f32),
            sub_ink,
        );

        // Mini corner I/O bars
        let io_r = Rect::from_min_max(
            Pos2::new(bar_r.right() - 34.0_f32, bar_r.top() + 3.0_f32),
            Pos2::new(bar_r.right() - 4.0_f32, bar_r.bottom() - 3.0_f32),
        );
        draw_mini_io(p, io_r, in_db, out_db);
        p.rect_stroke(outer, 3.0_f32, Stroke::new(1.2_f32, Color32::from_rgb(14, 16, 20)), StrokeKind::Inside);
    }

    let led_center = Pos2::new(outer.left() + ear_w + 13.0_f32, outer.top() + 10.0_f32);
    let led_resp = ui.interact(
        Rect::from_center_size(led_center, Vec2::splat(16.0_f32)),
        ui.make_persistent_id(("ext_fx_pwr", id_tag)),
        Sense::click(),
    );
    if led_resp.clicked() {
        *slot_active = !*slot_active;
        active_changed = true;
    }
    draw_jewel_led(ui.painter(), led_center, 3.8_f32, accent, *slot_active);
    let _ = led_resp.on_hover_text(if *slot_active {
        "Aktiv — Klick für Bypass"
    } else {
        "Bypass — Klick zum Aktivieren"
    });
    let _ = hdr_resp.on_hover_text(overview_tip);

    let body = Rect::from_min_max(
        Pos2::new(outer.left() + ear_w + 6.0_f32, outer.top() + 24.0_f32),
        Pos2::new(outer.right() - ear_w - 6.0_f32, outer.bottom() - 5.0_f32),
    );
    (body, active_changed)
}

fn draw_mini_io(p: &egui::Painter, rect: Rect, in_db: [f32; 2], out_db: [f32; 2]) {
    p.rect_filled(rect, 1.5_f32, Color32::from_rgb(10, 12, 16));
    let vals = [
        (in_db[0], Color32::from_rgb(80, 225, 130)),
        (in_db[1], Color32::from_rgb(80, 225, 130)),
        (out_db[0], Color32::from_rgb(85, 195, 250)),
        (out_db[1], Color32::from_rgb(85, 195, 250)),
    ];
    let bw = ((rect.width() - 6.0_f32) / 4.0_f32).max(2.0_f32);
    for (i, (db, col)) in vals.iter().enumerate() {
        let x0 = rect.left() + 2.0_f32 + i as f32 * (bw + 0.7_f32);
        let br = Rect::from_min_max(Pos2::new(x0, rect.top() + 2.0_f32), Pos2::new(x0 + bw, rect.bottom() - 2.0_f32));
        p.rect_filled(br, 0.5_f32, Color32::from_rgb(20, 24, 30));
        let norm = ((*db + 60.0_f32) / 60.0_f32).clamp(0.0_f32, 1.0_f32);
        if norm > 0.02_f32 {
            let fh = br.height() * norm;
            p.rect_filled(
                Rect::from_min_max(Pos2::new(br.left(), br.bottom() - fh), br.max),
                0.5_f32,
                if *db > -3.0_f32 { Color32::from_rgb(245, 70, 70) } else { *col },
            );
        }
    }
}

/// 1) Lexicon Light-Silver Vertical-Slider Faceplates: `HallReverb` & `Ambience` (Manual pp. 20–21).
fn render_lex_slider_reverb(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
    is_ambience: bool,
) -> bool {
    let tip = fx_overview_tooltip(slot.fx_type);
    let title = if is_ambience { "AMBIENCE" } else { "HALL REVERB" };
    let sub = if is_ambience { "LEXICON EARLY REFLECTIONS" } else { "LEXICON CONCERT HALL" };
    let accent = if is_ambience { Color32::from_rgb(70, 200, 175) } else { Color32::from_rgb(65, 165, 245) };
    let (body, mut changed) = begin_chassis(
        ui,
        avail_w,
        150.0_f32,
        Color32::from_rgb(198, 204, 212),
        Color32::from_rgb(176, 182, 190),
        Color32::from_rgb(148, 155, 164),
        Color32::from_rgb(36, 40, 48),
        accent,
        title,
        sub,
        true,
        &mut slot.fx_active,
        if is_ambience { "amb" } else { "hall" },
        in_db,
        out_db,
        tip,
    );

    let cols = 6_usize;
    let cw = (body.width() - 8.0_f32) / cols as f32;
    let track_h = (body.height() - 28.0_f32).clamp(64.0_f32, 98.0_f32);
    let fader_rect = |i: usize| -> Rect {
        let cx = body.left() + 4.0_f32 + (i as f32 + 0.5_f32) * cw;
        Rect::from_center_size(Pos2::new(cx, body.top() + 8.0_f32 + track_h * 0.5_f32), Vec2::new(26.0_f32, track_h))
    };
    let ink = Color32::from_rgb(22, 26, 32);

    if is_ambience {
        changed |= hw_v_fader_at(ui, "amb_pd", fader_rect(0), &mut slot.rev_pre_delay_ms, 0.0_f32, 200.0_f32, 10.0_f32, 1.0_f32, false, "PRE DEL", ink, |v| format!("{v:.0} ms"), "Pre-Delay (0..200 ms)").changed();
        changed |= hw_v_fader_at(ui, "amb_dec", fader_rect(1), &mut slot.rev_decay_s, 0.2_f32, 5.0_f32, 0.6_f32, 0.05_f32, true, "DECAY", ink, |v| format!("{v:.2} s"), "Decay-Zeit (0.2..5.0 s)").changed();
        changed |= hw_v_fader_at(ui, "amb_size", fader_rect(2), &mut slot.rev_size, 0.3_f32, 1.3_f32, 0.55_f32, 0.02_f32, false, "SIZE", ink, |v| format!("{:.0}", v * 100.0_f32), "Raumgröße").changed();
        changed |= hw_v_fader_at(ui, "amb_tail", fader_rect(3), &mut slot.rev_tail_gain, 0.0_f32, 100.0_f32, 50.0_f32, 1.0_f32, false, "TAIL GN", ink, |v| format!("{v:.0}%"), "Anteil der diffusen Hallfahne").changed();
        changed |= hw_v_fader_at(ui, "amb_damp", fader_rect(4), &mut slot.rev_damp_hz, 1000.0_f32, 18000.0_f32, 7500.0_f32, 0.0_f32, true, "DAMP", ink, |v| format!("{:.1}k", v / 1000.0_f32), "Höhendämpfung").changed();
        changed |= hw_v_fader_at(ui, "amb_lvl", fader_rect(5), &mut slot.rev_level_db, -12.0_f32, 12.0_f32, 0.0_f32, 0.5_f32, false, "LEVEL", ink, |v| format!("{v:+.1} dB"), "Effekt-Ausgangspegel").changed();
    } else {
        changed |= hw_v_fader_at(ui, "hal_pd", fader_rect(0), &mut slot.rev_pre_delay_ms, 0.0_f32, 200.0_f32, 24.0_f32, 1.0_f32, false, "PRE DEL", ink, |v| format!("{v:.0} ms"), "Pre-Delay (0..200 ms)").changed();
        changed |= hw_v_fader_at(ui, "hal_dec", fader_rect(1), &mut slot.rev_decay_s, 0.2_f32, 10.0_f32, 1.8_f32, 0.05_f32, true, "DECAY", ink, |v| format!("{v:.2} s"), "Hallzeit bei 1 kHz (0.2..10 s)").changed();
        changed |= hw_v_fader_at(ui, "hal_size", fader_rect(2), &mut slot.rev_size, 0.3_f32, 1.3_f32, 0.85_f32, 0.02_f32, false, "SIZE", ink, |v| format!("{:.0}", v * 100.0_f32), "Konzertsaal-Größe").changed();
        changed |= hw_v_fader_at(ui, "hal_diff", fader_rect(3), &mut slot.rev_diff, 0.0_f32, 100.0_f32, 65.0_f32, 1.0_f32, false, "DIFFUSE", ink, |v| format!("{v:.0}%"), "Diffusion / Dichte").changed();
        changed |= hw_v_fader_at(ui, "hal_damp", fader_rect(4), &mut slot.rev_damp_hz, 1000.0_f32, 18000.0_f32, 6000.0_f32, 0.0_f32, true, "DAMP", ink, |v| format!("{:.1}k", v / 1000.0_f32), "Höhendämpfung").changed();
        changed |= hw_v_fader_at(ui, "hal_bm", fader_rect(5), &mut slot.rev_bass_mult, 0.25_f32, 4.0_f32, 1.0_f32, 0.05_f32, false, "BASS X", ink, |v| format!("x{v:.2}"), "Bass-Decay-Multiplikator").changed();
    }

    // Bottom compact strip for secondary manual parameters
    let bot_y = body.bottom() - 10.0_f32;
    let p = ui.painter();
    p.text(
        Pos2::new(body.center().x, bot_y),
        Align2::CENTER_CENTER,
        format!(
            "LC {:.0}Hz  •  HC {:.1}kHz  •  MOD {:.0}%  •  LVL {:+.1}dB",
            slot.rev_low_cut_hz,
            slot.rev_hi_cut_hz / 1000.0_f32,
            slot.rev_mod_depth * 100.0_f32,
            slot.rev_level_db
        ),
        FontId::monospace(8.2_f32),
        Color32::from_rgb(28, 34, 42),
    );
    changed
}

/// 2) Lexicon PCM-70 dark faceplate for `PlateReverb` (Manual p. 21).
fn render_plate_pcm70_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    let tip = fx_overview_tooltip(slot.fx_type);
    let accent = Color32::from_rgb(95, 215, 250);
    let (body, mut changed) = begin_chassis(
        ui,
        avail_w,
        190.0_f32,
        Color32::from_rgb(44, 52, 62),
        Color32::from_rgb(28, 33, 40),
        Color32::from_rgb(20, 24, 30),
        Color32::from_rgb(16, 18, 22),
        accent,
        "PLATE REVERB",
        "PCM-70 STEEL PLATE MATRIX",
        false,
        &mut slot.fx_active,
        "plate",
        in_db,
        out_db,
        tip,
    );
    let kr = 16.0_f32;
    let xs = |i: usize| -> f32 { body.left() + (i as f32 + 0.5_f32) * (body.width() / 6.0_f32) };
    let y1 = body.top() + 40.0_f32;
    let y2 = body.top() + 120.0_f32;

    changed |= hw_dot_black_knob_at(ui, "pl_pd", Pos2::new(xs(0), y1), kr, &mut slot.rev_pre_delay_ms, 0.0_f32, 200.0_f32, 16.0_f32, 1.0_f32, "PRE DELAY", "0", "200", |v| format!("{v:.0} ms"), "Pre-Delay").changed();
    changed |= hw_dot_black_knob_at(ui, "pl_dec", Pos2::new(xs(1), y1), kr, &mut slot.rev_decay_s, 0.25_f32, 10.0_f32, 2.0_f32, 0.05_f32, "DECAY", "0.25", "10s", |v| format!("{v:.2} s"), "Plate Decay").changed();
    changed |= hw_dot_black_knob_at(ui, "pl_sz", Pos2::new(xs(2), y1), kr, &mut slot.rev_size, 0.3_f32, 1.3_f32, 0.7_f32, 0.02_f32, "SIZE", "S", "L", |v| format!("{:.0}%", v * 100.0_f32), "Plattengröße").changed();
    changed |= hw_dot_black_knob_at(ui, "pl_dmp", Pos2::new(xs(3), y1), kr, &mut slot.rev_damp_hz, 1000.0_f32, 18000.0_f32, 8500.0_f32, 100.0_f32, "DAMP", "1k", "18k", |v| format!("{:.1}k", v / 1000.0_f32), "Höhendämpfung").changed();
    changed |= hw_dot_black_knob_at(ui, "pl_dif", Pos2::new(xs(4), y1), kr, &mut slot.rev_diff, 0.0_f32, 100.0_f32, 75.0_f32, 1.0_f32, "DIFF", "0", "100", |v| format!("{v:.0}%"), "Diffusion").changed();
    changed |= hw_dot_black_knob_at(ui, "pl_lvl", Pos2::new(xs(5), y1), kr, &mut slot.rev_level_db, -12.0_f32, 12.0_f32, 0.0_f32, 0.5_f32, "LEVEL", "-12", "+12", |v| format!("{v:+.1} dB"), "Ausgangspegel").changed();

    changed |= hw_dot_black_knob_at(ui, "pl_lc", Pos2::new(xs(0), y2), kr, &mut slot.rev_low_cut_hz, 10.0_f32, 500.0_f32, 150.0_f32, 5.0_f32, "LO CUT", "10", "500", |v| format!("{v:.0} Hz"), "Low Cut Filter").changed();
    changed |= hw_dot_black_knob_at(ui, "pl_hc", Pos2::new(xs(1), y2), kr, &mut slot.rev_hi_cut_hz, 2000.0_f32, 20000.0_f32, 14000.0_f32, 200.0_f32, "HI CUT", "2k", "20k", |v| format!("{:.1}k", v / 1000.0_f32), "Hi Cut Filter").changed();
    changed |= hw_dot_black_knob_at(ui, "pl_bm", Pos2::new(xs(2), y2), kr, &mut slot.rev_bass_mult, 0.25_f32, 4.0_f32, 1.0_f32, 0.05_f32, "BASS MULT", "0.25", "4.0", |v| format!("x{v:.2}"), "Bass-Decay-Faktor").changed();
    changed |= hw_dot_black_knob_at(ui, "pl_xo", Pos2::new(xs(3), y2), kr, &mut slot.rev_xover_hz, 50.0_f32, 500.0_f32, 200.0_f32, 5.0_f32, "XOVER", "50", "500", |v| format!("{v:.0} Hz"), "Bass-Crossover").changed();
    changed |= hw_dot_black_knob_at(ui, "pl_md", Pos2::new(xs(4), y2), kr, &mut slot.rev_mod_depth, 0.0_f32, 1.0_f32, 0.20_f32, 0.02_f32, "MOD DEP", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "Modulationstiefe").changed();
    changed |= hw_dot_black_knob_at(ui, "pl_ms", Pos2::new(xs(5), y2), kr, &mut slot.rev_mod_speed, 0.0_f32, 100.0_f32, 35.0_f32, 1.0_f32, "MOD SPD", "0", "100", |v| format!("{v:.0}%"), "Modulationsrate").changed();

    changed
}

/// 3) Lexicon 300/480L dark envelope faceplate for `GatedReverb` & `ReverseReverb` (Manual pp. 20–21).
fn render_480l_env_reverb(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
    is_reverse: bool,
) -> bool {
    let tip = fx_overview_tooltip(slot.fx_type);
    let accent = if is_reverse { Color32::from_rgb(255, 145, 70) } else { Color32::from_rgb(225, 110, 245) };
    let (body, mut changed) = begin_chassis(
        ui,
        avail_w,
        186.0_f32,
        Color32::from_rgb(42, 26, 48),
        Color32::from_rgb(26, 18, 32),
        Color32::from_rgb(18, 13, 22),
        Color32::from_rgb(15, 12, 18),
        accent,
        if is_reverse { "REVERSE REVERB" } else { "GATED REVERB" },
        if is_reverse { "480L REVERSE ENVELOPE" } else { "480L DRUM GATE CHAMBER" },
        false,
        &mut slot.fx_active,
        if is_reverse { "revrev" } else { "gated" },
        in_db,
        out_db,
        tip,
    );

    // Mini envelope curve on the left
    let vis_r = Rect::from_min_size(body.min, Vec2::new((body.width() * 0.28_f32).clamp(90.0_f32, 150.0_f32), 48.0_f32));
    let p = ui.painter();
    p.rect_filled(vis_r, 3.0_f32, Color32::from_rgb(10, 10, 16));
    p.rect_stroke(vis_r, 3.0_f32, Stroke::new(1.0_f32, accent), StrokeKind::Inside);
    let plot = vis_r.shrink(5.0_f32);
    let mut pts = Vec::with_capacity(28);
    for i in 0..28 {
        let u = i as f32 / 27.0_f32;
        let a = if is_reverse {
            if u < 0.88_f32 { (u / 0.88_f32).powf(2.2_f32) } else { ((1.0_f32 - u) / 0.12_f32).max(0.0_f32) }
        } else {
            let hold = 0.25_f32 + slot.rev_mod_depth * 0.45_f32;
            if u < hold { 0.92_f32 } else { (-16.0_f32 * (u - hold)).exp() }
        };
        pts.push(Pos2::new(plot.left() + u * plot.width(), plot.bottom() - a * plot.height()));
    }
    p.add(Shape::line(pts, Stroke::new(2.0_f32, accent)));

    let kr = 15.0_f32;
    let right_x = vis_r.right() + 10.0_f32;
    let rw = (body.right() - right_x).max(160.0_f32);
    let rx = |i: usize| -> f32 { right_x + (i as f32 + 0.5_f32) * (rw / 4.0_f32) };
    let y1 = body.top() + 38.0_f32;
    let y2 = body.top() + 116.0_f32;
    let bx = |i: usize| -> f32 { body.left() + (i as f32 + 0.5_f32) * (body.width() / 5.0_f32) };

    changed |= hw_dot_black_knob_at(ui, "e480_pd", Pos2::new(rx(0), y1), kr, &mut slot.rev_pre_delay_ms, 0.0_f32, 200.0_f32, 10.0_f32, 1.0_f32, "PRE DLY", "0", "200", |v| format!("{v:.0} ms"), "Pre-Delay").changed();
    if is_reverse {
        changed |= hw_dot_black_knob_at(ui, "e480_dec", Pos2::new(rx(1), y1), kr, &mut slot.rev_decay_s, 0.148_f32, 0.961_f32, 0.45_f32, 0.01_f32, "DECAY", "148", "961", |v| format!("{:.0} ms", v * 1000.0_f32), "Reverse-Länge (148..961 ms)").changed();
        changed |= hw_dot_black_knob_at(ui, "e480_rise", Pos2::new(rx(2), y1), kr, &mut slot.rev_rise_ms, 10.0_f32, 500.0_f32, 180.0_f32, 5.0_f32, "RISE", "10", "500", |v| format!("{v:.0} ms"), "Anstiegszeit der Reverse-Hüllkurve").changed();
    } else {
        changed |= hw_dot_black_knob_at(ui, "e480_dec", Pos2::new(rx(1), y1), kr, &mut slot.rev_decay_s, 0.15_f32, 2.5_f32, 0.85_f32, 0.02_f32, "DECAY", "0.15", "2.5s", |v| format!("{v:.2} s"), "Gate Hold / Decay").changed();
        changed |= hw_dot_black_knob_at(ui, "e480_atk", Pos2::new(rx(2), y1), kr, &mut slot.rev_attack_ms, 1.0_f32, 100.0_f32, 12.0_f32, 1.0_f32, "ATTACK", "1", "100", |v| format!("{v:.0} ms"), "Gate-Attack-Zeit").changed();
    }
    changed |= hw_dot_black_knob_at(ui, "e480_lvl", Pos2::new(rx(3), y1), kr, &mut slot.rev_level_db, -12.0_f32, 12.0_f32, 0.0_f32, 0.5_f32, "LEVEL", "-12", "+12", |v| format!("{v:+.1} dB"), "Effekt-Pegel").changed();

    changed |= hw_dot_black_knob_at(ui, "e480_dif", Pos2::new(bx(0), y2), kr, &mut slot.rev_diff, 0.0_f32, 100.0_f32, 70.0_f32, 1.0_f32, "DIFF", "0", "100", |v| format!("{v:.0}%"), "Diffusion").changed();
    changed |= hw_dot_black_knob_at(ui, "e480_spr", Pos2::new(bx(1), y2), kr, &mut slot.rev_spread, 0.0_f32, 50.0_f32, 25.0_f32, 1.0_f32, "SPREAD", "0", "50", |v| format!("{v:.0}"), "Stereo-Breite").changed();
    changed |= hw_dot_black_knob_at(ui, "e480_lc", Pos2::new(bx(2), y2), kr, &mut slot.rev_low_cut_hz, 50.0_f32, 500.0_f32, 120.0_f32, 5.0_f32, "LO CUT", "50", "500", |v| format!("{v:.0} Hz"), "Low Cut Filter").changed();
    changed |= hw_dot_black_knob_at(ui, "e480_hsf", Pos2::new(bx(3), y2), kr, &mut slot.rev_hi_shelf_hz, 1000.0_f32, 16000.0_f32, 6000.0_f32, 200.0_f32, "HiSvFr", "1k", "16k", |v| format!("{:.1}k", v / 1000.0_f32), "High-Shelf Frequenz").changed();
    changed |= hw_dot_black_knob_at(ui, "e480_hsg", Pos2::new(bx(4), y2), kr, &mut slot.rev_hi_shelf_db, -12.0_f32, 12.0_f32, 0.0_f32, 0.5_f32, "HiSvGn", "-12", "+12", |v| format!("{v:+.1} dB"), "High-Shelf Gain").changed();

    changed
}

/// 4) `StereoDelay` faceplate with live ST/X/M routing diagram & rhythmic FACTOR L/R (Manual p. 20).
fn render_stereo_delay_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    let tip = fx_overview_tooltip(slot.fx_type);
    let accent = Color32::from_rgb(75, 235, 145);
    let (body, mut changed) = begin_chassis(
        ui,
        avail_w,
        186.0_f32,
        Color32::from_rgb(28, 44, 42),
        Color32::from_rgb(18, 28, 28),
        Color32::from_rgb(12, 20, 20),
        Color32::from_rgb(12, 16, 16),
        accent,
        "STEREO DELAY",
        "PRECISION 3-SEC ECHO + FACTOR L/R",
        false,
        &mut slot.fx_active,
        "stdly",
        in_db,
        out_db,
        tip,
    );
    let kr = 14.5_f32;
    let xs = |i: usize| -> f32 { body.left() + (i as f32 + 0.5_f32) * (body.width() / 6.0_f32) };
    let y1 = body.top() + 38.0_f32;
    let y2 = body.top() + 116.0_f32;

    changed |= hw_dot_black_knob_at(ui, "sd_mix", Pos2::new(xs(0), y1), kr, &mut slot.fx_mix, 0.0_f32, 1.0_f32, 1.0_f32, 0.02_f32, "MIX", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "Wet-Mix").changed();
    changed |= hw_dot_black_knob_at(ui, "sd_tl", Pos2::new(xs(1), y1), kr, &mut slot.dly_time_l_ms, 5.0_f32, 3000.0_f32, 360.0_f32, 1.0_f32, "TIME L", "5", "3000", |v| format!("{v:.0} ms"), "Delay-Zeit Links (bis 3 s)").changed();
    changed |= hw_dot_black_knob_at(ui, "sd_tr", Pos2::new(xs(2), y1), kr, &mut slot.dly_time_r_ms, 5.0_f32, 3000.0_f32, 480.0_f32, 1.0_f32, "TIME R", "5", "3000", |v| format!("{v:.0} ms"), "Delay-Zeit Rechts (bis 3 s)").changed();
    changed |= hw_dot_black_knob_at(ui, "sd_lc", Pos2::new(xs(3), y1), kr, &mut slot.dly_lo_cut_hz, 10.0_f32, 500.0_f32, 80.0_f32, 5.0_f32, "LO CUT", "10", "500", |v| format!("{v:.0} Hz"), "Input Low Cut").changed();
    changed |= hw_dot_black_knob_at(ui, "sd_hc", Pos2::new(xs(4), y1), kr, &mut slot.dly_hi_cut_hz, 400.0_f32, 20000.0_f32, 6000.0_f32, 100.0_f32, "HI CUT", "400", "20k", |v| format!("{:.1}k", v / 1000.0_f32), "Input Hi Cut").changed();

    let mut mode_i = (slot.dly_mode as usize).min(2);
    if hw_chicken_head_switch_at(
        ui,
        "sd_mode",
        Pos2::new(xs(5), y1),
        14.0_f32,
        &mut mode_i,
        &DLY_MODE_LABELS,
        0.78_f32 * PI,
        1.44_f32 * PI,
        accent,
        "Delay-Routing: ST = Stereo, X = Ping-Pong Cross, M = Mono Sum",
    )
    .changed()
    {
        slot.dly_mode = mode_i as u8;
        changed = true;
    }

    let mut fl_i = (slot.dly_factor_l_idx as usize).min(9);
    if hw_chicken_head_switch_at(ui, "sd_fl", Pos2::new(xs(0), y2), 14.0_f32, &mut fl_i, &DLY_FACTOR_LABELS, 0.72_f32 * PI, 1.56_f32 * PI, Color32::from_rgb(200, 235, 215), "Rhythm-Faktor Links").changed() {
        slot.dly_factor_l_idx = fl_i as u8;
        changed = true;
    }
    let mut fr_i = (slot.dly_factor_r_idx as usize).min(9);
    if hw_chicken_head_switch_at(ui, "sd_fr", Pos2::new(xs(1), y2), 14.0_f32, &mut fr_i, &DLY_FACTOR_LABELS, 0.72_f32 * PI, 1.56_f32 * PI, Color32::from_rgb(180, 225, 250), "Rhythm-Faktor Rechts").changed() {
        slot.dly_factor_r_idx = fr_i as u8;
        changed = true;
    }
    changed |= hw_dot_black_knob_at(ui, "sd_off", Pos2::new(xs(2), y2), kr, &mut slot.dly_offset_lr_ms, -100.0_f32, 100.0_f32, 0.0_f32, 1.0_f32, "OFFS LR", "-100", "+100", |v| format!("{v:+.0} ms"), "L/R Timing-Offset").changed();
    changed |= hw_dot_black_knob_at(ui, "sd_fbl", Pos2::new(xs(3), y2), kr, &mut slot.dly_feedback, 0.0_f32, 0.92_f32, 0.32_f32, 0.02_f32, "FEED L", "0", "92", |v| format!("{:.0}%", v * 100.0_f32), "Feedback Links").changed();
    changed |= hw_dot_black_knob_at(ui, "sd_fbr", Pos2::new(xs(4), y2), kr, &mut slot.dly_feed_r, 0.0_f32, 0.92_f32, 0.32_f32, 0.02_f32, "FEED R", "0", "92", |v| format!("{:.0}%", v * 100.0_f32), "Feedback Rechts").changed();
    changed |= hw_dot_black_knob_at(ui, "sd_fbhc", Pos2::new(xs(5), y2), kr, &mut slot.dly_feed_hi_cut_hz, 400.0_f32, 18000.0_f32, 5500.0_f32, 100.0_f32, "FB HC", "400", "18k", |v| format!("{:.1}k", v / 1000.0_f32), "Feedback Hi Cut").changed();

    changed
}

/// 5) `ThreeTapDelay` (Manual p. 20).
fn render_three_tap_delay_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    let tip = fx_overview_tooltip(slot.fx_type);
    let accent = Color32::from_rgb(80, 235, 165);
    let (body, mut changed) = begin_chassis(
        ui, avail_w, 186.0_f32,
        Color32::from_rgb(24, 42, 40), Color32::from_rgb(16, 26, 28), Color32::from_rgb(12, 18, 20),
        Color32::from_rgb(12, 16, 18), accent, "3-TAP DELAY", "BASE + TAP A + TAP B MATRIX", false,
        &mut slot.fx_active, "3tap", in_db, out_db, tip,
    );
    let kr = 14.0_f32;
    let xs = |i: usize| -> f32 { body.left() + (i as f32 + 0.5_f32) * (body.width() / 6.0_f32) };
    let y1 = body.top() + 38.0_f32;
    let y2 = body.top() + 116.0_f32;

    changed |= hw_dot_black_knob_at(ui, "3t_time", Pos2::new(xs(0), y1), kr, &mut slot.dly_time_l_ms, 5.0_f32, 3000.0_f32, 400.0_f32, 1.0_f32, "TIME BASE", "5", "3s", |v| format!("{v:.0} ms"), "Basis-Delay-Zeit").changed();
    changed |= hw_dot_black_knob_at(ui, "3t_bg", Pos2::new(xs(1), y1), kr, &mut slot.dly_base_gain, 0.0_f32, 1.0_f32, 1.0_f32, 0.02_f32, "GAIN BASE", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "Gain Basis-Tap").changed();
    changed |= hw_dot_black_knob_at(ui, "3t_bp", Pos2::new(xs(2), y1), kr, &mut slot.dly_base_pan, -1.0_f32, 1.0_f32, 0.0_f32, 0.05_f32, "PAN BASE", "L", "R", |v| format!("{:+.0}%", v * 100.0_f32), "Pan Basis-Tap").changed();
    changed |= hw_dot_black_knob_at(ui, "3t_fb", Pos2::new(xs(3), y1), kr, &mut slot.dly_feedback, 0.0_f32, 0.90_f32, 0.35_f32, 0.02_f32, "FEED", "0", "90", |v| format!("{:.0}%", v * 100.0_f32), "Feedback").changed();
    changed |= hw_dot_black_knob_at(ui, "3t_xfb", Pos2::new(xs(4), y1), kr, &mut slot.dly_cross_fb, 0.0_f32, 0.65_f32, 0.15_f32, 0.02_f32, "X-FEED", "0", "65", |v| format!("{:.0}%", v * 100.0_f32), "Cross-Feedback").changed();
    changed |= hw_led_pushbutton_at(ui, "3t_mono", Pos2::new(xs(5), y1 + 4.0_f32), -14.0_f32, &mut slot.dly_mono, accent, "MONO", "Mono-Summierung der Taps").changed();

    changed |= hw_dot_black_knob_at(ui, "3t_af", Pos2::new(xs(0), y2), kr, &mut slot.dly_tap_a_factor, 0.125_f32, 2.0_f32, 0.5_f32, 0.02_f32, "FACT A", "1/8", "2x", |v| format!("x{v:.2}"), "Tap A Faktor").changed();
    changed |= hw_dot_black_knob_at(ui, "3t_ag", Pos2::new(xs(1), y2), kr, &mut slot.dly_tap_a_gain, 0.0_f32, 1.0_f32, 0.7_f32, 0.02_f32, "GAIN A", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "Tap A Gain").changed();
    changed |= hw_dot_black_knob_at(ui, "3t_ap", Pos2::new(xs(2), y2), kr, &mut slot.dly_tap_a_pan, -1.0_f32, 1.0_f32, -0.7_f32, 0.05_f32, "PAN A", "L", "R", |v| format!("{:+.0}%", v * 100.0_f32), "Tap A Panorama").changed();
    changed |= hw_dot_black_knob_at(ui, "3t_bf", Pos2::new(xs(3), y2), kr, &mut slot.dly_tap_b_factor, 0.125_f32, 2.0_f32, 0.75_f32, 0.02_f32, "FACT B", "1/8", "2x", |v| format!("x{v:.2}"), "Tap B Faktor").changed();
    changed |= hw_dot_black_knob_at(ui, "3t_bg2", Pos2::new(xs(4), y2), kr, &mut slot.dly_tap_b_gain, 0.0_f32, 1.0_f32, 0.7_f32, 0.02_f32, "GAIN B", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "Tap B Gain").changed();
    changed |= hw_dot_black_knob_at(ui, "3t_bp2", Pos2::new(xs(5), y2), kr, &mut slot.dly_tap_b_pan, -1.0_f32, 1.0_f32, 0.7_f32, 0.05_f32, "PAN B", "L", "R", |v| format!("{:+.0}%", v * 100.0_f32), "Tap B Panorama").changed();
    changed
}

/// 6) `ModulationDelay`.
fn render_mod_delay_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    let tip = fx_overview_tooltip(slot.fx_type);
    let accent = Color32::from_rgb(90, 235, 195);
    let (body, mut changed) = begin_chassis(
        ui, avail_w, 146.0_f32,
        Color32::from_rgb(24, 44, 46), Color32::from_rgb(16, 30, 32), Color32::from_rgb(12, 20, 22),
        Color32::from_rgb(12, 16, 18), accent, "MODULATION DELAY", "CHORUS-MODULATED TAPE ECHO", false,
        &mut slot.fx_active, "moddly", in_db, out_db, tip,
    );
    let kr = 16.5_f32;
    let xs = |i: usize| -> f32 { body.left() + (i as f32 + 0.5_f32) * (body.width() / 6.0_f32) };
    let cy = body.center().y - 4.0_f32;
    changed |= hw_dot_black_knob_at(ui, "md_tl", Pos2::new(xs(0), cy), kr, &mut slot.dly_time_l_ms, 5.0_f32, 2500.0_f32, 380.0_f32, 1.0_f32, "TIME L", "5", "2.5s", |v| format!("{v:.0} ms"), "Delay-Zeit Links").changed();
    changed |= hw_dot_black_knob_at(ui, "md_tr", Pos2::new(xs(1), cy), kr, &mut slot.dly_time_r_ms, 5.0_f32, 2500.0_f32, 510.0_f32, 1.0_f32, "TIME R", "5", "2.5s", |v| format!("{v:.0} ms"), "Delay-Zeit Rechts").changed();
    changed |= hw_dot_black_knob_at(ui, "md_fb", Pos2::new(xs(2), cy), kr, &mut slot.dly_feedback, 0.0_f32, 0.90_f32, 0.35_f32, 0.02_f32, "FEEDBACK", "0", "90", |v| format!("{:.0}%", v * 100.0_f32), "Feedback").changed();
    changed |= hw_dot_black_knob_at(ui, "md_mod", Pos2::new(xs(3), cy), kr, &mut slot.dly_tap3_factor, 0.0_f32, 1.0_f32, 0.40_f32, 0.02_f32, "MOD DEP", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "Modulationstiefe").changed();
    changed |= hw_dot_black_knob_at(ui, "md_rate", Pos2::new(xs(4), cy), kr, &mut slot.cho_rate_hz, 0.1_f32, 6.0_f32, 0.65_f32, 0.05_f32, "MOD RATE", "0.1", "6Hz", |v| format!("{v:.2} Hz"), "LFO-Rate").changed();
    changed |= hw_dot_black_knob_at(ui, "md_hc", Pos2::new(xs(5), cy), kr, &mut slot.dly_feed_hi_cut_hz, 400.0_f32, 16000.0_f32, 4200.0_f32, 100.0_f32, "HI CUT", "400", "16k", |v| format!("{:.1}k", v / 1000.0_f32), "Echo Hi Cut").changed();
    changed
}

/// 7) Split-chassis Dual-Engine Combo FX faceplates (`DelayChamber`, `ChorusChamber`, `FlangerChamber`, `DelayChorus`, `DelayFlanger`, Manual pp. 24–25).
fn render_combo_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
    kind: ComboKind,
) -> bool {
    let tip = fx_overview_tooltip(slot.fx_type);
    let (title, sub, accent) = match kind {
        ComboKind::DelayChamber => ("DELAY + CHAMBER", "PCM 70 ECHO & CHAMBER", Color32::from_rgb(80, 215, 250)),
        ComboKind::ChorusChamber => ("CHORUS + CHAMBER", "PCM 70 CHORUS & CHAMBER", Color32::from_rgb(165, 145, 255)),
        ComboKind::FlangerChamber => ("FLANGER + CHAMBER", "PCM 70 FLANGER & CHAMBER", Color32::from_rgb(95, 225, 245)),
        ComboKind::DelayChorus => ("DELAY + CHORUS", "D-TWO PATTERN & CHORUS", Color32::from_rgb(85, 235, 160)),
        ComboKind::DelayFlanger => ("DELAY + FLANGER", "D-TWO PATTERN & FLANGER", Color32::from_rgb(115, 225, 235)),
    };
    let (body, mut changed) = begin_chassis(
        ui, avail_w, 186.0_f32,
        Color32::from_rgb(32, 38, 52), Color32::from_rgb(20, 24, 34), Color32::from_rgb(14, 17, 24),
        Color32::from_rgb(12, 15, 20), accent, title, sub, false,
        &mut slot.fx_active, title, in_db, out_db, tip,
    );
    let kr = 13.5_f32;
    let xs = |i: usize| -> f32 { body.left() + (i as f32 + 0.5_f32) * (body.width() / 6.0_f32) };
    let y1 = body.top() + 38.0_f32;
    let y2 = body.top() + 116.0_f32;

    // Top row: Shared Mix/Balance + Left Engine (Delay or Chorus/Flanger)
    changed |= hw_dot_black_knob_at(ui, ("cm_bal", kind as u8), Pos2::new(xs(0), y1), kr, &mut slot.combo_balance, -100.0_f32, 100.0_f32, 0.0_f32, 2.0_f32, "BALANCE", "A", "B", |v| format!("{v:+.0}%"), "Balance zwischen Effekt A & B").changed();
    changed |= hw_dot_black_knob_at(ui, ("cm_mix", kind as u8), Pos2::new(xs(1), y1), kr, &mut slot.fx_mix, 0.0_f32, 1.0_f32, 0.75_f32, 0.02_f32, "MIX", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "Gesamt-Wet-Mix").changed();

    match kind {
        ComboKind::DelayChamber | ComboKind::DelayChorus | ComboKind::DelayFlanger => {
            changed |= hw_dot_black_knob_at(ui, ("cm_dt", kind as u8), Pos2::new(xs(2), y1), kr, &mut slot.dly_time_l_ms, 5.0_f32, 3000.0_f32, 380.0_f32, 1.0_f32, "TIME", "5", "3s", |v| format!("{v:.0} ms"), "Delay-Zeit").changed();
            let mut pat = (slot.dly_pattern_idx as usize).min(11);
            const PAT_LBL: [&str; 12] = ["1", "3/4", "1/2", "2/3", "3/2", "1/3", "7/8", "5/4", "3/5", "2/5", ".9", "4/3"];
            if hw_chicken_head_switch_at(ui, ("cm_pat", kind as u8), Pos2::new(xs(3), y1), 13.0_f32, &mut pat, &PAT_LBL, 0.72_f32 * PI, 1.56_f32 * PI, accent, "Rhythm-Pattern").changed() {
                slot.dly_pattern_idx = pat as u8;
                changed = true;
            }
            changed |= hw_dot_black_knob_at(ui, ("cm_fb", kind as u8), Pos2::new(xs(4), y1), kr, &mut slot.dly_feedback, 0.0_f32, 0.90_f32, 0.35_f32, 0.02_f32, "FEEDBACK", "0", "90", |v| format!("{:.0}%", v * 100.0_f32), "Delay-Feedback").changed();
            changed |= hw_dot_black_knob_at(ui, ("cm_xf", kind as u8), Pos2::new(xs(5), y1), kr, &mut slot.dly_cross_fb, 0.0_f32, 0.65_f32, 0.18_f32, 0.02_f32, "XFEED", "0", "65", |v| format!("{:.0}%", v * 100.0_f32), "Cross-Feedback").changed();
        }
        ComboKind::ChorusChamber | ComboKind::FlangerChamber => {
            changed |= hw_dot_black_knob_at(ui, ("cm_sp", kind as u8), Pos2::new(xs(2), y1), kr, &mut slot.cho_rate_hz, 0.05_f32, 8.0_f32, 0.65_f32, 0.05_f32, "SPEED", "0.05", "8", |v| format!("{v:.2} Hz"), "Modulationsrate").changed();
            changed |= hw_dot_black_knob_at(ui, ("cm_dp", kind as u8), Pos2::new(xs(3), y1), kr, &mut slot.cho_depth, 0.0_f32, 1.0_f32, 0.55_f32, 0.02_f32, "DEPTH", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "Modulationstiefe").changed();
            changed |= hw_dot_black_knob_at(ui, ("cm_dl", kind as u8), Pos2::new(xs(4), y1), kr, &mut slot.mod_delay_l, 0.5_f32, 40.0_f32, 8.0_f32, 0.5_f32, "DELAY", "0.5", "40", |v| format!("{v:.1} ms"), "Basis-Delay").changed();
            if kind == ComboKind::FlangerChamber {
                changed |= hw_dot_black_knob_at(ui, "cm_flfb", Pos2::new(xs(5), y1), kr, &mut slot.mod_feedback, -0.90_f32, 0.90_f32, 0.35_f32, 0.02_f32, "FEED", "-90", "+90", |v| format!("{:+.0}%", v * 100.0_f32), "Flanger-Feedback").changed();
            } else {
                changed |= hw_dot_black_knob_at(ui, "cm_chph", Pos2::new(xs(5), y1), kr, &mut slot.mod_phase_deg, 0.0_f32, 180.0_f32, 90.0_f32, 2.0_f32, "PHASE", "0", "180", |v| format!("{v:.0}°"), "L/R Phasenversatz").changed();
            }
        }
    }

    // Bottom row: Right Engine (Chamber OR Chorus/Flanger)
    match kind {
        ComboKind::DelayChamber | ComboKind::ChorusChamber | ComboKind::FlangerChamber => {
            changed |= hw_dot_black_knob_at(ui, ("cm_lc", kind as u8), Pos2::new(xs(0), y2), kr, &mut slot.rev_low_cut_hz, 10.0_f32, 500.0_f32, 120.0_f32, 5.0_f32, "LO CUT", "10", "500", |v| format!("{v:.0} Hz"), "Low Cut Filter").changed();
            changed |= hw_dot_black_knob_at(ui, ("cm_pd", kind as u8), Pos2::new(xs(1), y2), kr, &mut slot.rev_pre_delay_ms, 0.0_f32, 200.0_f32, 22.0_f32, 1.0_f32, "PREDELAY", "0", "200", |v| format!("{v:.0} ms"), "Chamber Pre-Delay").changed();
            changed |= hw_dot_black_knob_at(ui, ("cm_dc", kind as u8), Pos2::new(xs(2), y2), kr, &mut slot.rev_decay_s, 0.25_f32, 10.0_f32, 1.8_f32, 0.05_f32, "DECAY", "0.25", "10s", |v| format!("{v:.2} s"), "Chamber Decay").changed();
            changed |= hw_dot_black_knob_at(ui, ("cm_sz", kind as u8), Pos2::new(xs(3), y2), kr, &mut slot.rev_size, 0.3_f32, 1.3_f32, 0.7_f32, 0.02_f32, "SIZE", "S", "L", |v| format!("{:.0}%", v * 100.0_f32), "Raumgröße").changed();
            changed |= hw_dot_black_knob_at(ui, ("cm_dm", kind as u8), Pos2::new(xs(4), y2), kr, &mut slot.rev_damp_hz, 1000.0_f32, 18000.0_f32, 6500.0_f32, 100.0_f32, "DAMPING", "1k", "18k", |v| format!("{:.1}k", v / 1000.0_f32), "Höhendämpfung").changed();
            changed |= hw_dot_black_knob_at(ui, ("cm_fh", kind as u8), Pos2::new(xs(5), y2), kr, &mut slot.dly_feed_hi_cut_hz, 400.0_f32, 18000.0_f32, 5500.0_f32, 100.0_f32, "FEED HC", "400", "18k", |v| format!("{:.1}k", v / 1000.0_f32), "Feedback Hi Cut").changed();
        }
        ComboKind::DelayChorus | ComboKind::DelayFlanger => {
            changed |= hw_dot_black_knob_at(ui, ("cm_sp2", kind as u8), Pos2::new(xs(0), y2), kr, &mut slot.cho_rate_hz, 0.05_f32, 8.0_f32, 0.65_f32, 0.05_f32, "SPEED", "0.05", "8", |v| format!("{v:.2} Hz"), "Modulationsrate").changed();
            changed |= hw_dot_black_knob_at(ui, ("cm_dp2", kind as u8), Pos2::new(xs(1), y2), kr, &mut slot.cho_depth, 0.0_f32, 1.0_f32, 0.55_f32, 0.02_f32, "DEPTH", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "Modulationstiefe").changed();
            changed |= hw_dot_black_knob_at(ui, ("cm_dl2", kind as u8), Pos2::new(xs(2), y2), kr, &mut slot.mod_delay_l, 0.5_f32, 40.0_f32, 8.0_f32, 0.5_f32, "DELAY", "0.5", "40", |v| format!("{v:.1} ms"), "Basis-Delay").changed();
            changed |= hw_dot_black_knob_at(ui, ("cm_ph2", kind as u8), Pos2::new(xs(3), y2), kr, &mut slot.mod_phase_deg, 0.0_f32, 180.0_f32, 90.0_f32, 2.0_f32, "PHASE", "0", "180", |v| format!("{v:.0}°"), "L/R Phasenversatz").changed();
            if kind == ComboKind::DelayFlanger {
                changed |= hw_dot_black_knob_at(ui, "cm_df_fb", Pos2::new(xs(4), y2), kr, &mut slot.mod_feedback, -0.90_f32, 0.90_f32, 0.35_f32, 0.02_f32, "FLG FEED", "-90", "+90", |v| format!("{:+.0}%", v * 100.0_f32), "Flanger-Feedback").changed();
            } else {
                let mut wi = (slot.mod_wave_idx as usize).min(6);
                if hw_chicken_head_switch_at(ui, "cm_dc_w", Pos2::new(xs(4), y2), 13.0_f32, &mut wi, &WAVE_LABELS, 0.72_f32 * PI, 1.56_f32 * PI, accent, "LFO-Wellenform").changed() {
                    slot.mod_wave_idx = wi as u8;
                    changed = true;
                }
            }
            changed |= hw_dot_black_knob_at(ui, ("cm_hc2", kind as u8), Pos2::new(xs(5), y2), kr, &mut slot.dly_feed_hi_cut_hz, 400.0_f32, 18000.0_f32, 5500.0_f32, 100.0_f32, "FEED HC", "400", "18k", |v| format!("{:.1}k", v / 1000.0_f32), "Feedback Hi Cut").changed();
        }
    }
    changed
}

/// 8) `VintageChorus` & `StereoFlanger` (Manual p. 22).
fn render_chorus_flanger_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
    is_flanger: bool,
) -> bool {
    let tip = fx_overview_tooltip(slot.fx_type);
    let accent = if is_flanger { Color32::from_rgb(80, 220, 248) } else { Color32::from_rgb(175, 130, 255) };
    let (body, mut changed) = begin_chassis(
        ui, avail_w, 186.0_f32,
        if is_flanger { Color32::from_rgb(28, 46, 56) } else { Color32::from_rgb(38, 34, 62) },
        if is_flanger { Color32::from_rgb(18, 30, 38) } else { Color32::from_rgb(26, 22, 44) },
        Color32::from_rgb(14, 16, 24),
        Color32::from_rgb(12, 14, 20), accent,
        if is_flanger { "STEREO FLANGER" } else { "STEREO CHORUS" },
        if is_flanger { "DUAL BBD JET SWEEP" } else { "DIMENSIONAL BBD ENSEMBLE" },
        false, &mut slot.fx_active,
        if is_flanger { "flanger" } else { "chorus" }, in_db, out_db, tip,
    );
    let kr = 14.5_f32;
    let xs = |i: usize| -> f32 { body.left() + (i as f32 + 0.5_f32) * (body.width() / 6.0_f32) };
    let y1 = body.top() + 38.0_f32;
    let y2 = body.top() + 116.0_f32;

    changed |= hw_dot_black_knob_at(ui, "cf_spd", Pos2::new(xs(0), y1), kr, &mut slot.cho_rate_hz, 0.05_f32, 10.0_f32, 0.65_f32, 0.05_f32, "SPEED", "0.05", "10", |v| format!("{v:.2} Hz"), "LFO-Rate").changed();
    changed |= hw_dot_black_knob_at(ui, "cf_wl", Pos2::new(xs(1), y1), kr, &mut slot.mod_width_l, 0.0_f32, 100.0_f32, 50.0_f32, 1.0_f32, "WIDTH L", "0", "100", |v| format!("{v:.0}%"), "Modulationsbreite Links").changed();
    changed |= hw_dot_black_knob_at(ui, "cf_wr", Pos2::new(xs(2), y1), kr, &mut slot.mod_width_r, 0.0_f32, 100.0_f32, 50.0_f32, 1.0_f32, "WIDTH R", "0", "100", |v| format!("{v:.0}%"), "Modulationsbreite Rechts").changed();
    changed |= hw_dot_black_knob_at(ui, "cf_dl", Pos2::new(xs(3), y1), kr, &mut slot.mod_delay_l, 0.5_f32, 40.0_f32, 8.0_f32, 0.5_f32, "DELAY L", "0.5", "40", |v| format!("{v:.1} ms"), "Basis-Delay Links").changed();
    changed |= hw_dot_black_knob_at(ui, "cf_dr", Pos2::new(xs(4), y1), kr, &mut slot.mod_delay_r, 0.5_f32, 40.0_f32, 8.0_f32, 0.5_f32, "DELAY R", "0.5", "40", |v| format!("{v:.1} ms"), "Basis-Delay Rechts").changed();
    changed |= hw_dot_black_knob_at(ui, "cf_mix", Pos2::new(xs(5), y1), kr, &mut slot.cho_mix, 0.0_f32, 1.0_f32, 0.75_f32, 0.02_f32, "MIX", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "Wet-Mix").changed();

    changed |= hw_dot_black_knob_at(ui, "cf_lc", Pos2::new(xs(0), y2), kr, &mut slot.mod_lo_cut_hz, 10.0_f32, 500.0_f32, 40.0_f32, 5.0_f32, "LO CUT", "10", "500", |v| format!("{v:.0} Hz"), "Low Cut").changed();
    changed |= hw_dot_black_knob_at(ui, "cf_hc", Pos2::new(xs(1), y2), kr, &mut slot.mod_hi_cut_hz, 400.0_f32, 20000.0_f32, 16000.0_f32, 200.0_f32, "HI CUT", "400", "20k", |v| format!("{:.1}k", v / 1000.0_f32), "Hi Cut").changed();
    changed |= hw_dot_black_knob_at(ui, "cf_ph", Pos2::new(xs(2), y2), kr, &mut slot.mod_phase_deg, 0.0_f32, 180.0_f32, 90.0_f32, 2.0_f32, "PHASE", "0", "180", |v| format!("{v:.0}°"), "L/R Phasenversatz").changed();
    let mut wi = (slot.mod_wave_idx as usize).min(6);
    if hw_chicken_head_switch_at(ui, "cf_wv", Pos2::new(xs(3), y2), 13.0_f32, &mut wi, &WAVE_LABELS, 0.72_f32 * PI, 1.56_f32 * PI, accent, "LFO-Wellenform").changed() {
        slot.mod_wave_idx = wi as u8;
        changed = true;
    }
    if is_flanger {
        changed |= hw_dot_black_knob_at(ui, "cf_fb", Pos2::new(xs(4), y2), kr, &mut slot.mod_feedback, -0.90_f32, 0.90_f32, 0.35_f32, 0.02_f32, "FEED", "-90", "+90", |v| format!("{:+.0}%", v * 100.0_f32), "Flanger-Feedback (bipolar)").changed();
        changed |= hw_dot_black_knob_at(ui, "cf_dep", Pos2::new(xs(5), y2), kr, &mut slot.cho_depth, 0.0_f32, 1.0_f32, 0.65_f32, 0.02_f32, "DEPTH", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "Sweep-Tiefe").changed();
    } else {
        changed |= hw_dot_black_knob_at(ui, "cf_spr", Pos2::new(xs(4), y2), kr, &mut slot.mod_spread, 0.0_f32, 100.0_f32, 60.0_f32, 1.0_f32, "SPREAD", "0", "100", |v| format!("{v:.0}%"), "Stereo-Basis").changed();
        changed |= hw_dot_black_knob_at(ui, "cf_dep2", Pos2::new(xs(5), y2), kr, &mut slot.cho_depth, 0.0_f32, 1.0_f32, 0.55_f32, 0.02_f32, "DEPTH", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "Chorus-Tiefe").changed();
    }
    changed
}

/// 9) `StereoPhaser` (Manual p. 22).
fn render_phaser_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    let tip = fx_overview_tooltip(slot.fx_type);
    let accent = Color32::from_rgb(255, 148, 56);
    let (body, mut changed) = begin_chassis(
        ui, avail_w, 186.0_f32,
        Color32::from_rgb(66, 32, 18), Color32::from_rgb(44, 22, 14), Color32::from_rgb(28, 14, 10),
        Color32::from_rgb(16, 12, 10), accent, "STEREO PHASER", "UP TO 12-STAGE ALLPASS + ENV", false,
        &mut slot.fx_active, "phaser", in_db, out_db, tip,
    );
    let kr = 14.0_f32;
    let xs = |i: usize| -> f32 { body.left() + (i as f32 + 0.5_f32) * (body.width() / 6.0_f32) };
    let y1 = body.top() + 38.0_f32;
    let y2 = body.top() + 116.0_f32;

    changed |= hw_dot_black_knob_at(ui, "ph_spd", Pos2::new(xs(0), y1), kr, &mut slot.cho_rate_hz, 0.05_f32, 10.0_f32, 0.55_f32, 0.05_f32, "SPEED", "0.05", "10", |v| format!("{v:.2} Hz"), "LFO-Rate").changed();
    changed |= hw_dot_black_knob_at(ui, "ph_dep", Pos2::new(xs(1), y1), kr, &mut slot.cho_depth, 0.0_f32, 1.0_f32, 0.65_f32, 0.02_f32, "DEPTH", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "Sweep-Tiefe").changed();
    changed |= hw_dot_black_knob_at(ui, "ph_res", Pos2::new(xs(2), y1), kr, &mut slot.mod_feedback, 0.0_f32, 0.85_f32, 0.45_f32, 0.02_f32, "RESO", "0", "85", |v| format!("{:.0}%", v * 100.0_f32), "Resonanz / Feedback").changed();
    changed |= hw_dot_black_knob_at(ui, "ph_bas", Pos2::new(xs(3), y1), kr, &mut slot.mod_tone_hz, 600.0_f32, 8000.0_f32, 3200.0_f32, 50.0_f32, "SWEEP HZ", "600", "8k", |v| format!("{v:.0} Hz"), "Maximale Sweep-Frequenz").changed();
    let mut st_f = slot.mod_stages as f32;
    if hw_dot_black_knob_at(ui, "ph_stg", Pos2::new(xs(4), y1), kr, &mut st_f, 2.0_f32, 12.0_f32, 6.0_f32, 2.0_f32, "STAGES", "2", "12", |v| format!("{v:.0}"), "Allpass-Stufen (2..12)").changed() {
        slot.mod_stages = st_f.round().clamp(2.0_f32, 12.0_f32) as u8;
        changed = true;
    }
    changed |= hw_dot_black_knob_at(ui, "ph_mix", Pos2::new(xs(5), y1), kr, &mut slot.cho_mix, 0.0_f32, 1.0_f32, 0.75_f32, 0.02_f32, "MIX", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "Wet-Mix").changed();

    let mut wi = (slot.mod_wave_idx as usize).min(6);
    if hw_chicken_head_switch_at(ui, "ph_wv", Pos2::new(xs(0), y2), 13.0_f32, &mut wi, &WAVE_LABELS, 0.72_f32 * PI, 1.56_f32 * PI, accent, "LFO-Wellenform").changed() {
        slot.mod_wave_idx = wi as u8;
        changed = true;
    }
    changed |= hw_dot_black_knob_at(ui, "ph_ph", Pos2::new(xs(1), y2), kr, &mut slot.mod_phase_deg, 0.0_f32, 180.0_f32, 90.0_f32, 2.0_f32, "PHASE", "0", "180", |v| format!("{v:.0}°"), "L/R Phasenversatz").changed();
    changed |= hw_dot_black_knob_at(ui, "ph_env", Pos2::new(xs(2), y2), kr, &mut slot.mod_env_mod, -100.0_f32, 100.0_f32, 0.0_f32, 2.0_f32, "ENV MOD", "-", "+", |v| format!("{v:+.0}%"), "Hüllkurven-Modulation").changed();
    changed |= hw_dot_black_knob_at(ui, "ph_atk", Pos2::new(xs(3), y2), kr, &mut slot.mod_attack_ms, 10.0_f32, 1000.0_f32, 25.0_f32, 5.0_f32, "ATTACK", "10", "1s", |v| format!("{v:.0} ms"), "Env Attack").changed();
    changed |= hw_dot_black_knob_at(ui, "ph_hld", Pos2::new(xs(4), y2), kr, &mut slot.mod_hold_ms, 1.0_f32, 2000.0_f32, 20.0_f32, 5.0_f32, "HOLD", "1", "2s", |v| format!("{v:.0} ms"), "Env Hold").changed();
    changed |= hw_dot_black_knob_at(ui, "ph_rel", Pos2::new(xs(5), y2), kr, &mut slot.mod_release_ms, 10.0_f32, 2000.0_f32, 150.0_f32, 10.0_f32, "RELEASE", "10", "2s", |v| format!("{v:.0} ms"), "Env Release").changed();
    changed
}

/// 10) `TremoloPanner` (Manual p. 23).
fn render_tremolo_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    let tip = fx_overview_tooltip(slot.fx_type);
    let accent = Color32::from_rgb(250, 210, 75);
    let (body, mut changed) = begin_chassis(
        ui, avail_w, 186.0_f32,
        Color32::from_rgb(56, 44, 24), Color32::from_rgb(38, 30, 18), Color32::from_rgb(24, 18, 12),
        Color32::from_rgb(16, 13, 10), accent, "TREMOLO / PANNER", "ANALOG BIAS LFO + ENVELOPE", false,
        &mut slot.fx_active, "trem", in_db, out_db, tip,
    );
    let kr = 14.5_f32;
    let xs = |i: usize| -> f32 { body.left() + (i as f32 + 0.5_f32) * (body.width() / 5.0_f32) };
    let y1 = body.top() + 38.0_f32;
    let y2 = body.top() + 116.0_f32;
    changed |= hw_dot_black_knob_at(ui, "tr_spd", Pos2::new(xs(0), y1), kr, &mut slot.cho_rate_hz, 0.05_f32, 12.0_f32, 3.0_f32, 0.05_f32, "SPEED", "0.05", "12", |v| format!("{v:.2} Hz"), "Tremolo-Rate").changed();
    changed |= hw_dot_black_knob_at(ui, "tr_ph", Pos2::new(xs(1), y1), kr, &mut slot.mod_phase_deg, 0.0_f32, 180.0_f32, 180.0_f32, 2.0_f32, "PHASE", "0°", "180°", |v| format!("{v:.0}°"), "0° = Tremolo, 180° = Auto-Pan").changed();
    let mut wi = (slot.mod_wave_idx as usize).min(6);
    if hw_chicken_head_switch_at(ui, "tr_wv", Pos2::new(xs(2), y1), 13.0_f32, &mut wi, &WAVE_LABELS, 0.72_f32 * PI, 1.56_f32 * PI, accent, "LFO-Wellenform").changed() {
        slot.mod_wave_idx = wi as u8;
        changed = true;
    }
    changed |= hw_dot_black_knob_at(ui, "tr_dep", Pos2::new(xs(3), y1), kr, &mut slot.cho_depth, 0.0_f32, 1.0_f32, 0.65_f32, 0.02_f32, "DEPTH", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "Modulationstiefe").changed();
    changed |= hw_dot_black_knob_at(ui, "tr_mix", Pos2::new(xs(4), y1), kr, &mut slot.cho_mix, 0.0_f32, 1.0_f32, 1.0_f32, 0.02_f32, "MIX", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "Wet-Mix").changed();

    changed |= hw_dot_black_knob_at(ui, "tr_es", Pos2::new(xs(0), y2), kr, &mut slot.mod_env_spd, -100.0_f32, 100.0_f32, 0.0_f32, 2.0_f32, "ENV SPD", "-", "+", |v| format!("{v:+.0}%"), "Env -> Speed").changed();
    changed |= hw_dot_black_knob_at(ui, "tr_ed", Pos2::new(xs(1), y2), kr, &mut slot.mod_env_mod, -100.0_f32, 100.0_f32, 0.0_f32, 2.0_f32, "ENV DPTH", "-", "+", |v| format!("{v:+.0}%"), "Env -> Depth").changed();
    changed |= hw_dot_black_knob_at(ui, "tr_atk", Pos2::new(xs(2), y2), kr, &mut slot.mod_attack_ms, 10.0_f32, 1000.0_f32, 25.0_f32, 5.0_f32, "ATTACK", "10", "1s", |v| format!("{v:.0} ms"), "Env Attack").changed();
    changed |= hw_dot_black_knob_at(ui, "tr_hld", Pos2::new(xs(3), y2), kr, &mut slot.mod_hold_ms, 1.0_f32, 2000.0_f32, 20.0_f32, 5.0_f32, "HOLD", "1", "2s", |v| format!("{v:.0} ms"), "Env Hold").changed();
    changed |= hw_dot_black_knob_at(ui, "tr_rel", Pos2::new(xs(4), y2), kr, &mut slot.mod_release_ms, 10.0_f32, 2000.0_f32, 150.0_f32, 10.0_f32, "RELEASE", "10", "2s", |v| format!("{v:.0} ms"), "Env Release").changed();
    changed
}

/// 11) `StereoPitch` (Manual p. 23).
fn render_pitch_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    let tip = fx_overview_tooltip(slot.fx_type);
    let accent = Color32::from_rgb(120, 205, 255);
    let (body, mut changed) = begin_chassis(
        ui, avail_w, 146.0_f32,
        Color32::from_rgb(30, 44, 62), Color32::from_rgb(20, 30, 42), Color32::from_rgb(14, 20, 28),
        Color32::from_rgb(12, 16, 22), accent, "STEREO PITCH", "EVENTIDE DUAL-GRAIN HARMONIZER", false,
        &mut slot.fx_active, "pitch", in_db, out_db, tip,
    );
    let kr = 16.5_f32;
    let xs = |i: usize| -> f32 { body.left() + (i as f32 + 0.5_f32) * (body.width() / 6.0_f32) };
    let cy = body.center().y - 4.0_f32;
    changed |= hw_dot_black_knob_at(ui, "pt_mix", Pos2::new(xs(0), cy), kr, &mut slot.cho_mix, 0.0_f32, 1.0_f32, 0.5_f32, 0.02_f32, "MIX", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "Wet-Mix").changed();
    changed |= hw_dot_black_knob_at(ui, "pt_semi", Pos2::new(xs(1), cy), kr, &mut slot.pitch_semitones, -12.0_f32, 12.0_f32, 0.0_f32, 1.0_f32, "SEMI", "-12", "+12", |v| format!("{v:+.0} st"), "Halbton-Verschiebung").changed();
    changed |= hw_dot_black_knob_at(ui, "pt_cent", Pos2::new(xs(2), cy), kr, &mut slot.pitch_cents, -50.0_f32, 50.0_f32, 12.0_f32, 1.0_f32, "CENT", "-50", "+50", |v| format!("{v:+.0} ct"), "Stereo-Detune L/R (±ct)").changed();
    changed |= hw_dot_black_knob_at(ui, "pt_dly", Pos2::new(xs(3), cy), kr, &mut slot.pitch_delay_ms, 0.0_f32, 500.0_f32, 0.0_f32, 2.0_f32, "DELAY", "0", "500", |v| format!("{v:.0} ms"), "Pre-Delay (0..500 ms)").changed();
    changed |= hw_dot_black_knob_at(ui, "pt_lc", Pos2::new(xs(4), cy), kr, &mut slot.mod_lo_cut_hz, 10.0_f32, 500.0_f32, 40.0_f32, 5.0_f32, "LO CUT", "10", "500", |v| format!("{v:.0} Hz"), "Low Cut Filter").changed();
    changed |= hw_dot_black_knob_at(ui, "pt_hc", Pos2::new(xs(5), cy), kr, &mut slot.mod_hi_cut_hz, 500.0_f32, 20000.0_f32, 16000.0_f32, 200.0_f32, "HI CUT", "500", "20k", |v| format!("{:.1}k", v / 1000.0_f32), "Hi Cut Filter").changed();
    changed
}

/// 12) `RotarySpeaker` (Leslie 122) with animated rotor & illuminated `STOP`/`FAST` buttons (Manual p. 22).
fn render_rotary_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
    let tip = fx_overview_tooltip(slot.fx_type);
    let accent = Color32::from_rgb(245, 180, 75);
    let (body, mut changed) = begin_chassis(
        ui, avail_w, 186.0_f32,
        Color32::from_rgb(66, 38, 22), Color32::from_rgb(44, 26, 16), Color32::from_rgb(28, 16, 10),
        Color32::from_rgb(16, 12, 10), accent, "ROTARY SPEAKER", "LESLIE 122 INERTIAL CABINET", false,
        &mut slot.fx_active, "rotary", in_db, out_db, tip,
    );

    // Animated Horn & Drum rotor window on left
    let vis_r = Rect::from_min_size(body.min + Vec2::new(2.0_f32, 22.0_f32), Vec2::new(104.0_f32, 108.0_f32));
    let now_s = ui.input(|i| i.time) as f32;
    let spd = if slot.rotary_stop {
        0.0_f32
    } else if slot.rotary_fast {
        slot.rotary_hi_speed
    } else {
        slot.rotary_lo_speed
    };
    let p = ui.painter();
    p.rect_filled(vis_r, 4.0_f32, Color32::from_rgb(14, 10, 8));
    p.rect_stroke(vis_r, 4.0_f32, Stroke::new(1.2_f32, accent), StrokeKind::Inside);
    let c_h = Pos2::new(vis_r.center().x - 24.0_f32, vis_r.center().y - 4.0_f32);
    let c_d = Pos2::new(vis_r.center().x + 24.0_f32, vis_r.center().y - 4.0_f32);
    let ah = now_s * spd * 2.0_f32 * PI;
    let ad = now_s * spd * 0.72_f32 * 2.0_f32 * PI;
    p.circle_stroke(c_h, 18.0_f32, Stroke::new(1.2_f32, Color32::from_rgb(120, 200, 250)));
    p.line_segment([c_h - Vec2::new(ah.cos(), ah.sin()) * 16.0_f32, c_h + Vec2::new(ah.cos(), ah.sin()) * 16.0_f32], Stroke::new(2.5_f32, Color32::from_rgb(120, 220, 255)));
    p.circle_stroke(c_d, 18.0_f32, Stroke::new(1.2_f32, accent));
    p.line_segment([c_d, c_d + Vec2::new(ad.cos(), ad.sin()) * 16.0_f32], Stroke::new(2.5_f32, accent));
    p.text(Pos2::new(c_h.x, vis_r.bottom() - 10.0_f32), Align2::CENTER_CENTER, "HORN", FontId::monospace(7.5_f32), Color32::from_rgb(160, 220, 255));
    p.text(Pos2::new(c_d.x, vis_r.bottom() - 10.0_f32), Align2::CENTER_CENTER, "DRUM", FontId::monospace(7.5_f32), accent);

    let x0 = vis_r.right() + 12.0_f32;
    let rw = (body.right() - x0).max(180.0_f32);
    let rx = |i: usize| -> f32 { x0 + (i as f32 + 0.5_f32) * (rw / 4.0_f32) };
    let kr = 14.5_f32;
    let y1 = body.top() + 38.0_f32;
    let y2 = body.top() + 116.0_f32;

    changed |= hw_dot_black_knob_at(ui, "rt_lo", Pos2::new(rx(0), y1), kr, &mut slot.rotary_lo_speed, 0.1_f32, 4.0_f32, 0.7_f32, 0.05_f32, "LO SPEED", "0.1", "4", |v| format!("{v:.2} Hz"), "Langsame Geschwindigkeit").changed();
    changed |= hw_dot_black_knob_at(ui, "rt_hi", Pos2::new(rx(1), y1), kr, &mut slot.rotary_hi_speed, 2.0_f32, 10.0_f32, 6.2_f32, 0.1_f32, "HI SPEED", "2", "10", |v| format!("{v:.1} Hz"), "Schnelle Geschwindigkeit").changed();
    changed |= hw_dot_black_knob_at(ui, "rt_acc", Pos2::new(rx(2), y1), kr, &mut slot.rotary_accel, 0.0_f32, 100.0_f32, 50.0_f32, 1.0_f32, "ACCEL", "0", "100", |v| format!("{v:.0}%"), "Beschleunigung / Trägheit").changed();
    changed |= hw_dot_black_knob_at(ui, "rt_dst", Pos2::new(rx(3), y1), kr, &mut slot.rotary_distance, 0.0_f32, 100.0_f32, 40.0_f32, 1.0_f32, "DIST", "0", "100", |v| format!("{v:.0}%"), "Mikrofon-Distanz").changed();

    changed |= hw_dot_black_knob_at(ui, "rt_bal", Pos2::new(rx(0), y2), kr, &mut slot.rotary_balance, -100.0_f32, 100.0_f32, 0.0_f32, 2.0_f32, "BAL H/D", "DRUM", "HORN", |v| format!("{v:+.0}%"), "Balance Drum vs. Horn").changed();
    changed |= hw_dot_black_knob_at(ui, "rt_mix", Pos2::new(rx(1), y2), kr, &mut slot.cho_mix, 0.0_f32, 1.0_f32, 0.9_f32, 0.02_f32, "MIX", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "Wet-Mix").changed();
    changed |= hw_square_illuminated_button_at(ui, "rt_stop", Pos2::new(rx(2), y2 - 4.0_f32), 22.0_f32, &mut slot.rotary_stop, Color32::from_rgb(245, 78, 65), "STOP", "", Color32::from_rgb(235, 220, 200), "Rotoren abbremsen / stoppen").changed();
    changed |= hw_square_illuminated_button_at(ui, "rt_fast", Pos2::new(rx(3), y2 - 4.0_f32), 22.0_f32, &mut slot.rotary_fast, Color32::from_rgb(80, 225, 130), "FAST", "", Color32::from_rgb(235, 220, 200), "Schnell (FAST) vs. Langsam (SLOW)").changed();
    changed
}

/// 13) `MoodFilter` (MiniMoog VCF dark walnut/black faceplate, Manual p. 24).
fn render_mood_filter_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    let tip = fx_overview_tooltip(slot.fx_type);
    let accent = Color32::from_rgb(235, 115, 250);
    let (body, mut changed) = begin_chassis(
        ui, avail_w, 186.0_f32,
        Color32::from_rgb(36, 26, 24), Color32::from_rgb(20, 18, 22), Color32::from_rgb(14, 12, 16),
        Color32::from_rgb(76, 44, 24), accent, "MOOD FILTER", "MINIMOOG 2/4-POLE LADDER VCF", false,
        &mut slot.fx_active, "mood", in_db, out_db, tip,
    );
    let kr = 14.0_f32;
    let xs = |i: usize| -> f32 { body.left() + (i as f32 + 0.5_f32) * (body.width() / 6.0_f32) };
    let y1 = body.top() + 38.0_f32;
    let y2 = body.top() + 116.0_f32;

    changed |= hw_dot_black_knob_at(ui, "mf_spd", Pos2::new(xs(0), y1), kr, &mut slot.cho_rate_hz, 0.05_f32, 10.0_f32, 0.65_f32, 0.05_f32, "SPEED", "0.05", "10", |v| format!("{v:.2} Hz"), "LFO-Geschwindigkeit").changed();
    changed |= hw_dot_black_knob_at(ui, "mf_dep", Pos2::new(xs(1), y1), kr, &mut slot.cho_depth, 0.0_f32, 1.0_f32, 0.45_f32, 0.02_f32, "DEPTH", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "LFO-Modulationstiefe").changed();
    changed |= hw_dot_black_knob_at(ui, "mf_res", Pos2::new(xs(2), y1), kr, &mut slot.mod_feedback, 0.0_f32, 0.90_f32, 0.45_f32, 0.02_f32, "RESO", "0", "90", |v| format!("{:.0}%", v * 100.0_f32), "Filter-Resonanz").changed();
    changed |= hw_dot_black_knob_at(ui, "mf_base", Pos2::new(xs(3), y1), kr, &mut slot.mod_tone_hz, 60.0_f32, 14000.0_f32, 900.0_f32, 20.0_f32, "BASE", "60", "14k", |v| format!("{v:.0} Hz"), "Cutoff-Basis-Frequenz").changed();
    let mut fm = (slot.mod_filter_mode as usize).min(3);
    if hw_chicken_head_switch_at(ui, "mf_mode", Pos2::new(xs(4), y1), 13.0_f32, &mut fm, &FILTER_MODE_LABELS, 0.78_f32 * PI, 1.44_f32 * PI, accent, "Filter-Modus: LP / HP / BP / Notch").changed() {
        slot.mod_filter_mode = fm as u8;
        changed = true;
    }
    changed |= hw_dot_black_knob_at(ui, "mf_mix", Pos2::new(xs(5), y1), kr, &mut slot.cho_mix, 0.0_f32, 1.0_f32, 0.90_f32, 0.02_f32, "MIX", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "Wet-Mix").changed();

    let mut wi = (slot.mod_wave_idx as usize).min(6);
    if hw_chicken_head_switch_at(ui, "mf_wv", Pos2::new(xs(0), y2), 13.0_f32, &mut wi, &WAVE_LABELS, 0.72_f32 * PI, 1.56_f32 * PI, accent, "7 LFO-Wellenformen").changed() {
        slot.mod_wave_idx = wi as u8;
        changed = true;
    }
    changed |= hw_dot_black_knob_at(ui, "mf_env", Pos2::new(xs(1), y2), kr, &mut slot.mod_env_mod, -100.0_f32, 100.0_f32, 35.0_f32, 2.0_f32, "ENV MOD", "-", "+", |v| format!("{v:+.0}%"), "Auto-Wah Hüllkurve").changed();
    changed |= hw_dot_black_knob_at(ui, "mf_atk", Pos2::new(xs(2), y2), kr, &mut slot.mod_attack_ms, 5.0_f32, 500.0_f32, 20.0_f32, 5.0_f32, "ATTACK", "5", "500", |v| format!("{v:.0} ms"), "Env Attack").changed();
    changed |= hw_dot_black_knob_at(ui, "mf_rel", Pos2::new(xs(3), y2), kr, &mut slot.mod_release_ms, 10.0_f32, 1500.0_f32, 150.0_f32, 10.0_f32, "RELEASE", "10", "1.5s", |v| format!("{v:.0} ms"), "Env Release").changed();
    changed |= hw_dot_black_knob_at(ui, "mf_drv", Pos2::new(xs(4), y2), kr, &mut slot.dyn_extra, 0.0_f32, 1.0_f32, 0.25_f32, 0.02_f32, "DRIVE", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "Analoge Ladder-Sättigung").changed();
    changed |= hw_toggle_switch_at(ui, "mf_4p", Pos2::new(xs(5), y2), &mut slot.mod_4pole, "4-POLE", "2-POLE", false, "Flankensteilheit: 4-Pole (24 dB/oct) vs. 2-Pole (12 dB/oct)").changed();
    changed
}

/// 14) `StereoImager` (Behringer Edison M/S matrix + correlation bar, Manual p. 22).
fn render_edison_imager_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    let tip = fx_overview_tooltip(slot.fx_type);
    let accent = Color32::from_rgb(95, 220, 250);
    let (body, mut changed) = begin_chassis(
        ui, avail_w, 148.0_f32,
        Color32::from_rgb(28, 42, 54), Color32::from_rgb(18, 28, 38), Color32::from_rgb(12, 18, 26),
        Color32::from_rgb(12, 16, 22), accent, "EDISON STEREO IMAGER", "M/S WIDTH, PAN & SIDE SHELF", false,
        &mut slot.fx_active, "edison", in_db, out_db, tip,
    );
    let kr = 14.5_f32;
    let xs = |i: usize| -> f32 { body.left() + (i as f32 + 0.5_f32) * (body.width() / 7.0_f32) };
    let y_k = body.top() + 34.0_f32;

    changed |= hw_dot_black_knob_at(ui, "ed_out", Pos2::new(xs(0), y_k), kr, &mut slot.dyn_output_db, -12.0_f32, 12.0_f32, 0.0_f32, 0.5_f32, "OUT GAIN", "-12", "+12", |v| format!("{v:+.1} dB"), "Ausgangspegel").changed();
    changed |= hw_dot_black_knob_at(ui, "ed_bal", Pos2::new(xs(1), y_k), kr, &mut slot.dyn_knee_or_bias, 0.0_f32, 1.0_f32, 0.5_f32, 0.02_f32, "BALANCE", "L", "R", |v| format!("{:+.0}%", (v - 0.5_f32) * 200.0_f32), "L/R Balance").changed();
    changed |= hw_dot_black_knob_at(ui, "ed_wd", Pos2::new(xs(2), y_k), kr, &mut slot.dyn_extra, 0.0_f32, 1.0_f32, 0.65_f32, 0.02_f32, "WIDTH", "0%", "200%", |v| format!("{:.0}%", v * 200.0_f32), "Stereo-Breite").changed();
    changed |= hw_dot_black_knob_at(ui, "ed_mp", Pos2::new(xs(3), y_k), kr, &mut slot.img_mono_pan, -100.0_f32, 100.0_f32, 0.0_f32, 2.0_f32, "MONO PAN", "L", "R", |v| format!("{v:+.0}%"), "Mid-Panorama").changed();
    changed |= hw_dot_black_knob_at(ui, "ed_sp", Pos2::new(xs(4), y_k), kr, &mut slot.img_stereo_pan, -100.0_f32, 100.0_f32, 0.0_f32, 2.0_f32, "ST PAN", "L", "R", |v| format!("{v:+.0}%"), "Side-Panorama").changed();
    changed |= hw_dot_black_knob_at(ui, "ed_sg", Pos2::new(xs(5), y_k), kr, &mut slot.img_shv_gain, -12.0_f32, 12.0_f32, 0.0_f32, 0.5_f32, "SHV GAIN", "-12", "+12", |v| format!("{v:+.1} dB"), "Side-Shelf Gain").changed();
    changed |= hw_dot_black_knob_at(ui, "ed_sf", Pos2::new(xs(6), y_k), kr, &mut slot.img_shv_freq, 100.0_f32, 10000.0_f32, 1000.0_f32, 50.0_f32, "SHV FREQ", "100", "10k", |v| format!("{v:.0} Hz"), "Side-Shelf Frequenz").changed();

    // Live stereo spread bar
    let bar_r = Rect::from_min_max(
        Pos2::new(body.left() + 18.0_f32, body.bottom() - 26.0_f32),
        Pos2::new(body.right() - 18.0_f32, body.bottom() - 10.0_f32),
    );
    let p = ui.painter();
    p.rect_filled(bar_r, 3.0_f32, Color32::from_rgb(10, 14, 20));
    p.rect_stroke(bar_r, 3.0_f32, Stroke::new(0.9_f32, accent), StrokeKind::Inside);
    let cx = bar_r.center().x;
    let hw = (bar_r.width() * 0.45_f32) * slot.dyn_extra.clamp(0.0_f32, 1.0_f32);
    p.rect_filled(
        Rect::from_min_max(Pos2::new(cx - hw, bar_r.top() + 3.0_f32), Pos2::new(cx + hw, bar_r.bottom() - 3.0_f32)),
        2.0_f32,
        accent,
    );
    changed
}

/// 15) `StereoExciter` (Aphex Aural Exciter silver faceplate, Manual p. 23).
fn render_aphex_exciter_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    avail_w: f32,
) -> bool {
    let tip = fx_overview_tooltip(slot.fx_type);
    let accent = Color32::from_rgb(235, 90, 75);
    let (body, mut changed) = begin_chassis(
        ui, avail_w, 146.0_f32,
        Color32::from_rgb(212, 216, 222), Color32::from_rgb(186, 192, 200), Color32::from_rgb(156, 162, 172),
        Color32::from_rgb(38, 40, 46), accent, "STEREO EXCITER", "APHEX AURAL HARMONIC", true,
        &mut slot.fx_active, "exciter", in_db, out_db, tip,
    );
    let kr = 15.5_f32;
    let xs = |i: usize| -> f32 { body.left() + (i as f32 + 0.5_f32) * (body.width() / 7.0_f32) };
    let cy = body.center().y - 4.0_f32;

    changed |= hw_square_illuminated_button_at(ui, "ex_solo", Pos2::new(xs(0), cy - 4.0_f32), 22.0_f32, &mut slot.exc_solo, Color32::from_rgb(255, 195, 55), "SOLO", "MODE", Color32::from_rgb(24, 28, 34), "Solo Mode: Nur erzeugte Obertöne abhören").changed();
    changed |= hw_dot_black_knob_at(ui, "ex_tune", Pos2::new(xs(1), cy), kr, &mut slot.exc_tune_hz, 1000.0_f32, 10000.0_f32, 3500.0_f32, 100.0_f32, "TUNE", "1k", "10k", |v| format!("{:.1}k", v / 1000.0_f32), "Einsatzfrequenz der Exciter-Stufe").changed();
    changed |= hw_dot_black_knob_at(ui, "ex_peak", Pos2::new(xs(2), cy), kr, &mut slot.exc_peak, 0.0_f32, 100.0_f32, 40.0_f32, 2.0_f32, "PEAK", "0", "100", |v| format!("{v:.0}%"), "Resonanz / Q").changed();
    changed |= hw_dot_black_knob_at(ui, "ex_zf", Pos2::new(xs(3), cy), kr, &mut slot.exc_zero_fill, 0.0_f32, 100.0_f32, 30.0_f32, 2.0_f32, "ZERO FILL", "0", "100", |v| format!("{v:.0}%"), "Transient-Lückenfüllung").changed();
    changed |= hw_dot_black_knob_at(ui, "ex_timb", Pos2::new(xs(4), cy), kr, &mut slot.exc_timbre, -50.0_f32, 50.0_f32, 0.0_f32, 1.0_f32, "TIMBRE", "EVEN", "ODD", |v| format!("{v:+.0}"), "Klangfarbe: Gerade vs. Ungerade Obertöne").changed();
    changed |= hw_dot_black_knob_at(ui, "ex_harm", Pos2::new(xs(5), cy), kr, &mut slot.exc_harmonics, 0.0_f32, 100.0_f32, 45.0_f32, 2.0_f32, "HARMONICS", "0", "100", |v| format!("{v:.0}%"), "Sättigungs-Intensität").changed();
    changed |= hw_dot_black_knob_at(ui, "ex_mix", Pos2::new(xs(6), cy), kr, &mut slot.fx_mix, 0.0_f32, 1.0_f32, 0.75_f32, 0.02_f32, "MIX", "0", "100", |v| format!("{:.0}%", v * 100.0_f32), "Beimischung zum Direktsignal").changed();
    changed
}

/// 16) `DeEsser` (Dual A/B sibilance suppressor with Female/Male selector & GR LEDs).
fn render_dual_deesser_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    gr_db: f32,
    avail_w: f32,
) -> bool {
    let tip = fx_overview_tooltip(slot.fx_type);
    let accent = Color32::from_rgb(105, 225, 185);
    let (body, mut changed) = begin_chassis(
        ui, avail_w, 146.0_f32,
        Color32::from_rgb(36, 42, 56), Color32::from_rgb(24, 28, 38), Color32::from_rgb(16, 18, 26),
        Color32::from_rgb(12, 14, 20), accent, "DUAL DE-ESSER", "INDEPENDENT A / B SIBILANCE CONTROL", false,
        &mut slot.fx_active, "deess", in_db, out_db, tip,
    );
    let mid_x = body.center().x;
    let cy = body.center().y - 4.0_f32;
    let kr = 16.0_f32;
    let half_w = (body.width() - 24.0_f32) * 0.5_f32;
    {
        let p = ui.painter();
        p.line_segment([Pos2::new(mid_x, body.top() + 8.0_f32), Pos2::new(mid_x, body.bottom() - 8.0_f32)], Stroke::new(1.2_f32, Color32::from_rgb(70, 82, 104)));
        p.text(Pos2::new(body.left() + 8.0_f32, body.top() + 8.0_f32), Align2::LEFT_CENTER, "CH A", FontId::monospace(9.5_f32), accent);
        p.text(Pos2::new(mid_x + 18.0_f32, body.top() + 8.0_f32), Align2::LEFT_CENTER, "CH B", FontId::monospace(9.5_f32), accent);
        p.text(
            Pos2::new(body.center().x, body.bottom() - 8.0_f32),
            Align2::CENTER_CENTER,
            format!("SIB GR: -{gr_db:.1} dB"),
            FontId::monospace(8.5_f32),
            Color32::from_rgb(245, 175, 55),
        );
    }

    // Channel A (Left)
    let ax = |i: usize| -> f32 { body.left() + (i as f32 + 0.5_f32) * (half_w / 3.0_f32) };
    changed |= hw_dot_black_knob_at(ui, "de_loa", Pos2::new(ax(0), cy), kr, &mut slot.deess_lo_a, 0.0_f32, 100.0_f32, 35.0_f32, 2.0_f32, "LOW BND", "0", "100", |v| format!("{v:.0}%"), "Stärke / Max Cut A").changed();
    changed |= hw_dot_black_knob_at(ui, "de_hia", Pos2::new(ax(1), cy), kr, &mut slot.deess_hi_a, 0.0_f32, 100.0_f32, 35.0_f32, 2.0_f32, "HIGH BND", "0", "100", |v| format!("{v:.0}%"), "Empfindlichkeit A").changed();
    changed |= hw_toggle_switch_at(ui, "de_ma", Pos2::new(ax(2), cy), &mut slot.deess_male_a, "MALE", "FEMALE", false, "Stimmcharakter A (Male ~4.6k / Female ~6.8k)").changed();

    // Channel B (Right)
    let bx = |i: usize| -> f32 { mid_x + 12.0_f32 + (i as f32 + 0.5_f32) * (half_w / 3.0_f32) };
    changed |= hw_dot_black_knob_at(ui, "de_lob", Pos2::new(bx(0), cy), kr, &mut slot.deess_lo_b, 0.0_f32, 100.0_f32, 35.0_f32, 2.0_f32, "LOW BND", "0", "100", |v| format!("{v:.0}%"), "Stärke / Max Cut B").changed();
    changed |= hw_dot_black_knob_at(ui, "de_hib", Pos2::new(bx(1), cy), kr, &mut slot.deess_hi_b, 0.0_f32, 100.0_f32, 35.0_f32, 2.0_f32, "HIGH BND", "0", "100", |v| format!("{v:.0}%"), "Empfindlichkeit B").changed();
    changed |= hw_toggle_switch_at(ui, "de_mb", Pos2::new(bx(2), cy), &mut slot.deess_male_b, "MALE", "FEMALE", false, "Stimmcharakter B (Male ~4.6k / Female ~6.8k)").changed();
    changed
}
