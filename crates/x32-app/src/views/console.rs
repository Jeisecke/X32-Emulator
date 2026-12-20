use egui::{Color32, Pos2, Rect, RichText, Stroke, StrokeKind, Ui, UiBuilder, Vec2};
use x32_audio::UsbRecorder;
use x32_core::{
    fader_to_db, AssignButtonTarget, AssignEncoderTarget, BusSend, ConsoleState, DynamicsConfig,
    EqBand, EqMode, FxType, MeterSnapshot, Scene, ScribbleStrip, SelectedStrip, SendTapPoint,
};

use crate::remote::RemoteController;
use crate::views::tft_extra::AssignSubTab;
use crate::views::tft_screen::{render_tft_section, HomeSubTab, TftMainPage, TftUiState};
use crate::widgets::{
    channel_status_leds, gr_meter_vertical, led_button, level_meter_vertical, motorized_fader,
    rotary_knob, rotary_knob_bipolar, scribble_strip_ex, scribble_strip_ex_link, x32_compact_bar,
    LedColor,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftFaderLayer {
    Ch1_8,
    Ch9_16,
    Ch17_24,
    Ch25_32,
    AuxUsb,
    FxRtn,
    Bus1_8,
    Bus9_16,
}

impl LeftFaderLayer {
    pub const ALL: [(Self, &'static str); 8] = [
        (Self::Ch1_8, "CH 1-8"),
        (Self::Ch9_16, "CH9-16"),
        (Self::Ch17_24, "CH17-24"),
        (Self::Ch25_32, "CH25-32"),
        (Self::AuxUsb, "AUX/USB"),
        (Self::FxRtn, "FX RTN"),
        (Self::Bus1_8, "BUS 1-8"),
        (Self::Bus9_16, "BUS9-16"),
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Ch1_8 => "CH 1-8",
            Self::Ch9_16 => "CH9-16",
            Self::Ch17_24 => "CH17-24",
            Self::Ch25_32 => "CH25-32",
            Self::AuxUsb => "AUX/USB",
            Self::FxRtn => "FX RTN",
            Self::Bus1_8 => "BUS 1-8",
            Self::Bus9_16 => "BUS9-16",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RightFaderLayer {
    Dca1_8,
    Bus1_8,
    Bus9_16,
    MatrixMainC,
    LeftMirror(LeftFaderLayer),
}

impl RightFaderLayer {
    pub const ALL: [(Self, &'static str); 4] = [
        (Self::Dca1_8, "DCA 1-8"),
        (Self::Bus1_8, "BUS 1-8"),
        (Self::Bus9_16, "BUS9-16"),
        (Self::MatrixMainC, "MTX/M/C"),
    ];

    pub fn from_left(layer: LeftFaderLayer) -> Self {
        match layer {
            LeftFaderLayer::Bus1_8 => Self::Bus1_8,
            LeftFaderLayer::Bus9_16 => Self::Bus9_16,
            other => Self::LeftMirror(other),
        }
    }
}

pub struct ConsoleUiState {
    pub left_layer: LeftFaderLayer,
    pub right_layer: RightFaderLayer,
    pub tft: TftUiState,
    pub bus_send_bank: usize,
    pub scene_undo_snapshot: Option<Box<ConsoleState>>,
    pub tap_times: Vec<f64>,
    pub last_tap_bpm: Option<f32>,
}

impl Default for ConsoleUiState {
    fn default() -> Self {
        Self {
            left_layer: LeftFaderLayer::Ch1_8,
            right_layer: RightFaderLayer::Bus1_8,
            tft: TftUiState::default(),
            bus_send_bank: 0,
            scene_undo_snapshot: None,
            tap_times: Vec::new(),
            last_tap_bpm: None,
        }
    }
}

/// Renders the Behringer X32 Compact front surface via strict hard-clipped mathematical Rect partitioning.
pub fn render_console_view(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    ui_state: &mut ConsoleUiState,
    scenes: &mut Vec<Scene>,
    usb_recorder: &UsbRecorder,
    remote: &mut RemoteController,
    is_playing: bool,
) -> bool {
    let mut changed = false;
    let prev_selected = console.selected;
    let full_rect = ui.available_rect_before_wrap();
    ui.allocate_rect(full_rect, egui::Sense::hover());

    if full_rect.width() < 200.0_f32 || full_rect.height() < 200.0_f32 {
        return false;
    }

    // Warm anodized gunmetal X32 Compact hardware chassis frame
    let chassis_p = ui.painter_at(full_rect);
    chassis_p.rect_filled(full_rect, 6.0_f32, Color32::from_rgb(22, 24, 27));
    chassis_p.rect_stroke(
        full_rect,
        6.0_f32,
        Stroke::new(1.5_f32, Color32::from_rgb(56, 59, 66)),
        StrokeKind::Inside,
    );

    let deck_rect = full_rect.shrink(4.0_f32);
    let gap = 5.0_f32;
    let bot_h = (deck_rect.height() * 0.41_f32)
        .clamp(225.0_f32, 320.0_f32)
        .min((deck_rect.height() - 230.0_f32).max(195.0_f32));
    let top_h = (deck_rect.height() - bot_h - gap).max(220.0_f32);
    let top_rect = Rect::from_min_max(
        deck_rect.min,
        Pos2::new(deck_rect.right(), deck_rect.top() + top_h),
    );
    let bot_rect = Rect::from_min_max(
        Pos2::new(deck_rect.left(), top_rect.bottom() + gap),
        deck_rect.max,
    );

    // Top row: Channel Strip + Top Hardware Bar (Left) + 7" TFT (Right)
    let strip_w = (top_rect.width() * 0.39_f32)
        .clamp(280.0_f32, 520.0_f32)
        .min(top_rect.width() * 0.44_f32);
    let strip_rect = Rect::from_min_max(
        top_rect.min,
        Pos2::new(top_rect.left() + strip_w, top_rect.bottom()),
    );
    let tft_rect = Rect::from_min_max(
        Pos2::new(strip_rect.right() + gap, top_rect.top()),
        top_rect.max,
    );

    ui.scope_builder(UiBuilder::new().max_rect(strip_rect), |ui| {
        ui.set_clip_rect(strip_rect);
        changed |= render_channel_strip(ui, console, meters, ui_state, strip_rect, is_playing);
    });

    ui.scope_builder(UiBuilder::new().max_rect(tft_rect), |ui| {
        ui.set_clip_rect(tft_rect);
        changed |= render_tft_section(
            ui,
            console,
            meters,
            &mut ui_state.tft,
            scenes,
            usb_recorder,
            remote,
            tft_rect,
        );
    });

    // Bottom row: 4 authentic X32 Compact zones:
    // 1. Left Fader Bank (INPUTS 1-8 + 8 faders)
    // 2. Slim Center BUSES/GROUPS column (Sends on Fader + Right Layer buttons)
    // 3. Right Fader Bank (8 Bus/DCA/Mtx faders + MAIN LR)
    // 4. Far-Right Workflow Column (SCENES UNDO/GO + ASSIGN 1-8 + MUTE GROUPS 1-6)
    let far_right_w = (bot_rect.width() * 0.13_f32).clamp(132.0_f32, 178.0_f32);
    let center_w = (bot_rect.width() * 0.055_f32).clamp(54.0_f32, 70.0_f32);
    let rem_w = (bot_rect.width() - center_w - far_right_w - gap * 3.0_f32).max(200.0_f32);
    let left_bank_w = (rem_w * (8.9_f32 / 18.0_f32)).floor();
    let right_bank_w = (rem_w - left_bank_w).max(100.0_f32);

    let left_rect = Rect::from_min_size(bot_rect.min, Vec2::new(left_bank_w, bot_rect.height()));
    let center_rect = Rect::from_min_size(
        Pos2::new(left_rect.right() + gap, bot_rect.top()),
        Vec2::new(center_w, bot_rect.height()),
    );
    let right_rect = Rect::from_min_size(
        Pos2::new(center_rect.right() + gap, bot_rect.top()),
        Vec2::new(right_bank_w, bot_rect.height()),
    );
    let far_right_rect = Rect::from_min_size(
        Pos2::new(right_rect.right() + gap, bot_rect.top()),
        Vec2::new(far_right_w, bot_rect.height()),
    );

    let sof_is_bus_to_ch = console.sends_on_fader
        && matches!(console.selected, SelectedStrip::MixBus(_));
    let sof_is_ch_to_bus = console.sends_on_fader
        && matches!(
            console.selected,
            SelectedStrip::Input(_) | SelectedStrip::Aux(_) | SelectedStrip::FxReturn(_)
        );

    ui.scope_builder(UiBuilder::new().max_rect(left_rect), |ui| {
        ui.set_clip_rect(left_rect);
        changed |= render_left_fader_bank(ui, console, meters, ui_state, left_rect, sof_is_bus_to_ch);
    });

    ui.scope_builder(UiBuilder::new().max_rect(center_rect), |ui| {
        ui.set_clip_rect(center_rect);
        changed |= render_center_buses_column(
            ui,
            console,
            ui_state,
            center_rect,
            sof_is_bus_to_ch,
            sof_is_ch_to_bus,
        );
    });

    ui.scope_builder(UiBuilder::new().max_rect(right_rect), |ui| {
        ui.set_clip_rect(right_rect);
        changed |= render_right_fader_bank(
            ui,
            console,
            meters,
            ui_state,
            right_rect,
            sof_is_bus_to_ch,
            sof_is_ch_to_bus,
        );
    });

    ui.scope_builder(UiBuilder::new().max_rect(far_right_rect), |ui| {
        ui.set_clip_rect(far_right_rect);
        changed |= render_far_right_workflow_column(ui, console, ui_state, scenes, far_right_rect);
    });

    if changed {
        console.sync_stereo_links_from(console.selected);
    }
    if console.selected != prev_selected {
        changed = true;
    }

    changed
}

fn strip_header_meta(console: &ConsoleState) -> (String, String, [u8; 3]) {
    match console.selected {
        SelectedStrip::Input(i) => (
            format!("CH {:02}", i + 1),
            console.channels[i].scribble.name.clone(),
            console.channels[i].scribble.color.rgb(),
        ),
        SelectedStrip::Aux(i) => (
            format!("AUX {}", i + 1),
            console.aux_channels[i].scribble.name.clone(),
            console.aux_channels[i].scribble.color.rgb(),
        ),
        SelectedStrip::FxReturn(i) => (
            format!("FX{}R", i + 1),
            console.fx_returns[i].scribble.name.clone(),
            console.fx_returns[i].scribble.color.rgb(),
        ),
        SelectedStrip::MixBus(i) => (
            format!("BUS {:02}", i + 1),
            console.mix_buses[i].scribble.name.clone(),
            console.mix_buses[i].scribble.color.rgb(),
        ),
        SelectedStrip::Matrix(i) => (
            format!("MTX {}", i + 1),
            console.matrices[i].scribble.name.clone(),
            console.matrices[i].scribble.color.rgb(),
        ),
        SelectedStrip::MainLr => (
            "MAIN LR".to_string(),
            console.main_bus.lr_scribble.name.clone(),
            console.main_bus.lr_scribble.color.rgb(),
        ),
        SelectedStrip::MainMc => (
            "MAIN M/C".to_string(),
            console.main_bus.mc_scribble.name.clone(),
            console.main_bus.mc_scribble.color.rgb(),
        ),
        SelectedStrip::Dca(i) => (
            format!("DCA {}", i + 1),
            console.dcas[i].scribble.name.clone(),
            console.dcas[i].scribble.color.rgb(),
        ),
    }
}

fn strip_dynamics_and_gr<'a>(
    console: &'a mut ConsoleState,
    meters: &MeterSnapshot,
) -> Option<(&'a mut DynamicsConfig, f32)> {
    match console.selected {
        SelectedStrip::Input(i) => Some((&mut console.channels[i].dynamics, meters.ch_comp_gr_db[i])),
        SelectedStrip::MixBus(i) => Some((&mut console.mix_buses[i].dynamics, meters.bus_comp_gr_db[i])),
        SelectedStrip::Matrix(i) => Some((&mut console.matrices[i].dynamics, 0.0_f32)),
        SelectedStrip::MainLr => Some((&mut console.main_bus.lr_dynamics, meters.main_comp_gr_db)),
        SelectedStrip::MainMc => Some((&mut console.main_bus.mc_dynamics, 0.0_f32)),
        _ => None,
    }
}

fn strip_eq_info(console: &mut ConsoleState) -> Option<(&mut bool, &mut [EqBand])> {
    match console.selected {
        SelectedStrip::Input(i) => {
            let eq = &mut console.channels[i].eq;
            Some((&mut eq.on, eq.bands.as_mut_slice()))
        }
        SelectedStrip::Aux(i) => {
            let eq = &mut console.aux_channels[i].eq;
            Some((&mut eq.on, eq.bands.as_mut_slice()))
        }
        SelectedStrip::FxReturn(i) => {
            let eq = &mut console.fx_returns[i].eq;
            Some((&mut eq.on, eq.bands.as_mut_slice()))
        }
        SelectedStrip::MixBus(i) => {
            let eq = &mut console.mix_buses[i].eq;
            Some((&mut eq.on, eq.bands.as_mut_slice()))
        }
        SelectedStrip::Matrix(i) => {
            let eq = &mut console.matrices[i].eq;
            Some((&mut eq.on, eq.bands.as_mut_slice()))
        }
        SelectedStrip::MainLr => {
            let eq = &mut console.main_bus.lr_eq;
            Some((&mut eq.on, eq.bands.as_mut_slice()))
        }
        SelectedStrip::MainMc => {
            let eq = &mut console.main_bus.mc_eq;
            Some((&mut eq.on, eq.bands.as_mut_slice()))
        }
        SelectedStrip::Dca(_) => None,
    }
}

fn render_channel_strip(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    ui_state: &mut ConsoleUiState,
    rect: Rect,
    is_playing: bool,
) -> bool {
    let mut changed = false;
    let selected = console.selected;
    let x32_orange = Color32::from_rgb(245, 118, 38);

    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 6.0_f32, Color32::from_rgb(38, 41, 46));
    painter.rect_stroke(
        rect,
        6.0_f32,
        Stroke::new(1.5_f32, Color32::from_rgb(60, 64, 72)),
        StrokeKind::Inside,
    );

    let inner = rect.shrink(6.0_f32);
    let hdr_h = 28.0_f32;
    let row_gap = 4.0_f32;
    let row_h = ((inner.height() - hdr_h - row_gap * 2.0_f32) * 0.5_f32).max(76.0_f32);
    let box_gap = 4.0_f32;

    // Authentic X32 COMPACT | MONITOR | USB Hardware Header Bar
    let (badge_txt, strip_name, badge_rgb) = strip_header_meta(console);
    let hdr_rect = Rect::from_min_size(inner.min, Vec2::new(inner.width(), hdr_h));
    let hp_bg = ui.painter_at(hdr_rect);
    hp_bg.rect_filled(hdr_rect, 3.5_f32, Color32::from_rgb(28, 31, 36));
    hp_bg.rect_stroke(
        hdr_rect,
        3.5_f32,
        Stroke::new(0.8_f32, Color32::from_rgb(56, 60, 68)),
        StrokeKind::Inside,
    );

    ui.scope_builder(UiBuilder::new().max_rect(hdr_rect.shrink2(Vec2::new(4.0_f32, 2.0_f32))), |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0_f32;
            ui.label(
                RichText::new("X32 COMPACT")
                    .strong()
                    .size(9.5_f32)
                    .color(Color32::from_rgb(218, 224, 232)),
            );
            let (b_rect, _) = ui.allocate_exact_size(Vec2::new(42.0_f32, 16.0_f32), egui::Sense::hover());
            let hp = ui.painter();
            hp.rect_filled(
                b_rect,
                2.5_f32,
                Color32::from_rgb(badge_rgb[0], badge_rgb[1], badge_rgb[2]),
            );
            hp.text(
                b_rect.center(),
                egui::Align2::CENTER_CENTER,
                &badge_txt,
                egui::FontId::monospace(8.0_f32),
                Color32::from_rgb(14, 16, 20),
            );
            let short_strip: String = strip_name.chars().take(10).collect();
            ui.label(
                RichText::new(short_strip)
                    .strong()
                    .size(9.0_f32)
                    .color(Color32::from_rgb(235, 190, 75)),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.5_f32;
                // USB Access Pill
                let (usb_r, _) = ui.allocate_exact_size(Vec2::new(34.0_f32, 16.0_f32), egui::Sense::hover());
                let up = ui.painter();
                up.rect_filled(usb_r, 2.0_f32, Color32::from_rgb(18, 20, 24));
                up.rect_stroke(usb_r, 2.0_f32, Stroke::new(0.8_f32, Color32::from_rgb(56, 60, 68)), StrokeKind::Inside);
                up.circle_filled(
                    Pos2::new(usb_r.left() + 6.0_f32, usb_r.center().y),
                    2.4_f32,
                    if is_playing { Color32::from_rgb(56, 224, 108) } else { Color32::from_rgb(76, 80, 88) },
                );
                up.text(
                    Pos2::new(usb_r.left() + 11.0_f32, usb_r.center().y),
                    egui::Align2::LEFT_CENTER,
                    "USB",
                    egui::FontId::monospace(7.5_f32),
                    Color32::from_rgb(190, 198, 210),
                );

                if led_button(ui, "OSC", console.monitor.osc_on, LedColor::Red, Vec2::new(28.0_f32, 16.0_f32), false)
                    .on_hover_text("Oszillator / Talkback-Signal an/aus")
                    .clicked()
                {
                    console.monitor.osc_on = !console.monitor.osc_on;
                    changed = true;
                }
                if led_button(ui, "MONO", console.monitor.mono_on, LedColor::Amber, Vec2::new(34.0_f32, 16.0_f32), false)
                    .on_hover_text("Monitor Mono Summierung")
                    .clicked()
                {
                    console.monitor.mono_on = !console.monitor.mono_on;
                    changed = true;
                }
                if led_button(ui, "DIM", console.monitor.dim_on, LedColor::Amber, Vec2::new(28.0_f32, 16.0_f32), false)
                    .on_hover_text("Monitor Dim (-20 dB)")
                    .clicked()
                {
                    console.monitor.dim_on = !console.monitor.dim_on;
                    changed = true;
                }
                let mon_bar_w = (hdr_rect.width() * 0.14_f32).clamp(48.0_f32, 74.0_f32);
                changed |= x32_compact_bar(
                    ui,
                    "MON",
                    &mut console.monitor.monitor_level,
                    0.0,
                    1.0,
                    0.75,
                    "%",
                    x32_orange,
                    false,
                    mon_bar_w,
                )
                .changed();
            });
        });
    });

    let r1_y = hdr_rect.bottom() + row_gap;
    let r2_y = r1_y + row_h + row_gap;

    // Row 1 widths: PREAMP (36%) | GATE (28%) | DYNAMICS (36%)
    let w_avail = inner.width() - box_gap * 2.0_f32;
    let w_pre = (w_avail * 0.36_f32).floor();
    let w_gate = (w_avail * 0.28_f32).floor();
    let w_dyn = (w_avail - w_pre - w_gate).max(60.0_f32);

    let pre_rect = Rect::from_min_size(Pos2::new(inner.left(), r1_y), Vec2::new(w_pre, row_h));
    let gate_rect = Rect::from_min_size(Pos2::new(pre_rect.right() + box_gap, r1_y), Vec2::new(w_gate, row_h));
    let dyn_rect = Rect::from_min_size(Pos2::new(gate_rect.right() + box_gap, r1_y), Vec2::new(w_dyn, row_h));

    // Row 2 widths: EQUALIZER (42%) | BUS SENDS (40%) | MAIN (18%)
    let w_eq = (w_avail * 0.42_f32).floor();
    let w_snd = (w_avail * 0.40_f32).floor();
    let w_main = (w_avail - w_eq - w_snd).max(52.0_f32);

    let eq_rect = Rect::from_min_size(Pos2::new(inner.left(), r2_y), Vec2::new(w_eq, row_h));
    let snd_rect = Rect::from_min_size(Pos2::new(eq_rect.right() + box_gap, r2_y), Vec2::new(w_snd, row_h));
    let main_rect = Rect::from_min_size(Pos2::new(snd_rect.right() + box_gap, r2_y), Vec2::new(w_main, row_h));

    // 1. PREAMP / CONFIG (incl. LEVEL/dB meter between GAIN and HPF)
    if draw_strip_box(
        ui,
        pre_rect,
        "PREAMP",
        ui_state.tft.page == TftMainPage::Home && ui_state.tft.home_tab == HomeSubTab::Config,
        |ui, box_in| {
            let knob_sz = (box_in.width() / 2.7_f32)
                .min(box_in.height() * 0.42_f32)
                .clamp(22.0_f32, 40.0_f32);
            let btn_h = if box_in.height() > 110.0_f32 { 21.0_f32 } else { 18.0_f32 };
            match selected {
                SelectedStrip::Input(ch_idx) => {
                    let ch = &mut console.channels[ch_idx];
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0_f32;
                        changed |= rotary_knob(
                            ui, "GAIN", &mut ch.preamp.gain_db, -12.0, 60.0, 0.0, "dB",
                            x32_orange, knob_sz,
                        ).changed();
                        level_meter_vertical(ui, meters.ch_pre_db[ch_idx], 6.0_f32, knob_sz + 18.0_f32);
                        changed |= rotary_knob(
                            ui, "HPF", &mut ch.preamp.low_cut_freq, 20.0, 400.0, 80.0, "Hz",
                            x32_orange, knob_sz,
                        ).changed();
                    });
                    ui.add_space(4.0_f32);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0_f32;
                        let bw = ((box_in.width() - 6.0_f32) / 3.0_f32).clamp(22.0_f32, 44.0_f32);
                        if led_button(ui, "+48V", ch.preamp.phantom_48v, LedColor::Red, Vec2::new(bw, btn_h), false).clicked() {
                            ch.preamp.phantom_48v = !ch.preamp.phantom_48v;
                            changed = true;
                        }
                        if led_button(ui, "Ø", ch.preamp.phase_invert, LedColor::Amber, Vec2::new(bw, btn_h), false).clicked() {
                            ch.preamp.phase_invert = !ch.preamp.phase_invert;
                            changed = true;
                        }
                        if led_button(ui, "LC", ch.preamp.low_cut_on, LedColor::Amber, Vec2::new(bw, btn_h), false).clicked() {
                            ch.preamp.low_cut_on = !ch.preamp.low_cut_on;
                            changed = true;
                        }
                    });
                }
                SelectedStrip::Aux(aux_idx) => {
                    let aux = &mut console.aux_channels[aux_idx];
                    changed |= rotary_knob_bipolar(
                        ui, "TRIM", &mut aux.trim_db, -18.0, 18.0, 0.0, "dB",
                        x32_orange, knob_sz,
                    ).changed();
                }
                _ => {
                    ui.add_space(12.0_f32);
                    ui.label(
                        RichText::new("Kein Mic-Preamp\nfür diesen Strip")
                            .size(8.5_f32)
                            .color(Color32::from_rgb(120, 126, 136)),
                    );
                }
            }
        },
    ) {
        ui_state.tft.page = TftMainPage::Home;
        ui_state.tft.home_tab = HomeSubTab::Config;
    }

    // 2. GATE
    if draw_strip_box(
        ui,
        gate_rect,
        "GATE",
        ui_state.tft.page == TftMainPage::Home && ui_state.tft.home_tab == HomeSubTab::Gate,
        |ui, box_in| {
            let knob_sz = (box_in.width() * 0.46_f32)
                .min(box_in.height() * 0.42_f32)
                .clamp(22.0_f32, 40.0_f32);
            let btn_h = if box_in.height() > 110.0_f32 { 21.0_f32 } else { 18.0_f32 };
            if let SelectedStrip::Input(ch_idx) = selected {
                let ch = &mut console.channels[ch_idx];
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0_f32;
                    changed |= rotary_knob(
                        ui, "THR", &mut ch.gate.threshold_db, -80.0, 0.0, -50.0, "dB",
                        x32_orange, knob_sz,
                    ).changed();
                    gr_meter_vertical(ui, meters.ch_gate_gr_db[ch_idx], 7.0_f32, knob_sz + 18.0_f32);
                });
                ui.add_space(4.0_f32);
                let bw = (box_in.width() - 4.0_f32).clamp(36.0_f32, 92.0_f32);
                if led_button(ui, "GATE", ch.gate.on, LedColor::Amber, Vec2::new(bw, btn_h), false).clicked() {
                    ch.gate.on = !ch.gate.on;
                    changed = true;
                }
            } else {
                ui.add_space(12.0_f32);
                ui.label(
                    RichText::new("Nur Input-Ch")
                        .size(8.5_f32)
                        .color(Color32::from_rgb(120, 126, 136)),
                );
            }
        },
    ) {
        ui_state.tft.page = TftMainPage::Home;
        ui_state.tft.home_tab = HomeSubTab::Gate;
    }

    // 3. DYNAMICS
    if draw_strip_box(
        ui,
        dyn_rect,
        "DYNAMICS",
        ui_state.tft.page == TftMainPage::Home && ui_state.tft.home_tab == HomeSubTab::Dyn,
        |ui, box_in| {
            let knob_sz = (box_in.width() / 2.7_f32)
                .min(box_in.height() * 0.42_f32)
                .clamp(22.0_f32, 40.0_f32);
            let btn_h = if box_in.height() > 110.0_f32 { 21.0_f32 } else { 18.0_f32 };
            if let Some((dyn_cfg, gr_db)) = strip_dynamics_and_gr(console, meters) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0_f32;
                    changed |= rotary_knob(
                        ui, "THR", &mut dyn_cfg.threshold_db, -60.0, 0.0, -18.0, "dB",
                        x32_orange, knob_sz,
                    ).changed();
                    changed |= rotary_knob(
                        ui, "RAT", &mut dyn_cfg.ratio, 1.1, 100.0, 3.0, ":1",
                        x32_orange, knob_sz,
                    ).changed();
                    gr_meter_vertical(ui, gr_db, 7.0_f32, knob_sz + 18.0_f32);
                });
                ui.add_space(4.0_f32);
                let bw = (box_in.width() - 4.0_f32).clamp(40.0_f32, 100.0_f32);
                if led_button(ui, "COMP", dyn_cfg.on, LedColor::Amber, Vec2::new(bw, btn_h), false).clicked() {
                    dyn_cfg.on = !dyn_cfg.on;
                    changed = true;
                }
            } else {
                ui.add_space(12.0_f32);
                ui.label(
                    RichText::new("Keine Dynamics\nfür diesen Strip")
                        .size(8.5_f32)
                        .color(Color32::from_rgb(120, 126, 136)),
                );
            }
        },
    ) {
        ui_state.tft.page = TftMainPage::Home;
        ui_state.tft.home_tab = HomeSubTab::Dyn;
    }

    // 4. EQUALIZER (4-Band for Inputs/Aux/FX, 6-Band for MixBus/Matrix/Main + MODE toggle)
    if draw_strip_box(
        ui,
        eq_rect,
        "EQUALIZER",
        ui_state.tft.page == TftMainPage::Home && ui_state.tft.home_tab == HomeSubTab::Eq,
        |ui, box_in| {
            if let Some((eq_on, bands)) = strip_eq_info(console) {
                let num_bands = bands.len().max(1);
                let b_idx = ui_state.tft.active_eq_band.min(num_bands - 1);
                ui_state.tft.active_eq_band = b_idx;
                let knob_sz = (box_in.width() / 3.4_f32)
                    .min(box_in.height() * 0.42_f32)
                    .clamp(21.0_f32, 36.0_f32);
                let btn_h = if box_in.height() > 110.0_f32 { 20.0_f32 } else { 17.0_f32 };
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0_f32;
                    let b = &mut bands[b_idx];
                    changed |= rotary_knob(
                        ui, "FREQ", &mut b.freq, 20.0, 20000.0, 1000.0, "Hz",
                        x32_orange, knob_sz,
                    ).changed();
                    changed |= rotary_knob_bipolar(
                        ui, "GAIN", &mut b.gain_db, -15.0, 15.0, 0.0, "dB",
                        x32_orange, knob_sz,
                    ).changed();
                    changed |= rotary_knob(
                        ui, "Q", &mut b.q, 0.3, 10.0, 1.5, "",
                        x32_orange, knob_sz,
                    ).changed();
                });
                ui.add_space(4.0_f32);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 1.5_f32;
                    let eq_bw = (box_in.width() * 0.16_f32).clamp(20.0_f32, 28.0_f32);
                    let mode_bw = (box_in.width() * 0.22_f32).clamp(26.0_f32, 38.0_f32);
                    let rem_w = (box_in.width() - eq_bw - mode_bw - (num_bands as f32 + 2.0_f32) * 1.5_f32).max(40.0_f32);
                    let b_bw = (rem_w / num_bands as f32).clamp(15.0_f32, 26.0_f32);

                    if led_button(ui, "EQ", *eq_on, LedColor::Amber, Vec2::new(eq_bw, btn_h), false).clicked() {
                        *eq_on = !*eq_on;
                        changed = true;
                    }
                    let cur_mode = bands[b_idx].mode;
                    if led_button(ui, cur_mode.label(), true, LedColor::White, Vec2::new(mode_bw, btn_h), false)
                        .on_hover_text("EQ-Filtertyp weiterschalten (PEQ / VEQ / LShv / HShv / LCut / HCut)")
                        .clicked()
                    {
                        let m_i = EqMode::ALL.iter().position(|&m| m == cur_mode).unwrap_or(2);
                        bands[b_idx].mode = EqMode::ALL[(m_i + 1) % EqMode::ALL.len()];
                        changed = true;
                    }
                    let band_names_4 = ["L", "LM", "HM", "H"];
                    let band_names_6 = ["L", "LM", "1", "2", "HM", "H"];
                    for i in 0..num_bands {
                        let lbl = if num_bands == 6 {
                            band_names_6[i]
                        } else {
                            band_names_4[i]
                        };
                        if led_button(
                            ui,
                            lbl,
                            ui_state.tft.active_eq_band == i,
                            LedColor::Amber,
                            Vec2::new(b_bw, btn_h),
                            false,
                        ).clicked() {
                            ui_state.tft.active_eq_band = i;
                            ui_state.tft.page = TftMainPage::Home;
                            ui_state.tft.home_tab = HomeSubTab::Eq;
                        }
                    }
                });
            } else {
                ui.add_space(12.0_f32);
                ui.label(
                    RichText::new("DCA-Steuergruppe\n(kein eigener EQ)")
                        .size(8.5_f32)
                        .color(Color32::from_rgb(120, 126, 136)),
                );
            }
        },
    ) {
        ui_state.tft.page = TftMainPage::Home;
        ui_state.tft.home_tab = HomeSubTab::Eq;
    }

    // 5. BUS SENDS / MATRIX SENDS
    if draw_strip_box(
        ui,
        snd_rect,
        "BUS SENDS",
        ui_state.tft.page == TftMainPage::Home && ui_state.tft.home_tab == HomeSubTab::Sends,
        |ui, box_in| {
            let sends_opt: Option<&mut [BusSend]> = match selected {
                SelectedStrip::Input(i) => Some(&mut console.channels[i].sends),
                SelectedStrip::Aux(i) => Some(&mut console.aux_channels[i].sends),
                SelectedStrip::FxReturn(i) => Some(&mut console.fx_returns[i].sends),
                _ => None,
            };
            if let Some(sends) = sends_opt {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0_f32;
                    for bank in 0..4 {
                        let lbl = match bank {
                            0 => "1-4",
                            1 => "5-8",
                            2 => "9-12",
                            _ => "13-16",
                        };
                        if ui
                            .selectable_label(ui_state.bus_send_bank == bank, RichText::new(lbl).size(8.0_f32))
                            .clicked()
                        {
                            ui_state.bus_send_bank = bank;
                        }
                    }
                });
                let base = ui_state.bus_send_bank * 4;
                let knob_sz = (box_in.width() / 4.6_f32)
                    .min(box_in.height() * 0.36_f32)
                    .clamp(19.0_f32, 28.0_f32);
                let btn_w = ((box_in.width() - 8.0_f32) / 4.0_f32).clamp(20.0_f32, 34.0_f32);
                let snd_btn_h = if box_in.height() > 110.0_f32 { 17.0_f32 } else { 14.0_f32 };
                ui.add_space(2.0_f32);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0_f32;
                    for offset in 0..4 {
                        let b = base + offset;
                        let is_sub = sends[b].tap == SendTapPoint::SubGroup;
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0_f32;
                            if is_sub {
                                ui.add_space(knob_sz * 0.35_f32);
                                ui.label(
                                    RichText::new(format!("Grp{}", b + 1))
                                        .size(8.5_f32)
                                        .color(Color32::from_rgb(120, 180, 245)),
                                );
                                if led_button(
                                    ui,
                                    "SUB",
                                    sends[b].on,
                                    LedColor::Blue,
                                    Vec2::new(btn_w, snd_btn_h + 2.0_f32),
                                    false,
                                )
                                .on_hover_text(format!("Subgruppe Bus {} zuweisen/trennen (Unity 0 dB)", b + 1))
                                .clicked()
                                {
                                    sends[b].on = !sends[b].on;
                                    changed = true;
                                }
                            } else {
                                changed |= rotary_knob(
                                    ui,
                                    &format!("B{}", b + 1),
                                    &mut sends[b].level,
                                    0.0,
                                    1.0,
                                    0.0,
                                    "",
                                    x32_orange,
                                    knob_sz,
                                )
                                .changed();
                                if led_button(
                                    ui,
                                    "ON",
                                    sends[b].on,
                                    LedColor::Green,
                                    Vec2::new(btn_w, snd_btn_h),
                                    false,
                                )
                                .clicked()
                                {
                                    sends[b].on = !sends[b].on;
                                    changed = true;
                                }
                            }
                        });
                    }
                });
            } else {
                let mtx_opt = match selected {
                    SelectedStrip::MixBus(i) => Some(&mut console.mix_buses[i].matrix_sends),
                    SelectedStrip::MainLr => Some(&mut console.main_bus.lr_matrix_sends),
                    SelectedStrip::MainMc => Some(&mut console.main_bus.mc_matrix_sends),
                    _ => None,
                };
                if let Some(mtx_sends) = mtx_opt {
                    ui.label(RichText::new("Matrix Sends 1-4:").size(8.5_f32).color(Color32::from_rgb(130, 190, 240)));
                    let knob_sz = (box_in.width() / 4.8_f32).clamp(19.0_f32, 25.0_f32);
                    let btn_w = ((box_in.width() - 8.0_f32) / 4.0_f32).clamp(20.0_f32, 34.0_f32);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0_f32;
                        for m in 0..4 {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0_f32;
                                changed |= rotary_knob(
                                    ui,
                                    &format!("M{}", m + 1),
                                    &mut mtx_sends[m].level,
                                    0.0,
                                    1.0,
                                    0.0,
                                    "",
                                    x32_orange,
                                    knob_sz,
                                ).changed();
                                if led_button(ui, "ON", mtx_sends[m].on, LedColor::Green, Vec2::new(btn_w, 13.0_f32), false).clicked() {
                                    mtx_sends[m].on = !mtx_sends[m].on;
                                    changed = true;
                                }
                            });
                        }
                    });
                } else {
                    ui.add_space(12.0_f32);
                    ui.label(
                        RichText::new("Keine Bus Sends")
                            .size(8.5_f32)
                            .color(Color32::from_rgb(120, 126, 136)),
                    );
                }
            }
        },
    ) {
        ui_state.tft.page = TftMainPage::Home;
        ui_state.tft.home_tab = HomeSubTab::Sends;
    }

    // 6. MAIN BUS (PAN/BAL + ST + M/C)
    if draw_strip_box(
        ui,
        main_rect,
        "MAIN",
        ui_state.tft.page == TftMainPage::Home && ui_state.tft.home_tab == HomeSubTab::Main,
        |ui, box_in| {
            let knob_sz = (box_in.width() * 0.62_f32)
                .min(box_in.height() * 0.42_f32)
                .clamp(22.0_f32, 38.0_f32);
            let btn_h = if box_in.height() > 110.0_f32 { 20.0_f32 } else { 17.0_f32 };
            let bw = ((box_in.width() - 4.0_f32) * 0.5_f32).clamp(18.0_f32, 36.0_f32);
            match selected {
                SelectedStrip::Input(i) => {
                    let ch = &mut console.channels[i];
                    changed |= rotary_knob_bipolar(
                        ui, "PAN", &mut ch.pan, -1.0, 1.0, 0.0, "Pan",
                        x32_orange, knob_sz,
                    ).changed();
                    ui.add_space(4.0_f32);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0_f32;
                        if led_button(ui, "ST", ch.main_st, LedColor::Amber, Vec2::new(bw, btn_h), false).clicked() {
                            ch.main_st = !ch.main_st;
                            changed = true;
                        }
                        if led_button(ui, "M/C", ch.main_mono, LedColor::Amber, Vec2::new(bw, btn_h), false).clicked() {
                            ch.main_mono = !ch.main_mono;
                            changed = true;
                        }
                    });
                }
                SelectedStrip::Aux(i) => {
                    let aux = &mut console.aux_channels[i];
                    changed |= rotary_knob_bipolar(
                        ui, "PAN", &mut aux.pan, -1.0, 1.0, 0.0, "Pan",
                        x32_orange, knob_sz,
                    ).changed();
                    ui.add_space(4.0_f32);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0_f32;
                        if led_button(ui, "ST", aux.main_st, LedColor::Amber, Vec2::new(bw, btn_h), false).clicked() {
                            aux.main_st = !aux.main_st;
                            changed = true;
                        }
                        if led_button(ui, "M/C", aux.main_mono, LedColor::Amber, Vec2::new(bw, btn_h), false).clicked() {
                            aux.main_mono = !aux.main_mono;
                            changed = true;
                        }
                    });
                }
                SelectedStrip::FxReturn(i) => {
                    let fx = &mut console.fx_returns[i];
                    changed |= rotary_knob_bipolar(
                        ui, "BAL", &mut fx.pan, -1.0, 1.0, 0.0, "Pan",
                        x32_orange, knob_sz,
                    ).changed();
                    ui.add_space(4.0_f32);
                    if led_button(ui, "LR", fx.main_st, LedColor::Amber, Vec2::new((box_in.width() - 2.0_f32).max(28.0_f32), btn_h), false).clicked() {
                        fx.main_st = !fx.main_st;
                        changed = true;
                    }
                }
                SelectedStrip::MixBus(i) => {
                    let bus = &mut console.mix_buses[i];
                    changed |= rotary_knob_bipolar(
                        ui, "PAN", &mut bus.pan, -1.0, 1.0, 0.0, "Pan",
                        x32_orange, knob_sz,
                    ).changed();
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0_f32;
                        if led_button(ui, "ST", bus.main_st, LedColor::Amber, Vec2::new(bw, 17.0_f32), false).clicked() {
                            bus.main_st = !bus.main_st;
                            changed = true;
                        }
                        if led_button(ui, "M/C", bus.main_mono, LedColor::Amber, Vec2::new(bw, 17.0_f32), false).clicked() {
                            bus.main_mono = !bus.main_mono;
                            changed = true;
                        }
                    });
                }
                SelectedStrip::MainLr => {
                    changed |= rotary_knob_bipolar(
                        ui, "BAL", &mut console.main_bus.lr_pan, -1.0, 1.0, 0.0, "Pan",
                        x32_orange, knob_sz,
                    ).changed();
                }
                SelectedStrip::Dca(i) => {
                    let dca = &mut console.dcas[i];
                    if led_button(ui, "MUTE", dca.mute, LedColor::Red, Vec2::new((box_in.width() - 2.0_f32).max(28.0_f32), 17.0_f32), false).clicked() {
                        dca.mute = !dca.mute;
                        changed = true;
                    }
                    if led_button(ui, "SOLO", dca.solo, LedColor::Yellow, Vec2::new((box_in.width() - 2.0_f32).max(28.0_f32), 17.0_f32), false).clicked() {
                        dca.solo = !dca.solo;
                        changed = true;
                    }
                }
                _ => {
                    ui.add_space(12.0_f32);
                    ui.label(RichText::new("Master").size(8.5_f32).color(Color32::GRAY));
                }
            }
        },
    ) {
        ui_state.tft.page = TftMainPage::Home;
        ui_state.tft.home_tab = HomeSubTab::Main;
    }

    changed
}

