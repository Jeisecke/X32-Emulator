use std::f32::consts::PI;

use egui::{
    Align2, Color32, ComboBox, FontId, Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Ui,
    UiBuilder, Vec2,
};
use x32_core::{
    EqBand, EqMode, ConsoleState, FxCategory, FxSlot, FxSource, FxType, MeterSnapshot,
    ISO_31_BANDS_HZ,
};
use x32_dsp::{Biquad, SAMPLE_RATE};

use crate::views::fx_faceplates::try_render_bespoke_faceplate;
use crate::views::fx_help::{fx_guide, fx_overview_tooltip, fx_param_tooltip, geq_band_tooltip};
use crate::views::fx_hw_widgets::{
    draw_brushed_metal_plate, draw_jewel_led, draw_phillips_screw, draw_v_gradient,
    draw_vintage_vu_meter, hw_pro_knob, lerp_color,
};
use crate::views::fx_presets::{apply_fx_default, presets_for_fx};
use crate::widgets::{discrete_knob, led_button, rotary_knob_hardware_plain, LedColor};

#[derive(Clone, Copy)]
struct RackTheme {
    chassis_bg: Color32,
    chassis_top: Color32,
    ear_bg: Color32,
    accent: Color32,
    text_primary: Color32,
    text_muted: Color32,
    nameplate: &'static str,
    subtitle: &'static str,
    light_face: bool,
}

fn theme_for_fx(fx_type: FxType) -> RackTheme {
    match fx_type {
        FxType::HallReverb => RackTheme {
            chassis_bg: Color32::from_rgb(20, 32, 52),
            chassis_top: Color32::from_rgb(32, 54, 88),
            ear_bg: Color32::from_rgb(18, 22, 28),
            accent: Color32::from_rgb(80, 190, 250),
            text_primary: Color32::from_rgb(225, 240, 255),
            text_muted: Color32::from_rgb(130, 170, 210),
            nameplate: "HALL REVERB",
            subtitle: "480L AMBIENT SPACE",
            light_face: false,
        },
        FxType::VintageReverb => RackTheme {
            chassis_bg: Color32::from_rgb(24, 30, 38),
            chassis_top: Color32::from_rgb(48, 56, 68),
            ear_bg: Color32::from_rgb(18, 20, 24),
            accent: Color32::from_rgb(245, 175, 50),
            text_primary: Color32::from_rgb(240, 244, 250),
            text_muted: Color32::from_rgb(165, 180, 198),
            nameplate: "VINTAGE REVERB",
            subtitle: "EMT 250 DIGITAL REVERBERATOR",
            light_face: false,
        },
        FxType::PlateReverb => RackTheme {
            chassis_bg: Color32::from_rgb(46, 52, 60),
            chassis_top: Color32::from_rgb(76, 84, 96),
            ear_bg: Color32::from_rgb(22, 25, 30),
            accent: Color32::from_rgb(110, 215, 250),
            text_primary: Color32::from_rgb(240, 245, 250),
            text_muted: Color32::from_rgb(175, 190, 205),
            nameplate: "PLATE REVERB",
            subtitle: "EMT 140 STEEL PLATE",
            light_face: false,
        },
        FxType::VintageRoom => RackTheme {
            chassis_bg: Color32::from_rgb(48, 44, 38),
            chassis_top: Color32::from_rgb(78, 70, 58),
            ear_bg: Color32::from_rgb(24, 22, 18),
            accent: Color32::from_rgb(240, 195, 100),
            text_primary: Color32::from_rgb(248, 240, 225),
            text_muted: Color32::from_rgb(195, 180, 155),
            nameplate: "VINTAGE ROOM",
            subtitle: "QUANTEC QRS ACOUSTIC",
            light_face: false,
        },
        FxType::Ambience => RackTheme {
            chassis_bg: Color32::from_rgb(22, 42, 46),
            chassis_top: Color32::from_rgb(36, 68, 74),
            ear_bg: Color32::from_rgb(16, 22, 24),
            accent: Color32::from_rgb(90, 235, 200),
            text_primary: Color32::from_rgb(225, 250, 245),
            text_muted: Color32::from_rgb(145, 200, 190),
            nameplate: "AMBIENCE",
            subtitle: "EARLY REFLECTION ENGINE",
            light_face: false,
        },
        FxType::GatedReverb => RackTheme {
            chassis_bg: Color32::from_rgb(36, 22, 44),
            chassis_top: Color32::from_rgb(64, 38, 78),
            ear_bg: Color32::from_rgb(20, 16, 24),
            accent: Color32::from_rgb(230, 115, 245),
            text_primary: Color32::from_rgb(248, 232, 255),
            text_muted: Color32::from_rgb(190, 150, 210),
            nameplate: "GATED REVERB",
            subtitle: "80S DRUM GATE ENGINE",
            light_face: false,
        },
        FxType::ReverseReverb => RackTheme {
            chassis_bg: Color32::from_rgb(40, 22, 34),
            chassis_top: Color32::from_rgb(76, 40, 58),
            ear_bg: Color32::from_rgb(18, 12, 16),
            accent: Color32::from_rgb(255, 145, 70),
            text_primary: Color32::from_rgb(255, 240, 232),
            text_muted: Color32::from_rgb(210, 165, 150),
            nameplate: "REVERSE REVERB",
            subtitle: "480L REVERSE ENVELOPE",
            light_face: false,
        },
        FxType::StereoDelay
        | FxType::ThreeTapDelay
        | FxType::ModulationDelay
        | FxType::DelayChamber
        | FxType::ChorusChamber
        | FxType::FlangerChamber
        | FxType::DelayChorus
        | FxType::DelayFlanger => RackTheme {
            chassis_bg: Color32::from_rgb(20, 28, 30),
            chassis_top: Color32::from_rgb(34, 48, 52),
            ear_bg: Color32::from_rgb(14, 18, 20),
            accent: Color32::from_rgb(80, 235, 145),
            text_primary: Color32::from_rgb(225, 250, 235),
            text_muted: Color32::from_rgb(135, 195, 160),
            nameplate: match fx_type {
                FxType::ThreeTapDelay => "3-TAP DELAY",
                FxType::ModulationDelay => "MODULATION DELAY",
                FxType::DelayChamber => "DELAY + CHAMBER",
                FxType::ChorusChamber => "CHORUS + CHAMBER",
                FxType::FlangerChamber => "FLANGER + CHAMBER",
                FxType::DelayChorus => "DELAY + CHORUS",
                FxType::DelayFlanger => "DELAY + FLANGER",
                _ => "STEREO DELAY",
            },
            subtitle: match fx_type {
                FxType::DelayChamber | FxType::ChorusChamber | FxType::FlangerChamber => "PCM 70 DUAL ENGINE + CHAMBER",
                FxType::DelayChorus | FxType::DelayFlanger => "D-TWO PATTERN + MODULATION",
                _ => "PRECISION DIGITAL ECHO",
            },
            light_face: false,
        },
        FxType::VintageChorus => RackTheme {
            chassis_bg: Color32::from_rgb(30, 28, 52),
            chassis_top: Color32::from_rgb(52, 48, 90),
            ear_bg: Color32::from_rgb(18, 18, 28),
            accent: Color32::from_rgb(175, 130, 255),
            text_primary: Color32::from_rgb(238, 234, 255),
            text_muted: Color32::from_rgb(175, 165, 225),
            nameplate: "DIMENSIONAL CHORUS",
            subtitle: "ROLAND SDD-320 BBD",
            light_face: false,
        },
        FxType::StereoFlanger => RackTheme {
            chassis_bg: Color32::from_rgb(26, 40, 48),
            chassis_top: Color32::from_rgb(42, 66, 80),
            ear_bg: Color32::from_rgb(16, 20, 24),
            accent: Color32::from_rgb(85, 220, 245),
            text_primary: Color32::from_rgb(230, 248, 255),
            text_muted: Color32::from_rgb(145, 195, 215),
            nameplate: "STEREO FLANGER",
            subtitle: "JET COMB SWEEP",
            light_face: false,
        },
        FxType::StereoPhaser => RackTheme {
            chassis_bg: Color32::from_rgb(56, 28, 18),
            chassis_top: Color32::from_rgb(94, 46, 28),
            ear_bg: Color32::from_rgb(24, 16, 14),
            accent: Color32::from_rgb(255, 145, 55),
            text_primary: Color32::from_rgb(255, 238, 220),
            text_muted: Color32::from_rgb(220, 170, 135),
            nameplate: "STEREO PHASER",
            subtitle: "4-STAGE OPTICAL ALLPASS",
            light_face: false,
        },
        FxType::TremoloPanner => RackTheme {
            chassis_bg: Color32::from_rgb(44, 34, 22),
            chassis_top: Color32::from_rgb(74, 56, 36),
            ear_bg: Color32::from_rgb(22, 18, 14),
            accent: Color32::from_rgb(250, 210, 75),
            text_primary: Color32::from_rgb(255, 245, 215),
            text_muted: Color32::from_rgb(210, 185, 140),
            nameplate: "TREMOLO / PANNER",
            subtitle: "ANALOG BIAS LFO",
            light_face: false,
        },
        FxType::StereoPitch => RackTheme {
            chassis_bg: Color32::from_rgb(24, 34, 46),
            chassis_top: Color32::from_rgb(40, 58, 80),
            ear_bg: Color32::from_rgb(16, 20, 26),
            accent: Color32::from_rgb(120, 205, 255),
            text_primary: Color32::from_rgb(232, 245, 255),
            text_muted: Color32::from_rgb(150, 188, 220),
            nameplate: "STEREO PITCH",
            subtitle: "EVENTIDE HARMONIZER",
            light_face: false,
        },
        FxType::RotarySpeaker => RackTheme {
            chassis_bg: Color32::from_rgb(48, 28, 18),
            chassis_top: Color32::from_rgb(86, 52, 32),
            ear_bg: Color32::from_rgb(24, 16, 12),
            accent: Color32::from_rgb(245, 180, 75),
            text_primary: Color32::from_rgb(255, 240, 220),
            text_muted: Color32::from_rgb(215, 175, 135),
            nameplate: "ROTARY SPEAKER",
            subtitle: "LESLIE 122 ROTATING CABINET",
            light_face: false,
        },
        FxType::MoodFilter => RackTheme {
            chassis_bg: Color32::from_rgb(30, 22, 42),
            chassis_top: Color32::from_rgb(56, 38, 82),
            ear_bg: Color32::from_rgb(18, 14, 24),
            accent: Color32::from_rgb(235, 115, 250),
            text_primary: Color32::from_rgb(248, 232, 255),
            text_muted: Color32::from_rgb(190, 155, 220),
            nameplate: "MOOD FILTER",
            subtitle: "24DB LADDER VCF + ENV/LFO",
            light_face: false,
        },
        FxType::UltimoComp => RackTheme {
            chassis_bg: Color32::from_rgb(22, 23, 26),
            chassis_top: Color32::from_rgb(165, 170, 178),
            ear_bg: Color32::from_rgb(16, 17, 20),
            accent: Color32::from_rgb(245, 185, 65),
            text_primary: Color32::from_rgb(242, 245, 250),
            text_muted: Color32::from_rgb(170, 176, 186),
            nameplate: "ULTIMO COMPRESSOR",
            subtitle: "UREI 1176LN FET LIMITER",
            light_face: false,
        },
        FxType::LeisureComp => RackTheme {
            chassis_bg: Color32::from_rgb(172, 174, 170),
            chassis_top: Color32::from_rgb(202, 204, 198),
            ear_bg: Color32::from_rgb(48, 52, 56),
            accent: Color32::from_rgb(215, 130, 35),
            text_primary: Color32::from_rgb(24, 28, 32),
            text_muted: Color32::from_rgb(65, 72, 80),
            nameplate: "LEISURE COMPRESSOR",
            subtitle: "TELETRONIX LA-2A LEVELING AMP",
            light_face: true,
        },
        FxType::FairComp => RackTheme {
            chassis_bg: Color32::from_rgb(38, 40, 44),
            chassis_top: Color32::from_rgb(64, 68, 76),
            ear_bg: Color32::from_rgb(20, 22, 25),
            accent: Color32::from_rgb(235, 165, 55),
            text_primary: Color32::from_rgb(244, 240, 228),
            text_muted: Color32::from_rgb(185, 180, 165),
            nameplate: "FAIR COMPRESSOR",
            subtitle: "FAIRCHILD 670 VARI-MU",
            light_face: false,
        },
        FxType::Combinator => RackTheme {
            chassis_bg: Color32::from_rgb(22, 26, 34),
            chassis_top: Color32::from_rgb(38, 48, 64),
            ear_bg: Color32::from_rgb(14, 17, 22),
            accent: Color32::from_rgb(65, 205, 250),
            text_primary: Color32::from_rgb(232, 244, 255),
            text_muted: Color32::from_rgb(145, 180, 210),
            nameplate: "COMBINATOR",
            subtitle: "5-BAND MULTIBAND COMP",
            light_face: false,
        },
        FxType::PrecisionLimiter => RackTheme {
            chassis_bg: Color32::from_rgb(26, 28, 34),
            chassis_top: Color32::from_rgb(46, 52, 62),
            ear_bg: Color32::from_rgb(16, 18, 22),
            accent: Color32::from_rgb(245, 95, 85),
            text_primary: Color32::from_rgb(240, 244, 250),
            text_muted: Color32::from_rgb(175, 185, 198),
            nameplate: "PRECISION LIMITER",
            subtitle: "LOOKAHEAD MASTERING CEILING",
            light_face: false,
        },
        FxType::DeEsser => RackTheme {
            chassis_bg: Color32::from_rgb(32, 34, 44),
            chassis_top: Color32::from_rgb(54, 58, 76),
            ear_bg: Color32::from_rgb(18, 20, 26),
            accent: Color32::from_rgb(120, 225, 185),
            text_primary: Color32::from_rgb(235, 245, 252),
            text_muted: Color32::from_rgb(160, 180, 200),
            nameplate: "DUAL DE-ESSER",
            subtitle: "DYNAMIC SIBILANCE CONTROL",
            light_face: false,
        },
        FxType::DualGeq31 => RackTheme {
            chassis_bg: Color32::from_rgb(26, 30, 36),
            chassis_top: Color32::from_rgb(46, 54, 66),
            ear_bg: Color32::from_rgb(16, 18, 22),
            accent: Color32::from_rgb(85, 195, 250),
            text_primary: Color32::from_rgb(235, 242, 250),
            text_muted: Color32::from_rgb(165, 180, 200),
            nameplate: "DUAL GEQ 31",
            subtitle: "KLARK TEKNIK DN360 1/3 OCT",
            light_face: false,
        },
        FxType::TruEq31 => RackTheme {
            chassis_bg: Color32::from_rgb(22, 34, 40),
            chassis_top: Color32::from_rgb(40, 62, 74),
            ear_bg: Color32::from_rgb(14, 18, 22),
            accent: Color32::from_rgb(80, 230, 195),
            text_primary: Color32::from_rgb(230, 248, 246),
            text_muted: Color32::from_rgb(150, 200, 195),
            nameplate: "TRUEQ 31 DUAL",
            subtitle: "PROPORTIONAL-Q 1/3 OCT + RTA",
            light_face: false,
        },
        FxType::XtecEq1 => RackTheme {
            chassis_bg: Color32::from_rgb(28, 42, 56),
            chassis_top: Color32::from_rgb(56, 82, 108),
            ear_bg: Color32::from_rgb(18, 22, 28),
            accent: Color32::from_rgb(245, 200, 90),
            text_primary: Color32::from_rgb(242, 246, 252),
            text_muted: Color32::from_rgb(175, 195, 218),
            nameplate: "XTEC-EQ1 TUBE EQ",
            subtitle: "PULTEC EQP-1A PASSIVE PROGRAM",
            light_face: false,
        },
        FxType::XtecEq5 => RackTheme {
            chassis_bg: Color32::from_rgb(36, 46, 52),
            chassis_top: Color32::from_rgb(66, 84, 94),
            ear_bg: Color32::from_rgb(18, 22, 25),
            accent: Color32::from_rgb(120, 220, 245),
            text_primary: Color32::from_rgb(240, 248, 252),
            text_muted: Color32::from_rgb(170, 192, 202),
            nameplate: "XTEC-EQ5 MID EQ",
            subtitle: "PULTEC MEQ-5 PASSIVE MIDRANGE",
            light_face: false,
        },
        FxType::WaveDesigner => RackTheme {
            chassis_bg: Color32::from_rgb(24, 34, 40),
            chassis_top: Color32::from_rgb(42, 62, 72),
            ear_bg: Color32::from_rgb(15, 20, 24),
            accent: Color32::from_rgb(80, 235, 165),
            text_primary: Color32::from_rgb(235, 250, 244),
            text_muted: Color32::from_rgb(150, 205, 185),
            nameplate: "WAVE DESIGNER",
            subtitle: "SPL TRANSIENT DESIGNER",
            light_face: false,
        },
        FxType::StereoExciter => RackTheme {
            chassis_bg: Color32::from_rgb(42, 24, 28),
            chassis_top: Color32::from_rgb(76, 40, 48),
            ear_bg: Color32::from_rgb(20, 14, 16),
            accent: Color32::from_rgb(255, 130, 105),
            text_primary: Color32::from_rgb(255, 238, 238),
            text_muted: Color32::from_rgb(215, 165, 170),
            nameplate: "STEREO EXCITER",
            subtitle: "APHEX AURAL HARMONIC",
            light_face: false,
        },
        FxType::StereoEnhancer => RackTheme {
            chassis_bg: Color32::from_rgb(218, 208, 136),
            chassis_top: Color32::from_rgb(236, 228, 158),
            ear_bg: Color32::from_rgb(186, 176, 108),
            accent: Color32::from_rgb(245, 165, 35),
            text_primary: Color32::from_rgb(22, 20, 14),
            text_muted: Color32::from_rgb(78, 72, 46),
            nameplate: "STEREO ENHANCER",
            subtitle: "3-BAND HARMONIC & SPREAD",
            light_face: true,
        },
        FxType::SoundMaxer => RackTheme {
            chassis_bg: Color32::from_rgb(138, 14, 12),
            chassis_top: Color32::from_rgb(198, 202, 208),
            ear_bg: Color32::from_rgb(180, 184, 190),
            accent: Color32::from_rgb(255, 232, 48),
            text_primary: Color32::from_rgb(165, 18, 16),
            text_muted: Color32::from_rgb(245, 215, 210),
            nameplate: "SOUND MAXER",
            subtitle: "BBE SONIC MAXIMIZER",
            light_face: true,
        },
        FxType::GuitarAmp => RackTheme {
            chassis_bg: Color32::from_rgb(48, 50, 54),
            chassis_top: Color32::from_rgb(22, 24, 28),
            ear_bg: Color32::from_rgb(16, 18, 22),
            accent: Color32::from_rgb(65, 240, 75),
            text_primary: Color32::from_rgb(244, 246, 250),
            text_muted: Color32::from_rgb(175, 182, 192),
            nameplate: "GUITAR AMP",
            subtitle: "TUBE AMP + 4x12 CABINET",
            light_face: false,
        },
        FxType::TubeStage => RackTheme {
            chassis_bg: Color32::from_rgb(38, 28, 20),
            chassis_top: Color32::from_rgb(72, 50, 32),
            ear_bg: Color32::from_rgb(20, 16, 12),
            accent: Color32::from_rgb(255, 165, 55),
            text_primary: Color32::from_rgb(255, 240, 220),
            text_muted: Color32::from_rgb(215, 180, 140),
            nameplate: "TUBE / TAPE STAGE",
            subtitle: "VACUUM TRIODE SATURATOR",
            light_face: false,
        },
        FxType::SubOctaver => RackTheme {
            chassis_bg: Color32::from_rgb(44, 18, 22),
            chassis_top: Color32::from_rgb(78, 30, 36),
            ear_bg: Color32::from_rgb(22, 12, 14),
            accent: Color32::from_rgb(255, 85, 95),
            text_primary: Color32::from_rgb(255, 232, 235),
            text_muted: Color32::from_rgb(220, 155, 165),
            nameplate: "SUB OCTAVER",
            subtitle: "SUBHARMONIC SYNTHESIZER",
            light_face: false,
        },
        FxType::StereoImager => RackTheme {
            chassis_bg: Color32::from_rgb(22, 34, 42),
            chassis_top: Color32::from_rgb(38, 60, 74),
            ear_bg: Color32::from_rgb(14, 18, 22),
            accent: Color32::from_rgb(100, 215, 245),
            text_primary: Color32::from_rgb(232, 246, 255),
            text_muted: Color32::from_rgb(155, 195, 215),
            nameplate: "STEREO IMAGER",
            subtitle: "M/S WIDTH & BALANCE MATRIX",
            light_face: false,
        },
        FxType::Bypass => RackTheme {
            chassis_bg: Color32::from_rgb(30, 33, 38),
            chassis_top: Color32::from_rgb(44, 48, 56),
            ear_bg: Color32::from_rgb(18, 20, 24),
            accent: Color32::from_rgb(110, 118, 130),
            text_primary: Color32::from_rgb(180, 188, 200),
            text_muted: Color32::from_rgb(120, 128, 140),
            nameplate: "BYPASS",
            subtitle: "EMPTY 19\" RACK BLANK",
            light_face: false,
        },
    }
}

