use egui::{Color32, Pos2, Rect, RichText, Stroke, StrokeKind, Ui, UiBuilder, Vec2};
use x32_core::{
    fader_to_db, BusSend, ConsoleState, MeterSnapshot, Scene, ScribbleStrip, SelectedStrip,
    SendTapPoint,
};

use crate::views::tft_screen::{render_tft_section, HomeSubTab, TftMainPage, TftUiState};
use crate::widgets::{
    gr_meter_vertical, led_button, level_meter_vertical, motorized_fader, rotary_knob,
    scribble_strip, LedColor,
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RightFaderLayer {
    Dca1_8,
    Bus1_8,
    Bus9_16,
    MatrixMainC,
}

impl RightFaderLayer {
    pub const ALL: [(Self, &'static str); 4] = [
        (Self::Dca1_8, "DCA 1-8"),
        (Self::Bus1_8, "BUS 1-8"),
        (Self::Bus9_16, "BUS9-16"),
        (Self::MatrixMainC, "MTX/M/C"),
    ];
}

pub struct ConsoleUiState {
    pub left_layer: LeftFaderLayer,
    pub right_layer: RightFaderLayer,
    pub tft: TftUiState,
    pub bus_send_bank: usize,
}

impl Default for ConsoleUiState {
    fn default() -> Self {
        Self {
            left_layer: LeftFaderLayer::Ch1_8,
            right_layer: RightFaderLayer::Bus1_8,
            tft: TftUiState::default(),
            bus_send_bank: 0,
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
) -> bool {
    let mut changed = false;
    let full_rect = ui.available_rect_before_wrap();
    // Reserve the full rect cleanly so egui layout matches
    ui.allocate_rect(full_rect, egui::Sense::hover());

    if full_rect.width() < 200.0 || full_rect.height() < 200.0 {
        return false;
    }

    let gap = 6.0;
    let top_h = (full_rect.height() * 0.50).clamp(220.0, (full_rect.height() - 190.0).max(220.0));
    let top_rect = Rect::from_min_max(
        full_rect.min,
        Pos2::new(full_rect.right(), full_rect.top() + top_h),
    );
    let bot_rect = Rect::from_min_max(
        Pos2::new(full_rect.left(), top_rect.bottom() + gap),
        full_rect.max,
    );

    // Top row: Channel Strip (Left) + 7" TFT (Right)
    let strip_w = (top_rect.width() * 0.43).clamp(280.0, 560.0).min(top_rect.width() * 0.48);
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
        changed |= render_channel_strip(ui, console, meters, ui_state, strip_rect);
    });

    ui.scope_builder(UiBuilder::new().max_rect(tft_rect), |ui| {
        ui.set_clip_rect(tft_rect);
        changed |= render_tft_section(ui, console, meters, &mut ui_state.tft, scenes, tft_rect);
    });

    // Bottom row: Left Fader Bank + Center Workflow + Right Fader Bank (incl. Main LR)
    let center_w = (bot_rect.width() * 0.055).clamp(50.0, 74.0);
    let rem_w = (bot_rect.width() - center_w - gap * 2.0).max(100.0);
    let left_bank_w = (rem_w * (8.9 / 18.9)).floor();
    let right_bank_w = (rem_w - left_bank_w).max(50.0);

    let left_rect = Rect::from_min_size(bot_rect.min, Vec2::new(left_bank_w, bot_rect.height()));
    let center_rect = Rect::from_min_size(
        Pos2::new(left_rect.right() + gap, bot_rect.top()),
        Vec2::new(center_w, bot_rect.height()),
    );
    let right_rect = Rect::from_min_size(
        Pos2::new(center_rect.right() + gap, bot_rect.top()),
        Vec2::new(right_bank_w, bot_rect.height()),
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
        changed |= render_center_utility_column(ui, console, ui_state, center_rect, sof_is_bus_to_ch, sof_is_ch_to_bus);
    });

    ui.scope_builder(UiBuilder::new().max_rect(right_rect), |ui| {
        ui.set_clip_rect(right_rect);
        changed |= render_right_fader_bank(ui, console, meters, ui_state, right_rect, sof_is_ch_to_bus);
    });

    changed
}

fn render_channel_strip(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    ui_state: &mut ConsoleUiState,
    rect: Rect,
) -> bool {
    let mut changed = false;
    let ch_idx = match console.selected {
        SelectedStrip::Input(i) => i,
        _ => 0,
    };

    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 6.0, Color32::from_rgb(28, 32, 38));
    painter.rect_stroke(
        rect,
        6.0,
        Stroke::new(1.5, Color32::from_rgb(52, 58, 68)),
        StrokeKind::Inside,
    );

    let inner = rect.shrink(6.0);
    let hdr_h = 18.0;
    let row_gap = 4.0;
    let row_h = ((inner.height() - hdr_h - row_gap * 2.0) * 0.5).max(80.0);
    let box_gap = 4.0;

    // Header
    let hdr_rect = Rect::from_min_size(inner.min, Vec2::new(inner.width(), hdr_h));
    ui.scope_builder(UiBuilder::new().max_rect(hdr_rect), |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "CHANNEL STRIP — Ch {:02} ({})",
                    ch_idx + 1,
                    console.channels[ch_idx].scribble.name
                ))
                .strong()
                .size(10.5)
                .color(Color32::from_rgb(240, 185, 55)),
            );
            if console.selected != SelectedStrip::Input(ch_idx) {
                ui.label(RichText::new("(Ch 01)").size(9.0).color(Color32::GRAY));
            }
        });
    });

    let r1_y = hdr_rect.bottom() + row_gap;
    let r2_y = r1_y + row_h + row_gap;

    // Row 1 widths: PREAMP (36%) | GATE (28%) | DYNAMICS (36%)
    let w_avail = inner.width() - box_gap * 2.0;
    let w_pre = (w_avail * 0.36).floor();
    let w_gate = (w_avail * 0.28).floor();
    let w_dyn = (w_avail - w_pre - w_gate).max(60.0);

    let pre_rect = Rect::from_min_size(Pos2::new(inner.left(), r1_y), Vec2::new(w_pre, row_h));
    let gate_rect = Rect::from_min_size(Pos2::new(pre_rect.right() + box_gap, r1_y), Vec2::new(w_gate, row_h));
    let dyn_rect = Rect::from_min_size(Pos2::new(gate_rect.right() + box_gap, r1_y), Vec2::new(w_dyn, row_h));

    // Row 2 widths: EQUALIZER (40%) | BUS SENDS (42%) | MAIN (18%)
    let w_eq = (w_avail * 0.40).floor();
    let w_snd = (w_avail * 0.42).floor();
    let w_main = (w_avail - w_eq - w_snd).max(50.0);

    let eq_rect = Rect::from_min_size(Pos2::new(inner.left(), r2_y), Vec2::new(w_eq, row_h));
    let snd_rect = Rect::from_min_size(Pos2::new(eq_rect.right() + box_gap, r2_y), Vec2::new(w_snd, row_h));
    let main_rect = Rect::from_min_size(Pos2::new(snd_rect.right() + box_gap, r2_y), Vec2::new(w_main, row_h));

    // 1. PREAMP
    if draw_strip_box(
        ui,
        pre_rect,
        "PREAMP",
        ui_state.tft.page == TftMainPage::Home && ui_state.tft.home_tab == HomeSubTab::Config,
        |ui, box_in| {
            let knob_sz = (box_in.width() / 2.6).clamp(22.0, 32.0);
            let ch = &mut console.channels[ch_idx];
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                changed |= rotary_knob(
                    ui, "GAIN", &mut ch.preamp.gain_db, -12.0, 60.0, 0.0, "dB",
                    Color32::from_rgb(245, 175, 45), knob_sz,
                ).changed();
                changed |= rotary_knob(
                    ui, "HPF", &mut ch.preamp.low_cut_freq, 20.0, 400.0, 80.0, "Hz",
                    Color32::from_rgb(80, 185, 250), knob_sz,
                ).changed();
            });
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let bw = ((box_in.width() - 6.0) / 3.0).clamp(22.0, 40.0);
                if led_button(ui, "+48V", ch.preamp.phantom_48v, LedColor::Red, Vec2::new(bw, 19.0), false).clicked() {
                    ch.preamp.phantom_48v = !ch.preamp.phantom_48v;
                    changed = true;
                }
                if led_button(ui, "Ø", ch.preamp.phase_invert, LedColor::Amber, Vec2::new(bw, 19.0), false).clicked() {
                    ch.preamp.phase_invert = !ch.preamp.phase_invert;
                    changed = true;
                }
                if led_button(ui, "LC", ch.preamp.low_cut_on, LedColor::Cyan, Vec2::new(bw, 19.0), false).clicked() {
                    ch.preamp.low_cut_on = !ch.preamp.low_cut_on;
                    changed = true;
                }
            });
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
            let knob_sz = (box_in.width() * 0.44).clamp(22.0, 32.0);
            let ch = &mut console.channels[ch_idx];
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                changed |= rotary_knob(
                    ui, "THR", &mut ch.gate.threshold_db, -80.0, 0.0, -50.0, "dB",
                    Color32::from_rgb(245, 175, 45), knob_sz,
                ).changed();
                gr_meter_vertical(ui, meters.ch_gate_gr_db[ch_idx], 7.0, knob_sz + 14.0);
            });
            let bw = (box_in.width() - 4.0).clamp(36.0, 82.0);
            if led_button(ui, "GATE", ch.gate.on, LedColor::Green, Vec2::new(bw, 19.0), false).clicked() {
                ch.gate.on = !ch.gate.on;
                changed = true;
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
            let knob_sz = (box_in.width() / 2.8).clamp(22.0, 32.0);
            let ch = &mut console.channels[ch_idx];
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                changed |= rotary_knob(
                    ui, "THR", &mut ch.dynamics.threshold_db, -60.0, 0.0, -18.0, "dB",
                    Color32::from_rgb(245, 175, 45), knob_sz,
                ).changed();
                changed |= rotary_knob(
                    ui, "RAT", &mut ch.dynamics.ratio, 1.1, 100.0, 3.0, ":1",
                    Color32::from_rgb(80, 185, 250), knob_sz,
                ).changed();
                gr_meter_vertical(ui, meters.ch_comp_gr_db[ch_idx], 7.0, knob_sz + 14.0);
            });
            let bw = (box_in.width() - 4.0).clamp(40.0, 92.0);
            if led_button(ui, "COMP", ch.dynamics.on, LedColor::Green, Vec2::new(bw, 19.0), false).clicked() {
                ch.dynamics.on = !ch.dynamics.on;
                changed = true;
            }
        },
    ) {
        ui_state.tft.page = TftMainPage::Home;
        ui_state.tft.home_tab = HomeSubTab::Dyn;
    }

    // 4. EQUALIZER
    if draw_strip_box(
        ui,
        eq_rect,
        "EQUALIZER",
        ui_state.tft.page == TftMainPage::Home && ui_state.tft.home_tab == HomeSubTab::Eq,
        |ui, box_in| {
            let knob_sz = (box_in.width() / 3.5).clamp(22.0, 32.0);
            let ch = &mut console.channels[ch_idx];
            let b_idx = ui_state.tft.active_eq_band.min(3);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let b = &mut ch.eq.bands[b_idx];
                changed |= rotary_knob(
                    ui, "FREQ", &mut b.freq, 20.0, 20000.0, 1000.0, "Hz",
                    Color32::from_rgb(80, 185, 250), knob_sz,
                ).changed();
                changed |= rotary_knob(
                    ui, "GAIN", &mut b.gain_db, -15.0, 15.0, 0.0, "dB",
                    Color32::from_rgb(245, 175, 45), knob_sz,
                ).changed();
                changed |= rotary_knob(
                    ui, "Q", &mut b.q, 0.3, 10.0, 1.5, "",
                    Color32::from_rgb(80, 215, 140), knob_sz,
                ).changed();
            });
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let eq_bw = (box_in.width() * 0.25).clamp(24.0, 36.0);
                let b_bw = ((box_in.width() - eq_bw - 10.0) / 4.0).clamp(18.0, 28.0);
                if led_button(ui, "EQ", ch.eq.on, LedColor::Green, Vec2::new(eq_bw, 19.0), false).clicked() {
                    ch.eq.on = !ch.eq.on;
                    changed = true;
                }
                for i in 0..4 {
                    if led_button(
                        ui,
                        &format!("B{}", i + 1),
                        ui_state.tft.active_eq_band == i,
                        LedColor::Amber,
                        Vec2::new(b_bw, 19.0),
                        false,
                    ).clicked() {
                        ui_state.tft.active_eq_band = i;
                        ui_state.tft.page = TftMainPage::Home;
                        ui_state.tft.home_tab = HomeSubTab::Eq;
                    }
                }
            });
        },
    ) {
        ui_state.tft.page = TftMainPage::Home;
        ui_state.tft.home_tab = HomeSubTab::Eq;
    }

    // 5. BUS SENDS
    if draw_strip_box(
        ui,
        snd_rect,
        "BUS SENDS",
        ui_state.tft.page == TftMainPage::Home && ui_state.tft.home_tab == HomeSubTab::Sends,
        |ui, box_in| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for bank in 0..4 {
                    let lbl = match bank {
                        0 => "1-4",
                        1 => "5-8",
                        2 => "9-12",
                        _ => "13-16",
                    };
                    if ui
                        .selectable_label(ui_state.bus_send_bank == bank, RichText::new(lbl).size(8.5))
                        .clicked()
                    {
                        ui_state.bus_send_bank = bank;
                    }
                }
            });
            let base = ui_state.bus_send_bank * 4;
            let knob_sz = (box_in.width() / 4.8).clamp(20.0, 27.0);
            let btn_w = ((box_in.width() - 8.0) / 4.0).clamp(20.0, 34.0);
            let ch = &mut console.channels[ch_idx];
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for offset in 0..4 {
                    let b = base + offset;
                    let is_sub = ch.sends[b].tap == SendTapPoint::SubGroup;
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        if is_sub {
                            ui.add_space(knob_sz * 0.35);
                            ui.label(
                                RichText::new(format!("Grp{}", b + 1))
                                    .size(8.5)
                                    .color(Color32::from_rgb(120, 180, 245)),
                            );
                            if led_button(
                                ui,
                                "SUB",
                                ch.sends[b].on,
                                LedColor::Blue,
                                Vec2::new(btn_w, 18.0),
                                false,
                            )
                            .on_hover_text(format!("Subgruppe Bus {} zuweisen/trennen (Unity 0 dB)", b + 1))
                            .clicked()
                            {
                                ch.sends[b].on = !ch.sends[b].on;
                                changed = true;
                            }
                        } else {
                            changed |= rotary_knob(
                                ui,
                                &format!("B{}", b + 1),
                                &mut ch.sends[b].level,
                                0.0,
                                1.0,
                                0.0,
                                "",
                                Color32::from_rgb(245, 175, 45),
                                knob_sz,
                            )
                            .changed();
                            if led_button(
                                ui,
                                "ON",
                                ch.sends[b].on,
                                LedColor::Green,
                                Vec2::new(btn_w, 14.0),
                                false,
                            )
                            .clicked()
                            {
                                ch.sends[b].on = !ch.sends[b].on;
                                changed = true;
                            }
                        }
                    });
                }
            });
        },
    ) {
        ui_state.tft.page = TftMainPage::Home;
        ui_state.tft.home_tab = HomeSubTab::Sends;
    }

    // 6. MAIN BUS
    if draw_strip_box(
        ui,
        main_rect,
        "MAIN",
        ui_state.tft.page == TftMainPage::Home && ui_state.tft.home_tab == HomeSubTab::Main,
        |ui, box_in| {
            let knob_sz = (box_in.width() * 0.68).clamp(22.0, 32.0);
            let ch = &mut console.channels[ch_idx];
            changed |= rotary_knob(
                ui, "PAN", &mut ch.pan, -1.0, 1.0, 0.0, "",
                Color32::from_rgb(245, 175, 45), knob_sz,
            ).changed();
            if led_button(
                ui,
                "LR",
                ch.main_st,
                LedColor::Amber,
                Vec2::new((box_in.width() - 2.0).max(28.0), 19.0),
                false,
            ).clicked() {
                ch.main_st = !ch.main_st;
                changed = true;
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
    p.rect_filled(rect, 4.0, Color32::from_rgb(22, 25, 30));
    let inner = rect.shrink(4.0);
    ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(title)
                    .size(8.5)
                    .strong()
                    .color(Color32::from_rgb(175, 185, 200)),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if led_button(ui, "VIEW", view_active, LedColor::Amber, Vec2::new(34.0, 13.0), false)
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
    p.rect_filled(rect, 6.0, Color32::from_rgb(26, 30, 36));
    p.rect_stroke(
        rect,
        6.0,
        Stroke::new(1.5, Color32::from_rgb(48, 54, 64)),
        StrokeKind::Inside,
    );

    let inner = rect.shrink(5.0);
    let layer_w = (inner.width() * 0.115).clamp(44.0, 62.0);
    let strips_rect = Rect::from_min_max(
        Pos2::new(inner.left() + layer_w + 4.0, inner.top()),
        inner.max,
    );
    let layer_rect = Rect::from_min_size(inner.min, Vec2::new(layer_w, inner.height()));

    ui.scope_builder(UiBuilder::new().max_rect(layer_rect), |ui| {
        ui.set_clip_rect(layer_rect);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(
                RichText::new("LAYER")
                    .size(8.0)
                    .color(Color32::from_rgb(160, 168, 180)),
            );
            let btn_h = ((layer_rect.height() - 30.0) / 8.0).clamp(16.0, 26.0);
            for (layer, label) in LeftFaderLayer::ALL {
                if led_button(
                    ui,
                    label,
                    ui_state.left_layer == layer,
                    LedColor::Amber,
                    Vec2::new(layer_w - 2.0, btn_h),
                    false,
                )
                .clicked()
                {
                    ui_state.left_layer = layer;
                }
            }
        });
    });

    let strip_gap = 3.0;
    let strip_w = ((strips_rect.width() - strip_gap * 7.0) / 8.0).max(26.0);
    let fader_h = (strips_rect.height() - 106.0).clamp(72.0, 195.0);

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
        if led_button(ui, "SUB", send.on, LedColor::Blue, Vec2::new(btn_w, 16.0), false).clicked() {
            send.on = !send.on;
            changed = true;
        }
        let mut unity_pos = if send.on { 0.75 } else { 0.0 };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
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
                send.on = unity_pos > 0.35;
                changed = true;
            }
        });
    } else {
        if led_button(ui, "SEND", send.on, LedColor::Green, Vec2::new(btn_w, 16.0), false).clicked() {
            send.on = !send.on;
            changed = true;
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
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
) -> bool {
    let mut changed = false;
    let active_bus = console.active_bus_for_sends;
    let p = ui.painter_at(s_rect);
    p.rect_filled(s_rect, 4.0, Color32::from_rgb(34, 38, 45));
    p.rect_stroke(
        s_rect,
        4.0,
        Stroke::new(1.0, Color32::from_rgb(20, 22, 26)),
        StrokeKind::Inside,
    );

    let inner = s_rect.shrink(3.0);
    let btn_w = inner.width().max(20.0);
    let meter_w = 6.0;
    let fader_w = (inner.width() - meter_w - 3.0).max(16.0);

    ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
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

                    if led_button(ui, "SEL", selected, LedColor::Amber, Vec2::new(btn_w, 16.0), false).clicked() {
                        console.selected = SelectedStrip::Input(ch_idx);
                    }
                    if led_button(ui, "SOLO", console.channels[ch_idx].solo, LedColor::Yellow, Vec2::new(btn_w, 15.0), false).clicked() {
                        let next = !console.channels[ch_idx].solo;
                        console.set_solo_input(ch_idx, next);
                        changed = true;
                    }
                    let sub_lbl = if sof_bus_to_ch {
                        format!("->B{:02}", active_bus + 1)
                    } else {
                        format!("Ch {:02}", ch_idx + 1)
                    };
                    if scribble_strip(ui, &console.channels[ch_idx].scribble, &sub_lbl, selected, btn_w).clicked() {
                        console.selected = SelectedStrip::Input(ch_idx);
                    }
                    if sof_bus_to_ch {
                        changed |= render_send_fader_body(
                            ui,
                            &mut console.channels[ch_idx].sends[active_bus],
                            meters.ch_pre_db[ch_idx],
                            ("left_send", ch_idx, active_bus),
                            btn_w,
                            meter_w,
                            fader_w,
                            fader_h,
                        );
                    } else {
                        let muted = console.channels[ch_idx].mute;
                        if led_button(ui, "MUTE", muted, LedColor::Red, Vec2::new(btn_w, 16.0), false).clicked() {
                            console.channels[ch_idx].mute = !muted;
                            changed = true;
                        }
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            level_meter_vertical(ui, meters.ch_pre_db[ch_idx], meter_w, fader_h);
                            changed |= motorized_fader(
                                ui,
                                ("left_ch", slot),
                                &mut console.channels[ch_idx].fader,
                                fader_w,
                                fader_h,
                                Color32::from_rgb(175, 182, 192),
                            ).changed();
                        });
                    }
                }
                LeftFaderLayer::AuxUsb => {
                    let selected = console.selected == SelectedStrip::Aux(slot);
                    if led_button(ui, "SEL", selected, LedColor::Amber, Vec2::new(btn_w, 16.0), false).clicked() {
                        console.selected = SelectedStrip::Aux(slot);
                    }
                    if led_button(ui, "SOLO", console.aux_channels[slot].solo, LedColor::Yellow, Vec2::new(btn_w, 15.0), false).clicked() {
                        console.aux_channels[slot].solo = !console.aux_channels[slot].solo;
                        changed = true;
                    }
                    let sub_lbl = if sof_bus_to_ch {
                        format!("->B{:02}", active_bus + 1)
                    } else {
                        format!("Aux {}", slot + 1)
                    };
                    if scribble_strip(ui, &console.aux_channels[slot].scribble, &sub_lbl, selected, btn_w).clicked() {
                        console.selected = SelectedStrip::Aux(slot);
                    }
                    if sof_bus_to_ch {
                        changed |= render_send_fader_body(
                            ui,
                            &mut console.aux_channels[slot].sends[active_bus],
                            meters.aux_db[slot],
                            ("left_aux_send", slot, active_bus),
                            btn_w,
                            meter_w,
                            fader_w,
                            fader_h,
                        );
                    } else {
                        if led_button(ui, "MUTE", console.aux_channels[slot].mute, LedColor::Red, Vec2::new(btn_w, 16.0), false).clicked() {
                            console.aux_channels[slot].mute = !console.aux_channels[slot].mute;
                            changed = true;
                        }
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            level_meter_vertical(ui, meters.aux_db[slot], meter_w, fader_h);
                            changed |= motorized_fader(
                                ui,
                                ("left_aux", slot),
                                &mut console.aux_channels[slot].fader,
                                fader_w,
                                fader_h,
                                Color32::from_rgb(95, 190, 225),
                            ).changed();
                        });
                    }
                }
                LeftFaderLayer::FxRtn => {
                    // Authentic 8 FX Return faders: FX 1L, FX 1R, FX 2L, FX 2R, FX 3L, FX 3R, FX 4L, FX 4R
                    let fx_idx = slot / 2;
                    let is_right = slot % 2 == 1;
                    let lr_tag = if is_right { "R" } else { "L" };
                    let selected = console.selected == SelectedStrip::FxReturn(fx_idx);

                    if led_button(ui, "SEL", selected, LedColor::Amber, Vec2::new(btn_w, 16.0), false).clicked() {
                        console.selected = SelectedStrip::FxReturn(fx_idx);
                    }
                    if led_button(ui, "SOLO", console.fx_returns[fx_idx].solo, LedColor::Yellow, Vec2::new(btn_w, 15.0), false).clicked() {
                        console.fx_returns[fx_idx].solo = !console.fx_returns[fx_idx].solo;
                        changed = true;
                    }
                    let mut scrib: ScribbleStrip = console.fx_returns[fx_idx].scribble.clone();
                    scrib.name = format!("FX {}{}", fx_idx + 1, lr_tag);
                    let sub_lbl = if sof_bus_to_ch && active_bus < 12 {
                        format!("->B{:02}", active_bus + 1)
                    } else {
                        format!("FX{} {lr_tag}", fx_idx + 1)
                    };
                    if scribble_strip(ui, &scrib, &sub_lbl, selected, btn_w).clicked() {
                        console.selected = SelectedStrip::FxReturn(fx_idx);
                    }
                    let meter_db = meters.fx_rtn_db[fx_idx][if is_right { 1 } else { 0 }];
                    if sof_bus_to_ch && active_bus < 12 {
                        changed |= render_send_fader_body(
                            ui,
                            &mut console.fx_returns[fx_idx].sends[active_bus],
                            meter_db,
                            ("left_fx_send", fx_idx, active_bus),
                            btn_w,
                            meter_w,
                            fader_w,
                            fader_h,
                        );
                    } else {
                        if led_button(ui, "MUTE", console.fx_returns[fx_idx].mute, LedColor::Red, Vec2::new(btn_w, 16.0), false).clicked() {
                            console.fx_returns[fx_idx].mute = !console.fx_returns[fx_idx].mute;
                            changed = true;
                        }
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            level_meter_vertical(ui, meter_db, meter_w, fader_h);
                            changed |= motorized_fader(
                                ui,
                                ("left_fx_lr", fx_idx, is_right),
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
                        ("left_bus", slot),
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

fn render_center_utility_column(
    ui: &mut Ui,
    console: &mut ConsoleState,
    ui_state: &mut ConsoleUiState,
    rect: Rect,
    sof_bus_to_ch: bool,
    sof_ch_to_bus: bool,
) -> bool {
    let mut changed = false;
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 6.0, Color32::from_rgb(24, 28, 34));
    p.rect_stroke(
        rect,
        6.0,
        Stroke::new(1.0, Color32::from_rgb(48, 54, 64)),
        StrokeKind::Inside,
    );

    let inner = rect.shrink(4.0);
    let bw = inner.width().max(32.0);
    ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 2.5;
            if led_button(
                ui,
                "SENDS\nFADER",
                console.sends_on_fader,
                LedColor::Amber,
                Vec2::new(bw, 32.0),
                true,
            )
            .on_hover_text("Sends on Fader (Bus->Ch bei Bus-Auswahl, Ch->Bus bei Kanal-Auswahl)")
            .clicked()
            {
                console.sends_on_fader = !console.sends_on_fader;
                // Auto-switch right layer to BUS 1-8 when entering Ch->Bus mode so sends are visible immediately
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
                        .size(8.5)
                        .color(Color32::from_rgb(245, 195, 55)),
                );
            }
            if led_button(
                ui,
                "CLR",
                console.any_solo_active(),
                LedColor::Yellow,
                Vec2::new(bw, 20.0),
                false,
            )
            .clicked()
            {
                console.clear_all_solos();
                changed = true;
            }
            ui.label(RichText::new("MUTE").size(8.0).color(Color32::GRAY));
            let mg_h = ((inner.height() - 96.0) / 6.0).clamp(14.0, 20.0);
            for mg in 0..6 {
                if led_button(
                    ui,
                    &format!("MG{}", mg + 1),
                    console.mute_groups[mg].active,
                    LedColor::Red,
                    Vec2::new(bw, mg_h),
                    false,
                )
                .clicked()
                {
                    console.mute_groups[mg].active = !console.mute_groups[mg].active;
                    changed = true;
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
    sof_ch_to_bus: bool,
) -> bool {
    let mut changed = false;
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 6.0, Color32::from_rgb(26, 30, 36));
    p.rect_stroke(
        rect,
        6.0,
        Stroke::new(1.5, Color32::from_rgb(48, 54, 64)),
        StrokeKind::Inside,
    );

    let inner = rect.shrink(5.0);
    let layer_w = (inner.width() * 0.105).clamp(44.0, 62.0);
    let strips_rect = Rect::from_min_max(
        Pos2::new(inner.left() + layer_w + 4.0, inner.top()),
        inner.max,
    );
    let layer_rect = Rect::from_min_size(inner.min, Vec2::new(layer_w, inner.height()));

    ui.scope_builder(UiBuilder::new().max_rect(layer_rect), |ui| {
        ui.set_clip_rect(layer_rect);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.label(
                RichText::new("GROUP")
                    .size(8.0)
                    .color(Color32::from_rgb(160, 168, 180)),
            );
            for (layer, label) in RightFaderLayer::ALL {
                if led_button(
                    ui,
                    label,
                    ui_state.right_layer == layer,
                    LedColor::Amber,
                    Vec2::new(layer_w - 2.0, 24.0),
                    false,
                )
                .clicked()
                {
                    ui_state.right_layer = layer;
                }
            }
        });
    });

    let strip_gap = 3.0;
    // 9 strips: 8 Group/Bus + 1 Main LR
    let strip_w = ((strips_rect.width() - strip_gap * 8.0) / 9.0).max(26.0);
    let fader_h = (strips_rect.height() - 106.0).clamp(72.0, 195.0);

    for slot in 0..8 {
        let s_rect = Rect::from_min_size(
            Pos2::new(
                strips_rect.left() + slot as f32 * (strip_w + strip_gap),
                strips_rect.top(),
            ),
            Vec2::new(strip_w, strips_rect.height()),
        );
        let sp = ui.painter_at(s_rect);
        sp.rect_filled(s_rect, 4.0, Color32::from_rgb(34, 38, 45));
        sp.rect_stroke(
            s_rect,
            4.0,
            Stroke::new(1.0, Color32::from_rgb(20, 22, 26)),
            StrokeKind::Inside,
        );

        let s_in = s_rect.shrink(3.0);
        let btn_w = s_in.width().max(20.0);
        let meter_w = 6.0;
        let fader_w = (s_in.width() - meter_w - 3.0).max(16.0);

        ui.scope_builder(UiBuilder::new().max_rect(s_in), |ui| {
            ui.set_clip_rect(s_in);
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                match ui_state.right_layer {
                    RightFaderLayer::Dca1_8 => {
                        let selected = console.selected == SelectedStrip::Dca(slot);
                        if led_button(ui, "SEL", selected, LedColor::Amber, Vec2::new(btn_w, 16.0), false).clicked() {
                            console.selected = SelectedStrip::Dca(slot);
                        }
                        ui.add_space(17.0);
                        scribble_strip(ui, &console.dcas[slot].scribble, &format!("DCA {}", slot + 1), selected, btn_w);
                        if led_button(ui, "MUTE", console.dcas[slot].mute, LedColor::Red, Vec2::new(btn_w, 16.0), false).clicked() {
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
                            if led_button(ui, "SEL", selected, LedColor::Amber, Vec2::new(btn_w, 16.0), false).clicked() {
                                console.selected = SelectedStrip::Matrix(slot);
                            }
                            if led_button(ui, "SOLO", console.matrices[slot].solo, LedColor::Yellow, Vec2::new(btn_w, 15.0), false).clicked() {
                                console.matrices[slot].solo = !console.matrices[slot].solo;
                                changed = true;
                            }
                            scribble_strip(ui, &console.matrices[slot].scribble, &format!("Mtx {}", slot + 1), selected, btn_w);
                            if led_button(ui, "MUTE", console.matrices[slot].mute, LedColor::Red, Vec2::new(btn_w, 16.0), false).clicked() {
                                console.matrices[slot].mute = !console.matrices[slot].mute;
                                changed = true;
                            }
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.0;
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
                            if led_button(ui, "SEL", selected, LedColor::Amber, Vec2::new(btn_w, 16.0), false).clicked() {
                                console.selected = SelectedStrip::MainMc;
                            }
                            if led_button(ui, "SOLO", console.main_bus.mc_solo, LedColor::Yellow, Vec2::new(btn_w, 15.0), false).clicked() {
                                console.main_bus.mc_solo = !console.main_bus.mc_solo;
                                changed = true;
                            }
                            scribble_strip(ui, &console.main_bus.mc_scribble, "Mono/C", selected, btn_w);
                            if led_button(ui, "MUTE", console.main_bus.mc_mute, LedColor::Red, Vec2::new(btn_w, 16.0), false).clicked() {
                                console.main_bus.mc_mute = !console.main_bus.mc_mute;
                                changed = true;
                            }
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.0;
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
                }
            });
        });
    }

    // 17th Motorized Fader: MAIN LR
    let main_rect = Rect::from_min_size(
        Pos2::new(
            strips_rect.left() + 8.0 * (strip_w + strip_gap),
            strips_rect.top(),
        ),
        Vec2::new(strip_w, strips_rect.height()),
    );
    let mp = ui.painter_at(main_rect);
    mp.rect_filled(main_rect, 4.0, Color32::from_rgb(42, 34, 34));
    mp.rect_stroke(
        main_rect,
        4.0,
        Stroke::new(1.5, Color32::from_rgb(165, 65, 65)),
        StrokeKind::Inside,
    );

    let m_in = main_rect.shrink(3.0);
    let m_btn_w = m_in.width().max(20.0);
    let m_fader_w = (m_in.width() - 12.0).max(16.0);
    ui.scope_builder(UiBuilder::new().max_rect(m_in), |ui| {
        ui.set_clip_rect(m_in);
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let selected = console.selected == SelectedStrip::MainLr;
            if led_button(ui, "SEL", selected, LedColor::Amber, Vec2::new(m_btn_w, 16.0), false).clicked() {
                console.selected = SelectedStrip::MainLr;
            }
            if led_button(ui, "SOLO", console.main_bus.lr_solo, LedColor::Yellow, Vec2::new(m_btn_w, 15.0), false).clicked() {
                console.main_bus.lr_solo = !console.main_bus.lr_solo;
                changed = true;
            }
            if scribble_strip(ui, &console.main_bus.lr_scribble, "MASTER", selected, m_btn_w).clicked() {
                console.selected = SelectedStrip::MainLr;
            }
            if led_button(ui, "MUTE", console.main_bus.lr_mute, LedColor::Red, Vec2::new(m_btn_w, 16.0), false).clicked() {
                console.main_bus.lr_mute = !console.main_bus.lr_mute;
                changed = true;
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 1.5;
                level_meter_vertical(ui, meters.main_lr_db[0], 5.0, fader_h);
                level_meter_vertical(ui, meters.main_lr_db[1], 5.0, fader_h);
                changed |= motorized_fader(
                    ui,
                    "main_lr_fader",
                    &mut console.main_bus.lr_fader,
                    m_fader_w,
                    fader_h,
                    Color32::from_rgb(215, 70, 70),
                ).changed();
            });
        });
    });

    changed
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

    if led_button(ui, "SEL", selected, LedColor::Amber, Vec2::new(btn_w, 16.0), false).clicked() {
        console.selected = SelectedStrip::MixBus(b_idx);
        console.active_bus_for_sends = b_idx;
        changed = true;
    }
    if led_button(ui, "SOLO", console.mix_buses[b_idx].solo, LedColor::Yellow, Vec2::new(btn_w, 15.0), false).clicked() {
        console.mix_buses[b_idx].solo = !console.mix_buses[b_idx].solo;
        changed = true;
    }
    if scribble_strip(ui, &console.mix_buses[b_idx].scribble, &format!("Bus {:02}", b_idx + 1), selected, btn_w).clicked() {
        console.selected = SelectedStrip::MixBus(b_idx);
        console.active_bus_for_sends = b_idx;
        changed = true;
    }
    if led_button(ui, "MUTE", console.mix_buses[b_idx].mute, LedColor::Red, Vec2::new(btn_w, 16.0), false).clicked() {
        console.mix_buses[b_idx].mute = !console.mix_buses[b_idx].mute;
        changed = true;
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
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

    if led_button(ui, "SEL", selected_bus, LedColor::Amber, Vec2::new(btn_w, 16.0), false).clicked() {
        console.selected = SelectedStrip::MixBus(b_idx);
        console.active_bus_for_sends = b_idx;
        changed = true;
    }
    if led_button(ui, "SOLO", console.mix_buses[b_idx].solo, LedColor::Yellow, Vec2::new(btn_w, 15.0), false).clicked() {
        console.mix_buses[b_idx].solo = !console.mix_buses[b_idx].solo;
        changed = true;
    }

    let (src_tag, send_mut): (String, Option<&mut BusSend>) = match console.selected {
        SelectedStrip::Input(i) => (format!("C{:02}->B{}", i + 1, b_idx + 1), Some(&mut console.channels[i].sends[b_idx])),
        SelectedStrip::Aux(i) => (format!("A{}->B{}", i + 1, b_idx + 1), Some(&mut console.aux_channels[i].sends[b_idx])),
        SelectedStrip::FxReturn(i) if b_idx < 12 => (
            format!("F{}->B{}", i + 1, b_idx + 1),
            Some(&mut console.fx_returns[i].sends[b_idx]),
        ),
        _ => (format!("Bus {:02}", b_idx + 1), None),
    };

    let bus_scribble = console.mix_buses[b_idx].scribble.clone();
    if scribble_strip(ui, &bus_scribble, &src_tag, selected_bus, btn_w).clicked() {
        console.selected = SelectedStrip::MixBus(b_idx);
        console.active_bus_for_sends = b_idx;
        changed = true;
    }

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
        ui.label(RichText::new("N/A").size(8.5).color(Color32::GRAY));
    }

    changed
}