fn draw_strip_box(
    ui: &mut Ui,
    rect: Rect,
    title: &str,
    view_active: bool,
    add_contents: impl FnOnce(&mut Ui, Rect),
) -> bool {
    let mut view_clicked = false;
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 4.0_f32, Color32::from_rgb(30, 33, 38));
    p.rect_stroke(
        rect,
        4.0_f32,
        Stroke::new(0.8_f32, Color32::from_rgb(56, 60, 68)),
        StrokeKind::Inside,
    );
    let inner = rect.shrink(4.0_f32);
    ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        ui.spacing_mut().item_spacing.y = 2.0_f32;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(title)
                    .size(8.5_f32)
                    .strong()
                    .color(Color32::from_rgb(205, 210, 218)),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if led_button(ui, "VIEW", view_active, LedColor::Amber, Vec2::new(34.0_f32, 13.0_f32), false)
                    .on_hover_text(format!("{title} im TFT-Display öffnen"))
                    .clicked()
                {
                    view_clicked = true;
                }
            });
        });
        add_contents(ui, inner);
    });
    view_clicked
}

fn render_left_fader_bank(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    ui_state: &mut ConsoleUiState,
    rect: Rect,
    sof_bus_to_ch: bool,
) -> bool {
    let mut changed = false;
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 6.0_f32, Color32::from_rgb(38, 41, 46));
    p.rect_stroke(
        rect,
        6.0_f32,
        Stroke::new(
            if sof_bus_to_ch { 2.0_f32 } else { 1.5_f32 },
            if sof_bus_to_ch {
                Color32::from_rgb(245, 175, 45)
            } else {
                Color32::from_rgb(60, 64, 72)
            },
        ),
        StrokeKind::Inside,
    );

    let inner = rect.shrink(5.0_f32);
    let layer_w = (inner.width() * 0.115_f32).clamp(44.0_f32, 62.0_f32);
    let banner_h = if sof_bus_to_ch { 16.0_f32 } else { 0.0_f32 };
    let strips_rect = Rect::from_min_max(
        Pos2::new(inner.left() + layer_w + 4.0_f32, inner.top() + banner_h),
        inner.max,
    );
    let layer_rect = Rect::from_min_size(inner.min, Vec2::new(layer_w, inner.height()));

    if sof_bus_to_ch {
        let b = console.active_bus_for_sends;
        let b_rect = Rect::from_min_size(
            Pos2::new(inner.left() + layer_w + 4.0_f32, inner.top()),
            Vec2::new(strips_rect.width(), 14.0_f32),
        );
        p.rect_filled(b_rect, 2.0_f32, Color32::from_rgb(72, 46, 14));
        p.text(
            b_rect.center(),
            egui::Align2::CENTER_CENTER,
            format!(
                "SENDS ON FADER -> Bus {:02} ({})",
                b + 1,
                console.mix_buses[b].scribble.name
            ),
            egui::FontId::monospace(8.5_f32),
            Color32::from_rgb(250, 200, 70),
        );
    }

    let shift_held = ui.input(|i| i.modifiers.shift);
    ui.scope_builder(UiBuilder::new().max_rect(layer_rect), |ui| {
        ui.set_clip_rect(layer_rect);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0_f32;
            let hdr_txt = if shift_held { "-> RECHTS" } else { "INPUTS" };
            let hdr_col = if shift_held {
                Color32::from_rgb(245, 190, 60)
            } else {
                Color32::from_rgb(175, 182, 194)
            };
            ui.label(RichText::new(hdr_txt).size(8.0_f32).color(hdr_col));
            let btn_h = ((layer_rect.height() - 30.0_f32) / 8.0_f32).clamp(16.0_f32, 26.0_f32);
            for (layer, label) in LeftFaderLayer::ALL {
                let is_left = ui_state.left_layer == layer;
                let is_right_mirror =
                    matches!(ui_state.right_layer, RightFaderLayer::LeftMirror(l) if l == layer);
                let active = is_left || is_right_mirror;
                let led_col = if is_left && is_right_mirror {
                    LedColor::Cyan
                } else if is_right_mirror {
                    LedColor::Amber
                } else {
                    LedColor::Green
                };
                if led_button(
                    ui,
                    label,
                    active,
                    led_col,
                    Vec2::new(layer_w - 2.0_f32, btn_h),
                    false,
                )
                .on_hover_text("Klick: Linke Fader-Bank\nShift + Klick: Auf rechte Fader-Bank legen")
                .clicked()
                {
                    if shift_held {
                        ui_state.right_layer = RightFaderLayer::from_left(layer);
                        ui_state.tft.geq_on_faders_slot = None;
                    } else {
                        ui_state.left_layer = layer;
                    }
                }
            }
        });
    });

    let strip_gap = 3.0_f32;
    let strip_w = ((strips_rect.width() - strip_gap * 7.0_f32) / 8.0_f32).max(26.0_f32);
    let fader_h = (strips_rect.height() - 116.0_f32).clamp(68.0_f32, 210.0_f32);

    for slot in 0..8 {
        let s_rect = Rect::from_min_size(
            Pos2::new(
                strips_rect.left() + slot as f32 * (strip_w + strip_gap),
                strips_rect.top(),
            ),
            Vec2::new(strip_w, strips_rect.height()),
        );
        ui.scope_builder(UiBuilder::new().max_rect(s_rect), |ui| {
            ui.set_clip_rect(s_rect);
            changed |= render_left_fader_strip(
                ui,
                console,
                meters,
                ui_state.left_layer,
                slot,
                s_rect,
                fader_h,
                sof_bus_to_ch,
                "L",
            );
        });
    }

    changed
}