fn draw_mini_meter_bar(p: &egui::Painter, rect: Rect, db: f32, active_col: Color32) {
    p.rect_filled(rect, 1.5, Color32::from_rgb(12, 16, 22));
    let norm = ((db + 60.0) / 60.0).clamp(0.0, 1.0);
    if norm > 0.01 {
        let fh = rect.height() * norm;
        let fill_col = if db > -3.0 {
            Color32::from_rgb(245, 70, 70)
        } else if db > -12.0 {
            Color32::from_rgb(245, 190, 50)
        } else {
            active_col
        };
        let fill_r = Rect::from_min_max(
            Pos2::new(rect.left() + 0.5, rect.bottom() - fh),
            Pos2::new(rect.right() - 0.5, rect.bottom()),
        );
        p.rect_filled(fill_r, 1.0, fill_col);
    }
}

/// Entry point for TftMainPage::Effects: renders either the 8-slot Visual Rack Overview (`home`), the searchable FX Browser, or the active FX Slot faceplate.
#[allow(clippy::too_many_arguments)]
pub fn render_effects_page(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    active_slot: &mut usize,
    fx_home_view: &mut bool,
    browser_open: &mut bool,
    search_query: &mut String,
    cat_filter: &mut Option<FxCategory>,
    geq_band: &mut usize,
    geq_on_faders_slot: &mut Option<usize>,
    geq_on_faders_ch_b: &mut bool,
    fx_preset_idx: &mut [usize; 8],
    avail_w: f32,
) -> bool {
    if *fx_home_view {
        *browser_open = false;
        render_fx_home_rack(ui, console, meters, active_slot, fx_home_view, avail_w);
        false
    } else if *browser_open {
        render_fx_browser(
            ui,
            console,
            *active_slot,
            browser_open,
            search_query,
            cat_filter,
            fx_preset_idx,
            avail_w,
        )
    } else {
        render_fx_slot_detail(
            ui,
            console,
            meters,
            *active_slot,
            fx_home_view,
            browser_open,
            geq_band,
            geq_on_faders_slot,
            geq_on_faders_ch_b,
            fx_preset_idx,
            avail_w,
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn render_fx_browser(
    ui: &mut Ui,
    console: &mut ConsoleState,
    slot_idx: usize,
    browser_open: &mut bool,
    search_query: &mut String,
    cat_filter: &mut Option<FxCategory>,
    fx_preset_idx: &mut [usize; 8],
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let slot = &mut console.fx_rack.slots[slot_idx];

    ui.horizontal_wrapped(|ui| {
        if ui.button(RichText::new("← Zurück zum Gerät").size(10.0).strong()).clicked() {
            *browser_open = false;
        }
        ui.label(
            RichText::new(format!("EFFEKT-BROWSER — FX{} (40 Effekte + Bypass)", slot_idx + 1))
                .strong()
                .size(10.0)
                .color(Color32::from_rgb(120, 210, 255)),
        );
    });

    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Suche:").size(9.5));
        ui.add(
            egui::TextEdit::singleline(search_query)
                .desired_width((avail_w * 0.42).clamp(110.0, 200.0))
                .hint_text("z.B. vocal, snare, 1176, pultec, feedback..."),
        );
        if ui.selectable_label(cat_filter.is_none(), RichText::new("Alle").size(9.0)).clicked() {
            *cat_filter = None;
        }
        for cat in FxCategory::ALL {
            if ui
                .selectable_label(*cat_filter == Some(cat), RichText::new(cat.tag()).size(9.0))
                .clicked()
            {
                *cat_filter = Some(cat);
            }
        }
    });

    ui.add_space(3.0);
    let q = search_query.trim().to_lowercase();
    let matches: Vec<FxType> = FxType::ALL
        .iter()
        .copied()
        .filter(|&t| {
            if let Some(cf) = *cat_filter {
                if t.category() != cf {
                    return false;
                }
            }
            if q.is_empty() {
                return true;
            }
            let g = fx_guide(t);
            t.label().to_lowercase().contains(&q)
                || g.title.to_lowercase().contains(&q)
                || g.heritage.to_lowercase().contains(&q)
                || g.when_to_use.to_lowercase().contains(&q)
                || g.what_it_does.to_lowercase().contains(&q)
                || g.search_tags.to_lowercase().contains(&q)
        })
        .collect();

    let preview_id = ui.make_persistent_id(("fx_browser_preview", slot_idx));
    let mut preview_fx = ui.data_mut(|d| d.get_temp::<FxType>(preview_id).unwrap_or(slot.fx_type));
    if !matches.contains(&preview_fx) {
        if let Some(&first) = matches.first() {
            preview_fx = first;
        }
    }

    let left_w = (avail_w * 0.39).clamp(135.0, 210.0);
    let right_w = (avail_w - left_w - 10.0).max(150.0);

    ui.horizontal_top(|ui| {
        // Left: searchable list
        ui.vertical(|ui| {
            ui.set_min_width(left_w);
            ui.set_max_width(left_w);
            egui::ScrollArea::vertical()
                .id_salt("fx_browser_list_scroll")
                .max_height(145.0)
                .show(ui, |ui| {
                    if matches.is_empty() {
                        ui.label(RichText::new("Kein Effekt passt zur Suche.").size(9.5).color(Color32::GRAY));
                    }
                    for &t in &matches {
                        let is_loaded = slot.fx_type == t;
                        let is_prev = preview_fx == t;
                        let lbl = format!(
                            "[{}] {}{}",
                            t.category().tag(),
                            fx_guide(t).title,
                            if is_loaded { " ✓" } else { "" }
                        );
                        let resp = ui.selectable_label(is_prev, RichText::new(lbl).size(9.5));
                        if resp.hovered() || resp.clicked() {
                            preview_fx = t;
                            ui.data_mut(|d| d.insert_temp(preview_id, preview_fx));
                        }
                        if resp.double_clicked() {
                            slot.fx_type = t;
                            slot.insert_mode = if slot_idx >= 4 { true } else { !t.is_send_effect() };
                            apply_fx_default(slot);
                            fx_preset_idx[slot_idx] = 0;
                            *browser_open = false;
                            changed = true;
                        }
                    }
                });
        });

        // Right: thorough explanation card for the hovered/selected FX
        ui.vertical(|ui| {
            ui.set_min_width(right_w);
            ui.set_max_width(right_w);
            let g = fx_guide(preview_fx);
            let theme = theme_for_fx(preview_fx);
            egui::Frame::NONE
                .fill(Color32::from_rgb(12, 20, 32))
                .stroke(Stroke::new(1.0_f32, theme.accent))
                .corner_radius(4.0)
                .inner_margin(egui::Margin::same(6))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(g.title).strong().size(11.0).color(theme.accent));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .button(
                                    RichText::new(format!("In FX{} laden", slot_idx + 1))
                                        .strong()
                                        .size(9.5)
                                        .color(Color32::from_rgb(120, 240, 165)),
                                )
                                .clicked()
                            {
                                slot.fx_type = preview_fx;
                                slot.insert_mode = if slot_idx >= 4 {
                                    true
                                } else {
                                    !preview_fx.is_send_effect()
                                };
                                apply_fx_default(slot);
                                fx_preset_idx[slot_idx] = 0;
                                *browser_open = false;
                                changed = true;
                            }
                        });
                    });
                    ui.label(RichText::new(format!("{} • {}", g.heritage, g.routing_hint)).size(8.5).color(Color32::from_rgb(145, 180, 215)));
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .id_salt("fx_browser_desc_scroll")
                        .max_height(102.0)
                        .show(ui, |ui| {
                            ui.label(RichText::new("Was macht der Effekt?").strong().size(9.0).color(Color32::from_rgb(235, 242, 250)));
                            ui.label(RichText::new(g.what_it_does).size(9.0).color(Color32::from_rgb(200, 212, 226)));
                            ui.add_space(3.0);
                            ui.label(RichText::new("Wann & wofür benutzen?").strong().size(9.0).color(Color32::from_rgb(245, 195, 85)));
                            ui.label(RichText::new(g.when_to_use).size(9.0).color(Color32::from_rgb(200, 212, 226)));
                            ui.add_space(3.0);
                            ui.label(RichText::new("Praxis-Startwerte:").strong().size(9.0).color(Color32::from_rgb(110, 225, 160)));
                            ui.label(RichText::new(g.quick_start).monospace().size(8.5).color(Color32::from_rgb(180, 235, 200)));
                            ui.add_space(3.0);
                            ui.label(RichText::new("Profi-Tipp:").strong().size(9.0).color(Color32::from_rgb(130, 200, 255)));
                            ui.label(RichText::new(g.pro_tip).size(9.0).color(Color32::from_rgb(195, 215, 238)));
                        });
                });
        });
    });

    changed
}

fn render_fx_home_rack(
    ui: &mut Ui,
    console: &ConsoleState,
    meters: &MeterSnapshot,
    active_slot: &mut usize,
    fx_home_view: &mut bool,
    avail_w: f32,
) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("19\" EFFECTS RACK (FX 1-4 Send/Insert • FX 5-8 Insert)")
                .strong()
                .size(10.5)
                .color(Color32::from_rgb(155, 210, 250)),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new("Klick auf Rack-Slot = Detail-Ansicht")
                    .size(9.0)
                    .color(Color32::from_rgb(150, 170, 190)),
            );
        });
    });
    ui.add_space(3.0);

    let col_gap = 6.0;
    let card_w = ((avail_w - col_gap) * 0.5).max(160.0);
    let card_h = 52.0;

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = col_gap;
        for col in 0..2 {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                for row in 0..4 {
                    let i = col * 4 + row;
                    let slot = &console.fx_rack.slots[i];
                    let theme = theme_for_fx(slot.fx_type);
                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::new(card_w, card_h), Sense::click());

                    if ui.is_rect_visible(rect) {
                        let p = ui.painter();
                        let selected_border = if *active_slot == i || resp.hovered() {
                            Stroke::new(1.5_f32, theme.accent)
                        } else {
                            Stroke::new(1.0_f32, Color32::from_rgb(45, 55, 70))
                        };

                        // Brushed metal chassis & 3D rack ears
                        let top_c = lerp_color(theme.chassis_bg, Color32::WHITE, 0.08_f32);
                        let bot_c = lerp_color(theme.chassis_bg, Color32::BLACK, 0.16_f32);
                        draw_brushed_metal_plate(
                            p,
                            rect,
                            top_c,
                            theme.chassis_bg,
                            bot_c,
                            7,
                            slot.fx_type == FxType::LeisureComp,
                        );
                        let ear_l = Rect::from_min_max(
                            rect.min,
                            Pos2::new(rect.left() + 10.0_f32, rect.bottom()),
                        );
                        let ear_r = Rect::from_min_max(
                            Pos2::new(rect.right() - 10.0_f32, rect.top()),
                            rect.max,
                        );
                        p.rect_filled(ear_l, 2.0_f32, theme.ear_bg);
                        p.rect_filled(ear_r, 2.0_f32, theme.ear_bg);
                        let dark_screws = matches!(slot.fx_type, FxType::LeisureComp | FxType::SoundMaxer);
                        draw_phillips_screw(p, Pos2::new(ear_l.center().x, rect.top() + 9.0_f32), 2.8_f32, dark_screws);
                        draw_phillips_screw(p, Pos2::new(ear_l.center().x, rect.bottom() - 9.0_f32), 2.8_f32, dark_screws);
                        draw_phillips_screw(p, Pos2::new(ear_r.center().x, rect.top() + 9.0_f32), 2.8_f32, dark_screws);
                        draw_phillips_screw(p, Pos2::new(ear_r.center().x, rect.bottom() - 9.0_f32), 2.8_f32, dark_screws);

                        // Top accent trim
                        let top_bar = Rect::from_min_max(
                            Pos2::new(rect.left() + 10.0_f32, rect.top()),
                            Pos2::new(rect.right() - 10.0_f32, rect.top() + 13.0_f32),
                        );
                        draw_v_gradient(
                            p,
                            top_bar,
                            lerp_color(theme.chassis_top, Color32::WHITE, 0.12_f32),
                            theme.chassis_top,
                            lerp_color(theme.chassis_top, Color32::BLACK, 0.14_f32),
                            0.0_f32,
                        );
                        p.rect_stroke(rect, 3.0_f32, selected_border, StrokeKind::Inside);

                        // Slot badge & unit name
                        let title_col = if theme.light_face {
                            Color32::from_rgb(20, 24, 30)
                        } else {
                            Color32::from_rgb(245, 248, 255)
                        };
                        p.text(
                            Pos2::new(rect.left() + 15.0, rect.top() + 6.5),
                            Align2::LEFT_CENTER,
                            format!("FX{}", i + 1),
                            FontId::monospace(9.0),
                            theme.accent,
                        );
                        p.text(
                            Pos2::new(rect.left() + 38.0, rect.top() + 6.5),
                            Align2::LEFT_CENTER,
                            theme.nameplate,
                            FontId::proportional(9.0),
                            title_col,
                        );

                        // Routing badge on lower left (shows real Insert patch targets or Send Bus)
                        let route_str = if slot.fx_type == FxType::Bypass {
                            "BYPASS".to_string()
                        } else if slot.insert_mode {
                            let pl = console.insert_patch_label(i, x32_core::InsertSide::LeftA);
                            let pr = console.insert_patch_label(i, x32_core::InsertSide::RightB);
                            match (pl, pr) {
                                (Some(a), Some(b)) if a == b => format!("INS {a}"),
                                (Some(a), Some(b)) => format!("{a}/{b}"),
                                (Some(a), None) => format!("L:{a}"),
                                (None, Some(b)) => format!("R:{b}"),
                                (None, None) => "INSERT".to_string(),
                            }
                        } else if let FxSource::MixBus(b) = slot.source_left {
                            format!("BUS {}", b + 1)
                        } else {
                            "SEND".to_string()
                        };
                        let badge_r = Rect::from_min_max(
                            Pos2::new(rect.left() + 15.0, rect.top() + 19.0),
                            Pos2::new(rect.left() + 66.0, rect.bottom() - 7.0),
                        );
                        p.rect_filled(badge_r, 2.0, Color32::from_rgba_unmultiplied(12, 16, 22, 180));
                        p.text(
                            badge_r.center(),
                            Align2::CENTER_CENTER,
                            route_str,
                            FontId::monospace(8.5),
                            theme.accent,
                        );

                        // Miniature emblem in the middle
                        let emb_left = rect.left() + 72.0;
                        let emb_right = rect.right() - 38.0;
                        if emb_right > emb_left + 16.0 {
                            let emb_r = Rect::from_min_max(
                                Pos2::new(emb_left, rect.top() + 17.0),
                                Pos2::new(emb_right, rect.bottom() - 6.0),
                            );
                            draw_mini_emblem(p, emb_r, slot, meters.fx_gr_db[i], &meters.fx_band_gr_db[i], theme);
                        }

                        // Compact live IN / OUT LED meters on the right
                        let m_base_x = rect.right() - 32.0;
                        let m_top = rect.top() + 16.0;
                        let m_bot = rect.bottom() - 5.0;
                        let in_avg = meters.fx_in_db[i][0].max(meters.fx_in_db[i][1]);
                        let out_avg = meters.fx_out_db[i][0].max(meters.fx_out_db[i][1]);
                        draw_mini_meter_bar(
                            p,
                            Rect::from_min_max(Pos2::new(m_base_x, m_top), Pos2::new(m_base_x + 5.0, m_bot)),
                            in_avg,
                            Color32::from_rgb(80, 220, 125),
                        );
                        draw_mini_meter_bar(
                            p,
                            Rect::from_min_max(Pos2::new(m_base_x + 7.0, m_top), Pos2::new(m_base_x + 12.0, m_bot)),
                            out_avg,
                            Color32::from_rgb(80, 195, 250),
                        );
                        // GR amber LED dot
                        if meters.fx_gr_db[i] > 0.3 {
                            p.circle_filled(
                                Pos2::new(m_base_x + 17.0, (m_top + m_bot) * 0.5),
                                3.0,
                                Color32::from_rgb(255, 165, 45),
                            );
                        }
                    }

                    if resp.clicked() {
                        *active_slot = i;
                        *fx_home_view = false;
                    }
                    resp.on_hover_text(fx_overview_tooltip(slot.fx_type));
                }
            });
        }
    });
}