/// Shared helper to render a fader strip when it is flipped into Sends-on-Fader mode.
#[allow(clippy::too_many_arguments)]
fn render_send_fader_body(
    ui: &mut Ui,
    send: &mut BusSend,
    meter_db: f32,
    fader_id: impl std::hash::Hash,
    btn_w: f32,
    meter_w: f32,
    fader_w: f32,
    fader_h: f32,
) -> bool {
    let mut changed = false;
    let is_sub = send.tap == SendTapPoint::SubGroup;
    if is_sub {
        if led_button(ui, "SUB", send.on, LedColor::Blue, Vec2::new(btn_w, 16.0_f32), false).clicked() {
            send.on = !send.on;
            changed = true;
        }
        let mut unity_pos = if send.on { 0.75_f32 } else { 0.0_f32 };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0_f32;
            level_meter_vertical(ui, meter_db, meter_w, fader_h);
            if motorized_fader(
                ui,
                fader_id,
                &mut unity_pos,
                fader_w,
                fader_h,
                Color32::from_rgb(80, 145, 235),
            )
            .changed()
            {
                send.on = unity_pos > 0.35_f32;
                changed = true;
            }
        });
    } else {
        if led_button(ui, "SEND", send.on, LedColor::Green, Vec2::new(btn_w, 16.0_f32), false).clicked() {
            send.on = !send.on;
            changed = true;
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0_f32;
            level_meter_vertical(ui, meter_db, meter_w, fader_h);
            changed |= motorized_fader(
                ui,
                fader_id,
                &mut send.level,
                fader_w,
                fader_h,
                Color32::from_rgb(235, 175, 50),
            )
            .changed();
        });
    }
    changed
}

#[allow(clippy::too_many_arguments)]
fn render_left_fader_strip(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    layer: LeftFaderLayer,
    slot: usize,
    s_rect: Rect,
    fader_h: f32,
    sof_bus_to_ch: bool,
    bank_salt: &str,
) -> bool {
    let mut changed = false;
    let active_bus = console.active_bus_for_sends;
    let p = ui.painter_at(s_rect);
    p.rect_filled(s_rect, 4.0_f32, Color32::from_rgb(46, 49, 55));
    p.rect_stroke(
        s_rect,
        4.0_f32,
        Stroke::new(1.0_f32, Color32::from_rgb(24, 26, 30)),
        StrokeKind::Inside,
    );

    let inner = s_rect.shrink(3.0_f32);
    let btn_w = inner.width().max(20.0_f32);
    let meter_w = 6.0_f32;
    let fader_w = (inner.width() - meter_w - 3.0_f32).max(16.0_f32);

    ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0_f32;
            match layer {
                LeftFaderLayer::Ch1_8
                | LeftFaderLayer::Ch9_16
                | LeftFaderLayer::Ch17_24
                | LeftFaderLayer::Ch25_32 => {
                    let base = match layer {
                        LeftFaderLayer::Ch1_8 => 0,
                        LeftFaderLayer::Ch9_16 => 8,
                        LeftFaderLayer::Ch17_24 => 16,
                        _ => 24,
                    };
                    let ch_idx = base + slot;
                    let selected = console.selected == SelectedStrip::Input(ch_idx);

                    if led_button(ui, "SEL", selected, LedColor::Green, Vec2::new(btn_w, 16.0_f32), false).clicked() {
                        console.select_strip(SelectedStrip::Input(ch_idx));
                    }
                    if led_button(ui, "SOLO", console.channels[ch_idx].solo, LedColor::Yellow, Vec2::new(btn_w, 14.0_f32), false).clicked() {
                        let next = !console.channels[ch_idx].solo;
                        console.set_solo(SelectedStrip::Input(ch_idx), next);
                        changed = true;
                    }
                    channel_status_leds(
                        ui,
                        meters.ch_pre_db[ch_idx],
                        meters.ch_gate_gr_db[ch_idx],
                        meters.ch_comp_gr_db[ch_idx],
                        btn_w,
                    );
                    let sub_lbl = if sof_bus_to_ch {
                        format!("->B{:02}", active_bus + 1)
                    } else {
                        format!("Ch {:02}", ch_idx + 1)
                    };
                    if scribble_strip_ex_link(
                        ui,
                        &console.channels[ch_idx].scribble,
                        &sub_lbl,
                        console.channels[ch_idx].dca_mask,
                        console.channels[ch_idx].mute_group_mask,
                        selected,
                        console.channels[ch_idx].stereo_link,
                        btn_w,
                    )
                    .clicked()
                    {
                        console.select_strip(SelectedStrip::Input(ch_idx));
                    }
                    if sof_bus_to_ch {
                        changed |= render_send_fader_body(
                            ui,
                            &mut console.channels[ch_idx].sends[active_bus],
                            meters.ch_pre_db[ch_idx],
                            (bank_salt, "send", ch_idx, active_bus),
                            btn_w,
                            meter_w,
                            fader_w,
                            fader_h,
                        );
                    } else {
                        let muted = console.channels[ch_idx].mute;
                        if led_button(ui, "MUTE", muted, LedColor::Red, Vec2::new(btn_w, 16.0_f32), false).clicked() {
                            console.channels[ch_idx].mute = !muted;
                            changed = true;
                        }
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0_f32;
                            level_meter_vertical(ui, meters.ch_pre_db[ch_idx], meter_w, fader_h);
                            changed |= motorized_fader(
                                ui,
                                (bank_salt, "ch", slot),
                                &mut console.channels[ch_idx].fader,
                                fader_w,
                                fader_h,
                                Color32::from_rgb(178, 185, 196),
                            ).changed();
                        });
                    }
                }
                LeftFaderLayer::AuxUsb => {
                    let selected = console.selected == SelectedStrip::Aux(slot);
                    if led_button(ui, "SEL", selected, LedColor::Green, Vec2::new(btn_w, 16.0_f32), false).clicked() {
                        console.select_strip(SelectedStrip::Aux(slot));
                    }
                    if led_button(ui, "SOLO", console.aux_channels[slot].solo, LedColor::Yellow, Vec2::new(btn_w, 14.0_f32), false).clicked() {
                        console.aux_channels[slot].solo = !console.aux_channels[slot].solo;
                        changed = true;
                    }
                    channel_status_leds(ui, meters.aux_db[slot], 0.0_f32, 0.0_f32, btn_w);
                    let sub_lbl = if sof_bus_to_ch {
                        format!("->B{:02}", active_bus + 1)
                    } else {
                        format!("Aux {}", slot + 1)
                    };
                    if scribble_strip_ex(
                        ui,
                        &console.aux_channels[slot].scribble,
                        &sub_lbl,
                        console.aux_channels[slot].dca_mask,
                        console.aux_channels[slot].mute_group_mask,
                        selected,
                        btn_w,
                    )
                    .clicked()
                    {
                        console.select_strip(SelectedStrip::Aux(slot));
                    }
                    if sof_bus_to_ch {
                        changed |= render_send_fader_body(
                            ui,
                            &mut console.aux_channels[slot].sends[active_bus],
                            meters.aux_db[slot],
                            (bank_salt, "aux_send", slot, active_bus),
                            btn_w,
                            meter_w,
                            fader_w,
                            fader_h,
                        );
                    } else {
                        if led_button(ui, "MUTE", console.aux_channels[slot].mute, LedColor::Red, Vec2::new(btn_w, 16.0_f32), false).clicked() {
                            console.aux_channels[slot].mute = !console.aux_channels[slot].mute;
                            changed = true;
                        }
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0_f32;
                            level_meter_vertical(ui, meters.aux_db[slot], meter_w, fader_h);
                            changed |= motorized_fader(
                                ui,
                                (bank_salt, "aux", slot),
                                &mut console.aux_channels[slot].fader,
                                fader_w,
                                fader_h,
                                Color32::from_rgb(95, 190, 225),
                            ).changed();
                        });
                    }
                }
                LeftFaderLayer::FxRtn => {
                    let fx_idx = slot / 2;
                    let is_right = slot % 2 == 1;
                    let lr_tag = if is_right { "R" } else { "L" };
                    let selected = console.selected == SelectedStrip::FxReturn(fx_idx);

                    if led_button(ui, "SEL", selected, LedColor::Green, Vec2::new(btn_w, 16.0_f32), false).clicked() {
                        console.select_strip(SelectedStrip::FxReturn(fx_idx));
                    }
                    if led_button(ui, "SOLO", console.fx_returns[fx_idx].solo, LedColor::Yellow, Vec2::new(btn_w, 14.0_f32), false).clicked() {
                        console.fx_returns[fx_idx].solo = !console.fx_returns[fx_idx].solo;
                        changed = true;
                    }
                    let meter_db = meters.fx_rtn_db[fx_idx][if is_right { 1 } else { 0 }];
                    channel_status_leds(ui, meter_db, 0.0_f32, 0.0_f32, btn_w);
                    let mut scrib: ScribbleStrip = console.fx_returns[fx_idx].scribble.clone();
                    scrib.name = format!("FX {}{}", fx_idx + 1, lr_tag);
                    let sub_lbl = if sof_bus_to_ch && active_bus < 12 {
                        format!("->B{:02}", active_bus + 1)
                    } else {
                        format!("FX{} {lr_tag}", fx_idx + 1)
                    };
                    if scribble_strip_ex(
                        ui,
                        &scrib,
                        &sub_lbl,
                        console.fx_returns[fx_idx].dca_mask,
                        console.fx_returns[fx_idx].mute_group_mask,
                        selected,
                        btn_w,
                    )
                    .clicked()
                    {
                        console.select_strip(SelectedStrip::FxReturn(fx_idx));
                    }
                    if sof_bus_to_ch && active_bus < 12 {
                        changed |= render_send_fader_body(
                            ui,
                            &mut console.fx_returns[fx_idx].sends[active_bus],
                            meter_db,
                            (bank_salt, "fx_send", fx_idx, active_bus),
                            btn_w,
                            meter_w,
                            fader_w,
                            fader_h,
                        );
                    } else {
                        if led_button(ui, "MUTE", console.fx_returns[fx_idx].mute, LedColor::Red, Vec2::new(btn_w, 16.0_f32), false).clicked() {
                            console.fx_returns[fx_idx].mute = !console.fx_returns[fx_idx].mute;
                            changed = true;
                        }
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0_f32;
                            level_meter_vertical(ui, meter_db, meter_w, fader_h);
                            changed |= motorized_fader(
                                ui,
                                (bank_salt, "fx_lr", fx_idx, is_right),
                                &mut console.fx_returns[fx_idx].fader,
                                fader_w,
                                fader_h,
                                Color32::from_rgb(205, 115, 225),
                            ).changed();
                        });
                    }
                }
                LeftFaderLayer::Bus1_8 | LeftFaderLayer::Bus9_16 => {
                    let base = if layer == LeftFaderLayer::Bus1_8 { 0 } else { 8 };
                    changed |= render_bus_strip_body(
                        ui,
                        console,
                        meters,
                        base + slot,
                        (bank_salt, "bus", slot),
                        btn_w,
                        meter_w,
                        fader_w,
                        fader_h,
                    );
                }
            }
        });
    });

    changed
}