fn draw_mini_emblem(
    p: &egui::Painter,
    rect: Rect,
    slot: &FxSlot,
    gr_db: f32,
    band_gr: &[f32; 5],
    theme: RackTheme,
) {
    // Bespoke miniature emblems for iconic hardware units
    if slot.fx_type == FxType::SoundMaxer {
        p.rect_filled(rect, 4.0_f32, Color32::from_rgb(138, 12, 10));
        p.rect_stroke(rect, 4.0_f32, Stroke::new(1.0_f32, Color32::from_rgb(72, 8, 8)), StrokeKind::Inside);
        let step = rect.width() / 7.0_f32;
        for k in 0..6 {
            let cx = rect.left() + (k as f32 + 1.0_f32) * step;
            let cy = rect.center().y;
            if k == 0 || k == 3 {
                p.circle_filled(Pos2::new(cx - step * 0.48_f32, cy - 4.0_f32), 2.0_f32, Color32::from_rgb(255, 238, 40));
            }
            p.circle_filled(Pos2::new(cx, cy), 4.5_f32, Color32::from_rgb(185, 190, 198));
            p.circle_stroke(Pos2::new(cx, cy), 4.5_f32, Stroke::new(0.8_f32, Color32::from_rgb(24, 26, 30)));
        }
        return;
    }
    if slot.fx_type == FxType::StereoEnhancer {
        p.rect_filled(rect, 2.0_f32, Color32::from_rgb(232, 224, 152));
        let step = rect.width() / 9.0_f32;
        for k in 0..8 {
            let cx = rect.left() + (k as f32 + 1.0_f32) * step;
            p.circle_filled(Pos2::new(cx, rect.center().y), 3.6_f32, Color32::from_rgb(24, 24, 28));
        }
        return;
    }
    if slot.fx_type == FxType::GuitarAmp {
        p.rect_filled(rect, 2.0_f32, Color32::from_rgb(54, 56, 60));
        p.rect_stroke(rect, 2.0_f32, Stroke::new(1.0_f32, Color32::from_rgb(225, 228, 232)), StrokeKind::Inside);
        let step = (rect.width() - 16.0_f32) / 8.0_f32;
        for k in 0..8 {
            let cx = rect.left() + 6.0_f32 + (k as f32 + 0.5_f32) * step;
            p.circle_filled(Pos2::new(cx, rect.center().y), 3.2_f32, Color32::from_rgb(20, 22, 26));
        }
        p.circle_filled(
            Pos2::new(rect.right() - 7.0_f32, rect.center().y),
            3.2_f32,
            if slot.amp_cabinet { Color32::from_rgb(65, 245, 70) } else { Color32::from_rgb(38, 60, 40) },
        );
        return;
    }
    if slot.fx_type == FxType::LeisureComp {
        p.rect_filled(rect, 2.0_f32, Color32::from_rgb(176, 180, 184));
        // Mini LA-2A red stripe + central yellow VU + two Bakelite knobs
        p.line_segment(
            [Pos2::new(rect.left() + 4.0_f32, rect.top() + 6.0_f32), Pos2::new(rect.left() + 20.0_f32, rect.top() + 6.0_f32)],
            Stroke::new(2.0_f32, Color32::from_rgb(198, 22, 20)),
        );
        let vu = Rect::from_center_size(rect.center(), Vec2::new((rect.width() * 0.34_f32).clamp(22.0_f32, 38.0_f32), rect.height() - 5.0_f32));
        p.rect_filled(vu, 1.5_f32, Color32::from_rgb(16, 18, 20));
        let face = vu.shrink(2.0_f32);
        p.rect_filled(face, 1.0_f32, Color32::from_rgb(244, 212, 92));
        let pivot = Pos2::new(face.center().x, face.bottom());
        let norm = (gr_db / 20.0_f32).clamp(0.0_f32, 1.0_f32);
        let ang = -0.35_f32 * PI - norm * (0.30_f32 * PI);
        p.line_segment(
            [pivot, pivot + Vec2::new(ang.cos(), ang.sin()) * (face.height() * 0.9_f32)],
            Stroke::new(1.3_f32, Color32::from_rgb(20, 20, 22)),
        );
        p.circle_filled(Pos2::new(rect.left() + rect.width() * 0.18_f32, rect.center().y + 3.0_f32), 5.0_f32, Color32::from_rgb(24, 26, 30));
        p.circle_filled(Pos2::new(rect.right() - rect.width() * 0.18_f32, rect.center().y + 3.0_f32), 5.0_f32, Color32::from_rgb(24, 26, 30));
        return;
    }

    p.rect_filled(rect, 2.0, Color32::from_rgba_unmultiplied(10, 14, 20, 165));
    match slot.fx_type.category() {
        FxCategory::Dynamics => {
            if slot.fx_type == FxType::Combinator {
                let bw = (rect.width() - 8.0) / 5.0;
                for (b, &gr) in band_gr.iter().enumerate() {
                    let h = ((gr / 18.0).clamp(0.05, 1.0)) * (rect.height() - 6.0);
                    let r = Rect::from_min_max(
                        Pos2::new(rect.left() + 4.0 + b as f32 * bw, rect.top() + 3.0),
                        Pos2::new(rect.left() + 4.0 + (b + 1) as f32 * bw - 2.0, rect.top() + 3.0 + h),
                    );
                    p.rect_filled(r, 1.0, theme.accent);
                }
            } else {
                // Mini VU window
                let vu_r = rect.shrink2(Vec2::new(6.0, 3.0));
                p.rect_filled(vu_r, 2.0, Color32::from_rgb(245, 224, 175));
                let pivot = Pos2::new(vu_r.center().x, vu_r.bottom() - 1.0);
                let norm = (gr_db / 20.0).clamp(0.0, 1.0);
                let ang = -0.35 * PI - norm * (0.30 * PI);
                let tip = pivot + Vec2::new(ang.cos(), ang.sin()) * (vu_r.height() * 0.85);
                p.line_segment([pivot, tip], Stroke::new(1.5_f32, Color32::from_rgb(25, 25, 25)));
            }
        }
        FxCategory::Reverb => {
            let mut pts = Vec::with_capacity(14);
            let pre_frac = (slot.rev_pre_delay_ms / 250.0).clamp(0.05, 0.25);
            let dec_scale = (slot.rev_decay_s / 5.0).clamp(0.2, 1.0);
            for i in 0..14 {
                let t = i as f32 / 13.0;
                let amp = if t < pre_frac {
                    0.0
                } else {
                    let dt = (t - pre_frac) / (1.0 - pre_frac);
                    (-dt * (3.5 - dec_scale * 2.2)).exp()
                };
                pts.push(Pos2::new(
                    rect.left() + 3.0 + t * (rect.width() - 6.0),
                    rect.bottom() - 3.0 - amp * (rect.height() - 6.0),
                ));
            }
            p.add(Shape::line(pts, Stroke::new(1.5_f32, theme.accent)));
        }
        FxCategory::Delay => {
            for k in 0..5 {
                let x = rect.left() + 6.0 + k as f32 * ((rect.width() - 12.0) / 5.0);
                let h = (rect.height() - 6.0) * (slot.dly_feedback.max(0.25)).powi(k as i32);
                p.line_segment(
                    [Pos2::new(x, rect.bottom() - 3.0), Pos2::new(x, rect.bottom() - 3.0 - h)],
                    Stroke::new(2.0_f32, theme.accent),
                );
            }
        }
        FxCategory::Modulation => {
            let mut pts = Vec::with_capacity(16);
            for i in 0..16 {
                let t = i as f32 / 15.0;
                let y = rect.center().y + (t * 2.0 * PI).sin() * (rect.height() * 0.32);
                pts.push(Pos2::new(rect.left() + 3.0 + t * (rect.width() - 6.0), y));
            }
            p.add(Shape::line(pts, Stroke::new(1.5_f32, theme.accent)));
        }
        FxCategory::EqEnhancer => {
            if matches!(slot.fx_type, FxType::DualGeq31 | FxType::TruEq31) {
                let mut pts = Vec::with_capacity(12);
                for i in 0..12 {
                    let t = i as f32 / 11.0;
                    let g = slot.geq_left[(i * 2).min(30)] / 15.0;
                    pts.push(Pos2::new(
                        rect.left() + 3.0 + t * (rect.width() - 6.0),
                        rect.center().y - g * (rect.height() * 0.38),
                    ));
                }
                p.add(Shape::line(pts, Stroke::new(1.5_f32, theme.accent)));
            } else {
                let mut pts = Vec::with_capacity(12);
                for i in 0..12 {
                    let t = i as f32 / 11.0;
                    let amp = rect.center().y - (t * PI).sin() * (rect.height() * 0.3);
                    pts.push(Pos2::new(rect.left() + 3.0 + t * (rect.width() - 6.0), amp));
                }
                p.add(Shape::line(pts, Stroke::new(1.5_f32, theme.accent)));
            }
        }
        FxCategory::Utility => {
            p.text(
                rect.center(),
                Align2::CENTER_CENTER,
                "—",
                FontId::monospace(10.0),
                Color32::GRAY,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_fx_slot_detail(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    slot_idx: usize,
    fx_home_view: &mut bool,
    browser_open: &mut bool,
    geq_band: &mut usize,
    geq_on_faders_slot: &mut Option<usize>,
    geq_on_faders_ch_b: &mut bool,
    fx_preset_idx: &mut [usize; 8],
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let slot = &mut console.fx_rack.slots[slot_idx];

    // Header bar: Back to Rack, FX slot badge, Quick Combo + Searchable FX Browser, Presets + Reset, Insert/Send + Source Bus
    ui.horizontal_wrapped(|ui| {
        if ui
            .button(RichText::new("← Rack").size(10.0).strong())
            .clicked()
        {
            *fx_home_view = true;
        }
        ui.label(
            RichText::new(format!("FX{}", slot_idx + 1))
                .monospace()
                .strong()
                .color(Color32::from_rgb(95, 200, 255)),
        );

        let cur_label = format!("[{}] {}", slot.fx_type.category().tag(), slot.fx_type.label());
        ComboBox::from_id_salt("fx_type_combo")
            .selected_text(cur_label)
            .width((avail_w * 0.27).clamp(112.0, 175.0))
            .show_ui(ui, |ui| {
                for cat in FxCategory::ALL {
                    ui.label(
                        RichText::new(format!("── {} ──", cat.label()))
                            .size(9.5)
                            .strong()
                            .color(Color32::from_rgb(120, 195, 250)),
                    );
                    for &t in &FxType::ALL {
                        if t.category() == cat {
                            let r = ui.selectable_value(&mut slot.fx_type, t, t.label());
                            if r.changed() {
                                slot.insert_mode = if slot_idx >= 4 { true } else { !t.is_send_effect() };
                                apply_fx_default(slot);
                                fx_preset_idx[slot_idx] = 0;
                                changed = true;
                            }
                            r.on_hover_text(fx_overview_tooltip(t));
                        }
                    }
                }
            })
            .response
            .on_hover_text(fx_overview_tooltip(slot.fx_type));

        let presets = presets_for_fx(slot.fx_type);
        let cur_p_idx = fx_preset_idx[slot_idx].min(presets.len().saturating_sub(1));
        ComboBox::from_id_salt(("fx_preset_combo", slot_idx))
            .selected_text(presets[cur_p_idx].name)
            .width((avail_w * 0.20).clamp(84.0, 130.0))
            .show_ui(ui, |ui| {
                for (p_idx, preset) in presets.iter().enumerate() {
                    let r = ui.selectable_label(cur_p_idx == p_idx, preset.name);
                    if r.clicked() {
                        (preset.apply)(slot);
                        fx_preset_idx[slot_idx] = p_idx;
                        changed = true;
                    }
                    r.on_hover_text(preset.hint);
                }
            })
            .response
            .on_hover_text("Werksvorgaben / Standard-Einstellungen für dieses Gerät laden");

        if ui
            .button(RichText::new("↺").size(10.5))
            .on_hover_text("Auf Standard (Init)-Einstellung zurücksetzen")
            .clicked()
        {
            apply_fx_default(slot);
            fx_preset_idx[slot_idx] = 0;
            changed = true;
        }

        if ui
            .button(
                RichText::new("🔍 Info")
                    .size(9.5)
                    .color(Color32::from_rgb(140, 220, 255)),
            )
            .on_hover_text("Öffnet den durchsuchbaren Effekt-Browser mit ausführlichen Erklärungen zu allen 32 Effekten")
            .clicked()
        {
            *browser_open = true;
        }

        ui.add(
            egui::Label::new(
                RichText::new(" ? ")
                    .monospace()
                    .strong()
                    .size(10.0)
                    .color(Color32::from_rgb(140, 220, 255))
                    .background_color(Color32::from_rgb(24, 44, 68)),
            )
            .sense(Sense::hover()),
        )
        .on_hover_text(fx_overview_tooltip(slot.fx_type));

        if slot_idx < 4 {
            let mode_lbl = if slot.insert_mode { "INSERT" } else { "SEND/RTN" };
            let mode_resp = led_button(
                ui,
                mode_lbl,
                !slot.insert_mode,
                LedColor::Cyan,
                Vec2::new(64.0, 20.0),
                false,
            );
            if mode_resp.clicked() {
                slot.insert_mode = !slot.insert_mode;
                changed = true;
            }
            mode_resp.on_hover_text(fx_param_tooltip(slot.fx_type, "MODE_SEND_INSERT"));
            if !slot.insert_mode {
                let cur_bus = match slot.source_left {
                    FxSource::MixBus(b) => format!("Bus {}", b + 1),
                    FxSource::Insert => "Insert".to_string(),
                };
                ComboBox::from_id_salt("fx_bus_src_combo")
                    .selected_text(cur_bus)
                    .width(72.0)
                    .show_ui(ui, |ui| {
                        for b in 0..16 {
                            let lbl = format!("Bus {}", b + 1);
                            if ui
                                .selectable_value(&mut slot.source_left, FxSource::MixBus(b), lbl)
                                .changed()
                            {
                                slot.source_right = FxSource::MixBus(b);
                                changed = true;
                            }
                        }
                    })
                    .response
                    .on_hover_text(fx_param_tooltip(slot.fx_type, "BUS_SOURCE"));
            }
        } else {
            slot.insert_mode = true;
            ui.add(
                egui::Label::new(
                    RichText::new("INSERT ONLY")
                        .monospace()
                        .size(9.5)
                        .color(Color32::from_rgb(245, 180, 65)),
                )
                .sense(Sense::hover()),
            )
            .on_hover_text(fx_param_tooltip(slot.fx_type, "MODE_SEND_INSERT"));
        }
    });

    ui.add_space(4.0);

    let theme = theme_for_fx(slot.fx_type);
    let in_db = meters.fx_in_db[slot_idx];
    let out_db = meters.fx_out_db[slot_idx];
    let gr_db = meters.fx_gr_db[slot_idx];
    let band_gr = meters.fx_band_gr_db[slot_idx];
    let show_gr = slot.fx_type.category() == FxCategory::Dynamics;

    let overview_tip = fx_overview_tooltip(slot.fx_type);
    if let Some(bespoke_changed) = try_render_bespoke_faceplate(ui, slot, in_db, out_db, gr_db, band_gr, avail_w) {
        return changed || bespoke_changed;
    }

    let mut fx_active = slot.fx_active;
    let power_toggled = draw_rack_chassis(
        ui,
        avail_w,
        theme,
        &overview_tip,
        &mut fx_active,
        in_db,
        out_db,
        gr_db,
        show_gr,
        |ui, inner_w| {
            match slot.fx_type {
                FxType::HallReverb
                | FxType::VintageReverb
                | FxType::PlateReverb
                | FxType::VintageRoom
                | FxType::Ambience
                | FxType::GatedReverb
                | FxType::ReverseReverb => {
                    changed |= render_reverb_faceplate(ui, slot, in_db, out_db, theme, inner_w);
                }
                FxType::StereoDelay
                | FxType::ThreeTapDelay
                | FxType::ModulationDelay
                | FxType::DelayChamber
                | FxType::ChorusChamber
                | FxType::FlangerChamber
                | FxType::DelayChorus
                | FxType::DelayFlanger => {
                    changed |= render_delay_faceplate(ui, slot, in_db, out_db, theme, inner_w);
                }
                FxType::VintageChorus
                | FxType::StereoFlanger
                | FxType::StereoPhaser
                | FxType::TremoloPanner
                | FxType::StereoPitch
                | FxType::RotarySpeaker
                | FxType::MoodFilter => {
                    changed |= render_mod_faceplate(ui, slot, in_db, theme, inner_w);
                }
                FxType::UltimoComp
                | FxType::LeisureComp
                | FxType::FairComp
                | FxType::Combinator
                | FxType::PrecisionLimiter
                | FxType::DeEsser => {
                    changed |= render_dynamics_faceplate(ui, slot, in_db, out_db, gr_db, &band_gr, theme, inner_w);
                }
                FxType::DualGeq31 | FxType::TruEq31 => {
                    changed |= render_geq_faceplate(ui, slot, meters, geq_band, geq_on_faders_slot, geq_on_faders_ch_b, theme, inner_w);
                }
                FxType::XtecEq1 | FxType::XtecEq5 => {
                    changed |= render_xtec_faceplate(ui, slot, theme, inner_w);
                }
                FxType::WaveDesigner
                | FxType::StereoExciter
                | FxType::StereoEnhancer
                | FxType::SoundMaxer
                | FxType::GuitarAmp
                | FxType::TubeStage
                | FxType::SubOctaver
                | FxType::StereoImager => {
                    changed |= render_enhancer_faceplate(ui, slot, in_db, out_db, theme, inner_w);
                }
                FxType::Bypass => {
                    ui.vertical_centered(|ui| {
                        ui.add_space(18.0);
                        ui.label(
                            RichText::new("Slot steht auf BYPASS — Klicke oben auf '🔍 Info' für alle 40 X32-Effektgeräte.")
                                .size(11.0)
                                .color(theme.text_muted),
                        );
                        ui.add_space(18.0);
                    });
                }
            }
        },
    );
    if power_toggled {
        slot.fx_active = fx_active;
        changed = true;
    }

    changed
}

#[allow(clippy::too_many_arguments)]
fn draw_rack_chassis(
    ui: &mut Ui,
    avail_w: f32,
    theme: RackTheme,
    overview_tip: &str,
    fx_active: &mut bool,
    in_db: [f32; 2],
    out_db: [f32; 2],
    gr_db: f32,
    show_gr: bool,
    body_fn: impl FnOnce(&mut Ui, f32),
) -> bool {
    let mut power_toggled = false;
    let w = avail_w.max(240.0_f32);
    let ear_w = 16.0_f32;
    let meter_col_w = 34.0_f32;
    let header_h = 24.0_f32;
    let inner_w = (w - ear_w * 2.0_f32 - meter_col_w - 14.0_f32).max(160.0_f32);

    let frame = egui::Frame::NONE
        .fill(theme.chassis_bg)
        .stroke(Stroke::new(1.5_f32, Color32::from_rgb(14, 16, 20)))
        .corner_radius(4.0_f32)
        .inner_margin(egui::Margin::symmetric(0, 0));

    let resp = frame.show(ui, |ui| {
        ui.set_min_width(w);
        ui.set_max_width(w);

        // Top brushed metallic nameplate band with clickable jewel power/active LED
        let (hdr_rect, hdr_resp) = ui.allocate_exact_size(Vec2::new(w, header_h), Sense::hover());
        let p = ui.painter();
        let top_band = Rect::from_min_max(
            Pos2::new(hdr_rect.left() + ear_w, hdr_rect.top()),
            Pos2::new(hdr_rect.right() - ear_w, hdr_rect.bottom()),
        );
        draw_brushed_metal_plate(
            p,
            top_band,
            lerp_color(theme.chassis_top, Color32::WHITE, 0.10_f32),
            theme.chassis_top,
            lerp_color(theme.chassis_top, Color32::BLACK, 0.16_f32),
            8,
            false,
        );

        // Interactive glowing jewel power/active indicator
        let led_center = Pos2::new(hdr_rect.left() + ear_w + 13.0_f32, hdr_rect.center().y);
        let led_hit = Rect::from_center_size(led_center, Vec2::splat(16.0_f32));
        let led_resp = ui.interact(led_hit, ui.make_persistent_id(("fx_power_led", theme.nameplate)), Sense::click());
        if led_resp.clicked() {
            *fx_active = !*fx_active;
            power_toggled = true;
        }
        draw_jewel_led(ui.painter(), led_center, 4.0_f32, theme.accent, *fx_active);
        led_resp.on_hover_text(if *fx_active {
            "Effekt AKTIV — Klick für Hardware-Bypass"
        } else {
            "Effekt im BYPASS — Klick zum Einschalten"
        });

        let p = ui.painter();
        p.text(
            Pos2::new(hdr_rect.left() + ear_w + 25.0_f32, hdr_rect.center().y),
            Align2::LEFT_CENTER,
            theme.nameplate,
            FontId::proportional(11.5_f32),
            theme.text_primary,
        );
        p.text(
            Pos2::new(hdr_rect.right() - ear_w - 10.0_f32, hdr_rect.center().y),
            Align2::RIGHT_CENTER,
            theme.subtitle,
            FontId::monospace(8.5_f32),
            theme.text_muted,
        );
        hdr_resp.on_hover_text(overview_tip);

        // Body row: Left ear margin | Interactive Controls | Stereo I/O & GR Meter Bank | Right ear margin
        ui.horizontal(|ui| {
            ui.add_space(ear_w + 4.0_f32);
            ui.vertical(|ui| {
                ui.set_min_width(inner_w);
                ui.set_max_width(inner_w);
                ui.add_space(4.0_f32);
                body_fn(ui, inner_w);
                ui.add_space(6.0_f32);
            });

            // Right-hand stereo I/O LED meter strip
            let (m_rect, _) = ui.allocate_exact_size(Vec2::new(meter_col_w, 132.0_f32), Sense::hover());
            let mp = ui.painter();
            mp.rect_filled(m_rect, 2.5_f32, Color32::from_rgb(10, 13, 18));
            mp.rect_stroke(m_rect, 2.5_f32, Stroke::new(0.8_f32, Color32::from_rgb(44, 52, 66)), StrokeKind::Inside);
            let bar_top = m_rect.top() + 14.0_f32;
            let bar_bot = m_rect.bottom() - 12.0_f32;
            mp.text(
                Pos2::new(m_rect.left() + 8.0_f32, m_rect.top() + 7.0_f32),
                Align2::CENTER_CENTER,
                "IN",
                FontId::monospace(7.5_f32),
                Color32::from_rgb(130, 225, 160),
            );
            mp.text(
                Pos2::new(m_rect.right() - 8.0_f32, m_rect.top() + 7.0_f32),
                Align2::CENTER_CENTER,
                "OUT",
                FontId::monospace(7.5_f32),
                Color32::from_rgb(100, 195, 250),
            );
            draw_mini_meter_bar(
                mp,
                Rect::from_min_max(Pos2::new(m_rect.left() + 3.0_f32, bar_top), Pos2::new(m_rect.left() + 7.0_f32, bar_bot)),
                in_db[0],
                Color32::from_rgb(80, 220, 125),
            );
            draw_mini_meter_bar(
                mp,
                Rect::from_min_max(Pos2::new(m_rect.left() + 9.0_f32, bar_top), Pos2::new(m_rect.left() + 13.0_f32, bar_bot)),
                in_db[1],
                Color32::from_rgb(80, 220, 125),
            );
            draw_mini_meter_bar(
                mp,
                Rect::from_min_max(Pos2::new(m_rect.right() - 13.0_f32, bar_top), Pos2::new(m_rect.right() - 9.0_f32, bar_bot)),
                out_db[0],
                Color32::from_rgb(80, 195, 250),
            );
            draw_mini_meter_bar(
                mp,
                Rect::from_min_max(Pos2::new(m_rect.right() - 7.0_f32, bar_top), Pos2::new(m_rect.right() - 3.0_f32, bar_bot)),
                out_db[1],
                Color32::from_rgb(80, 195, 250),
            );
            if show_gr {
                mp.text(
                    Pos2::new(m_rect.center().x, m_rect.bottom() - 5.0_f32),
                    Align2::CENTER_CENTER,
                    format!("-{gr_db:.1}"),
                    FontId::monospace(7.5_f32),
                    Color32::from_rgb(245, 175, 55),
                );
            }
            ui.add_space(ear_w);
        });
    });

    // Paint metallic 19" rack ears + 3D Phillips screws over the outer edges
    let outer = resp.response.rect;
    let p = ui.painter();
    let ear_l = Rect::from_min_max(outer.min, Pos2::new(outer.left() + ear_w, outer.bottom()));
    let ear_r = Rect::from_min_max(Pos2::new(outer.right() - ear_w, outer.top()), outer.max);
    draw_brushed_metal_plate(
        p,
        ear_l,
        lerp_color(theme.ear_bg, Color32::WHITE, 0.12_f32),
        theme.ear_bg,
        lerp_color(theme.ear_bg, Color32::BLACK, 0.20_f32),
        8,
        false,
    );
    draw_brushed_metal_plate(
        p,
        ear_r,
        lerp_color(theme.ear_bg, Color32::WHITE, 0.12_f32),
        theme.ear_bg,
        lerp_color(theme.ear_bg, Color32::BLACK, 0.20_f32),
        8,
        false,
    );
    draw_phillips_screw(p, Pos2::new(ear_l.center().x, outer.top() + 14.0_f32), 4.0_f32, false);
    draw_phillips_screw(p, Pos2::new(ear_l.center().x, outer.bottom() - 14.0_f32), 4.0_f32, false);
    draw_phillips_screw(p, Pos2::new(ear_r.center().x, outer.top() + 14.0_f32), 4.0_f32, false);
    draw_phillips_screw(p, Pos2::new(ear_r.center().x, outer.bottom() - 14.0_f32), 4.0_f32, false);
    p.rect_stroke(outer, 4.0_f32, Stroke::new(1.4_f32, Color32::from_rgb(14, 16, 20)), StrokeKind::Inside);
    power_toggled
}

fn draw_analog_vu_meter(
    ui: &mut Ui,
    size: Vec2,
    value_db: f32,
    is_gr: bool,
    warm_backlight: bool,
    title: &str,
    tooltip: &str,
) {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    if ui.is_rect_visible(rect) {
        draw_vintage_vu_meter(
            ui.painter(),
            rect,
            value_db,
            is_gr,
            warm_backlight,
            title,
            if is_gr { "GR" } else { "VU" },
        );
    }
    resp.on_hover_text(tooltip);
}

fn render_reverb_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    theme: RackTheme,
    inner_w: f32,
) -> bool {
    let mut changed = false;
    let vis_h = 48.0;
    let (vrect, vresp) = ui.allocate_exact_size(Vec2::new(inner_w.min(480.0), vis_h), Sense::hover());
    if ui.is_rect_visible(vrect) {
        let p = ui.painter();
        p.rect_filled(vrect, 3.0, Color32::from_rgb(10, 15, 22));
        p.rect_stroke(vrect, 3.0, Stroke::new(1.0_f32, Color32::from_rgb(40, 58, 80)), StrokeKind::Inside);

        let plot = vrect.shrink2(Vec2::new(8.0, 6.0));
        let in_norm = ((in_db[0].max(in_db[1]) + 54.0) / 54.0).clamp(0.15, 1.0);
        let out_norm = ((out_db[0].max(out_db[1]) + 54.0) / 54.0).clamp(0.20, 1.0);
        let pre_x = plot.left() + (slot.rev_pre_delay_ms / 180.0).clamp(0.0, 0.35) * plot.width();
        p.line_segment(
            [
                Pos2::new(plot.left(), plot.bottom()),
                Pos2::new(plot.left(), plot.bottom() - in_norm * plot.height()),
            ],
            Stroke::new(2.5_f32, Color32::from_rgb(245, 245, 245)),
        );

        let mut pts = Vec::with_capacity(36);
        let decay_norm = (slot.rev_decay_s / 6.0).clamp(0.08, 1.0);
        for i in 0..36 {
            let t = i as f32 / 35.0;
            let x = pre_x + t * (plot.right() - pre_x);
            let amp = if slot.fx_type == FxType::GatedReverb {
                let hold_end = 0.25 + slot.rev_mod_depth * 0.45;
                if t < hold_end {
                    (0.92 - t * 0.2) * out_norm
                } else {
                    (0.8 * (-18.0 * (t - hold_end)).exp()).max(0.0) * out_norm
                }
            } else {
                (-t * (4.8 - decay_norm * 3.4)).exp() * out_norm
            };
            let y = plot.bottom() - amp * plot.height();
            pts.push(Pos2::new(x, y));
            if i > 0 && amp > 0.02 {
                p.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(pts[i - 1].x, y),
                        Pos2::new(x, plot.bottom()),
                    ),
                    0.0,
                    Color32::from_rgba_unmultiplied(theme.accent.r(), theme.accent.g(), theme.accent.b(), 35),
                );
            }
        }
        p.add(Shape::line(pts, Stroke::new(2.0_f32, theme.accent)));
        p.text(
            Pos2::new(vrect.right() - 8.0, vrect.top() + 10.0),
            Align2::RIGHT_CENTER,
            format!(
                "PRE {:.0}ms • DEC {:.1}s • DAMP {:.1}k",
                slot.rev_pre_delay_ms,
                slot.rev_decay_s,
                slot.rev_damp_hz / 1000.0
            ),
            FontId::monospace(8.5),
            theme.accent,
        );
    }
    vresp.on_hover_text("Hall-Hüllkurve: Weiß = Direktsignal-Impuls | Lücke = Pre-Delay | Farbkurve = Hallfahne (reagiert live auf Signalpegel)");

    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        let t = slot.fx_type;
        changed |= hw_pro_knob(ui, "PRE DLY", &mut slot.rev_pre_delay_ms, 0.0, 150.0, 22.0, "ms", theme.accent, 36.0, false, false)
            .on_hover_text(fx_param_tooltip(t, "PRE DLY"))
            .changed();
        changed |= hw_pro_knob(ui, "DECAY", &mut slot.rev_decay_s, 0.3, 6.0, 1.6, "s", Color32::from_rgb(80, 195, 250), 36.0, false, false)
            .on_hover_text(fx_param_tooltip(t, "DECAY"))
            .changed();
        changed |= hw_pro_knob(ui, "SIZE", &mut slot.rev_size, 0.3, 1.3, 0.7, "", Color32::from_rgb(245, 190, 60), 36.0, false, false)
            .on_hover_text(fx_param_tooltip(t, "SIZE"))
            .changed();
        let mod_lbl = if t == FxType::GatedReverb { "HOLD" } else { "MOD" };
        changed |= hw_pro_knob(ui, mod_lbl, &mut slot.rev_mod_depth, 0.0, 1.0, 0.25, "%", Color32::from_rgb(215, 130, 245), 36.0, false, false)
            .on_hover_text(fx_param_tooltip(t, mod_lbl))
            .changed();
        changed |= hw_pro_knob(ui, "HI DAMP", &mut slot.rev_damp_hz, 1000.0, 18000.0, 6500.0, "Hz", Color32::from_rgb(80, 220, 145), 36.0, true, false)
            .on_hover_text(fx_param_tooltip(t, "HI DAMP"))
            .changed();
        changed |= hw_pro_knob(ui, "LOW CUT", &mut slot.rev_low_cut_hz, 20.0, 500.0, 120.0, "Hz", Color32::from_rgb(200, 210, 224), 36.0, true, false)
            .on_hover_text(fx_param_tooltip(t, "LOW CUT"))
            .changed();
    });
    changed
}