fn render_center_buses_column(
    ui: &mut Ui,
    console: &mut ConsoleState,
    ui_state: &mut ConsoleUiState,
    rect: Rect,
    sof_bus_to_ch: bool,
    sof_ch_to_bus: bool,
) -> bool {
    let mut changed = false;
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 6.0_f32, Color32::from_rgb(38, 41, 46));
    p.rect_stroke(
        rect,
        6.0_f32,
        Stroke::new(1.0_f32, Color32::from_rgb(60, 64, 72)),
        StrokeKind::Inside,
    );

    let inner = rect.shrink(4.0_f32);
    let bw = inner.width().max(34.0_f32);
    ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 3.0_f32;
            if led_button(
                ui,
                "SENDS\nFADER",
                console.sends_on_fader,
                LedColor::Amber,
                Vec2::new(bw, 30.0_f32),
                true,
            )
            .on_hover_text("Sends on Fader [Taste S]")
            .clicked()
            {
                console.sends_on_fader = !console.sends_on_fader;
                if console.sends_on_fader
                    && !matches!(console.selected, SelectedStrip::MixBus(_))
                    && !matches!(
                        ui_state.right_layer,
                        RightFaderLayer::Bus1_8 | RightFaderLayer::Bus9_16
                    )
                {
                    ui_state.right_layer = RightFaderLayer::Bus1_8;
                }
                changed = true;
            }
            if console.sends_on_fader {
                let lbl = if sof_bus_to_ch {
                    format!("->B{:02}", console.active_bus_for_sends + 1)
                } else if sof_ch_to_bus {
                    match console.selected {
                        SelectedStrip::Input(i) => format!("C{:02}->B", i + 1),
                        SelectedStrip::Aux(i) => format!("A{}->B", i + 1),
                        SelectedStrip::FxReturn(i) => format!("F{}->B", i + 1),
                        _ => "Ch->B".to_string(),
                    }
                } else {
                    format!("B{:02}", console.active_bus_for_sends + 1)
                };
                ui.label(
                    RichText::new(lbl)
                        .size(8.0_f32)
                        .color(Color32::from_rgb(245, 195, 55)),
                );
            }

            ui.add_space(4.0_f32);
            ui.label(
                RichText::new("BUSES /\nGROUPS")
                    .size(7.5_f32)
                    .color(Color32::from_rgb(175, 182, 194)),
            );
            let btn_h = ((inner.height() - 78.0_f32) / 4.0_f32).clamp(22.0_f32, 42.0_f32);
            for (layer, label) in RightFaderLayer::ALL {
                if led_button(
                    ui,
                    label,
                    ui_state.right_layer == layer,
                    LedColor::Amber,
                    Vec2::new(bw, btn_h),
                    false,
                )
                .clicked()
                {
                    ui_state.right_layer = layer;
                    ui_state.tft.geq_on_faders_slot = None;
                }
            }
        });
    });
    changed
}

fn render_right_fader_bank(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    ui_state: &mut ConsoleUiState,
    rect: Rect,
    sof_bus_to_ch: bool,
    sof_ch_to_bus: bool,
) -> bool {
    let mut changed = false;
    let mirrored_left = match ui_state.right_layer {
        RightFaderLayer::LeftMirror(l) => Some(l),
        _ => None,
    };
    let is_geq_on_faders = ui_state.tft.geq_on_faders_slot.is_some();
    let sof_active_here = (sof_ch_to_bus && mirrored_left.is_none())
        || (sof_bus_to_ch && mirrored_left.is_some());

    let p = ui.painter_at(rect);
    p.rect_filled(rect, 6.0_f32, Color32::from_rgb(38, 41, 46));
    let (stroke_w, stroke_col) = if sof_active_here {
        (2.0_f32, Color32::from_rgb(245, 175, 45))
    } else if mirrored_left.is_some() {
        (1.5_f32, Color32::from_rgb(210, 155, 55))
    } else {
        (1.5_f32, Color32::from_rgb(60, 64, 72))
    };
    p.rect_stroke(rect, 6.0_f32, Stroke::new(stroke_w, stroke_col), StrokeKind::Inside);

    let inner = rect.shrink(5.0_f32);
    let banner_h = if is_geq_on_faders || (sof_ch_to_bus && mirrored_left.is_none()) || mirrored_left.is_some() {
        18.0_f32
    } else {
        0.0_f32
    };
    let strips_rect = Rect::from_min_max(
        Pos2::new(inner.left(), inner.top() + banner_h),
        inner.max,
    );

    if let Some(fx_slot_idx) = ui_state.tft.geq_on_faders_slot {
        let b_rect = Rect::from_min_size(inner.min, Vec2::new(strips_rect.width(), 16.0_f32));
        p.rect_filled(b_rect, 2.0_f32, Color32::from_rgb(16, 56, 72));
        ui.scope_builder(UiBuilder::new().max_rect(b_rect), |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0_f32;
                let ch_lbl = if ui_state.tft.geq_on_faders_ch_b { "B" } else { "A" };
                let bank = ui_state.tft.geq_on_faders_bank.min(3);
                let bank_range = ["20-100Hz", "125-630Hz", "800-4kHz", "5k-20kHz"][bank];
                ui.label(
                    RichText::new(format!("GEQ ON FADERS: FX{} Ch {ch_lbl} [{bank_range}]", fx_slot_idx + 1))
                        .monospace()
                        .size(8.5_f32)
                        .color(Color32::from_rgb(120, 235, 250)),
                );
                if ui.small_button("◀").clicked() {
                    ui_state.tft.geq_on_faders_bank = bank.saturating_sub(1);
                }
                if ui.small_button("▶").clicked() {
                    ui_state.tft.geq_on_faders_bank = (bank + 1).min(3);
                }
                if ui.small_button(if ui_state.tft.geq_on_faders_ch_b { "-> A" } else { "-> B" }).clicked() {
                    ui_state.tft.geq_on_faders_ch_b = !ui_state.tft.geq_on_faders_ch_b;
                }
                if ui.small_button("EXIT").clicked() {
                    ui_state.tft.geq_on_faders_slot = None;
                }
            });
        });
    } else if let Some(left_layer) = mirrored_left {
        let b_rect = Rect::from_min_size(inner.min, Vec2::new(strips_rect.width(), 16.0_f32));
        let (bg, fg, txt) = if sof_bus_to_ch {
            (
                Color32::from_rgb(72, 46, 14),
                Color32::from_rgb(250, 200, 70),
                format!(
                    "SOF -> B{:02} | RECHTE BANK: {}",
                    console.active_bus_for_sends + 1,
                    left_layer.label()
                ),
            )
        } else {
            (
                Color32::from_rgb(56, 44, 22),
                Color32::from_rgb(245, 200, 95),
                format!("RECHTE BANK: {} (Shift+Klick)", left_layer.label()),
            )
        };
        p.rect_filled(b_rect, 2.0_f32, bg);
        ui.scope_builder(UiBuilder::new().max_rect(b_rect.shrink2(Vec2::new(4.0_f32, 0.0_f32))), |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(txt).monospace().size(8.5_f32).color(fg));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("↩ BUS").clicked() {
                        ui_state.right_layer = RightFaderLayer::Bus1_8;
                    }
                });
            });
        });
    } else if sof_ch_to_bus {
        let (_, src_name, _) = strip_header_meta(console);
        let b_rect = Rect::from_min_size(inner.min, Vec2::new(strips_rect.width(), 14.0_f32));
        p.rect_filled(b_rect, 2.0_f32, Color32::from_rgb(72, 46, 14));
        p.text(
            b_rect.center(),
            egui::Align2::CENTER_CENTER,
            format!("SENDS ON FADER: {src_name} -> MixBus 1-16"),
            egui::FontId::monospace(8.5_f32),
            Color32::from_rgb(250, 200, 70),
        );
    }

    let strip_gap = 3.0_f32;
    let strip_w = ((strips_rect.width() - strip_gap * 8.0_f32) / 9.0_f32).max(26.0_f32);
    let fader_h = (strips_rect.height() - 116.0_f32).clamp(68.0_f32, 210.0_f32);

    for slot in 0..8 {
        let s_rect = Rect::from_min_size(
            Pos2::new(
                strips_rect.left() + slot as f32 * (strip_w + strip_gap),
                strips_rect.top(),
            ),
            Vec2::new(strip_w, strips_rect.height()),
        );
        if ui_state.tft.geq_on_faders_slot.is_none() {
            if let Some(left_layer) = mirrored_left {
                ui.scope_builder(UiBuilder::new().max_rect(s_rect), |ui| {
                    ui.set_clip_rect(s_rect);
                    changed |= render_left_fader_strip(
                        ui,
                        console,
                        meters,
                        left_layer,
                        slot,
                        s_rect,
                        fader_h,
                        sof_bus_to_ch,
                        "R",
                    );
                });
                continue;
            }
        }
        let sp = ui.painter_at(s_rect);
        sp.rect_filled(s_rect, 4.0_f32, Color32::from_rgb(46, 49, 55));
        sp.rect_stroke(
            s_rect,
            4.0_f32,
            Stroke::new(1.0_f32, Color32::from_rgb(24, 26, 30)),
            StrokeKind::Inside,
        );

        let s_in = s_rect.shrink(3.0_f32);
        let btn_w = s_in.width().max(20.0_f32);
        let meter_w = 6.0_f32;
        let fader_w = (s_in.width() - meter_w - 3.0_f32).max(16.0_f32);

        ui.scope_builder(UiBuilder::new().max_rect(s_in), |ui| {
            ui.set_clip_rect(s_in);
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0_f32;
                if let Some(fx_idx) = ui_state.tft.geq_on_faders_slot {
                    let bank = ui_state.tft.geq_on_faders_bank.min(3);
                    let band_idx = (bank * 8 + slot).min(30);
                    let valid = bank * 8 + slot < 31;
                    if valid {
                        let freq = x32_core::ISO_31_BANDS_HZ[band_idx];
                        let f_lbl = if freq >= 1000.0_f32 {
                            format!("{:.1}k", freq / 1000.0_f32)
                        } else {
                            format!("{freq:.0}")
                        };
                        let fx_slot = &mut console.fx_rack.slots[fx_idx.min(7)];
                        let linked = fx_slot.geq_stereo_link;
                        let is_b = ui_state.tft.geq_on_faders_ch_b && !linked;
                        let mut cur_gain = if is_b {
                            fx_slot.geq_right[band_idx]
                        } else {
                            fx_slot.geq_left[band_idx]
                        };
                        let scrib = ScribbleStrip::new(
                            format!("{cur_gain:+.1}dB"),
                            x32_core::ScribbleColor::Cyan,
                        );
                        let _ = scribble_strip_ex(ui, &scrib, &f_lbl, 0, 0, false, btn_w);
                        if led_button(ui, "0 dB", cur_gain.abs() > 0.05_f32, LedColor::Cyan, Vec2::new(btn_w, 16.0_f32), false)
                            .on_hover_text("Band auf 0.0 dB zurücksetzen")
                            .clicked()
                        {
                            cur_gain = 0.0_f32;
                            changed = true;
                        }
                        let mut norm = ((cur_gain + 15.0_f32) / 30.0_f32).clamp(0.0_f32, 1.0_f32);
                        if motorized_fader(
                            ui,
                            ("geq_fader", fx_idx, band_idx),
                            &mut norm,
                            btn_w,
                            fader_h,
                            Color32::from_rgb(80, 220, 245),
                        )
                        .changed()
                        {
                            let db = ((norm * 30.0_f32 - 15.0_f32) * 2.0_f32).round() * 0.5_f32;
                            cur_gain = db.clamp(-15.0_f32, 15.0_f32);
                            changed = true;
                        }
                        if changed {
                            if is_b {
                                fx_slot.geq_right[band_idx] = cur_gain;
                            } else {
                                fx_slot.geq_left[band_idx] = cur_gain;
                                if linked {
                                    fx_slot.geq_right[band_idx] = cur_gain;
                                }
                            }
                        }
                    } else {
                        ui.label(RichText::new("-").color(Color32::DARK_GRAY));
                    }
                    return;
                }
                match ui_state.right_layer {
                    RightFaderLayer::Dca1_8 => {
                        let selected = console.selected == SelectedStrip::Dca(slot);
                        if led_button(ui, "SEL", selected, LedColor::Green, Vec2::new(btn_w, 16.0_f32), false).clicked() {
                            console.select_strip(SelectedStrip::Dca(slot));
                        }
                        if led_button(ui, "SOLO", console.dcas[slot].solo, LedColor::Yellow, Vec2::new(btn_w, 14.0_f32), false).clicked() {
                            let next = !console.dcas[slot].solo;
                            console.set_solo(SelectedStrip::Dca(slot), next);
                            changed = true;
                        }
                        ui.add_space(10.0_f32);
                        if scribble_strip_ex(ui, &console.dcas[slot].scribble, &format!("DCA {}", slot + 1), 0, 0, selected, btn_w).clicked() {
                            console.select_strip(SelectedStrip::Dca(slot));
                        }
                        if led_button(ui, "MUTE", console.dcas[slot].mute, LedColor::Red, Vec2::new(btn_w, 16.0_f32), false).clicked() {
                            console.dcas[slot].mute = !console.dcas[slot].mute;
                            changed = true;
                        }
                        changed |= motorized_fader(
                            ui,
                            ("right_dca", slot),
                            &mut console.dcas[slot].fader,
                            btn_w,
                            fader_h,
                            Color32::from_rgb(90, 145, 225),
                        ).changed();
                    }
                    RightFaderLayer::Bus1_8 | RightFaderLayer::Bus9_16 => {
                        let base = if ui_state.right_layer == RightFaderLayer::Bus1_8 { 0 } else { 8 };
                        let b_idx = base + slot;
                        if sof_ch_to_bus {
                            changed |= render_channel_to_bus_strip(
                                ui,
                                console,
                                meters,
                                b_idx,
                                ("right_sof_bus", slot),
                                btn_w,
                                meter_w,
                                fader_w,
                                fader_h,
                            );
                        } else {
                            changed |= render_bus_strip_body(
                                ui,
                                console,
                                meters,
                                b_idx,
                                ("right_bus", slot),
                                btn_w,
                                meter_w,
                                fader_w,
                                fader_h,
                            );
                        }
                    }
                    RightFaderLayer::MatrixMainC => {
                        if slot < 6 {
                            let selected = console.selected == SelectedStrip::Matrix(slot);
                            if led_button(ui, "SEL", selected, LedColor::Green, Vec2::new(btn_w, 16.0_f32), false).clicked() {
                                console.select_strip(SelectedStrip::Matrix(slot));
                            }
                            if led_button(ui, "SOLO", console.matrices[slot].solo, LedColor::Yellow, Vec2::new(btn_w, 14.0_f32), false).clicked() {
                                let next = !console.matrices[slot].solo;
                                console.set_solo(SelectedStrip::Matrix(slot), next);
                                changed = true;
                            }
                            channel_status_leds(ui, meters.matrix_db[slot], 0.0_f32, 0.0_f32, btn_w);
                            if scribble_strip_ex(ui, &console.matrices[slot].scribble, &format!("Mtx {}", slot + 1), 0, 0, selected, btn_w).clicked() {
                                console.select_strip(SelectedStrip::Matrix(slot));
                            }
                            if led_button(ui, "MUTE", console.matrices[slot].mute, LedColor::Red, Vec2::new(btn_w, 16.0_f32), false).clicked() {
                                console.matrices[slot].mute = !console.matrices[slot].mute;
                                changed = true;
                            }
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.0_f32;
                                level_meter_vertical(ui, meters.matrix_db[slot], meter_w, fader_h);
                                changed |= motorized_fader(
                                    ui,
                                    ("right_mtx", slot),
                                    &mut console.matrices[slot].fader,
                                    fader_w,
                                    fader_h,
                                    Color32::from_rgb(205, 210, 220),
                                ).changed();
                            });
                        } else if slot == 6 {
                            let selected = console.selected == SelectedStrip::MainMc;
                            if led_button(ui, "SEL", selected, LedColor::Green, Vec2::new(btn_w, 16.0_f32), false).clicked() {
                                console.select_strip(SelectedStrip::MainMc);
                            }
                            if led_button(ui, "SOLO", console.main_bus.mc_solo, LedColor::Yellow, Vec2::new(btn_w, 14.0_f32), false).clicked() {
                                let next = !console.main_bus.mc_solo;
                                console.set_solo(SelectedStrip::MainMc, next);
                                changed = true;
                            }
                            channel_status_leds(ui, meters.main_mc_db, 0.0_f32, 0.0_f32, btn_w);
                            if scribble_strip_ex(ui, &console.main_bus.mc_scribble, "Mono/C", 0, 0, selected, btn_w).clicked() {
                                console.select_strip(SelectedStrip::MainMc);
                            }
                            if led_button(ui, "MUTE", console.main_bus.mc_mute, LedColor::Red, Vec2::new(btn_w, 16.0_f32), false).clicked() {
                                console.main_bus.mc_mute = !console.main_bus.mc_mute;
                                changed = true;
                            }
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.0_f32;
                                level_meter_vertical(ui, meters.main_mc_db, meter_w, fader_h);
                                changed |= motorized_fader(
                                    ui,
                                    "right_mc",
                                    &mut console.main_bus.mc_fader,
                                    fader_w,
                                    fader_h,
                                    Color32::from_rgb(220, 220, 230),
                                ).changed();
                            });
                        } else {
                            ui.label(RichText::new("-").color(Color32::DARK_GRAY));
                        }
                    }
                    RightFaderLayer::LeftMirror(_) => {}
                }
            });
        });
    }

    // 17th Motorized Fader: MAIN LR (CLR SOLO + SOLO + red-accent master strip + stereo L/R meter)
    let main_rect = Rect::from_min_size(
        Pos2::new(
            strips_rect.left() + 8.0_f32 * (strip_w + strip_gap),
            strips_rect.top(),
        ),
        Vec2::new(strip_w, strips_rect.height()),
    );
    let mp = ui.painter_at(main_rect);
    mp.rect_filled(main_rect, 4.0_f32, Color32::from_rgb(52, 38, 38));
    mp.rect_stroke(
        main_rect,
        4.0_f32,
        Stroke::new(1.5_f32, Color32::from_rgb(185, 72, 68)),
        StrokeKind::Inside,
    );

    let m_in = main_rect.shrink(3.0_f32);
    let m_btn_w = m_in.width().max(20.0_f32);
    let m_fader_w = (m_in.width() - 13.0_f32).max(16.0_f32);
    let main_fader_h = (fader_h - 15.0_f32).max(52.0_f32);
    ui.scope_builder(UiBuilder::new().max_rect(m_in), |ui| {
        ui.set_clip_rect(m_in);
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0_f32;
            let selected = console.selected == SelectedStrip::MainLr;
            if led_button(ui, "SEL", selected, LedColor::Green, Vec2::new(m_btn_w, 15.0_f32), false).clicked() {
                console.select_strip(SelectedStrip::MainLr);
            }
            if led_button(
                ui,
                "CLR SOLO",
                console.any_solo_active(),
                LedColor::Red,
                Vec2::new(m_btn_w, 13.0_f32),
                true,
            )
            .on_hover_text("Alle aktiven Solos löschen [Esc]")
            .clicked()
            {
                console.clear_all_solos();
                changed = true;
            }
            if led_button(ui, "SOLO", console.main_bus.lr_solo, LedColor::Yellow, Vec2::new(m_btn_w, 14.0_f32), false).clicked() {
                let next = !console.main_bus.lr_solo;
                console.set_solo(SelectedStrip::MainLr, next);
                changed = true;
            }
            channel_status_leds(
                ui,
                meters.main_lr_db[0].max(meters.main_lr_db[1]),
                0.0_f32,
                meters.main_comp_gr_db,
                m_btn_w,
            );
            if scribble_strip_ex(ui, &console.main_bus.lr_scribble, "MASTER", 0, 0, selected, m_btn_w).clicked() {
                console.select_strip(SelectedStrip::MainLr);
            }
            if led_button(ui, "MUTE", console.main_bus.lr_mute, LedColor::Red, Vec2::new(m_btn_w, 15.0_f32), false).clicked() {
                console.main_bus.lr_mute = !console.main_bus.lr_mute;
                changed = true;
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 1.5_f32;
                level_meter_vertical(ui, meters.main_lr_db[0], 5.0_f32, main_fader_h);
                level_meter_vertical(ui, meters.main_lr_db[1], 5.0_f32, main_fader_h);
                changed |= motorized_fader(
                    ui,
                    "main_lr_fader",
                    &mut console.main_bus.lr_fader,
                    m_fader_w,
                    main_fader_h,
                    Color32::from_rgb(232, 236, 242),
                ).changed();
            });
        });
    });

    changed
}