fn render_delay_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    theme: RackTheme,
    inner_w: f32,
) -> bool {
    let mut changed = false;
    let vis_h = 46.0;
    let (vrect, vresp) = ui.allocate_exact_size(Vec2::new(inner_w.min(480.0), vis_h), Sense::hover());
    if ui.is_rect_visible(vrect) {
        let p = ui.painter();
        p.rect_filled(vrect, 3.0, Color32::from_rgb(8, 18, 16));
        p.rect_stroke(vrect, 3.0, Stroke::new(1.0_f32, Color32::from_rgb(40, 80, 65)), StrokeKind::Inside);

        let plot = vrect.shrink2(Vec2::new(10.0, 6.0));
        let level_boost = ((in_db[0].max(in_db[1]).max(out_db[0]) + 48.0) / 48.0).clamp(0.45, 1.0);
        if slot.fx_type == FxType::DelayChamber {
            // Chamber reverb wash behind the delay taps
            let chm_alpha = (25.0 + slot.fx_mix * 55.0) as u8;
            let mut chm_pts = Vec::with_capacity(24);
            for i in 0..24 {
                let f = i as f32 / 23.0;
                let a = (-f * (4.0 - (slot.rev_decay_s / 6.0).clamp(0.1, 0.9) * 2.5)).exp() * level_boost;
                let x = plot.left() + f * plot.width();
                let y = plot.bottom() - a * plot.height() * 0.75;
                chm_pts.push(Pos2::new(x, y));
                if i > 0 {
                    p.rect_filled(
                        Rect::from_min_max(Pos2::new(chm_pts[i - 1].x, y), Pos2::new(x, plot.bottom())),
                        0.0,
                        Color32::from_rgba_unmultiplied(110, 190, 250, chm_alpha / 2),
                    );
                }
            }
            p.add(Shape::line(chm_pts, Stroke::new(1.2_f32, Color32::from_rgb(110, 195, 250))));
        }

        let max_ms = 1600.0;
        for tap in 1..=5 {
            let amp = slot.dly_feedback.max(0.25).powi(tap - 1) * level_boost;
            let xl = plot.left() + ((slot.dly_time_l_ms * tap as f32) / max_ms).clamp(0.02, 0.98) * plot.width();
            let xr = plot.left() + ((slot.dly_time_r_ms * tap as f32) / max_ms).clamp(0.02, 0.98) * plot.width();
            p.line_segment(
                [Pos2::new(xl, plot.bottom()), Pos2::new(xl, plot.bottom() - amp * plot.height())],
                Stroke::new(2.2_f32, Color32::from_rgb(80, 235, 145)),
            );
            p.line_segment(
                [Pos2::new(xr, plot.bottom()), Pos2::new(xr, plot.bottom() - amp * plot.height() * 0.85)],
                Stroke::new(2.2_f32, Color32::from_rgb(80, 195, 250)),
            );
        }
        p.text(
            Pos2::new(vrect.right() - 8.0, vrect.top() + 10.0),
            Align2::RIGHT_CENTER,
            format!("L {:.0}ms • R {:.0}ms • FB {:.0}%", slot.dly_time_l_ms, slot.dly_time_r_ms, slot.dly_feedback * 100.0),
            FontId::monospace(8.5),
            theme.accent,
        );
    }
    vresp.on_hover_text("Delay-Timeline: Grüne Balken = Echo L | Blaue Balken = Echo R | Höhe = abklingendes Feedback");

    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        let t = slot.fx_type;
        changed |= hw_pro_knob(ui, "TIME L", &mut slot.dly_time_l_ms, 10.0, 1500.0, 360.0, "ms", Color32::from_rgb(80, 235, 145), 36.0, true, false)
            .on_hover_text(fx_param_tooltip(t, "TIME L"))
            .changed();
        changed |= hw_pro_knob(ui, "TIME R", &mut slot.dly_time_r_ms, 10.0, 1500.0, 480.0, "ms", Color32::from_rgb(80, 195, 250), 36.0, true, false)
            .on_hover_text(fx_param_tooltip(t, "TIME R"))
            .changed();
        changed |= hw_pro_knob(ui, "FEEDBACK", &mut slot.dly_feedback, 0.0, 0.88, 0.32, "%", Color32::from_rgb(245, 185, 55), 36.0, false, false)
            .on_hover_text(fx_param_tooltip(t, "FEEDBACK"))
            .changed();
        if t == FxType::DelayChamber {
            changed |= hw_pro_knob(ui, "DECAY", &mut slot.rev_decay_s, 0.4, 5.0, 1.6, "s", Color32::from_rgb(120, 200, 255), 36.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "DECAY"))
                .changed();
            changed |= hw_pro_knob(ui, "HI CUT", &mut slot.dly_hi_cut_hz, 800.0, 16000.0, 5500.0, "Hz", Color32::from_rgb(245, 120, 120), 36.0, true, false)
                .on_hover_text(fx_param_tooltip(t, "HI CUT"))
                .changed();
            changed |= hw_pro_knob(ui, "DLY<>CHM", &mut slot.fx_mix, 0.0, 1.0, 0.5, "%", Color32::from_rgb(235, 145, 250), 36.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "DLY<>CHM"))
                .changed();
        } else {
            changed |= hw_pro_knob(ui, "CROSS FB", &mut slot.dly_cross_fb, 0.0, 0.55, 0.15, "%", Color32::from_rgb(210, 220, 232), 36.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "CROSS FB"))
                .changed();
            changed |= hw_pro_knob(ui, "HI CUT", &mut slot.dly_hi_cut_hz, 800.0, 16000.0, 5500.0, "Hz", Color32::from_rgb(245, 120, 120), 36.0, true, false)
                .on_hover_text(fx_param_tooltip(t, "HI CUT"))
                .changed();
            if t == FxType::ThreeTapDelay {
                changed |= hw_pro_knob(ui, "TAP 3", &mut slot.dly_tap3_factor, 0.15, 0.95, 0.5, "", Color32::from_rgb(235, 145, 250), 36.0, false, false)
                    .on_hover_text(fx_param_tooltip(t, "TAP 3"))
                    .changed();
            } else if t == FxType::ModulationDelay {
                changed |= hw_pro_knob(ui, "MOD DEPTH", &mut slot.dly_tap3_factor, 0.0, 1.0, 0.4, "%", Color32::from_rgb(235, 145, 250), 36.0, false, false)
                    .on_hover_text(fx_param_tooltip(t, "MOD DEPTH"))
                    .changed();
            }
        }
    });
    changed
}

fn render_mod_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    theme: RackTheme,
    inner_w: f32,
) -> bool {
    let mut changed = false;
    let vis_h = 46.0;
    let (vrect, vresp) = ui.allocate_exact_size(Vec2::new(inner_w.min(480.0), vis_h), Sense::hover());
    let now_s = ui.input(|i| i.time) as f32;
    let t = slot.fx_type;
    if matches!(
        t,
        FxType::RotarySpeaker
            | FxType::VintageChorus
            | FxType::StereoFlanger
            | FxType::StereoPhaser
            | FxType::TremoloPanner
    ) {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(33));
    }

    if ui.is_rect_visible(vrect) {
        let p = ui.painter();
        p.rect_filled(vrect, 3.0, Color32::from_rgb(12, 16, 24));
        p.rect_stroke(vrect, 3.0, Stroke::new(1.0_f32, theme.accent), StrokeKind::Inside);
        let plot = vrect.shrink2(Vec2::new(8.0, 5.0));

        if t == FxType::RotarySpeaker {
            let speed = slot.cho_rate_hz.clamp(0.2, 8.0);
            let drum_ang = now_s * speed * 0.72 * 2.0 * PI;
            let horn_ang = now_s * speed * 2.0 * PI;
            let r = (plot.height() * 0.42).max(10.0);
            let c_drum = Pos2::new(plot.left() + r + 14.0, plot.center().y);
            let c_horn = Pos2::new(plot.left() + r * 3.4 + 28.0, plot.center().y);

            p.circle_stroke(c_drum, r, Stroke::new(1.3_f32, Color32::from_rgb(180, 140, 95)));
            p.line_segment(
                [c_drum, c_drum + Vec2::new(drum_ang.cos(), drum_ang.sin()) * (r - 2.0)],
                Stroke::new(2.2_f32, theme.accent),
            );
            p.circle_stroke(c_horn, r, Stroke::new(1.3_f32, Color32::from_rgb(120, 200, 250)));
            p.line_segment(
                [
                    c_horn - Vec2::new(horn_ang.cos(), horn_ang.sin()) * (r - 2.0),
                    c_horn + Vec2::new(horn_ang.cos(), horn_ang.sin()) * (r - 2.0),
                ],
                Stroke::new(2.2_f32, Color32::from_rgb(120, 220, 255)),
            );
            p.text(
                Pos2::new(vrect.right() - 8.0, vrect.center().y),
                Align2::RIGHT_CENTER,
                format!(
                    "DRUM {:.1}Hz • HORN {:.1}Hz • {}",
                    speed * 0.72,
                    speed,
                    if speed > 2.8 { "FAST" } else { "SLOW" }
                ),
                FontId::monospace(8.5),
                theme.accent,
            );
        } else if t == FxType::MoodFilter {
            let fc = slot.mod_tone_hz.clamp(80.0, 12000.0);
            let reso = slot.mod_feedback.clamp(0.0, 0.85);
            let mut pts = Vec::with_capacity(48);
            for i in 0..48 {
                let u = i as f32 / 47.0;
                let f = 40.0 * (450.0_f32).powf(u);
                let ratio = f / fc;
                let mag_db = if ratio < 0.7 {
                    0.0
                } else if ratio < 1.3 {
                    let bump = reso * 12.0 * (1.0 - ((ratio - 1.0) / 0.3).abs()).max(0.0);
                    let drop = if ratio > 1.0 { -12.0 * (ratio - 1.0) } else { 0.0 };
                    bump + drop
                } else {
                    -24.0 * (ratio / 1.3).log2().max(0.0)
                };
                let x = plot.left() + u * plot.width();
                let ny = ((mag_db + 24.0) / 36.0).clamp(0.0, 1.0);
                pts.push(Pos2::new(x, plot.bottom() - ny * plot.height()));
            }
            p.add(Shape::line(pts, Stroke::new(2.0_f32, theme.accent)));
            p.text(
                Pos2::new(vrect.right() - 8.0, vrect.top() + 9.0),
                Align2::RIGHT_CENTER,
                format!("VCF {:.0}Hz • RESO {:.0}%", fc, reso * 100.0),
                FontId::monospace(8.5),
                theme.accent,
            );
        } else if t == FxType::StereoPitch {
            let sig_w = ((in_db[0].max(in_db[1]) + 48.0) / 48.0).clamp(0.2, 1.0);
            let mid_x = plot.center().x;
            let shift_l = ((slot.pitch_semitones + slot.pitch_cents * 0.01) / 12.5).clamp(-1.0, 1.0);
            let shift_r = ((slot.pitch_semitones - slot.pitch_cents * 0.01) / 12.5).clamp(-1.0, 1.0);
            p.line_segment(
                [Pos2::new(mid_x, plot.top() + 4.0), Pos2::new(mid_x, plot.bottom() - 4.0)],
                Stroke::new(1.0_f32, Color32::from_rgb(70, 90, 115)),
            );
            let xl = mid_x + shift_l * (plot.width() * 0.42);
            let xr = mid_x + shift_r * (plot.width() * 0.42);
            p.circle_filled(Pos2::new(xl, plot.top() + 10.0), 4.0 + sig_w * 2.5, theme.accent);
            p.circle_filled(Pos2::new(xr, plot.bottom() - 10.0), 4.0 + sig_w * 2.5, Color32::from_rgb(245, 185, 65));
            p.text(
                Pos2::new(vrect.right() - 8.0, vrect.center().y),
                Align2::RIGHT_CENTER,
                format!("SEMI {:+.0}st • DETUNE ±{:.0}ct", slot.pitch_semitones, slot.pitch_cents.abs()),
                FontId::monospace(8.5),
                theme.accent,
            );
        } else {
            let mut pts_l = Vec::with_capacity(40);
            let mut pts_r = Vec::with_capacity(40);
            let cycles = 1.0 + (slot.cho_rate_hz * 0.35).min(4.0);
            let anim = now_s * slot.cho_rate_hz.clamp(0.1, 6.0) * 2.0;
            for i in 0..40 {
                let u = i as f32 / 39.0;
                let amp = slot.cho_depth.clamp(0.15, 1.0) * (plot.height() * 0.42);
                let x = plot.left() + u * plot.width();
                let phase_r = if t == FxType::TremoloPanner {
                    slot.mod_feedback * PI
                } else {
                    PI * 0.5
                };
                pts_l.push(Pos2::new(x, plot.center().y + (u * cycles * 2.0 * PI + anim).sin() * amp));
                pts_r.push(Pos2::new(x, plot.center().y + (u * cycles * 2.0 * PI + anim + phase_r).sin() * amp));
            }
            p.add(Shape::line(pts_l, Stroke::new(1.8_f32, theme.accent)));
            p.add(Shape::line(pts_r, Stroke::new(1.5_f32, Color32::from_rgb(245, 195, 70))));
        }
    }
    vresp.on_hover_text("Echtzeit-Modulations-/Filter-Visualisierung des aktiven Effekts");

    ui.add_space(4.0);
    if t == FxType::StereoPitch {
        ui.horizontal_wrapped(|ui| {
            changed |= hw_pro_knob(ui, "SEMI", &mut slot.pitch_semitones, -12.0, 12.0, 0.0, "st", theme.accent, 38.0, false, true)
                .on_hover_text(fx_param_tooltip(t, "SEMI"))
                .changed();
            changed |= hw_pro_knob(ui, "DETUNE", &mut slot.pitch_cents, -50.0, 50.0, 12.0, "ct", Color32::from_rgb(245, 185, 65), 38.0, false, true)
                .on_hover_text(fx_param_tooltip(t, "DETUNE"))
                .changed();
            changed |= hw_pro_knob(ui, "MIX", &mut slot.cho_mix, 0.0, 1.0, 0.5, "%", Color32::from_rgb(80, 220, 140), 38.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "MIX"))
                .changed();
        });
    } else if t == FxType::RotarySpeaker {
        ui.horizontal_wrapped(|ui| {
            changed |= hw_pro_knob(ui, "RATE", &mut slot.cho_rate_hz, 0.4, 7.0, 0.85, "Hz", theme.accent, 36.0, true, false)
                .on_hover_text(fx_param_tooltip(t, "RATE"))
                .changed();
            changed |= hw_pro_knob(ui, "DEPTH", &mut slot.cho_depth, 0.0, 1.0, 0.70, "%", Color32::from_rgb(80, 195, 250), 36.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "DEPTH"))
                .changed();
            changed |= hw_pro_knob(ui, "DRIVE", &mut slot.dyn_extra, 0.0, 1.0, 0.35, "%", Color32::from_rgb(245, 145, 65), 36.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "DRIVE"))
                .changed();
            changed |= hw_pro_knob(ui, "MIX", &mut slot.cho_mix, 0.0, 1.0, 0.90, "%", Color32::from_rgb(80, 220, 145), 36.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "MIX"))
                .changed();
        });
    } else if t == FxType::MoodFilter {
        ui.horizontal_wrapped(|ui| {
            changed |= hw_pro_knob(ui, "CUTOFF", &mut slot.mod_tone_hz, 80.0, 12000.0, 900.0, "Hz", theme.accent, 34.0, true, false)
                .on_hover_text(fx_param_tooltip(t, "CUTOFF"))
                .changed();
            changed |= hw_pro_knob(ui, "RESO", &mut slot.mod_feedback, 0.0, 0.85, 0.45, "%", Color32::from_rgb(245, 175, 55), 34.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "FEEDBACK"))
                .changed();
            changed |= hw_pro_knob(ui, "ENV DEPTH", &mut slot.dyn_extra, 0.0, 1.0, 0.55, "%", Color32::from_rgb(80, 220, 145), 34.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "ENV DEPTH"))
                .changed();
            changed |= hw_pro_knob(ui, "RATE", &mut slot.cho_rate_hz, 0.08, 8.0, 0.65, "Hz", Color32::from_rgb(80, 195, 250), 34.0, true, false)
                .on_hover_text(fx_param_tooltip(t, "RATE"))
                .changed();
            changed |= hw_pro_knob(ui, "DEPTH", &mut slot.cho_depth, 0.0, 1.0, 0.35, "%", Color32::from_rgb(175, 145, 250), 34.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "DEPTH"))
                .changed();
            changed |= hw_pro_knob(ui, "MIX", &mut slot.cho_mix, 0.0, 1.0, 0.85, "%", Color32::from_rgb(200, 215, 230), 34.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "MIX"))
                .changed();
        });
    } else {
        ui.horizontal_wrapped(|ui| {
            changed |= hw_pro_knob(ui, "RATE", &mut slot.cho_rate_hz, 0.08, 8.0, 0.65, "Hz", theme.accent, 36.0, true, false)
                .on_hover_text(fx_param_tooltip(t, "RATE"))
                .changed();
            changed |= hw_pro_knob(ui, "DEPTH", &mut slot.cho_depth, 0.0, 1.0, 0.55, "%", Color32::from_rgb(80, 195, 250), 36.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "DEPTH"))
                .changed();
            if matches!(t, FxType::StereoFlanger | FxType::StereoPhaser | FxType::TremoloPanner) {
                let fb_lbl = if t == FxType::TremoloPanner { "PAN PHASE" } else { "FEEDBACK" };
                let (min, max) = if t == FxType::TremoloPanner { (0.0, 1.0) } else { (0.0, 0.85) };
                changed |= hw_pro_knob(ui, fb_lbl, &mut slot.mod_feedback, min, max, 0.35, "%", Color32::from_rgb(245, 175, 55), 36.0, false, false)
                    .on_hover_text(fx_param_tooltip(t, fb_lbl))
                    .changed();
            }
            if t == FxType::StereoPhaser {
                changed |= hw_pro_knob(ui, "SWEEP HZ", &mut slot.mod_tone_hz, 800.0, 6000.0, 3500.0, "Hz", Color32::from_rgb(235, 130, 250), 36.0, true, false)
                    .on_hover_text(fx_param_tooltip(t, "SWEEP HZ"))
                    .changed();
            }
            changed |= hw_pro_knob(ui, "MIX", &mut slot.cho_mix, 0.0, 1.0, 0.85, "%", Color32::from_rgb(80, 220, 145), 36.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "MIX"))
                .changed();
        });
    }
    changed
}