/// Far-right X32 Compact workflow column: SCENES (UNDO/GO/PREV/NEXT/VIEW), ASSIGN (2x4), MUTE GROUPS (2x3).
fn render_far_right_workflow_column(
    ui: &mut Ui,
    console: &mut ConsoleState,
    ui_state: &mut ConsoleUiState,
    scenes: &[Scene],
    rect: Rect,
) -> bool {
    let mut changed = false;
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 6.0_f32, Color32::from_rgb(38, 41, 46));
    p.rect_stroke(
        rect,
        6.0_f32,
        Stroke::new(1.5_f32, Color32::from_rgb(60, 64, 72)),
        StrokeKind::Inside,
    );

    let inner = rect.shrink(4.0_f32);
    let gap = 4.0_f32;
    let h_avail = (inner.height() - gap * 2.0_f32).max(160.0_f32);
    let scenes_h = (h_avail * 0.22_f32).clamp(56.0_f32, 68.0_f32);
    let mute_h = (h_avail * 0.25_f32).clamp(58.0_f32, 74.0_f32);
    let assign_h = (h_avail - scenes_h - mute_h).max(115.0_f32);

    let scenes_rect = Rect::from_min_size(inner.min, Vec2::new(inner.width(), scenes_h));
    let assign_rect = Rect::from_min_size(
        Pos2::new(inner.left(), scenes_rect.bottom() + gap),
        Vec2::new(inner.width(), assign_h),
    );
    let mute_rect = Rect::from_min_size(
        Pos2::new(inner.left(), assign_rect.bottom() + gap),
        Vec2::new(inner.width(), mute_h),
    );

    // 1. SCENES box
    draw_workflow_box(ui, scenes_rect, "SCENES", |ui, box_in| {
        ui.spacing_mut().item_spacing.y = 1.5_f32;
        let half_w = ((box_in.width() - 3.0_f32) * 0.5_f32).max(20.0_f32);
        let third_w = ((box_in.width() - 6.0_f32) / 3.0_f32).max(16.0_f32);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0_f32;
            if led_button(
                ui,
                "UNDO",
                ui_state.scene_undo_snapshot.is_some(),
                LedColor::Amber,
                Vec2::new(half_w, 15.0_f32),
                false,
            )
            .on_hover_text("Letzten Szenen-Recall rückgängig machen")
            .clicked()
            {
                if let Some(prev) = ui_state.scene_undo_snapshot.take() {
                    *console = *prev;
                    changed = true;
                }
            }
            if led_button(
                ui,
                "GO",
                !scenes.is_empty(),
                LedColor::Red,
                Vec2::new(half_w, 15.0_f32),
                false,
            )
            .on_hover_text("Ausgewählte Szene laden (mit Recall Safes)")
            .clicked()
            {
                if let Some(i) = ui_state.tft.active_scene_idx {
                    if let Some(sc) = scenes.get(i) {
                        ui_state.scene_undo_snapshot = Some(Box::new(console.clone()));
                        let safes = console.recall_safes;
                        sc.recall_into(console, &safes);
                        changed = true;
                    }
                }
            }
        });
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0_f32;
            if led_button(ui, "◀", false, LedColor::White, Vec2::new(third_w, 14.0_f32), false)
                .on_hover_text("Vorherige nicht übersprungene Szene")
                .clicked()
                && !scenes.is_empty()
            {
                let cur = ui_state.tft.active_scene_idx.unwrap_or(0);
                let mut next = cur;
                for step in 1..=scenes.len() {
                    let cand = (cur + scenes.len() - step % scenes.len()) % scenes.len();
                    if !scenes[cand].skip {
                        next = cand;
                        break;
                    }
                }
                ui_state.tft.active_scene_idx = Some(next);
            }
            if led_button(ui, "▶", false, LedColor::White, Vec2::new(third_w, 14.0_f32), false)
                .on_hover_text("Nächste nicht übersprungene Szene")
                .clicked()
                && !scenes.is_empty()
            {
                let cur = ui_state.tft.active_scene_idx.unwrap_or(0);
                let mut next = cur;
                for step in 1..=scenes.len() {
                    let cand = (cur + step) % scenes.len();
                    if !scenes[cand].skip {
                        next = cand;
                        break;
                    }
                }
                ui_state.tft.active_scene_idx = Some(next);
            }
            if led_button(
                ui,
                "VIEW",
                ui_state.tft.page == TftMainPage::Scenes,
                LedColor::Amber,
                Vec2::new(third_w, 14.0_f32),
                false,
            )
            .on_hover_text("Scenes-Menü im TFT öffnen")
            .clicked()
            {
                ui_state.tft.page = TftMainPage::Scenes;
            }
        });
        let sc_lbl = ui_state
            .tft
            .active_scene_idx
            .and_then(|i| scenes.get(i).map(|s| format!("{:02}: {}", i + 1, s.name)))
            .unwrap_or_else(|| "-- Keine Szene".to_string());
        ui.label(
            RichText::new(sc_lbl)
                .monospace()
                .size(7.5_f32)
                .color(Color32::from_rgb(205, 212, 224)),
        );
    });

    // 2. ASSIGN box (Set A/B/C + VIEW + 4 mini encoders + 2x4 buttons driven by console.assign)
    draw_workflow_box(ui, assign_rect, "ASSIGN", |ui, box_in| {
        let active_set = console.assign.active_set.min(2);
        let q_w = ((box_in.width() - 6.0_f32) / 4.0_f32).max(12.0_f32);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0_f32;
            for (idx, lbl) in [(0, "A"), (1, "B"), (2, "C")] {
                if led_button(
                    ui,
                    lbl,
                    active_set == idx,
                    LedColor::Cyan,
                    Vec2::new(q_w, 14.0_f32),
                    false,
                )
                .clicked()
                {
                    console.assign.active_set = idx;
                }
            }
            if led_button(
                ui,
                "VIEW",
                ui_state.tft.page == TftMainPage::Assign,
                LedColor::Amber,
                Vec2::new(q_w, 14.0_f32),
                false,
            )
            .on_hover_text("Assign A/B/C Seite im TFT öffnen")
            .clicked()
            {
                ui_state.tft.page = TftMainPage::Assign;
            }
        });

        let enc_w = ((box_in.width() - 3.0_f32) * 0.5_f32).max(44.0_f32);
        let active_assign_tab = match active_set {
            0 => AssignSubTab::SetA,
            1 => AssignSubTab::SetB,
            _ => AssignSubTab::SetC,
        };
        for erow in 0..2 {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0_f32;
                for ecol in 0..2 {
                    let e_idx = erow * 2 + ecol;
                    let target = console.assign.sets[active_set].encoders[e_idx];
                    let (enc_chg, open_cfg) =
                        render_assign_encoder_mini(ui, console, target, e_idx, enc_w);
                    changed |= enc_chg;
                    if open_cfg {
                        ui_state.tft.page = TftMainPage::Assign;
                        ui_state.tft.assign_tab = active_assign_tab;
                    }
                }
            });
        }

        let half_w = ((box_in.width() - 3.0_f32) * 0.5_f32).max(20.0_f32);
        let btn_h = ((ui.available_height() - 6.0_f32) / 4.0_f32).clamp(12.0_f32, 19.0_f32);
        let now = ui.input(|i| i.time);
        for row in 0..4 {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0_f32;
                for col in 0..2 {
                    let idx = row * 2 + col;
                    let target = console.assign.sets[active_set].buttons[idx];
                    let active = assign_button_is_active(target, console, ui_state, now, ui.ctx());
                    let led_col = match target {
                        AssignButtonTarget::TapTempo
                        | AssignButtonTarget::ToggleGeqOnFaders
                        | AssignButtonTarget::SelectStrip(_) => LedColor::Green,
                        AssignButtonTarget::ClearSolo
                        | AssignButtonTarget::ToggleOsc
                        | AssignButtonTarget::MuteGroup(_)
                        | AssignButtonTarget::MuteStrip(_) => LedColor::Red,
                        AssignButtonTarget::JumpToPage(_) => LedColor::Cyan,
                        _ => LedColor::Amber,
                    };
                    let mut tip = format!(
                        "{} [Set {} B{}]: {}\nRechtsklick = im TFT konfigurieren",
                        target.short_label(),
                        ["A", "B", "C"][active_set],
                        idx + 1,
                        target.label()
                    );
                    if target == AssignButtonTarget::TapTempo {
                        if let Some(bpm) = ui_state.last_tap_bpm {
                            tip.push_str(&format!("\nAktuell: {bpm:.1} BPM"));
                        }
                    }
                    let short = target.short_label();
                    let resp = led_button(
                        ui,
                        &short,
                        active,
                        led_col,
                        Vec2::new(half_w, btn_h),
                        false,
                    )
                    .on_hover_text(tip);
                    if resp.clicked() {
                        changed |= execute_assign_target(target, console, ui_state, scenes, now);
                    }
                    if resp.secondary_clicked() {
                        ui_state.tft.page = TftMainPage::Assign;
                        ui_state.tft.assign_tab = active_assign_tab;
                    }
                }
            });
        }
    });

    // 3. MUTE GROUPS box (2x3 grid of 6 glowing coral-red buttons 1..6)
    draw_workflow_box(ui, mute_rect, "MUTE GROUPS", |ui, box_in| {
        let half_w = ((box_in.width() - 3.0_f32) * 0.5_f32).max(20.0_f32);
        let btn_h = ((ui.available_height() - 4.0_f32) / 3.0_f32).clamp(13.0_f32, 20.0_f32);
        for row in 0..3 {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0_f32;
                for col in 0..2 {
                    let mg = row * 2 + col;
                    if led_button(
                        ui,
                        &format!("{}", mg + 1),
                        console.mute_groups[mg].active,
                        LedColor::Red,
                        Vec2::new(half_w, btn_h),
                        false,
                    )
                    .on_hover_text(format!("Mute Group {} aktivieren/deaktivieren", mg + 1))
                    .clicked()
                    {
                        console.mute_groups[mg].active = !console.mute_groups[mg].active;
                        changed = true;
                    }
                }
            });
        }
    });

    changed
}

fn draw_workflow_box(
    ui: &mut Ui,
    rect: Rect,
    title: &str,
    add_contents: impl FnOnce(&mut Ui, Rect),
) {
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 4.0_f32, Color32::from_rgb(30, 33, 38));
    p.rect_stroke(
        rect,
        4.0_f32,
        Stroke::new(0.8_f32, Color32::from_rgb(56, 60, 68)),
        StrokeKind::Inside,
    );
    let inner = rect.shrink(3.5_f32);
    ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0_f32;
            ui.label(
                RichText::new(title)
                    .size(7.5_f32)
                    .strong()
                    .color(Color32::from_rgb(195, 202, 214)),
            );
            add_contents(ui, inner);
        });
    });
}

fn render_assign_encoder_mini(
    ui: &mut Ui,
    console: &mut ConsoleState,
    target: AssignEncoderTarget,
    _e_idx: usize,
    width: f32,
) -> (bool, bool) {
    let lbl = target.short_label();
    let accent = Color32::from_rgb(80, 185, 250);
    let resp_opt = match target {
        AssignEncoderTarget::None => {
            let (rect, resp) =
                ui.allocate_exact_size(Vec2::new(width.max(36.0_f32), 16.0_f32), egui::Sense::click());
            let p = ui.painter();
            p.rect_filled(rect, 3.0_f32, Color32::from_rgb(16, 20, 28));
            p.rect_stroke(
                rect,
                3.0_f32,
                Stroke::new(0.8_f32, Color32::from_rgb(42, 48, 60)),
                StrokeKind::Inside,
            );
            p.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "---",
                egui::FontId::monospace(8.0_f32),
                Color32::from_rgb(100, 110, 126),
            );
            Some(resp.on_hover_text("Nicht belegt — Rechtsklick zum Konfigurieren"))
        }
        AssignEncoderTarget::MonitorLevel => Some(x32_compact_bar(
            ui,
            &lbl,
            &mut console.monitor.monitor_level,
            0.0_f32,
            1.0_f32,
            0.75_f32,
            "",
            accent,
            false,
            width,
        )),
        AssignEncoderTarget::OscLevel => Some(x32_compact_bar(
            ui,
            &lbl,
            &mut console.monitor.osc_level_db,
            -60.0_f32,
            -3.0_f32,
            -20.0_f32,
            "",
            Color32::from_rgb(245, 135, 55),
            false,
            width,
        )),
        AssignEncoderTarget::ChannelFader(c) if c < 32 => Some(x32_compact_bar(
            ui,
            &lbl,
            &mut console.channels[c].fader,
            0.0_f32,
            1.0_f32,
            0.75_f32,
            "dB_fader",
            Color32::from_rgb(245, 165, 55),
            false,
            width,
        )),
        AssignEncoderTarget::ChannelGain(c) if c < 32 => Some(x32_compact_bar(
            ui,
            &lbl,
            &mut console.channels[c].preamp.gain_db,
            -12.0_f32,
            60.0_f32,
            0.0_f32,
            "dB",
            Color32::from_rgb(245, 118, 38),
            false,
            width,
        )),
        AssignEncoderTarget::ChannelPan(c) if c < 32 => Some(x32_compact_bar(
            ui,
            &lbl,
            &mut console.channels[c].pan,
            -1.0_f32,
            1.0_f32,
            0.0_f32,
            "",
            accent,
            true,
            width,
        )),
        AssignEncoderTarget::ChannelSend(c, b) if c < 32 && b < 16 => Some(x32_compact_bar(
            ui,
            &lbl,
            &mut console.channels[c].sends[b].level,
            0.0_f32,
            1.0_f32,
            0.0_f32,
            "",
            Color32::from_rgb(205, 120, 225),
            false,
            width,
        )),
        AssignEncoderTarget::BusMasterFader(b) if b < 16 => Some(x32_compact_bar(
            ui,
            &lbl,
            &mut console.mix_buses[b].fader,
            0.0_f32,
            1.0_f32,
            0.75_f32,
            "dB_fader",
            Color32::from_rgb(245, 195, 55),
            false,
            width,
        )),
        AssignEncoderTarget::MatrixFader(m) if m < 6 => Some(x32_compact_bar(
            ui,
            &lbl,
            &mut console.matrices[m].fader,
            0.0_f32,
            1.0_f32,
            0.75_f32,
            "dB_fader",
            Color32::from_rgb(95, 210, 175),
            false,
            width,
        )),
        AssignEncoderTarget::DcaFader(d) if d < 8 => Some(x32_compact_bar(
            ui,
            &lbl,
            &mut console.dcas[d].fader,
            0.0_f32,
            1.0_f32,
            0.75_f32,
            "dB_fader",
            Color32::from_rgb(235, 155, 75),
            false,
            width,
        )),
        AssignEncoderTarget::MainLrFader => Some(x32_compact_bar(
            ui,
            &lbl,
            &mut console.main_bus.lr_fader,
            0.0_f32,
            1.0_f32,
            0.75_f32,
            "dB_fader",
            Color32::from_rgb(245, 95, 75),
            false,
            width,
        )),
        AssignEncoderTarget::MainMcFader => Some(x32_compact_bar(
            ui,
            &lbl,
            &mut console.main_bus.mc_fader,
            0.0_f32,
            1.0_f32,
            0.75_f32,
            "dB_fader",
            Color32::from_rgb(245, 130, 85),
            false,
            width,
        )),
        AssignEncoderTarget::FxParam { slot, param_idx } if slot < 8 => {
            let fx = &mut console.fx_rack.slots[slot];
            let col = Color32::from_rgb(195, 125, 240);
            match param_idx {
                0 => Some(x32_compact_bar(
                    ui,
                    &lbl,
                    &mut fx.rev_decay_s,
                    0.2_f32,
                    8.0_f32,
                    2.0_f32,
                    "",
                    col,
                    false,
                    width,
                )),
                1 => Some(x32_compact_bar(
                    ui,
                    &lbl,
                    &mut fx.fx_mix,
                    0.0_f32,
                    1.0_f32,
                    1.0_f32,
                    "%",
                    col,
                    false,
                    width,
                )),
                2 => Some(x32_compact_bar(
                    ui,
                    &lbl,
                    &mut fx.rev_size,
                    0.3_f32,
                    1.3_f32,
                    0.7_f32,
                    "",
                    col,
                    false,
                    width,
                )),
                _ => Some(x32_compact_bar(
                    ui,
                    &lbl,
                    &mut fx.dyn_output_db,
                    -12.0_f32,
                    12.0_f32,
                    0.0_f32,
                    "dB",
                    col,
                    false,
                    width,
                )),
            }
        }
        _ => None,
    };
    if let Some(resp) = resp_opt {
        (resp.changed(), resp.secondary_clicked())
    } else {
        (false, false)
    }
}

fn assign_button_is_active(
    target: AssignButtonTarget,
    console: &ConsoleState,
    ui_state: &ConsoleUiState,
    now: f64,
    ctx: &egui::Context,
) -> bool {
    match target {
        AssignButtonTarget::TapTempo => {
            let flash = ui_state.tap_times.last().is_some_and(|&t| now - t < 0.25_f64);
            if flash {
                ctx.request_repaint_after(std::time::Duration::from_millis(120));
            }
            flash
        }
        AssignButtonTarget::MonitorMono => console.monitor.mono_on,
        AssignButtonTarget::MonitorDim => console.monitor.dim_on,
        AssignButtonTarget::CycleRta => ui_state.tft.eq_rta_mode != 0,
        AssignButtonTarget::ToggleOsc => console.monitor.osc_on,
        AssignButtonTarget::TalkbackA => console.monitor.talkback.talk_a_on,
        AssignButtonTarget::TalkbackB => console.monitor.talkback.talk_b_on,
        AssignButtonTarget::ToggleSof => console.sends_on_fader,
        AssignButtonTarget::ToggleGeqOnFaders => ui_state.tft.geq_on_faders_slot.is_some(),
        AssignButtonTarget::ClearSolo => console.any_solo_active(),
        AssignButtonTarget::MuteGroup(g) if g < 6 => console.mute_groups[g].active,
        AssignButtonTarget::FxBypass(s) if s < 8 => !console.fx_rack.slots[s].fx_active,
        AssignButtonTarget::SelectStrip(s) => console.selected == s,
        AssignButtonTarget::MuteStrip(s) => match s {
            SelectedStrip::Input(i) if i < 32 => console.channels[i].mute,
            SelectedStrip::Aux(i) if i < 8 => console.aux_channels[i].mute,
            SelectedStrip::FxReturn(i) if i < 4 => console.fx_returns[i].mute,
            SelectedStrip::MixBus(i) if i < 16 => console.mix_buses[i].mute,
            SelectedStrip::Matrix(i) if i < 6 => console.matrices[i].mute,
            SelectedStrip::Dca(i) if i < 8 => console.dcas[i].mute,
            SelectedStrip::MainLr => console.main_bus.lr_mute,
            SelectedStrip::MainMc => console.main_bus.mc_mute,
            _ => false,
        },
        AssignButtonTarget::SoloStrip(s) => match s {
            SelectedStrip::Input(i) if i < 32 => console.channels[i].solo,
            SelectedStrip::Aux(i) if i < 8 => console.aux_channels[i].solo,
            SelectedStrip::FxReturn(i) if i < 4 => console.fx_returns[i].solo,
            SelectedStrip::MixBus(i) if i < 16 => console.mix_buses[i].solo,
            SelectedStrip::Matrix(i) if i < 6 => console.matrices[i].solo,
            SelectedStrip::Dca(i) if i < 8 => console.dcas[i].solo,
            SelectedStrip::MainLr => console.main_bus.lr_solo,
            SelectedStrip::MainMc => console.main_bus.mc_solo,
            _ => false,
        },
        _ => false,
    }
}

fn execute_assign_target(
    target: AssignButtonTarget,
    console: &mut ConsoleState,
    ui_state: &mut ConsoleUiState,
    scenes: &[Scene],
    now: f64,
) -> bool {
    match target {
        AssignButtonTarget::None => false,
        AssignButtonTarget::TapTempo => {
            ui_state.tap_times.retain(|&t| now - t <= 2.5_f64);
            ui_state.tap_times.push(now);
            if ui_state.tap_times.len() >= 2 {
                let span = ui_state.tap_times.last().unwrap() - ui_state.tap_times.first().unwrap();
                let avg_s = (span / (ui_state.tap_times.len() - 1) as f64).clamp(0.15_f64, 2.5_f64);
                ui_state.last_tap_bpm = Some((60.0_f64 / avg_s) as f32);
                let ms = (avg_s * 1000.0_f64) as f32;
                for slot in &mut console.fx_rack.slots {
                    if matches!(
                        slot.fx_type,
                        FxType::StereoDelay
                            | FxType::ThreeTapDelay
                            | FxType::ModulationDelay
                            | FxType::DelayChamber
                            | FxType::DelayChorus
                            | FxType::DelayFlanger
                    ) {
                        slot.dly_time_l_ms = ms.clamp(1.0_f32, 3000.0_f32);
                        slot.dly_time_r_ms = ms.clamp(1.0_f32, 3000.0_f32);
                    }
                }
                return true;
            }
            false
        }
        AssignButtonTarget::MonitorMono => {
            console.monitor.mono_on = !console.monitor.mono_on;
            true
        }
        AssignButtonTarget::MonitorDim => {
            console.monitor.dim_on = !console.monitor.dim_on;
            true
        }
        AssignButtonTarget::CycleRta => {
            ui_state.tft.eq_rta_mode = (ui_state.tft.eq_rta_mode + 1) % 3;
            false
        }
        AssignButtonTarget::ToggleOsc => {
            console.monitor.osc_on = !console.monitor.osc_on;
            true
        }
        AssignButtonTarget::TalkbackA => {
            console.monitor.talkback.talk_a_on = !console.monitor.talkback.talk_a_on;
            true
        }
        AssignButtonTarget::TalkbackB => {
            console.monitor.talkback.talk_b_on = !console.monitor.talkback.talk_b_on;
            true
        }
        AssignButtonTarget::ToggleSof => {
            console.sends_on_fader = !console.sends_on_fader;
            true
        }
        AssignButtonTarget::ToggleGeqOnFaders => {
            ui_state.tft.geq_on_faders_slot = if ui_state.tft.geq_on_faders_slot.is_some() {
                None
            } else {
                Some(4)
            };
            false
        }
        AssignButtonTarget::ClearSolo => {
            console.clear_all_solos();
            true
        }
        AssignButtonTarget::MuteGroup(g) if g < 6 => {
            console.mute_groups[g].active = !console.mute_groups[g].active;
            true
        }
        AssignButtonTarget::FxBypass(s) if s < 8 => {
            console.fx_rack.slots[s].fx_active = !console.fx_rack.slots[s].fx_active;
            true
        }
        AssignButtonTarget::SelectStrip(s) => {
            console.select_strip(s);
            true
        }
        AssignButtonTarget::MuteStrip(s) => match s {
            SelectedStrip::Input(i) if i < 32 => {
                console.channels[i].mute = !console.channels[i].mute;
                true
            }
            SelectedStrip::Aux(i) if i < 8 => {
                console.aux_channels[i].mute = !console.aux_channels[i].mute;
                true
            }
            SelectedStrip::FxReturn(i) if i < 4 => {
                console.fx_returns[i].mute = !console.fx_returns[i].mute;
                true
            }
            SelectedStrip::MixBus(i) if i < 16 => {
                console.mix_buses[i].mute = !console.mix_buses[i].mute;
                true
            }
            SelectedStrip::Matrix(i) if i < 6 => {
                console.matrices[i].mute = !console.matrices[i].mute;
                true
            }
            SelectedStrip::Dca(i) if i < 8 => {
                console.dcas[i].mute = !console.dcas[i].mute;
                true
            }
            SelectedStrip::MainLr => {
                console.main_bus.lr_mute = !console.main_bus.lr_mute;
                true
            }
            SelectedStrip::MainMc => {
                console.main_bus.mc_mute = !console.main_bus.mc_mute;
                true
            }
            _ => false,
        },
        AssignButtonTarget::SoloStrip(s) => match s {
            SelectedStrip::Input(i) if i < 32 => {
                console.channels[i].solo = !console.channels[i].solo;
                true
            }
            SelectedStrip::Aux(i) if i < 8 => {
                console.aux_channels[i].solo = !console.aux_channels[i].solo;
                true
            }
            SelectedStrip::FxReturn(i) if i < 4 => {
                console.fx_returns[i].solo = !console.fx_returns[i].solo;
                true
            }
            SelectedStrip::MixBus(i) if i < 16 => {
                console.mix_buses[i].solo = !console.mix_buses[i].solo;
                true
            }
            SelectedStrip::Matrix(i) if i < 6 => {
                console.matrices[i].solo = !console.matrices[i].solo;
                true
            }
            SelectedStrip::Dca(i) if i < 8 => {
                console.dcas[i].solo = !console.dcas[i].solo;
                true
            }
            SelectedStrip::MainLr => {
                console.main_bus.lr_solo = !console.main_bus.lr_solo;
                true
            }
            SelectedStrip::MainMc => {
                console.main_bus.mc_solo = !console.main_bus.mc_solo;
                true
            }
            _ => false,
        },
        AssignButtonTarget::JumpToPage(p) => {
            if let Some((page, _)) = TftMainPage::ALL.get(p as usize) {
                ui_state.tft.page = *page;
            }
            false
        }
        AssignButtonTarget::ScenePrev if !scenes.is_empty() => {
            let cur = ui_state.tft.active_scene_idx.unwrap_or(0);
            ui_state.tft.active_scene_idx = Some(if cur == 0 { scenes.len() - 1 } else { cur - 1 });
            false
        }
        AssignButtonTarget::SceneNext if !scenes.is_empty() => {
            let cur = ui_state.tft.active_scene_idx.unwrap_or(0);
            ui_state.tft.active_scene_idx = Some((cur + 1) % scenes.len());
            false
        }
        AssignButtonTarget::SceneGo => {
            if let Some(i) = ui_state.tft.active_scene_idx {
                if let Some(sc) = scenes.get(i) {
                    ui_state.scene_undo_snapshot = Some(Box::new(console.clone()));
                    let safes = console.recall_safes;
                    sc.recall_into(console, &safes);
                    return true;
                }
            }
            false
        }
        _ => false,
    }
}

#[allow(clippy::too_many_arguments)]
fn render_bus_strip_body(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    b_idx: usize,
    fader_id: impl std::hash::Hash,
    btn_w: f32,
    meter_w: f32,
    fader_w: f32,
    fader_h: f32,
) -> bool {
    let mut changed = false;
    let is_send_target = console.sends_on_fader && console.active_bus_for_sends == b_idx;
    let selected = console.selected == SelectedStrip::MixBus(b_idx) || is_send_target;

    if led_button(ui, "SEL", selected, LedColor::Green, Vec2::new(btn_w, 16.0_f32), false).clicked() {
        console.select_strip(SelectedStrip::MixBus(b_idx));
        console.active_bus_for_sends = b_idx;
        changed = true;
    }
    if led_button(ui, "SOLO", console.mix_buses[b_idx].solo, LedColor::Yellow, Vec2::new(btn_w, 14.0_f32), false).clicked() {
        let next = !console.mix_buses[b_idx].solo;
        console.set_solo(SelectedStrip::MixBus(b_idx), next);
        changed = true;
    }
    channel_status_leds(ui, meters.bus_db[b_idx], 0.0_f32, meters.bus_comp_gr_db[b_idx], btn_w);
    if scribble_strip_ex_link(
        ui,
        &console.mix_buses[b_idx].scribble,
        &format!("Bus {:02}", b_idx + 1),
        console.mix_buses[b_idx].dca_mask,
        console.mix_buses[b_idx].mute_group_mask,
        selected,
        console.mix_buses[b_idx].stereo_link,
        btn_w,
    )
    .clicked()
    {
        console.select_strip(SelectedStrip::MixBus(b_idx));
        console.active_bus_for_sends = b_idx;
        changed = true;
    }
    if led_button(ui, "MUTE", console.mix_buses[b_idx].mute, LedColor::Red, Vec2::new(btn_w, 16.0_f32), false).clicked() {
        console.mix_buses[b_idx].mute = !console.mix_buses[b_idx].mute;
        changed = true;
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0_f32;
        level_meter_vertical(ui, meters.bus_db[b_idx], meter_w, fader_h);
        changed |= motorized_fader(
            ui,
            fader_id,
            &mut console.mix_buses[b_idx].fader,
            fader_w,
            fader_h,
            Color32::from_rgb(230, 190, 75),
        )
        .changed();
    });
    changed
}

/// Renders one right-bank strip in Channel-Centric Sends-on-Fader mode (`Ch XX -> Bus 01..16`).
#[allow(clippy::too_many_arguments)]
fn render_channel_to_bus_strip(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    b_idx: usize,
    fader_id: impl std::hash::Hash,
    btn_w: f32,
    meter_w: f32,
    fader_w: f32,
    fader_h: f32,
) -> bool {
    let mut changed = false;
    let selected_bus = console.selected == SelectedStrip::MixBus(b_idx);

    if led_button(ui, "SEL", selected_bus, LedColor::Green, Vec2::new(btn_w, 16.0_f32), false).clicked() {
        console.select_strip(SelectedStrip::MixBus(b_idx));
        console.active_bus_for_sends = b_idx;
        changed = true;
    }
    if led_button(ui, "SOLO", console.mix_buses[b_idx].solo, LedColor::Yellow, Vec2::new(btn_w, 14.0_f32), false).clicked() {
        console.mix_buses[b_idx].solo = !console.mix_buses[b_idx].solo;
        changed = true;
    }
    channel_status_leds(ui, meters.bus_db[b_idx], 0.0_f32, meters.bus_comp_gr_db[b_idx], btn_w);

    let src_tag = match console.selected {
        SelectedStrip::Input(i) => format!("C{:02}->B{}", i + 1, b_idx + 1),
        SelectedStrip::Aux(i) => format!("A{}->B{}", i + 1, b_idx + 1),
        SelectedStrip::FxReturn(i) if b_idx < 12 => format!("F{}->B{}", i + 1, b_idx + 1),
        _ => format!("Bus {:02}", b_idx + 1),
    };

    let bus_scribble = console.mix_buses[b_idx].scribble.clone();
    if scribble_strip_ex(ui, &bus_scribble, &src_tag, 0, 0, selected_bus, btn_w).clicked() {
        console.select_strip(SelectedStrip::MixBus(b_idx));
        console.active_bus_for_sends = b_idx;
        changed = true;
    }

    let send_mut: Option<&mut BusSend> = match console.selected {
        SelectedStrip::Input(i) => Some(&mut console.channels[i].sends[b_idx]),
        SelectedStrip::Aux(i) => Some(&mut console.aux_channels[i].sends[b_idx]),
        SelectedStrip::FxReturn(i) if b_idx < 12 => Some(&mut console.fx_returns[i].sends[b_idx]),
        _ => None,
    };

    if let Some(send) = send_mut {
        let db = fader_to_db(send.level);
        let _ = db;
        changed |= render_send_fader_body(
            ui,
            send,
            meters.bus_db[b_idx],
            fader_id,
            btn_w,
            meter_w,
            fader_w,
            fader_h,
        );
    } else {
        ui.label(RichText::new("N/A").size(8.5_f32).color(Color32::GRAY));
    }

    changed
}