fn draw_mini_dyn_transfer(
    ui: &mut Ui,
    threshold_db: f32,
    ratio: f32,
    in_level_db: f32,
    gr_db: f32,
    accent: Color32,
) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(68.0, 68.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        p.rect_filled(rect, 3.0, Color32::from_rgb(10, 14, 22));
        p.rect_stroke(rect, 3.0, Stroke::new(1.0_f32, Color32::from_rgb(45, 58, 78)), StrokeKind::Inside);
        let to_p = |x_db: f32, y_db: f32| -> Pos2 {
            let nx = ((x_db + 42.0) / 42.0).clamp(0.0, 1.0);
            let ny = ((y_db + 42.0) / 42.0).clamp(0.0, 1.0);
            Pos2::new(
                rect.left() + 5.0 + nx * (rect.width() - 10.0),
                rect.bottom() - 5.0 - ny * (rect.height() - 10.0),
            )
        };
        p.line_segment(
            [to_p(-42.0, -42.0), to_p(0.0, 0.0)],
            Stroke::new(0.9_f32, Color32::from_rgb(45, 58, 75)),
        );
        let mut pts = Vec::with_capacity(28);
        let slope = 1.0 / ratio.max(1.0);
        for i in 0..28 {
            let x = -42.0 + (i as f32 / 27.0) * 42.0;
            let over = x - threshold_db;
            let y = if over > 0.0 {
                threshold_db + over * slope
            } else {
                x
            };
            pts.push(to_p(x, y));
        }
        p.add(Shape::line(pts, Stroke::new(1.8_f32, accent)));
        let dot = to_p(in_level_db.clamp(-42.0, 0.0), (in_level_db - gr_db).clamp(-42.0, 0.0));
        p.circle_filled(dot, 3.0, Color32::from_rgb(90, 230, 140));
    }
    resp.on_hover_text("Statische Kompressor-/Limiter-Kennlinie inkl. aktuellem Signalpunkt (grün)");
}

#[allow(clippy::too_many_arguments)]
fn render_dynamics_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    _out_db: [f32; 2],
    gr_db: f32,
    band_gr: &[f32; 5],
    theme: RackTheme,
    _inner_w: f32,
) -> bool {
    let mut changed = false;
    let in_peak = in_db[0].max(in_db[1]);
    let t = slot.fx_type;
    match t {
        FxType::UltimoComp => {
            ui.horizontal_wrapped(|ui| {
                draw_analog_vu_meter(ui, Vec2::new(104.0, 68.0), gr_db, true, true, "GR VU", fx_param_tooltip(t, "VU_GR"));
                draw_mini_dyn_transfer(ui, slot.dyn_threshold_db, slot.dyn_ratio, in_peak + slot.dyn_input_db, gr_db, theme.accent);
                ui.vertical(|ui| {
                    ui.horizontal_wrapped(|ui| {
                        changed |= hw_pro_knob(ui, "INPUT", &mut slot.dyn_input_db, -12.0, 24.0, 0.0, "dB", theme.accent, 34.0, false, false)
                            .on_hover_text(fx_param_tooltip(t, "INPUT"))
                            .changed();
                        changed |= hw_pro_knob(ui, "THRESH", &mut slot.dyn_threshold_db, -36.0, 0.0, -10.0, "dB", Color32::from_rgb(80, 195, 250), 34.0, false, false)
                            .on_hover_text(fx_param_tooltip(t, "THRESH"))
                            .changed();
                        changed |= hw_pro_knob(ui, "ATTACK", &mut slot.dyn_attack, 0.0, 1.0, 0.5, "", Color32::from_rgb(210, 220, 232), 34.0, false, false)
                            .on_hover_text(fx_param_tooltip(t, "ATTACK"))
                            .changed();
                        changed |= hw_pro_knob(ui, "RELEASE", &mut slot.dyn_release, 0.0, 1.0, 0.5, "", Color32::from_rgb(210, 220, 232), 34.0, false, false)
                            .on_hover_text(fx_param_tooltip(t, "RELEASE"))
                            .changed();
                        changed |= hw_pro_knob(ui, "OUTPUT", &mut slot.dyn_output_db, -12.0, 18.0, 0.0, "dB", Color32::from_rgb(80, 220, 145), 34.0, false, true)
                            .on_hover_text(fx_param_tooltip(t, "OUTPUT"))
                            .changed();
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("RATIO:").size(9.5).color(theme.text_muted));
                        for (lbl, r_val, key) in [
                            ("4:1", 4.0, "RATIO_4"),
                            ("8:1", 8.0, "RATIO_8"),
                            ("12:1", 12.0, "RATIO_12"),
                            ("20:1", 20.0, "RATIO_20"),
                            ("ALL", 100.0, "RATIO_ALL"),
                        ] {
                            let active = (slot.dyn_ratio - r_val).abs() < 1.5;
                            let r = led_button(ui, lbl, active, LedColor::Amber, Vec2::new(34.0, 18.0), false);
                            if r.clicked() {
                                slot.dyn_ratio = r_val;
                                changed = true;
                            }
                            r.on_hover_text(fx_param_tooltip(t, key));
                        }
                    });
                });
            });
        }
        FxType::LeisureComp => {
            ui.horizontal_wrapped(|ui| {
                draw_analog_vu_meter(ui, Vec2::new(108.0, 68.0), gr_db, true, true, "T4 OPTO GR", fx_param_tooltip(t, "VU_GR"));
                let r_opto = if slot.dyn_knee_or_bias >= 0.5 { 15.0 } else { 3.5 };
                draw_mini_dyn_transfer(ui, slot.dyn_threshold_db, r_opto, in_peak + slot.dyn_input_db, gr_db, theme.accent);
                changed |= hw_pro_knob(ui, "PEAK RED", &mut slot.dyn_input_db, -12.0, 24.0, 4.0, "dB", theme.accent, 38.0, false, false)
                    .on_hover_text(fx_param_tooltip(t, "PEAK RED"))
                    .changed();
                changed |= hw_pro_knob(ui, "THRESH", &mut slot.dyn_threshold_db, -36.0, 0.0, -12.0, "dB", Color32::from_rgb(60, 140, 210), 36.0, false, false)
                    .on_hover_text(fx_param_tooltip(t, "THRESH"))
                    .changed();
                changed |= hw_pro_knob(ui, "GAIN", &mut slot.dyn_output_db, -12.0, 18.0, 2.0, "dB", Color32::from_rgb(55, 165, 95), 38.0, false, true)
                    .on_hover_text(fx_param_tooltip(t, "GAIN"))
                    .changed();
                ui.vertical(|ui| {
                    ui.add_space(6.0);
                    let is_lim = slot.dyn_knee_or_bias >= 0.5;
                    let lim_r = led_button(
                        ui,
                        if is_lim { "LIMIT" } else { "COMP" },
                        is_lim,
                        LedColor::Red,
                        Vec2::new(52.0, 20.0),
                        false,
                    );
                    if lim_r.clicked() {
                        slot.dyn_knee_or_bias = if is_lim { 0.0 } else { 1.0 };
                        changed = true;
                    }
                    lim_r.on_hover_text(fx_param_tooltip(t, "MODE_LIMIT"));
                    ui.add_space(2.0);
                    changed |= hw_pro_knob(ui, "MIX", &mut slot.fx_mix, 0.0, 1.0, 1.0, "%", Color32::from_rgb(80, 195, 250), 30.0, false, false)
                        .on_hover_text(fx_param_tooltip(t, "MIX"))
                        .changed();
                });
            });
        }
        FxType::FairComp => {
            ui.horizontal_wrapped(|ui| {
                draw_analog_vu_meter(ui, Vec2::new(104.0, 68.0), gr_db, true, true, "670 GR", fx_param_tooltip(t, "VU_GR"));
                draw_mini_dyn_transfer(ui, slot.dyn_threshold_db, slot.dyn_ratio, in_peak + slot.dyn_input_db, gr_db, theme.accent);
                changed |= hw_pro_knob(ui, "INPUT", &mut slot.dyn_input_db, -12.0, 20.0, 2.0, "dB", theme.accent, 34.0, false, false)
                    .on_hover_text(fx_param_tooltip(t, "INPUT"))
                    .changed();
                changed |= hw_pro_knob(ui, "THRESH", &mut slot.dyn_threshold_db, -32.0, 0.0, -10.0, "dB", Color32::from_rgb(80, 195, 250), 34.0, false, false)
                    .on_hover_text(fx_param_tooltip(t, "THRESH"))
                    .changed();
                changed |= hw_pro_knob(ui, "BIAS", &mut slot.dyn_ratio, 2.0, 16.0, 6.0, "", Color32::from_rgb(235, 185, 85), 34.0, false, false)
                    .on_hover_text(fx_param_tooltip(t, "BIAS"))
                    .changed();
                changed |= hw_pro_knob(ui, "TIME CONST", &mut slot.dyn_release, 0.0, 1.0, 0.4, "", Color32::from_rgb(210, 220, 230), 34.0, false, false)
                    .on_hover_text(fx_param_tooltip(t, "TIME CONST"))
                    .changed();
                changed |= hw_pro_knob(ui, "OUTPUT", &mut slot.dyn_output_db, -12.0, 16.0, 0.0, "dB", Color32::from_rgb(80, 220, 145), 34.0, false, true)
                    .on_hover_text(fx_param_tooltip(t, "OUTPUT"))
                    .changed();
            });
        }
        FxType::Combinator => {
            ui.horizontal_wrapped(|ui| {
                // 5-band GR bar display
                let (brect, brect_resp) = ui.allocate_exact_size(Vec2::new(138.0, 74.0), Sense::hover());
                if ui.is_rect_visible(brect) {
                    let p = ui.painter();
                    p.rect_filled(brect, 3.0, Color32::from_rgb(10, 14, 20));
                    p.rect_stroke(brect, 3.0, Stroke::new(1.0_f32, theme.accent), StrokeKind::Inside);
                    let bw = (brect.width() - 12.0) / 5.0;
                    for (b, lbl) in ["LO", "L-M", "MID", "H-M", "HI"].iter().enumerate() {
                        let x0 = brect.left() + 6.0 + b as f32 * bw + 2.0;
                        let x1 = x0 + bw - 4.0;
                        let top = brect.top() + 8.0;
                        let bot = brect.bottom() - 16.0;
                        let gr_h = (band_gr[b] / 18.0).clamp(0.0, 1.0) * (bot - top);
                        p.rect_filled(Rect::from_min_max(Pos2::new(x0, top), Pos2::new(x1, bot)), 1.0, Color32::from_rgb(24, 30, 40));
                        if gr_h > 0.5 {
                            p.rect_filled(
                                Rect::from_min_max(Pos2::new(x0, top), Pos2::new(x1, top + gr_h)),
                                1.0,
                                theme.accent,
                            );
                        }
                        p.text(
                            Pos2::new((x0 + x1) * 0.5, brect.bottom() - 7.0),
                            Align2::CENTER_CENTER,
                            lbl,
                            FontId::monospace(7.5),
                            theme.text_muted,
                        );
                    }
                }
                brect_resp.on_hover_text(fx_param_tooltip(t, "BAND_METERS"));
                changed |= hw_pro_knob(ui, "THRESH", &mut slot.dyn_threshold_db, -36.0, 0.0, -12.0, "dB", theme.accent, 36.0, false, false)
                    .on_hover_text(fx_param_tooltip(t, "THRESH"))
                    .changed();
                changed |= hw_pro_knob(ui, "RATIO", &mut slot.dyn_ratio, 1.2, 10.0, 3.5, ":1", Color32::from_rgb(245, 185, 55), 36.0, false, false)
                    .on_hover_text(fx_param_tooltip(t, "RATIO"))
                    .changed();
                changed |= hw_pro_knob(ui, "SPECTRAL", &mut slot.dyn_knee_or_bias, 0.0, 1.0, 0.5, "", Color32::from_rgb(225, 145, 250), 36.0, false, true)
                    .on_hover_text(fx_param_tooltip(t, "SPECTRAL"))
                    .changed();
                changed |= hw_pro_knob(ui, "MAKEUP", &mut slot.dyn_output_db, -12.0, 18.0, 2.0, "dB", Color32::from_rgb(80, 220, 145), 36.0, false, true)
                    .on_hover_text(fx_param_tooltip(t, "MAKEUP"))
                    .changed();
                changed |= hw_pro_knob(ui, "MIX", &mut slot.fx_mix, 0.0, 1.0, 1.0, "%", Color32::from_rgb(200, 215, 230), 36.0, false, false)
                    .on_hover_text(fx_param_tooltip(t, "MIX"))
                    .changed();
            });
        }
        FxType::PrecisionLimiter => {
            ui.horizontal_wrapped(|ui| {
                draw_analog_vu_meter(ui, Vec2::new(100.0, 68.0), gr_db, true, false, "LIMIT GR", fx_param_tooltip(t, "VU_GR"));
                draw_mini_dyn_transfer(ui, slot.dyn_threshold_db, 100.0, in_peak + slot.dyn_input_db, gr_db, theme.accent);
                changed |= hw_pro_knob(ui, "INPUT", &mut slot.dyn_input_db, -12.0, 24.0, 0.0, "dB", Color32::from_rgb(245, 185, 55), 36.0, false, false)
                    .on_hover_text(fx_param_tooltip(t, "INPUT"))
                    .changed();
                changed |= hw_pro_knob(ui, "THRESH", &mut slot.dyn_threshold_db, -30.0, 0.0, -6.0, "dB", theme.accent, 36.0, false, false)
                    .on_hover_text(fx_param_tooltip(t, "THRESH"))
                    .changed();
                changed |= hw_pro_knob(ui, "CEILING", &mut slot.dyn_output_db, -12.0, 0.0, -0.3, "dB", Color32::from_rgb(80, 220, 145), 36.0, false, false)
                    .on_hover_text(fx_param_tooltip(t, "CEILING"))
                    .changed();
                changed |= hw_pro_knob(ui, "MIX", &mut slot.fx_mix, 0.0, 1.0, 1.0, "%", Color32::from_rgb(200, 215, 230), 34.0, false, false)
                    .on_hover_text(fx_param_tooltip(t, "MIX"))
                    .changed();
            });
        }
        FxType::DeEsser => {
            ui.horizontal_wrapped(|ui| {
                draw_analog_vu_meter(ui, Vec2::new(100.0, 68.0), gr_db, true, false, "ESS GR", fx_param_tooltip(t, "VU_GR"));
                // Live S-Band frequency window visualization
                let (srect, sresp) = ui.allocate_exact_size(Vec2::new(72.0, 68.0), Sense::hover());
                if ui.is_rect_visible(srect) {
                    let p = ui.painter();
                    p.rect_filled(srect, 3.0, Color32::from_rgb(10, 16, 24));
                    p.rect_stroke(srect, 3.0, Stroke::new(1.0_f32, Color32::from_rgb(55, 80, 96)), StrokeKind::Inside);
                    let f_norm = ((slot.mod_tone_hz.clamp(2200.0, 11000.0).log10() - 2200.0_f32.log10())
                        / (11000.0_f32.log10() - 2200.0_f32.log10()))
                        .clamp(0.1, 0.9);
                    let cx = srect.left() + 6.0 + f_norm * (srect.width() - 12.0);
                    let cut_norm = (gr_db / 18.0).clamp(0.0, 1.0);
                    let top_y = srect.top() + 12.0;
                    p.line_segment(
                        [Pos2::new(srect.left() + 4.0, top_y), Pos2::new(cx - 10.0, top_y)],
                        Stroke::new(2.0_f32, theme.accent),
                    );
                    p.line_segment(
                        [Pos2::new(cx - 10.0, top_y), Pos2::new(cx, top_y + cut_norm * 36.0)],
                        Stroke::new(2.0_f32, Color32::from_rgb(245, 130, 95)),
                    );
                    p.line_segment(
                        [Pos2::new(cx, top_y + cut_norm * 36.0), Pos2::new(srect.right() - 4.0, top_y + cut_norm * 32.0)],
                        Stroke::new(2.0_f32, Color32::from_rgb(245, 130, 95)),
                    );
                    p.text(
                        Pos2::new(srect.center().x, srect.bottom() - 8.0),
                        Align2::CENTER_CENTER,
                        format!("{:.1}kHz", slot.mod_tone_hz / 1000.0),
                        FontId::monospace(8.0),
                        theme.accent,
                    );
                }
                sresp.on_hover_text("Live S-Laut-Absenkung (High-Shelf Cut im eingestellten Zisch-Band)");
                changed |= hw_pro_knob(ui, "FREQ", &mut slot.mod_tone_hz, 2200.0, 11000.0, 6200.0, "Hz", theme.accent, 36.0, true, false)
                    .on_hover_text(fx_param_tooltip(t, "FREQ"))
                    .changed();
                changed |= hw_pro_knob(ui, "THRESH", &mut slot.dyn_threshold_db, -42.0, 0.0, -18.0, "dB", Color32::from_rgb(80, 195, 250), 36.0, false, false)
                    .on_hover_text(fx_param_tooltip(t, "THRESH"))
                    .changed();
                changed |= hw_pro_knob(ui, "MAX CUT", &mut slot.dyn_ratio, 1.0, 18.0, 10.0, "dB", Color32::from_rgb(245, 130, 95), 36.0, false, false)
                    .on_hover_text(fx_param_tooltip(t, "MAX CUT"))
                    .changed();
            });
        }
        _ => {}
    }

    changed
}

/// Completely rebuilt single-row 19" 31-band ISO GEQ (`DualGeq31` & `TruEq31`) with Live-RTA background & summed EQ curve overlay.
fn render_geq_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    meters: &MeterSnapshot,
    geq_band: &mut usize,
    geq_on_faders_slot: &mut Option<usize>,
    geq_on_faders_ch_b: &mut bool,
    theme: RackTheme,
    inner_w: f32,
) -> bool {
    let mut changed = false;
    let id = ui.make_persistent_id(("geq_edit_ch_b", slot.index));
    let mut edit_ch_b = ui.data_mut(|d| d.get_temp::<bool>(id).unwrap_or(false));
    if slot.geq_stereo_link {
        edit_ch_b = false;
    }

    let t = slot.fx_type;
    let prop_q = t == FxType::TruEq31;
    *geq_band = (*geq_band).min(30);

    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(if prop_q {
                "TruEQ 31 (Prop-Q)"
            } else {
                "Dual GEQ 31"
            })
            .size(9.5)
            .strong()
            .color(theme.accent),
        );
        let link_r = led_button(
            ui,
            if slot.geq_stereo_link { "L=R LINK" } else { "DUAL A/B" },
            slot.geq_stereo_link,
            LedColor::Cyan,
            Vec2::new(66.0, 18.0),
            false,
        );
        if link_r.clicked() {
            slot.geq_stereo_link = !slot.geq_stereo_link;
            if slot.geq_stereo_link {
                slot.geq_right = slot.geq_left;
            }
            changed = true;
        }
        link_r.on_hover_text(fx_param_tooltip(t, "L=R LINK"));

        if !slot.geq_stereo_link {
            let ch_r = led_button(
                ui,
                if edit_ch_b { "EDIT CH B" } else { "EDIT CH A" },
                edit_ch_b,
                LedColor::Amber,
                Vec2::new(70.0, 18.0),
                false,
            );
            if ch_r.clicked() {
                edit_ch_b = !edit_ch_b;
                ui.data_mut(|d| d.insert_temp(id, edit_ch_b));
            }
            ch_r.on_hover_text(fx_param_tooltip(t, "EDIT CH"));
        }

        if ui
            .button(RichText::new("Flat 0 dB").size(9.5))
            .on_hover_text(fx_param_tooltip(t, "FLAT"))
            .clicked()
        {
            if slot.geq_stereo_link || !edit_ch_b {
                slot.geq_left = [0.0; 31];
            }
            if slot.geq_stereo_link || edit_ch_b {
                slot.geq_right = [0.0; 31];
            }
            changed = true;
        }

        let is_gof = *geq_on_faders_slot == Some(slot.index);
        if led_button(
            ui,
            "GEQ ON FADERS",
            is_gof,
            LedColor::Cyan,
            Vec2::new(88.0_f32, 18.0_f32),
            false,
        )
        .on_hover_text("Legt die 31 GEQ-Bänder direkt auf die rechte 8er-Fader-Bank der Konsole (X32 Handbuch S. 55)")
        .clicked()
        {
            if is_gof {
                *geq_on_faders_slot = None;
            } else {
                *geq_on_faders_slot = Some(slot.index);
                *geq_on_faders_ch_b = edit_ch_b;
            }
        }

        let mg = if edit_ch_b {
            &mut slot.geq_master_gain_b_db
        } else {
            &mut slot.geq_master_gain_a_db
        };
        ui.label(RichText::new("Mstr:").size(9.0_f32).color(theme.text_muted));
        if ui
            .add(egui::DragValue::new(mg).range(-15.0_f32..=15.0_f32).speed(0.2_f32).suffix("dB"))
            .on_hover_text("Master Gain (Handbuch S. 25)")
            .changed()
        {
            if slot.geq_stereo_link {
                slot.geq_master_gain_b_db = slot.geq_master_gain_a_db;
            }
            changed = true;
        }

        let sel_f = ISO_31_BANDS_HZ[*geq_band];
        let sel_g = if edit_ch_b {
            slot.geq_right[*geq_band]
        } else {
            slot.geq_left[*geq_band]
        };
        let f_txt = if sel_f >= 1000.0 {
            format!("{:.2}k", sel_f / 1000.0)
        } else {
            format!("{:.1}Hz", sel_f)
        };
        ui.label(
            RichText::new(format!("Band {}: {} {:+.1}dB", *geq_band + 1, f_txt, sel_g))
                .monospace()
                .size(9.0)
                .color(Color32::from_rgb(245, 210, 105)),
        );
    });

    ui.add_space(2.0);
    let plot_w = inner_w.max(220.0);
    let plot_h = 92.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(plot_w, plot_h), Sense::click_and_drag());
    let fader_top = rect.top() + 5.0;
    let fader_bot = rect.bottom() - 14.0;
    let fader_h = (fader_bot - fader_top).max(30.0);
    let mid_y = 0.5 * (fader_top + fader_bot);
    let band_w = rect.width() / 31.0;

    // Hover & drag/click interaction directly on the 31-band canvas
    let mut hovered_band = *geq_band;
    if let Some(hpos) = resp.hover_pos().or_else(|| resp.interact_pointer_pos()) {
        hovered_band = (((hpos.x - rect.left()) / band_w).floor() as usize).min(30);
    }
    if resp.clicked() || resp.drag_started() {
        *geq_band = hovered_band;
    }
    if resp.double_clicked() {
        *geq_band = hovered_band;
        if edit_ch_b {
            slot.geq_right[hovered_band] = 0.0;
        } else {
            slot.geq_left[hovered_band] = 0.0;
            if slot.geq_stereo_link {
                slot.geq_right[hovered_band] = 0.0;
            }
        }
        changed = true;
    } else if resp.dragged() {
        if let Some(ptr) = resp.interact_pointer_pos() {
            let b = (((ptr.x - rect.left()) / band_w).floor() as usize).min(30);
            *geq_band = b;
            let norm = (1.0 - ((ptr.y - fader_top) / fader_h).clamp(0.0, 1.0)) * 30.0 - 15.0;
            let val = (norm * 2.0).round() * 0.5;
            if edit_ch_b {
                slot.geq_right[b] = val.clamp(-15.0, 15.0);
            } else {
                slot.geq_left[b] = val.clamp(-15.0, 15.0);
                if slot.geq_stereo_link {
                    slot.geq_right[b] = slot.geq_left[b];
                }
            }
            changed = true;
        }
    } else if resp.hovered() {
        let scale = crate::widgets::scroll_step_scale(ui.input(|i| i.raw_scroll_delta.y));
        if scale != 0.0 {
            *geq_band = hovered_band;
            let step = scale * 0.5;
            if edit_ch_b {
                slot.geq_right[hovered_band] = (slot.geq_right[hovered_band] + step).clamp(-15.0, 15.0);
            } else {
                slot.geq_left[hovered_band] = (slot.geq_left[hovered_band] + step).clamp(-15.0, 15.0);
                if slot.geq_stereo_link {
                    slot.geq_right[hovered_band] = slot.geq_left[hovered_band];
                }
            }
            changed = true;
        }
    }

    if ui.is_rect_visible(rect) {
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 3.0, Color32::from_rgb(8, 13, 20));
        p.rect_stroke(rect, 3.0, Stroke::new(1.0_f32, Color32::from_rgb(42, 62, 86)), StrokeKind::Inside);

        // dB grid lines (+12, +6, 0, -6, -12)
        for db in [-12.0_f32, -6.0, 0.0, 6.0, 12.0] {
            let gy = fader_bot - ((db + 15.0) / 30.0) * fader_h;
            p.line_segment(
                [Pos2::new(rect.left() + 2.0, gy), Pos2::new(rect.right() - 2.0, gy)],
                Stroke::new(
                    if db == 0.0 { 1.1 } else { 0.6_f32 },
                    if db == 0.0 {
                        Color32::from_rgb(75, 102, 134)
                    } else {
                        Color32::from_rgb(20, 32, 48)
                    },
                ),
            );
        }

        // Draw 31 live RTA bars + tracks + boost/cut fill + fader caps
        let gains = if edit_ch_b { &slot.geq_right } else { &slot.geq_left };
        for i in 0..31 {
            let cx = rect.left() + (i as f32 + 0.5) * band_w;
            let col_r = Rect::from_min_max(
                Pos2::new(rect.left() + i as f32 * band_w, fader_top),
                Pos2::new(rect.left() + (i as f32 + 1.0) * band_w, fader_bot),
            );
            if i == *geq_band {
                p.rect_filled(
                    col_r,
                    1.0,
                    Color32::from_rgba_unmultiplied(theme.accent.r(), theme.accent.g(), theme.accent.b(), 26),
                );
            }

            // Live RTA background energy bar for this 1/3-oct band
            let rta_norm = ((meters.rta_bins_db[i] + 75.0) / 75.0).clamp(0.0, 1.0);
            if rta_norm > 0.02 {
                let rh = rta_norm * fader_h;
                p.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(cx - band_w * 0.36, fader_bot - rh),
                        Pos2::new(cx + band_w * 0.36, fader_bot),
                    ),
                    0.5,
                    Color32::from_rgba_unmultiplied(60, 210, 235, 45),
                );
            }

            // Track slot
            let slot_w = (band_w * 0.24).clamp(1.8, 3.2);
            p.rect_filled(
                Rect::from_min_max(
                    Pos2::new(cx - slot_w * 0.5, fader_top + 2.0),
                    Pos2::new(cx + slot_w * 0.5, fader_bot - 2.0),
                ),
                1.0,
                Color32::from_rgb(16, 22, 32),
            );

            // Active boost/cut fill + metallic fader cap
            let g_db = gains[i];
            let norm = ((g_db + 15.0) / 30.0).clamp(0.0, 1.0);
            let cap_y = fader_bot - norm * fader_h;
            let bar_col = if g_db >= 0.0 {
                Color32::from_rgb(75, 200, 250)
            } else {
                Color32::from_rgb(245, 165, 48)
            };
            if g_db.abs() > 0.1 {
                let (fy0, fy1) = if cap_y <= mid_y { (cap_y, mid_y) } else { (mid_y, cap_y) };
                p.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(cx - slot_w * 0.55, fy0),
                        Pos2::new(cx + slot_w * 0.55, fy1),
                    ),
                    1.0,
                    bar_col,
                );
            }
            let cap_w = (band_w * 0.78).clamp(6.0, 13.0);
            p.rect_filled(
                Rect::from_center_size(Pos2::new(cx, cap_y), Vec2::new(cap_w, 5.5)),
                1.2,
                if i == *geq_band {
                    Color32::from_rgb(252, 235, 150)
                } else {
                    Color32::from_rgb(205, 214, 226)
                },
            );

            // Clean staggered labels every 3rd band (plus 20k) so zero overlap
            if i % 3 == 0 || i == 30 {
                let f = ISO_31_BANDS_HZ[i];
                let lbl = if f >= 1000.0 {
                    format!("{:.0}k", f / 1000.0)
                } else {
                    format!("{:.0}", f)
                };
                p.text(
                    Pos2::new(cx, rect.bottom() - 6.5),
                    Align2::CENTER_CENTER,
                    lbl,
                    FontId::monospace(7.2),
                    if i == *geq_band { theme.accent } else { Color32::from_rgb(135, 156, 182) },
                );
            }
        }

        // True summed EQ frequency curve overlay across the 31 bands (with TruEQ overlap compensation)
        let has_eq = gains.iter().any(|g| g.abs() > 0.05);
        if has_eq {
            let eff_gains = if prop_q {
                x32_dsp::fx_dsp::trueq_compensated_gains(gains)
            } else {
                *gains
            };
            const GEQ_CURVE_PTS: usize = 80;
            let mut curve_pts = Vec::with_capacity(GEQ_CURVE_PTS);
            for k in 0..GEQ_CURVE_PTS {
                let u = k as f32 / (GEQ_CURVE_PTS - 1) as f32;
                let f = 20.0 * (1000.0_f32).powf(u);
                let mut sum_db = 0.0_f32;
                for (i, &g) in eff_gains.iter().enumerate() {
                    if g.abs() > 0.05 {
                        let q = if prop_q {
                            (2.2 + gains[i].abs() * 0.28).clamp(2.2, 6.2)
                        } else {
                            4.3
                        };
                        let b = EqBand {
                            mode: EqMode::PEQ,
                            freq: ISO_31_BANDS_HZ[i],
                            gain_db: g,
                            q,
                        };
                        sum_db += Biquad::magnitude_db_at(&b, f, SAMPLE_RATE);
                    }
                }
                let x = rect.left() + 0.5 * band_w + u * (rect.width() - band_w);
                let y = fader_bot - ((sum_db.clamp(-15.0, 15.0) + 15.0) / 30.0) * fader_h;
                curve_pts.push(Pos2::new(x, y));
            }
            p.add(Shape::line(
                curve_pts,
                Stroke::new(1.6_f32, Color32::from_rgba_unmultiplied(255, 240, 150, 210)),
            ));
        }
    }

    let hb_f = ISO_31_BANDS_HZ[hovered_band];
    let hb_g = if edit_ch_b {
        slot.geq_right[hovered_band]
    } else {
        slot.geq_left[hovered_band]
    };
    resp.on_hover_text(format!(
        "Band {} ({:.0} Hz): {:+.1} dB\n{}\n(Klick/Ziehen = Kurve zeichnen, Doppelklick = 0 dB, Mausrad = ±0.5 dB)",
        hovered_band + 1,
        hb_f,
        hb_g,
        geq_band_tooltip(hb_f)
    ));

    changed
}

fn render_xtec_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    theme: RackTheme,
    inner_w: f32,
) -> bool {
    let mut changed = false;
    let t = slot.fx_type;
    let vis_h = 48.0;
    let (vrect, vresp) = ui.allocate_exact_size(Vec2::new(inner_w.min(480.0), vis_h), Sense::hover());
    if ui.is_rect_visible(vrect) {
        let p = ui.painter();
        p.rect_filled(vrect, 3.0, Color32::from_rgb(10, 17, 26));
        p.rect_stroke(vrect, 3.0, Stroke::new(1.0_f32, theme.accent), StrokeKind::Inside);
        let plot = vrect.shrink2(Vec2::new(8.0, 6.0));
        let mid_y = plot.center().y;
        p.line_segment(
            [Pos2::new(plot.left(), mid_y), Pos2::new(plot.right(), mid_y)],
            Stroke::new(0.8_f32, Color32::from_rgb(55, 78, 108)),
        );

        let bands: Vec<EqBand> = if t == FxType::XtecEq1 {
            let low_f = slot.rev_low_cut_hz.clamp(20.0, 120.0);
            let low_b = slot.dyn_input_db.clamp(0.0, 12.0);
            let low_a = -slot.dyn_extra.clamp(0.0, 1.0) * 12.0;
            let hi_f = slot.mod_tone_hz.clamp(3000.0, 16000.0);
            let hi_b = slot.dyn_output_db.clamp(0.0, 12.0);
            let hi_a = -slot.dyn_knee_or_bias.clamp(0.0, 1.0) * 12.0;
            let bw_q = (0.5 + (1.0 - slot.dyn_attack.clamp(0.0, 1.0)) * 2.2).clamp(0.5, 2.7);
            vec![
                EqBand { mode: EqMode::LShv, freq: low_f, gain_db: low_b, q: 0.707 },
                EqBand { mode: EqMode::LShv, freq: low_f * 1.65, gain_db: low_a, q: 0.707 },
                EqBand { mode: EqMode::PEQ, freq: hi_f, gain_db: hi_b, q: bw_q },
                EqBand { mode: EqMode::HShv, freq: 10000.0, gain_db: hi_a, q: 0.707 },
            ]
        } else {
            vec![
                EqBand { mode: EqMode::PEQ, freq: slot.rev_low_cut_hz.clamp(200.0, 1000.0), gain_db: slot.dyn_input_db.clamp(0.0, 10.0), q: 0.9 },
                EqBand { mode: EqMode::PEQ, freq: slot.mod_tone_hz.clamp(200.0, 7000.0), gain_db: slot.dyn_threshold_db.clamp(-10.0, 0.0), q: 1.1 },
                EqBand { mode: EqMode::PEQ, freq: slot.rev_damp_hz.clamp(1500.0, 5000.0), gain_db: slot.dyn_output_db.clamp(0.0, 10.0), q: 0.9 },
            ]
        };

        const STEPS: usize = 72;
        let mut pts = Vec::with_capacity(STEPS);
        for i in 0..STEPS {
            let u = i as f32 / (STEPS - 1) as f32;
            let f = 20.0 * (1000.0_f32).powf(u);
            let db: f32 = bands.iter().map(|b| Biquad::magnitude_db_at(b, f, SAMPLE_RATE)).sum();
            let ny = ((db.clamp(-14.0, 14.0) + 14.0) / 28.0).clamp(0.0, 1.0);
            pts.push(Pos2::new(
                plot.left() + u * plot.width(),
                plot.bottom() - ny * plot.height(),
            ));
        }
        p.add(Shape::line(pts, Stroke::new(2.0_f32, theme.accent)));
    }
    vresp.on_hover_text(if t == FxType::XtecEq1 {
        "Echtzeit-Pultec-EQP-1A-Kurve (zeigt u.a. den typischen Low-Boost+Atten-Dip über 80–150 Hz)"
    } else {
        "Echtzeit-Pultec-MEQ-5 Mitten-EQ-Kurve (Low Peak • Mid Dip • High Peak)"
    });

    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        if t == FxType::XtecEq1 {
            changed |= hw_pro_knob(ui, "LO FREQ", &mut slot.rev_low_cut_hz, 20.0, 120.0, 60.0, "Hz", Color32::from_rgb(200, 210, 224), 32.0, true, false)
                .on_hover_text(fx_param_tooltip(t, "LOW CUT"))
                .changed();
            changed |= hw_pro_knob(ui, "LO BOOST", &mut slot.dyn_input_db, 0.0, 12.0, 3.0, "dB", theme.accent, 34.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "INPUT"))
                .changed();
            changed |= hw_pro_knob(ui, "LO ATTEN", &mut slot.dyn_extra, 0.0, 1.0, 0.25, "%", Color32::from_rgb(245, 130, 95), 34.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "LO ATTEN"))
                .changed();
            changed |= hw_pro_knob(ui, "BANDW", &mut slot.dyn_attack, 0.0, 1.0, 0.5, "", Color32::from_rgb(185, 145, 250), 32.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "BANDWIDTH"))
                .changed();
            changed |= hw_pro_knob(ui, "HI FREQ", &mut slot.mod_tone_hz, 3000.0, 16000.0, 10000.0, "Hz", Color32::from_rgb(80, 195, 250), 32.0, true, false)
                .on_hover_text(fx_param_tooltip(t, "HIGH FREQ"))
                .changed();
            changed |= hw_pro_knob(ui, "HI BOOST", &mut slot.dyn_output_db, 0.0, 12.0, 2.5, "dB", Color32::from_rgb(80, 220, 145), 34.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "OUTPUT"))
                .changed();
            changed |= hw_pro_knob(ui, "HI ATTEN", &mut slot.dyn_knee_or_bias, 0.0, 1.0, 0.1, "%", Color32::from_rgb(245, 175, 55), 34.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "HI ATTEN"))
                .changed();
        } else {
            changed |= hw_pro_knob(ui, "LO FREQ", &mut slot.rev_low_cut_hz, 200.0, 1000.0, 300.0, "Hz", Color32::from_rgb(200, 210, 224), 34.0, true, false)
                .on_hover_text(fx_param_tooltip(t, "LOW CUT"))
                .changed();
            changed |= hw_pro_knob(ui, "LO PEAK", &mut slot.dyn_input_db, 0.0, 10.0, 2.0, "dB", theme.accent, 34.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "INPUT"))
                .changed();
            changed |= hw_pro_knob(ui, "MID FREQ", &mut slot.mod_tone_hz, 200.0, 7000.0, 1000.0, "Hz", Color32::from_rgb(245, 185, 65), 34.0, true, false)
                .on_hover_text(fx_param_tooltip(t, "MID FREQ"))
                .changed();
            changed |= hw_pro_knob(ui, "MID DIP", &mut slot.dyn_threshold_db, -10.0, 0.0, -2.5, "dB", Color32::from_rgb(245, 120, 110), 34.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "MID DIP"))
                .changed();
            changed |= hw_pro_knob(ui, "HI FREQ", &mut slot.rev_damp_hz, 1500.0, 5000.0, 3000.0, "Hz", Color32::from_rgb(80, 195, 250), 34.0, true, false)
                .on_hover_text(fx_param_tooltip(t, "HIGH FREQ"))
                .changed();
            changed |= hw_pro_knob(ui, "HI PEAK", &mut slot.dyn_output_db, 0.0, 10.0, 2.5, "dB", Color32::from_rgb(80, 220, 145), 34.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "OUTPUT"))
                .changed();
        }
    });
    changed
}

fn render_enhancer_faceplate(
    ui: &mut Ui,
    slot: &mut FxSlot,
    in_db: [f32; 2],
    out_db: [f32; 2],
    theme: RackTheme,
    inner_w: f32,
) -> bool {
    let mut changed = false;
    let t = slot.fx_type;

    // Live audio visualizer tailored to each enhancer / saturator / sub / imager
    let (vrect, vresp) = ui.allocate_exact_size(Vec2::new(inner_w.min(480.0), 42.0), Sense::hover());
    if ui.is_rect_visible(vrect) {
        let p = ui.painter();
        p.rect_filled(vrect, 3.0, Color32::from_rgb(12, 16, 22));
        p.rect_stroke(vrect, 3.0, Stroke::new(1.0_f32, theme.accent), StrokeKind::Inside);

        let drv = slot.dyn_extra.clamp(0.0, 1.0);
        let sig_norm = ((in_db[0].max(in_db[1]).max(out_db[0]) + 48.0) / 48.0).clamp(0.15, 1.0);
        let plot = vrect.shrink2(Vec2::new(8.0, 5.0));

        if t == FxType::TubeStage || t == FxType::StereoExciter {
            // Glowing filament + live tanh soft-clipping curve
            let glow_r = 8.0 + drv * 6.0 * sig_norm;
            let c = Pos2::new(plot.left() + 18.0, plot.center().y);
            p.circle_filled(
                c,
                glow_r,
                Color32::from_rgba_unmultiplied(255, 145, 40, (75.0 + drv * 155.0) as u8),
            );
            p.circle_filled(c, 4.5, Color32::from_rgb(255, 215, 120));

            let curve_r = Rect::from_min_max(Pos2::new(plot.left() + 42.0, plot.top()), Pos2::new(plot.left() + 150.0, plot.bottom()));
            let drive = 1.0 + drv * 6.0;
            let bias = if t == FxType::TubeStage { (slot.dyn_knee_or_bias - 0.5) * 0.45 } else { 0.0 };
            let mut pts = Vec::with_capacity(28);
            for i in 0..28 {
                let x = -1.0 + (i as f32 / 27.0) * 2.0;
                let y = ((x * drive + bias).tanh() - bias.tanh()).clamp(-1.0, 1.0);
                pts.push(Pos2::new(
                    curve_r.left() + ((x + 1.0) * 0.5) * curve_r.width(),
                    curve_r.bottom() - ((y + 1.0) * 0.5) * curve_r.height(),
                ));
            }
            p.add(Shape::line(pts, Stroke::new(1.8_f32, theme.accent)));
            p.text(
                Pos2::new(vrect.right() - 8.0, vrect.center().y),
                Align2::RIGHT_CENTER,
                format!("DRIVE {:.0}% • TONE {:.0}Hz", drv * 100.0, slot.mod_tone_hz),
                FontId::monospace(8.5),
                theme.accent,
            );
        } else if t == FxType::WaveDesigner {
            let atk = slot.dyn_extra * 2.0 - 1.0;
            let sus = slot.dyn_knee_or_bias * 2.0 - 1.0;
            let mut pts = Vec::with_capacity(32);
            for i in 0..32 {
                let u = i as f32 / 31.0;
                let base = if u < 0.15 { u / 0.15 } else { (-(u - 0.15) * 4.5).exp() };
                let shaped = if u < 0.25 {
                    base * (1.0 + atk * 0.55)
                } else {
                    base * (1.0 + sus * 0.65)
                } * sig_norm;
                pts.push(Pos2::new(
                    plot.left() + u * plot.width(),
                    plot.bottom() - shaped.clamp(0.0, 1.0) * plot.height(),
                ));
            }
            p.add(Shape::line(pts, Stroke::new(2.0_f32, theme.accent)));
            p.text(
                Pos2::new(vrect.right() - 8.0, vrect.top() + 9.0),
                Align2::RIGHT_CENTER,
                format!("ATK {:+.0}% • SUS {:+.0}%", atk * 100.0, sus * 100.0),
                FontId::monospace(8.5),
                theme.accent,
            );
        } else if t == FxType::SubOctaver {
            let bars = [
                ("DIRECT", slot.fx_mix * sig_norm, Color32::from_rgb(80, 195, 250)),
                ("-1 OCT", slot.dyn_extra * sig_norm, theme.accent),
                ("-2 OCT", slot.dyn_knee_or_bias * sig_norm, Color32::from_rgb(245, 175, 55)),
            ];
            let bw = (plot.width() - 20.0) / 3.0;
            for (idx, (lbl, amp, col)) in bars.iter().enumerate() {
                let x0 = plot.left() + idx as f32 * (bw + 8.0);
                let fill_w = amp.clamp(0.02, 1.0) * bw;
                p.rect_filled(Rect::from_min_max(Pos2::new(x0, plot.top() + 8.0), Pos2::new(x0 + bw, plot.bottom() - 2.0)), 2.0, Color32::from_rgb(22, 26, 36));
                p.rect_filled(Rect::from_min_max(Pos2::new(x0, plot.top() + 8.0), Pos2::new(x0 + fill_w, plot.bottom() - 2.0)), 2.0, *col);
                p.text(Pos2::new(x0 + 2.0, plot.top() + 3.0), Align2::LEFT_CENTER, *lbl, FontId::monospace(7.5), *col);
            }
        } else if t == FxType::StereoImager {
            let c = plot.center();
            let half_span = (plot.width() * 0.42) * drv;
            let bal_x = c.x + (slot.dyn_knee_or_bias - 0.5) * plot.width() * 0.35;
            p.line_segment(
                [Pos2::new(c.x - half_span, c.y), Pos2::new(c.x + half_span, c.y)],
                Stroke::new(3.5_f32, theme.accent),
            );
            p.circle_filled(Pos2::new(bal_x, c.y), 4.5, Color32::from_rgb(245, 200, 75));
            p.text(
                Pos2::new(plot.left() + 4.0, plot.top() + 7.0),
                Align2::LEFT_CENTER,
                format!("M/S WIDTH {:.0}%", drv * 200.0),
                FontId::monospace(8.5),
                theme.text_primary,
            );
        }
    }
    vresp.on_hover_text("Echtzeit-Signalverarbeitungsanzeige des Prozessors");

    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| match t {
        FxType::WaveDesigner => {
            changed |= hw_pro_knob(ui, "ATTACK", &mut slot.dyn_extra, 0.0, 1.0, 0.5, "%", theme.accent, 38.0, false, true)
                .on_hover_text(fx_param_tooltip(t, "ATTACK"))
                .changed();
            changed |= hw_pro_knob(ui, "SUSTAIN", &mut slot.dyn_knee_or_bias, 0.0, 1.0, 0.5, "%", Color32::from_rgb(80, 195, 250), 38.0, false, true)
                .on_hover_text(fx_param_tooltip(t, "SUSTAIN"))
                .changed();
            changed |= hw_pro_knob(ui, "GAIN", &mut slot.dyn_output_db, -12.0, 12.0, 0.0, "dB", Color32::from_rgb(245, 185, 55), 38.0, false, true)
                .on_hover_text(fx_param_tooltip(t, "GAIN"))
                .changed();
            changed |= hw_pro_knob(ui, "MIX", &mut slot.fx_mix, 0.0, 1.0, 1.0, "%", Color32::from_rgb(200, 215, 230), 36.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "MIX"))
                .changed();
        }
        FxType::StereoExciter | FxType::TubeStage => {
            changed |= hw_pro_knob(ui, "DRIVE", &mut slot.dyn_extra, 0.0, 1.0, 0.5, "%", theme.accent, 38.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "DRIVE"))
                .changed();
            changed |= hw_pro_knob(ui, "TONE", &mut slot.mod_tone_hz, 1200.0, 12000.0, 4500.0, "Hz", Color32::from_rgb(80, 195, 250), 38.0, true, false)
                .on_hover_text(fx_param_tooltip(t, "TONE"))
                .changed();
            if t == FxType::TubeStage {
                changed |= hw_pro_knob(ui, "BIAS", &mut slot.dyn_knee_or_bias, 0.0, 1.0, 0.5, "", Color32::from_rgb(245, 185, 55), 36.0, false, true)
                    .on_hover_text(fx_param_tooltip(t, "BIAS"))
                    .changed();
                changed |= hw_pro_knob(ui, "OUTPUT", &mut slot.dyn_output_db, -12.0, 12.0, 0.0, "dB", Color32::from_rgb(80, 220, 145), 36.0, false, true)
                    .on_hover_text(fx_param_tooltip(t, "OUTPUT"))
                    .changed();
            }
            changed |= hw_pro_knob(ui, "MIX", &mut slot.fx_mix, 0.0, 1.0, 0.8, "%", Color32::from_rgb(200, 215, 230), 36.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "MIX"))
                .changed();
        }
        FxType::SubOctaver => {
            changed |= hw_pro_knob(ui, "-1 OCT", &mut slot.dyn_extra, 0.0, 1.0, 0.5, "%", theme.accent, 38.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "-1 OCT"))
                .changed();
            changed |= hw_pro_knob(ui, "-2 OCT", &mut slot.dyn_knee_or_bias, 0.0, 1.0, 0.25, "%", Color32::from_rgb(245, 175, 55), 38.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "-2 OCT"))
                .changed();
            changed |= hw_pro_knob(ui, "DIRECT", &mut slot.fx_mix, 0.0, 1.0, 1.0, "%", Color32::from_rgb(80, 195, 250), 38.0, false, false)
                .on_hover_text(fx_param_tooltip(t, "DIRECT"))
                .changed();
        }
        FxType::StereoImager => {
            changed |= hw_pro_knob(ui, "WIDTH", &mut slot.dyn_extra, 0.0, 1.0, 0.65, "%", theme.accent, 40.0, false, true)
                .on_hover_text(fx_param_tooltip(t, "WIDTH"))
                .changed();
            changed |= hw_pro_knob(ui, "BALANCE", &mut slot.dyn_knee_or_bias, 0.0, 1.0, 0.5, "", Color32::from_rgb(245, 185, 55), 38.0, false, true)
                .on_hover_text(fx_param_tooltip(t, "BALANCE"))
                .changed();
            changed |= hw_pro_knob(ui, "OUTPUT", &mut slot.dyn_output_db, -12.0, 12.0, 0.0, "dB", Color32::from_rgb(80, 220, 145), 38.0, false, true)
                .on_hover_text(fx_param_tooltip(t, "OUTPUT"))
                .changed();
        }
        _ => {}
    });

    changed
}

/// Labels for the 6 hardware TFT encoders when `TftMainPage::Effects` is active.
/// In Rack Home view they navigate slots/types/presets; in FX Detail view they mirror the real X32
/// Layer 1 / Layer 2 parameter controls of the active effect.
pub fn fx_encoder_labels(
    console: &ConsoleState,
    active_slot: usize,
    fx_preset_idx: &[usize; 8],
    fx_home_view: bool,
    fx_enc_layer: u8,
) -> [String; 6] {
    let slot_idx = active_slot.min(7);
    let slot = &console.fx_rack.slots[slot_idx];
    if fx_home_view {
        let presets = presets_for_fx(slot.fx_type);
        let p_idx = fx_preset_idx[slot_idx].min(presets.len().saturating_sub(1));
        let route_lbl = if slot_idx >= 4 || slot.insert_mode {
            "Insert".to_string()
        } else if let FxSource::MixBus(b) = slot.source_left {
            format!("Bus {}", b + 1)
        } else {
            "Send".to_string()
        };
        let mode_btn = if slot_idx >= 4 {
            "—".to_string()
        } else if slot.insert_mode {
            "Insert".to_string()
        } else {
            "Send/Rtn".to_string()
        };
        return [
            format!("Slot FX{}", slot_idx + 1),
            slot.fx_type.short_label().to_string(),
            presets[p_idx].name.chars().take(10).collect(),
            route_lbl,
            mode_btn,
            "Öffnen".to_string(),
        ];
    }

    let l2 = fx_enc_layer != 0;
    match slot.fx_type {
        FxType::LeisureComp => {
            let gain = ((slot.dyn_input_db + 12.0_f32) / 36.0_f32 * 100.0_f32).clamp(0.0_f32, 100.0_f32);
            let peak = (-slot.dyn_threshold_db / 36.0_f32 * 100.0_f32).clamp(0.0_f32, 100.0_f32);
            [
                if slot.fx_active { "Active ON" } else { "Bypass" }.to_string(),
                format!("Gain {:.0}", gain),
                format!("Peak {:.0}", peak),
                if slot.dyn_knee_or_bias >= 0.5_f32 { "LIMIT" } else { "COMP" }.to_string(),
                format!("Out {:+.1}dB", slot.dyn_output_db),
                "FX Home".to_string(),
            ]
        }
        FxType::SoundMaxer => {
            if !l2 {
                [
                    format!("A Lo {:.1}", slot.maxer_lo_a),
                    format!("A Prc {:.1}", slot.maxer_proc_a),
                    format!("A {:+.1}dB", slot.maxer_gain_a),
                    format!("B Lo {:.1}", slot.maxer_lo_b),
                    format!("B Prc {:.1}", slot.maxer_proc_b),
                    "Layer 1/2".to_string(),
                ]
            } else {
                [
                    if slot.fx_active { "Ch A IN" } else { "Ch A OFF" }.to_string(),
                    if slot.fx_active_b { "Ch B IN" } else { "Ch B OFF" }.to_string(),
                    format!("B {:+.1}dB", slot.maxer_gain_b),
                    "—".to_string(),
                    "Layer 2/2".to_string(),
                    "FX Home".to_string(),
                ]
            }
        }
        FxType::StereoEnhancer => {
            if !l2 {
                [
                    format!("Out {:+.1}", slot.enh_out_gain_db),
                    format!("Sprd {:.0}%", slot.enh_spread),
                    format!("Bass {:.0}%", slot.enh_bass_gain),
                    format!("BFrq {:.0}", slot.enh_bass_freq),
                    format!("Mid {:.0}%", slot.enh_mid_gain),
                    "Layer 1/2".to_string(),
                ]
            } else {
                [
                    format!("MidQ {:.0}", slot.enh_mid_q),
                    format!("Hi {:.0}%", slot.enh_hi_gain),
                    format!("HFrq {:.0}", slot.enh_hi_freq),
                    if slot.enh_solo { "Solo ON" } else { "Solo OFF" }.to_string(),
                    "Layer 2/2".to_string(),
                    "FX Home".to_string(),
                ]
            }
        }
        FxType::XtecEq5 => {
            if !l2 {
                [
                    format!("LoB {:.1}", slot.dyn_input_db),
                    format!("LoF {:.0}", slot.rev_low_cut_hz),
                    format!("MidC {:.1}", -slot.dyn_threshold_db),
                    format!("MidF {:.0}", slot.mod_tone_hz),
                    format!("HiB {:.1}", slot.dyn_output_db),
                    "Layer 1/2".to_string(),
                ]
            } else {
                [
                    format!("HiF {:.1}k", slot.rev_damp_hz / 1000.0_f32),
                    format!("Gain {:+.1}", slot.xtec_gain_db),
                    if slot.fx_active { "Active" } else { "Bypass" }.to_string(),
                    if slot.xtec_transformer { "Trf ON" } else { "Trf OFF" }.to_string(),
                    "Layer 2/2".to_string(),
                    "FX Home".to_string(),
                ]
            }
        }
        FxType::FairComp => {
            if !l2 {
                let thr = (-slot.dyn_threshold_db / 3.6_f32).clamp(0.0_f32, 10.0_f32);
                let tc = ((slot.dyn_release * 5.0_f32).round() as usize + 1).clamp(1, 6);
                [
                    format!("In {:+.1}dB", slot.dyn_input_db),
                    format!("Thr {:.1}", thr),
                    format!("Time {tc}"),
                    format!("Bias {:.0}%", slot.fair_bias_pct),
                    format!("Bal {:.0}%", slot.fair_balance_pct),
                    "Layer 1/2".to_string(),
                ]
            } else {
                [
                    format!("Out {:+.1}", slot.dyn_output_db),
                    if slot.fx_active { "ON" } else { "Bypass" }.to_string(),
                    if slot.fair_ms_mode { "M/S" } else { "Stereo" }.to_string(),
                    "—".to_string(),
                    "Layer 2/2".to_string(),
                    "FX Home".to_string(),
                ]
            }
        }
        FxType::GuitarAmp => {
            if !l2 {
                [
                    format!("Pre {:.1}", slot.amp_preamp),
                    format!("Buzz {:.1}", slot.amp_buzz),
                    format!("Pnch {:.1}", slot.amp_punch),
                    format!("Crch {:.1}", slot.amp_crunch),
                    format!("Drv {:.1}", slot.amp_drive),
                    "Layer 1/2".to_string(),
                ]
            } else {
                [
                    format!("Lvl {:.1}", slot.amp_level),
                    format!("Low {:.1}", slot.amp_low),
                    format!("High {:.1}", slot.amp_high),
                    if slot.amp_cabinet { "Cab ON" } else { "Cab OFF" }.to_string(),
                    "Layer 2/2".to_string(),
                    "FX Home".to_string(),
                ]
            }
        }
        FxType::UltimoComp => [
            if slot.fx_active { "ON" } else { "Bypass" }.to_string(),
            format!("In {:+.1}dB", slot.dyn_input_db),
            format!("Out {:+.1}", slot.dyn_output_db),
            format!("Att {:.1}", 1.0_f32 + slot.dyn_attack * 6.0_f32),
            format!("Rel {:.1}", 1.0_f32 + slot.dyn_release * 6.0_f32),
            "FX Home".to_string(),
        ],
        FxType::HallReverb
        | FxType::VintageReverb
        | FxType::PlateReverb
        | FxType::VintageRoom
        | FxType::Ambience
        | FxType::GatedReverb
        | FxType::ReverseReverb => [
            format!("Pre {:.0}ms", slot.rev_pre_delay_ms),
            format!("Dec {:.1}s", slot.rev_decay_s),
            format!("Size {:.2}", slot.rev_size),
            format!("Mod {:.0}%", slot.rev_mod_depth * 100.0_f32),
            format!("Dmp {:.1}k", slot.rev_damp_hz / 1000.0_f32),
            "FX Home".to_string(),
        ],
        FxType::StereoDelay
        | FxType::ThreeTapDelay
        | FxType::ModulationDelay
        | FxType::DelayChamber
        | FxType::ChorusChamber
        | FxType::FlangerChamber
        | FxType::DelayChorus
        | FxType::DelayFlanger => [
            format!("L {:.0}ms", slot.dly_time_l_ms),
            format!("R {:.0}ms", slot.dly_time_r_ms),
            format!("FB {:.0}%", slot.dly_feedback * 100.0_f32),
            format!("Bal {:+.0}%", slot.combo_balance),
            format!("HiC {:.1}k", slot.dly_feed_hi_cut_hz / 1000.0_f32),
            "FX Home".to_string(),
        ],
        _ => [
            format!("FX{}", slot_idx + 1),
            slot.fx_type.short_label().to_string(),
            if slot.fx_active { "Active ON" } else { "Bypass" }.to_string(),
            format!("Mix {:.0}%", slot.fx_mix * 100.0_f32),
            format!("Out {:+.1}", slot.dyn_output_db),
            "FX Home".to_string(),
        ],
    }
}

/// Interactive 6 hardware encoders below the TFT when `TftMainPage::Effects` is active:
/// - In Rack Home view: Slot / Type / Preset / Bus / Send-Insert / Open Detail.
/// - In FX Detail view: Real X32 parameter Layer 1 / Layer 2 encoders matching the active effect!
#[allow(clippy::too_many_arguments)]
pub fn render_fx_bottom_encoders(
    ui: &mut Ui,
    console: &mut ConsoleState,
    active_slot: &mut usize,
    fx_home_view: &mut bool,
    browser_open: &mut bool,
    fx_enc_layer: &mut u8,
    fx_preset_idx: &mut [usize; 8],
    col_rect: impl Fn(usize) -> Rect,
    knob_size: f32,
    btn_sz: Vec2,
) -> bool {
    let mut changed = false;
    let slot_idx = (*active_slot).min(7);

    if *fx_home_view {
        const SLOT_LABELS: [&str; 8] = ["FX1", "FX2", "FX3", "FX4", "FX5", "FX6", "FX7", "FX8"];
        ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
            ui.vertical_centered(|ui| {
                if discrete_knob(
                    ui, "fx_slot_enc", "Slot", active_slot, &SLOT_LABELS,
                    Color32::from_rgb(80, 185, 250), knob_size,
                ).changed() {
                    *browser_open = false;
                    *fx_enc_layer = 0;
                }
            });
        });

        let s_idx = (*active_slot).min(7);
        let slot = &mut console.fx_rack.slots[s_idx];

        let mut type_i = FxType::ALL.iter().position(|&x| x == slot.fx_type).unwrap_or(0);
        ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
            ui.vertical_centered(|ui| {
                let kn_r = discrete_knob(
                    ui, "fx_typ", "Typ", &mut type_i, &FxType::SHORT_LABELS,
                    Color32::from_rgb(205, 115, 225), knob_size,
                );
                if kn_r.changed() {
                    slot.fx_type = FxType::ALL[type_i.min(FxType::ALL.len() - 1)];
                    slot.insert_mode = if s_idx >= 4 { true } else { !slot.fx_type.is_send_effect() };
                    apply_fx_default(slot);
                    fx_preset_idx[s_idx] = 0;
                    *fx_enc_layer = 0;
                    changed = true;
                }
            });
        });

        let presets = presets_for_fx(slot.fx_type);
        let preset_names: Vec<&str> = presets.iter().map(|p| p.name).collect();
        let mut p_idx = fx_preset_idx[s_idx].min(presets.len().saturating_sub(1));
        ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
            ui.vertical_centered(|ui| {
                if discrete_knob(
                    ui, ("fx_pre_enc", s_idx, slot.fx_type as usize), "Preset", &mut p_idx,
                    &preset_names, Color32::from_rgb(80, 220, 145), knob_size,
                ).changed() {
                    (presets[p_idx].apply)(slot);
                    fx_preset_idx[s_idx] = p_idx;
                    changed = true;
                }
            });
        });

        ui.scope_builder(UiBuilder::new().max_rect(col_rect(3)), |ui| {
            ui.vertical_centered(|ui| {
                if s_idx < 4 && !slot.insert_mode {
                    let mut bus_i = match slot.source_left {
                        FxSource::MixBus(b) if (12..16).contains(&b) => b - 12,
                        _ => s_idx.min(3),
                    };
                    const BUS_LABELS: [&str; 4] = ["Bus 13", "Bus 14", "Bus 15", "Bus 16"];
                    if discrete_knob(
                        ui, ("fx_src_enc", s_idx), "Bus", &mut bus_i, &BUS_LABELS,
                        Color32::from_rgb(245, 175, 45), knob_size,
                    ).changed() {
                        let src = FxSource::MixBus(12 + bus_i.min(3));
                        slot.source_left = src;
                        slot.source_right = src;
                        changed = true;
                    }
                } else {
                    ui.add_space(12.0_f32);
                    ui.label(RichText::new("Insert").monospace().size(9.0_f32).color(Color32::from_rgb(155, 172, 195)));
                }
            });
        });

        ui.scope_builder(UiBuilder::new().max_rect(col_rect(4)), |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(10.0_f32);
                if s_idx < 4 {
                    if led_button(
                        ui,
                        if slot.insert_mode { "INSERT" } else { "SEND" },
                        slot.insert_mode,
                        LedColor::Amber,
                        btn_sz,
                        false,
                    ).clicked() {
                        slot.insert_mode = !slot.insert_mode;
                        changed = true;
                    }
                }
            });
        });

        ui.scope_builder(UiBuilder::new().max_rect(col_rect(5)), |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(10.0_f32);
                if led_button(ui, "ÖFFNEN", false, LedColor::Cyan, btn_sz, false).clicked() {
                    *fx_home_view = false;
                    *browser_open = false;
                    *fx_enc_layer = 0;
                }
            });
        });
        return changed;
    }

    // --- FX DETAIL VIEW: Real X32 Parameter Encoders (Layer 1 / Layer 2) ---
    let slot = &mut console.fx_rack.slots[slot_idx];
    let l2 = *fx_enc_layer != 0;
    let c_cyan = Color32::from_rgb(80, 185, 250);
    let c_amb = Color32::from_rgb(245, 175, 45);
    let c_grn = Color32::from_rgb(80, 220, 145);

    let layer_btn = |ui: &mut Ui, col: usize, layer: &mut u8| {
        ui.scope_builder(UiBuilder::new().max_rect(col_rect(col)), |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(10.0_f32);
                let lbl = if *layer == 0 { "LYR 1/2" } else { "LYR 2/2" };
                if led_button(ui, lbl, *layer != 0, LedColor::Amber, btn_sz, false).clicked() {
                    *layer = if *layer == 0 { 1 } else { 0 };
                }
            });
        });
    };
    let home_btn = |ui: &mut Ui, col: usize, home: &mut bool, br: &mut bool, layer: &mut u8| {
        ui.scope_builder(UiBuilder::new().max_rect(col_rect(col)), |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(10.0_f32);
                if led_button(ui, "FX HOME", false, LedColor::Cyan, btn_sz, false).clicked() {
                    *home = true;
                    *br = false;
                    *layer = 0;
                }
            });
        });
    };

    match slot.fx_type {
        FxType::LeisureComp => {
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(10.0_f32);
                    if led_button(ui, "ACTIVE", slot.fx_active, LedColor::Amber, btn_sz, false).clicked() {
                        slot.fx_active = !slot.fx_active;
                        changed = true;
                    }
                });
            });
            let mut gain_v = ((slot.dyn_input_db + 12.0_f32) / 36.0_f32 * 100.0_f32).clamp(0.0_f32, 100.0_f32);
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                ui.vertical_centered(|ui| {
                    if rotary_knob_hardware_plain(ui, "Gain", &mut gain_v, 0.0_f32, 100.0_f32, 40.0_f32, "", c_amb, knob_size).changed() {
                        slot.dyn_input_db = (gain_v / 100.0_f32) * 36.0_f32 - 12.0_f32;
                        changed = true;
                    }
                });
            });
            let mut peak_v = (-slot.dyn_threshold_db / 36.0_f32 * 100.0_f32).clamp(0.0_f32, 100.0_f32);
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                ui.vertical_centered(|ui| {
                    if rotary_knob_hardware_plain(ui, "Peak", &mut peak_v, 0.0_f32, 100.0_f32, 30.0_f32, "", c_amb, knob_size).changed() {
                        slot.dyn_threshold_db = -(peak_v / 100.0_f32) * 36.0_f32;
                        changed = true;
                    }
                });
            });
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(3)), |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(10.0_f32);
                    let lim = slot.dyn_knee_or_bias >= 0.5_f32;
                    if led_button(ui, if lim { "LIMIT" } else { "COMP" }, lim, LedColor::Red, btn_sz, false).clicked() {
                        slot.dyn_knee_or_bias = if lim { 0.0_f32 } else { 1.0_f32 };
                        changed = true;
                    }
                });
            });
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(4)), |ui| {
                ui.vertical_centered(|ui| {
                    changed |= rotary_knob_hardware_plain(ui, "Out", &mut slot.dyn_output_db, -18.0_f32, 6.0_f32, 0.0_f32, "dB", c_grn, knob_size).changed();
                });
            });
            home_btn(ui, 5, fx_home_view, browser_open, fx_enc_layer);
        }
        FxType::SoundMaxer => {
            if !l2 {
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "A Lo", &mut slot.maxer_lo_a, 0.0_f32, 10.0_f32, 2.5_f32, "", c_amb, knob_size).changed();
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "A Prc", &mut slot.maxer_proc_a, 0.0_f32, 10.0_f32, 3.5_f32, "", c_amb, knob_size).changed();
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "A Gain", &mut slot.maxer_gain_a, -12.0_f32, 12.0_f32, 0.0_f32, "dB", c_grn, knob_size).changed();
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(3)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "B Lo", &mut slot.maxer_lo_b, 0.0_f32, 10.0_f32, 2.5_f32, "", c_cyan, knob_size).changed();
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(4)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "B Prc", &mut slot.maxer_proc_b, 0.0_f32, 10.0_f32, 3.5_f32, "", c_cyan, knob_size).changed();
                    });
                });
                layer_btn(ui, 5, fx_enc_layer);
            } else {
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(10.0_f32);
                        if led_button(ui, "CH A IN", slot.fx_active, LedColor::Amber, btn_sz, false).clicked() {
                            slot.fx_active = !slot.fx_active;
                            changed = true;
                        }
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(10.0_f32);
                        if led_button(ui, "CH B IN", slot.fx_active_b, LedColor::Amber, btn_sz, false).clicked() {
                            slot.fx_active_b = !slot.fx_active_b;
                            changed = true;
                        }
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "B Gain", &mut slot.maxer_gain_b, -12.0_f32, 12.0_f32, 0.0_f32, "dB", c_grn, knob_size).changed();
                    });
                });
                layer_btn(ui, 4, fx_enc_layer);
                home_btn(ui, 5, fx_home_view, browser_open, fx_enc_layer);
            }
        }
        FxType::StereoEnhancer => {
            if !l2 {
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "Out", &mut slot.enh_out_gain_db, -12.0_f32, 12.0_f32, 0.0_f32, "dB", c_grn, knob_size).changed();
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "Spread", &mut slot.enh_spread, 0.0_f32, 100.0_f32, 50.0_f32, "%", c_cyan, knob_size).changed();
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "Bass", &mut slot.enh_bass_gain, 0.0_f32, 100.0_f32, 30.0_f32, "%", c_amb, knob_size).changed();
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(3)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "BFrq", &mut slot.enh_bass_freq, 1.0_f32, 50.0_f32, 25.0_f32, "", c_amb, knob_size).changed();
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(4)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "Mid", &mut slot.enh_mid_gain, 0.0_f32, 100.0_f32, 20.0_f32, "%", c_cyan, knob_size).changed();
                    });
                });
                layer_btn(ui, 5, fx_enc_layer);
            } else {
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "MidQ", &mut slot.enh_mid_q, 1.0_f32, 50.0_f32, 25.0_f32, "", c_cyan, knob_size).changed();
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "Hi", &mut slot.enh_hi_gain, 0.0_f32, 100.0_f32, 30.0_f32, "%", c_amb, knob_size).changed();
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "HFrq", &mut slot.enh_hi_freq, 1.0_f32, 50.0_f32, 25.0_f32, "", c_amb, knob_size).changed();
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(3)), |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(10.0_f32);
                        if led_button(ui, "SOLO", slot.enh_solo, LedColor::Amber, btn_sz, false).clicked() {
                            slot.enh_solo = !slot.enh_solo;
                            changed = true;
                        }
                    });
                });
                layer_btn(ui, 4, fx_enc_layer);
                home_btn(ui, 5, fx_home_view, browser_open, fx_enc_layer);
            }
        }
        FxType::XtecEq5 => {
            if !l2 {
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "LoBst", &mut slot.dyn_input_db, 0.0_f32, 10.0_f32, 2.0_f32, "", c_amb, knob_size).changed();
                    });
                });
                const LF: [f32; 5] = [200.0, 300.0, 500.0, 700.0, 1000.0];
                const LFL: [&str; 5] = ["200", "300", "500", "700", "1k"];
                let mut lfi = LF.iter().enumerate().min_by(|(_, a), (_, b)| ((**a - slot.rev_low_cut_hz).abs()).total_cmp(&((**b - slot.rev_low_cut_hz).abs()))).map(|(i, _)| i).unwrap_or(1);
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                    ui.vertical_centered(|ui| {
                        if discrete_knob(ui, ("eq5_b_lf", slot_idx), "LoF", &mut lfi, &LFL, c_cyan, knob_size).changed() {
                            slot.rev_low_cut_hz = LF[lfi];
                            changed = true;
                        }
                    });
                });
                let mut mc = (-slot.dyn_threshold_db).clamp(0.0_f32, 10.0_f32);
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                    ui.vertical_centered(|ui| {
                        if rotary_knob_hardware_plain(ui, "MidC", &mut mc, 0.0_f32, 10.0_f32, 2.5_f32, "", c_amb, knob_size).changed() {
                            slot.dyn_threshold_db = -mc;
                            changed = true;
                        }
                    });
                });
                const MF: [f32; 11] = [200.0, 300.0, 500.0, 700.0, 1000.0, 1500.0, 2000.0, 3000.0, 4000.0, 5000.0, 7000.0];
                const MFL: [&str; 11] = ["200", "300", "500", "700", "1k", "1.5k", "2k", "3k", "4k", "5k", "7k"];
                let mut mfi = MF.iter().enumerate().min_by(|(_, a), (_, b)| ((**a - slot.mod_tone_hz).abs()).total_cmp(&((**b - slot.mod_tone_hz).abs()))).map(|(i, _)| i).unwrap_or(4);
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(3)), |ui| {
                    ui.vertical_centered(|ui| {
                        if discrete_knob(ui, ("eq5_b_mf", slot_idx), "MidF", &mut mfi, &MFL, c_cyan, knob_size).changed() {
                            slot.mod_tone_hz = MF[mfi];
                            changed = true;
                        }
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(4)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "HiBst", &mut slot.dyn_output_db, 0.0_f32, 10.0_f32, 2.5_f32, "", c_grn, knob_size).changed();
                    });
                });
                layer_btn(ui, 5, fx_enc_layer);
            } else {
                const HF: [f32; 5] = [1500.0, 2000.0, 3000.0, 4000.0, 5000.0];
                const HFL: [&str; 5] = ["1.5k", "2k", "3k", "4k", "5k"];
                let mut hfi = HF.iter().enumerate().min_by(|(_, a), (_, b)| ((**a - slot.rev_damp_hz).abs()).total_cmp(&((**b - slot.rev_damp_hz).abs()))).map(|(i, _)| i).unwrap_or(2);
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
                    ui.vertical_centered(|ui| {
                        if discrete_knob(ui, ("eq5_b_hf", slot_idx), "HiF", &mut hfi, &HFL, c_cyan, knob_size).changed() {
                            slot.rev_damp_hz = HF[hfi];
                            changed = true;
                        }
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "Gain", &mut slot.xtec_gain_db, -12.0_f32, 12.0_f32, 0.0_f32, "dB", c_grn, knob_size).changed();
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(10.0_f32);
                        if led_button(ui, "ACTIVE", slot.fx_active, LedColor::Amber, btn_sz, false).clicked() {
                            slot.fx_active = !slot.fx_active;
                            changed = true;
                        }
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(3)), |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(10.0_f32);
                        if led_button(ui, "TRANSF", slot.xtec_transformer, LedColor::Red, btn_sz, false).clicked() {
                            slot.xtec_transformer = !slot.xtec_transformer;
                            changed = true;
                        }
                    });
                });
                layer_btn(ui, 4, fx_enc_layer);
                home_btn(ui, 5, fx_home_view, browser_open, fx_enc_layer);
            }
        }
        FxType::FairComp => {
            if !l2 {
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "In", &mut slot.dyn_input_db, -20.0_f32, 0.0_f32, 0.0_f32, "dB", c_amb, knob_size).changed();
                    });
                });
                let mut thr = (-slot.dyn_threshold_db / 3.6_f32).clamp(0.0_f32, 10.0_f32);
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                    ui.vertical_centered(|ui| {
                        if rotary_knob_hardware_plain(ui, "Thr", &mut thr, 0.0_f32, 10.0_f32, 3.0_f32, "", c_amb, knob_size).changed() {
                            slot.dyn_threshold_db = -(thr * 3.6_f32);
                            changed = true;
                        }
                    });
                });
                let mut tc = ((slot.dyn_release * 5.0_f32).round() as usize).min(5);
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                    ui.vertical_centered(|ui| {
                        if discrete_knob(ui, ("fair_b_tc", slot_idx), "Time", &mut tc, &["1", "2", "3", "4", "5", "6"], c_cyan, knob_size).changed() {
                            slot.dyn_release = tc as f32 / 5.0_f32;
                            changed = true;
                        }
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(3)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "Bias", &mut slot.fair_bias_pct, 0.0_f32, 100.0_f32, 50.0_f32, "%", c_grn, knob_size).changed();
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(4)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "Bal", &mut slot.fair_balance_pct, 0.0_f32, 100.0_f32, 50.0_f32, "%", c_grn, knob_size).changed();
                    });
                });
                layer_btn(ui, 5, fx_enc_layer);
            } else {
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "Out", &mut slot.dyn_output_db, -18.0_f32, 6.0_f32, 0.0_f32, "dB", c_grn, knob_size).changed();
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(10.0_f32);
                        if led_button(ui, "ON", slot.fx_active, LedColor::Amber, btn_sz, false).clicked() {
                            slot.fx_active = !slot.fx_active;
                            changed = true;
                        }
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(10.0_f32);
                        if led_button(ui, if slot.fair_ms_mode { "M/S" } else { "STEREO" }, slot.fair_ms_mode, LedColor::Cyan, btn_sz, false).clicked() {
                            slot.fair_ms_mode = !slot.fair_ms_mode;
                            changed = true;
                        }
                    });
                });
                layer_btn(ui, 4, fx_enc_layer);
                home_btn(ui, 5, fx_home_view, browser_open, fx_enc_layer);
            }
        }
        FxType::GuitarAmp => {
            if !l2 {
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "Pre", &mut slot.amp_preamp, 0.0_f32, 10.0_f32, 6.5_f32, "", c_amb, knob_size).changed();
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "Buzz", &mut slot.amp_buzz, 0.0_f32, 10.0_f32, 4.5_f32, "", c_amb, knob_size).changed();
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "Pnch", &mut slot.amp_punch, 0.0_f32, 10.0_f32, 5.5_f32, "", c_cyan, knob_size).changed();
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(3)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "Crch", &mut slot.amp_crunch, 0.0_f32, 10.0_f32, 5.5_f32, "", c_cyan, knob_size).changed();
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(4)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "Drive", &mut slot.amp_drive, 0.0_f32, 10.0_f32, 5.0_f32, "", c_grn, knob_size).changed();
                    });
                });
                layer_btn(ui, 5, fx_enc_layer);
            } else {
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "Level", &mut slot.amp_level, 0.0_f32, 10.0_f32, 5.0_f32, "", c_grn, knob_size).changed();
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "Low", &mut slot.amp_low, 0.0_f32, 10.0_f32, 5.0_f32, "", c_amb, knob_size).changed();
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                    ui.vertical_centered(|ui| {
                        changed |= rotary_knob_hardware_plain(ui, "High", &mut slot.amp_high, 0.0_f32, 10.0_f32, 5.0_f32, "", c_cyan, knob_size).changed();
                    });
                });
                ui.scope_builder(UiBuilder::new().max_rect(col_rect(3)), |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(10.0_f32);
                        if led_button(ui, "CABINET", slot.amp_cabinet, LedColor::Green, btn_sz, false).clicked() {
                            slot.amp_cabinet = !slot.amp_cabinet;
                            changed = true;
                        }
                    });
                });
                layer_btn(ui, 4, fx_enc_layer);
                home_btn(ui, 5, fx_home_view, browser_open, fx_enc_layer);
            }
        }
        FxType::UltimoComp => {
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(10.0_f32);
                    if led_button(ui, "ON", slot.fx_active, LedColor::Amber, btn_sz, false).clicked() {
                        slot.fx_active = !slot.fx_active;
                        changed = true;
                    }
                });
            });
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                ui.vertical_centered(|ui| {
                    changed |= rotary_knob_hardware_plain(ui, "In", &mut slot.dyn_input_db, -12.0_f32, 24.0_f32, 0.0_f32, "dB", c_amb, knob_size).changed();
                });
            });
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                ui.vertical_centered(|ui| {
                    changed |= rotary_knob_hardware_plain(ui, "Out", &mut slot.dyn_output_db, -12.0_f32, 18.0_f32, 0.0_f32, "dB", c_grn, knob_size).changed();
                });
            });
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(3)), |ui| {
                ui.vertical_centered(|ui| {
                    changed |= rotary_knob_hardware_plain(ui, "Att", &mut slot.dyn_attack, 0.0_f32, 1.0_f32, 0.5_f32, "", c_cyan, knob_size).changed();
                });
            });
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(4)), |ui| {
                ui.vertical_centered(|ui| {
                    changed |= rotary_knob_hardware_plain(ui, "Rel", &mut slot.dyn_release, 0.0_f32, 1.0_f32, 0.5_f32, "", c_cyan, knob_size).changed();
                });
            });
            home_btn(ui, 5, fx_home_view, browser_open, fx_enc_layer);
        }
        FxType::HallReverb
        | FxType::VintageReverb
        | FxType::PlateReverb
        | FxType::VintageRoom
        | FxType::Ambience
        | FxType::GatedReverb
        | FxType::ReverseReverb => {
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
                ui.vertical_centered(|ui| {
                    changed |= rotary_knob_hardware_plain(ui, "PreDly", &mut slot.rev_pre_delay_ms, 0.0_f32, 150.0_f32, 22.0_f32, "ms", c_cyan, knob_size).changed();
                });
            });
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                ui.vertical_centered(|ui| {
                    changed |= rotary_knob_hardware_plain(ui, "Decay", &mut slot.rev_decay_s, 0.3_f32, 6.0_f32, 1.6_f32, "s", c_cyan, knob_size).changed();
                });
            });
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                ui.vertical_centered(|ui| {
                    changed |= rotary_knob_hardware_plain(ui, "Size", &mut slot.rev_size, 0.3_f32, 1.3_f32, 0.7_f32, "", c_amb, knob_size).changed();
                });
            });
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(3)), |ui| {
                ui.vertical_centered(|ui| {
                    changed |= rotary_knob_hardware_plain(ui, "Mod", &mut slot.rev_mod_depth, 0.0_f32, 1.0_f32, 0.25_f32, "%", c_amb, knob_size).changed();
                });
            });
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(4)), |ui| {
                ui.vertical_centered(|ui| {
                    changed |= rotary_knob_hardware_plain(ui, "Damp", &mut slot.rev_damp_hz, 1000.0_f32, 18000.0_f32, 6500.0_f32, "Hz", c_grn, knob_size).changed();
                });
            });
            home_btn(ui, 5, fx_home_view, browser_open, fx_enc_layer);
        }
        FxType::StereoDelay
        | FxType::ThreeTapDelay
        | FxType::ModulationDelay
        | FxType::DelayChamber
        | FxType::ChorusChamber
        | FxType::FlangerChamber
        | FxType::DelayChorus
        | FxType::DelayFlanger => {
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
                ui.vertical_centered(|ui| {
                    changed |= rotary_knob_hardware_plain(ui, "TimeL", &mut slot.dly_time_l_ms, 10.0_f32, 1500.0_f32, 360.0_f32, "ms", c_grn, knob_size).changed();
                });
            });
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                ui.vertical_centered(|ui| {
                    changed |= rotary_knob_hardware_plain(ui, "TimeR", &mut slot.dly_time_r_ms, 10.0_f32, 1500.0_f32, 480.0_f32, "ms", c_cyan, knob_size).changed();
                });
            });
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                ui.vertical_centered(|ui| {
                    changed |= rotary_knob_hardware_plain(ui, "FB", &mut slot.dly_feedback, 0.0_f32, 0.88_f32, 0.32_f32, "%", c_amb, knob_size).changed();
                });
            });
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(3)), |ui| {
                ui.vertical_centered(|ui| {
                    changed |= rotary_knob_hardware_plain(ui, "XFB", &mut slot.dly_cross_fb, 0.0_f32, 0.55_f32, 0.15_f32, "%", c_amb, knob_size).changed();
                });
            });
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(4)), |ui| {
                ui.vertical_centered(|ui| {
                    changed |= rotary_knob_hardware_plain(ui, "HiCut", &mut slot.dly_hi_cut_hz, 800.0_f32, 16000.0_f32, 5500.0_f32, "Hz", c_cyan, knob_size).changed();
                });
            });
            home_btn(ui, 5, fx_home_view, browser_open, fx_enc_layer);
        }
        _ => {
            const SLOT_LABELS: [&str; 8] = ["FX1", "FX2", "FX3", "FX4", "FX5", "FX6", "FX7", "FX8"];
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
                ui.vertical_centered(|ui| {
                    if discrete_knob(ui, "fx_slot_d", "Slot", active_slot, &SLOT_LABELS, c_cyan, knob_size).changed() {
                        *browser_open = false;
                        *fx_enc_layer = 0;
                    }
                });
            });
            let s_idx = (*active_slot).min(7);
            let s = &mut console.fx_rack.slots[s_idx];
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(10.0_f32);
                    if led_button(ui, "ACTIVE", s.fx_active, LedColor::Amber, btn_sz, false).clicked() {
                        s.fx_active = !s.fx_active;
                        changed = true;
                    }
                });
            });
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(3)), |ui| {
                ui.vertical_centered(|ui| {
                    changed |= rotary_knob_hardware_plain(ui, "Mix", &mut s.fx_mix, 0.0_f32, 1.0_f32, 1.0_f32, "%", c_cyan, knob_size).changed();
                });
            });
            ui.scope_builder(UiBuilder::new().max_rect(col_rect(4)), |ui| {
                ui.vertical_centered(|ui| {
                    changed |= rotary_knob_hardware_plain(ui, "Out", &mut s.dyn_output_db, -12.0_f32, 12.0_f32, 0.0_f32, "dB", c_grn, knob_size).changed();
                });
            });
            home_btn(ui, 5, fx_home_view, browser_open, fx_enc_layer);
        }
    }

    changed
}
