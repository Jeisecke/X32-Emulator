use egui::{Color32, RichText, Stroke, Ui, Vec2};
use x32_core::{ConsoleState, MeterSnapshot, Scene, SelectedStrip};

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
        (Self::Ch9_16, "CH 9-16"),
        (Self::Ch17_24, "CH 17-24"),
        (Self::Ch25_32, "CH 25-32"),
        (Self::AuxUsb, "AUX / USB"),
        (Self::FxRtn, "FX RTN"),
        (Self::Bus1_8, "BUS 1-8"),
        (Self::Bus9_16, "BUS 9-16"),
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
        (Self::Bus9_16, "BUS 9-16"),
        (Self::MatrixMainC, "MTX / M/C"),
    ];
}

pub struct ConsoleUiState {
    pub left_layer: LeftFaderLayer,
    pub right_layer: RightFaderLayer,
    pub tft: TftUiState,
    pub bus_send_bank: usize, // 0..4 (1-4, 5-8, 9-12, 13-16)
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

/// Renders the full Behringer X32 Compact front surface (Channel Strip, 7" TFT, 17 motorized faders).
pub fn render_console_view(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    ui_state: &mut ConsoleUiState,
    scenes: &mut Vec<Scene>,
) -> bool {
    let mut changed = false;

    egui::ScrollArea::both()
        .id_salt("x32_surface_scroll")
        .show(ui, |ui| {
            // Top half: Channel Strip (Left) + 7" TFT Display (Right)
            ui.horizontal_top(|ui| {
                changed |= render_channel_strip(ui, console, meters, ui_state);
                ui.add_space(8.0);
                changed |=
                    render_tft_section(ui, console, meters, &mut ui_state.tft, scenes);
            });

            ui.add_space(10.0);

            // Bottom half: 8 Channel Faders (Left) + Center Controls + 8 Bus/DCA Faders + Main LR Fader (Right)
            ui.horizontal_top(|ui| {
                changed |= render_left_fader_bank(ui, console, meters, ui_state);
                ui.add_space(6.0);
                changed |= render_center_utility_column(ui, console);
                ui.add_space(6.0);
                changed |= render_right_fader_bank(ui, console, meters, ui_state);
            });
        });

    changed
}

fn render_channel_strip(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    ui_state: &mut ConsoleUiState,
) -> bool {
    let mut changed = false;
    let ch_idx = match console.selected {
        SelectedStrip::Input(i) => i,
        _ => 0,
    };

    egui::Frame::new()
        .fill(Color32::from_rgb(28, 32, 38))
        .stroke(Stroke::new(1.5, Color32::from_rgb(52, 58, 68)))
        .corner_radius(6.0)
        .inner_margin(8.0)
        .show(ui, |ui| {
            ui.set_width(510.0);
            ui.set_min_height(335.0);

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "CHANNEL STRIP — Ch {:02} ({})",
                        ch_idx + 1,
                        console.channels[ch_idx].scribble.name
                    ))
                    .strong()
                    .size(12.0)
                    .color(Color32::from_rgb(240, 185, 55)),
                );
                if console.selected != SelectedStrip::Input(ch_idx) {
                    ui.label(
                        RichText::new("(Zeige Ch 01 — wähle einen Input-Kanal)")
                            .size(10.0)
                            .color(Color32::GRAY),
                    );
                }
            });
            ui.separator();

            // Row 1: CONFIG/PREAMP | GATE | DYNAMICS
            ui.horizontal(|ui| {
                // CONFIG / PREAMP
                egui::Frame::new()
                    .fill(Color32::from_rgb(22, 25, 30))
                    .corner_radius(4.0)
                    .inner_margin(6.0)
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("CONFIG / PREAMP").size(10.0).strong());
                            let ch = &mut console.channels[ch_idx];
                            ui.horizontal(|ui| {
                                changed |= rotary_knob(
                                    ui,
                                    "GAIN",
                                    &mut ch.preamp.gain_db,
                                    -12.0,
                                    60.0,
                                    0.0,
                                    "dB",
                                    Color32::from_rgb(245, 175, 45),
                                    38.0,
                                )
                                .changed();
                                changed |= rotary_knob(
                                    ui,
                                    "LOW CUT",
                                    &mut ch.preamp.low_cut_freq,
                                    20.0,
                                    400.0,
                                    80.0,
                                    "Hz",
                                    Color32::from_rgb(80, 185, 250),
                                    38.0,
                                )
                                .changed();
                            });
                            ui.horizontal(|ui| {
                                if led_button(
                                    ui,
                                    "+48V",
                                    ch.preamp.phantom_48v,
                                    LedColor::Red,
                                    Vec2::new(40.0, 22.0),
                                    false,
                                )
                                .clicked()
                                {
                                    ch.preamp.phantom_48v = !ch.preamp.phantom_48v;
                                    changed = true;
                                }
                                if led_button(
                                    ui,
                                    "Ø INV",
                                    ch.preamp.phase_invert,
                                    LedColor::Amber,
                                    Vec2::new(40.0, 22.0),
                                    false,
                                )
                                .clicked()
                                {
                                    ch.preamp.phase_invert = !ch.preamp.phase_invert;
                                    changed = true;
                                }
                                if led_button(
                                    ui,
                                    "HPF",
                                    ch.preamp.low_cut_on,
                                    LedColor::Cyan,
                                    Vec2::new(36.0, 22.0),
                                    false,
                                )
                                .clicked()
                                {
                                    ch.preamp.low_cut_on = !ch.preamp.low_cut_on;
                                    changed = true;
                                }
                            });
                        });
                    });

                // GATE
                egui::Frame::new()
                    .fill(Color32::from_rgb(22, 25, 30))
                    .corner_radius(4.0)
                    .inner_margin(6.0)
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("GATE").size(10.0).strong());
                            let ch = &mut console.channels[ch_idx];
                            ui.horizontal(|ui| {
                                changed |= rotary_knob(
                                    ui,
                                    "THRESH",
                                    &mut ch.gate.threshold_db,
                                    -80.0,
                                    0.0,
                                    -50.0,
                                    "dB",
                                    Color32::from_rgb(245, 175, 45),
                                    38.0,
                                )
                                .changed();
                                gr_meter_vertical(ui, meters.ch_gate_gr_db[ch_idx], 10.0, 52.0);
                            });
                            ui.horizontal(|ui| {
                                if led_button(
                                    ui,
                                    "GATE ON",
                                    ch.gate.on,
                                    LedColor::Green,
                                    Vec2::new(56.0, 22.0),
                                    false,
                                )
                                .clicked()
                                {
                                    ch.gate.on = !ch.gate.on;
                                    changed = true;
                                }
                                if led_button(
                                    ui,
                                    "VIEW",
                                    ui_state.tft.page == TftMainPage::Home
                                        && ui_state.tft.home_tab == HomeSubTab::Gate,
                                    LedColor::Amber,
                                    Vec2::new(38.0, 22.0),
                                    false,
                                )
                                .clicked()
                                {
                                    ui_state.tft.page = TftMainPage::Home;
                                    ui_state.tft.home_tab = HomeSubTab::Gate;
                                }
                            });
                        });
                    });

                // DYNAMICS
                egui::Frame::new()
                    .fill(Color32::from_rgb(22, 25, 30))
                    .corner_radius(4.0)
                    .inner_margin(6.0)
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("DYNAMICS").size(10.0).strong());
                            let ch = &mut console.channels[ch_idx];
                            ui.horizontal(|ui| {
                                changed |= rotary_knob(
                                    ui,
                                    "THRESH",
                                    &mut ch.dynamics.threshold_db,
                                    -60.0,
                                    0.0,
                                    -18.0,
                                    "dB",
                                    Color32::from_rgb(245, 175, 45),
                                    38.0,
                                )
                                .changed();
                                changed |= rotary_knob(
                                    ui,
                                    "RATIO",
                                    &mut ch.dynamics.ratio,
                                    1.0,
                                    20.0,
                                    3.0,
                                    ":1",
                                    Color32::from_rgb(80, 185, 250),
                                    38.0,
                                )
                                .changed();
                                gr_meter_vertical(ui, meters.ch_comp_gr_db[ch_idx], 10.0, 52.0);
                            });
                            ui.horizontal(|ui| {
                                if led_button(
                                    ui,
                                    "COMP ON",
                                    ch.dynamics.on,
                                    LedColor::Green,
                                    Vec2::new(62.0, 22.0),
                                    false,
                                )
                                .clicked()
                                {
                                    ch.dynamics.on = !ch.dynamics.on;
                                    changed = true;
                                }
                                if led_button(
                                    ui,
                                    "VIEW",
                                    ui_state.tft.page == TftMainPage::Home
                                        && ui_state.tft.home_tab == HomeSubTab::Dyn,
                                    LedColor::Amber,
                                    Vec2::new(38.0, 22.0),
                                    false,
                                )
                                .clicked()
                                {
                                    ui_state.tft.page = TftMainPage::Home;
                                    ui_state.tft.home_tab = HomeSubTab::Dyn;
                                }
                            });
                        });
                    });
            });

            ui.add_space(6.0);

            // Row 2: EQUALIZER | BUS SENDS | MAIN BUS
            ui.horizontal(|ui| {
                // EQUALIZER
                egui::Frame::new()
                    .fill(Color32::from_rgb(22, 25, 30))
                    .corner_radius(4.0)
                    .inner_margin(6.0)
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("EQUALIZER").size(10.0).strong());
                            let ch = &mut console.channels[ch_idx];
                            let b_idx = ui_state.tft.active_eq_band.min(3);
                            ui.horizontal(|ui| {
                                let b = &mut ch.eq.bands[b_idx];
                                changed |= rotary_knob(
                                    ui,
                                    "FREQ",
                                    &mut b.freq,
                                    20.0,
                                    20000.0,
                                    1000.0,
                                    "Hz",
                                    Color32::from_rgb(80, 185, 250),
                                    38.0,
                                )
                                .changed();
                                changed |= rotary_knob(
                                    ui,
                                    "GAIN",
                                    &mut b.gain_db,
                                    -15.0,
                                    15.0,
                                    0.0,
                                    "dB",
                                    Color32::from_rgb(245, 175, 45),
                                    38.0,
                                )
                                .changed();
                                changed |= rotary_knob(
                                    ui,
                                    "Q",
                                    &mut b.q,
                                    0.3,
                                    10.0,
                                    1.5,
                                    "",
                                    Color32::from_rgb(80, 215, 140),
                                    38.0,
                                )
                                .changed();
                            });
                            ui.horizontal(|ui| {
                                if led_button(
                                    ui,
                                    "EQ ON",
                                    ch.eq.on,
                                    LedColor::Green,
                                    Vec2::new(48.0, 22.0),
                                    false,
                                )
                                .clicked()
                                {
                                    ch.eq.on = !ch.eq.on;
                                    changed = true;
                                }
                                for i in 0..4 {
                                    if led_button(
                                        ui,
                                        &format!("B{}", i + 1),
                                        ui_state.tft.active_eq_band == i,
                                        LedColor::Amber,
                                        Vec2::new(26.0, 22.0),
                                        false,
                                    )
                                    .clicked()
                                    {
                                        ui_state.tft.active_eq_band = i;
                                        ui_state.tft.page = TftMainPage::Home;
                                        ui_state.tft.home_tab = HomeSubTab::Eq;
                                    }
                                }
                            });
                        });
                    });

                // BUS SENDS
                egui::Frame::new()
                    .fill(Color32::from_rgb(22, 25, 30))
                    .corner_radius(4.0)
                    .inner_margin(6.0)
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("BUS SENDS").size(10.0).strong());
                                for bank in 0..4 {
                                    let lbl = match bank {
                                        0 => "1-4",
                                        1 => "5-8",
                                        2 => "9-12",
                                        _ => "13-16",
                                    };
                                    if ui
                                        .selectable_label(ui_state.bus_send_bank == bank, lbl)
                                        .clicked()
                                    {
                                        ui_state.bus_send_bank = bank;
                                    }
                                }
                            });
                            let base = ui_state.bus_send_bank * 4;
                            let ch = &mut console.channels[ch_idx];
                            ui.horizontal(|ui| {
                                for offset in 0..4 {
                                    let b = base + offset;
                                    ui.vertical(|ui| {
                                        changed |= rotary_knob(
                                            ui,
                                            &format!("B{}", b + 1),
                                            &mut ch.sends[b].level,
                                            0.0,
                                            1.0,
                                            0.0,
                                            "",
                                            Color32::from_rgb(245, 175, 45),
                                            34.0,
                                        )
                                        .changed();
                                        if led_button(
                                            ui,
                                            "ON",
                                            ch.sends[b].on,
                                            LedColor::Green,
                                            Vec2::new(36.0, 18.0),
                                            false,
                                        )
                                        .clicked()
                                        {
                                            ch.sends[b].on = !ch.sends[b].on;
                                            changed = true;
                                        }
                                    });
                                }
                            });
                        });
                    });

                // MAIN BUS
                egui::Frame::new()
                    .fill(Color32::from_rgb(22, 25, 30))
                    .corner_radius(4.0)
                    .inner_margin(6.0)
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("MAIN BUS").size(10.0).strong());
                            let ch = &mut console.channels[ch_idx];
                            changed |= rotary_knob(
                                ui,
                                "PAN",
                                &mut ch.pan,
                                -1.0,
                                1.0,
                                0.0,
                                "",
                                Color32::from_rgb(245, 175, 45),
                                38.0,
                            )
                            .changed();
                            if led_button(
                                ui,
                                "MAIN LR",
                                ch.main_st,
                                LedColor::Amber,
                                Vec2::new(62.0, 20.0),
                                false,
                            )
                            .clicked()
                            {
                                ch.main_st = !ch.main_st;
                                changed = true;
                            }
                        });
                    });
            });
        });

    changed
}

fn render_left_fader_bank(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    ui_state: &mut ConsoleUiState,
) -> bool {
    let mut changed = false;

    egui::Frame::new()
        .fill(Color32::from_rgb(26, 30, 36))
        .stroke(Stroke::new(1.5, Color32::from_rgb(48, 54, 64)))
        .corner_radius(6.0)
        .inner_margin(8.0)
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                // Layer Buttons
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("INPUT LAYER")
                            .size(9.0)
                            .color(Color32::from_rgb(160, 168, 180)),
                    );
                    ui.add_space(4.0);
                    for (layer, label) in LeftFaderLayer::ALL {
                        if led_button(
                            ui,
                            label,
                            ui_state.left_layer == layer,
                            LedColor::Amber,
                            Vec2::new(70.0, 26.0),
                            false,
                        )
                        .clicked()
                        {
                            ui_state.left_layer = layer;
                        }
                        ui.add_space(3.0);
                    }
                });

                ui.add_space(6.0);

                // 8 Channel Strips
                for slot in 0..8 {
                    changed |= render_left_fader_strip(ui, console, meters, ui_state.left_layer, slot);
                    if slot < 7 {
                        ui.add_space(4.0);
                    }
                }
            });
        });

    changed
}

fn render_left_fader_strip(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    layer: LeftFaderLayer,
    slot: usize,
) -> bool {
    let mut changed = false;
    let soff = console.sends_on_fader;
    let active_bus = console.active_bus_for_sends;

    egui::Frame::new()
        .fill(Color32::from_rgb(34, 38, 45))
        .stroke(Stroke::new(1.0, Color32::from_rgb(20, 22, 26)))
        .corner_radius(4.0)
        .inner_margin(4.0)
        .show(ui, |ui| {
            ui.set_width(58.0);
            ui.vertical_centered(|ui| {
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

                        if led_button(
                            ui,
                            "SELECT",
                            selected,
                            LedColor::Amber,
                            Vec2::new(50.0, 20.0),
                            false,
                        )
                        .clicked()
                        {
                            console.selected = SelectedStrip::Input(ch_idx);
                        }
                        ui.add_space(2.0);
                        if led_button(
                            ui,
                            "SOLO",
                            console.channels[ch_idx].solo,
                            LedColor::Yellow,
                            Vec2::new(50.0, 18.0),
                            false,
                        )
                        .clicked()
                        {
                            let next = !console.channels[ch_idx].solo;
                            console.set_solo_input(ch_idx, next);
                            changed = true;
                        }
                        ui.add_space(2.0);
                        let sub_lbl = if soff {
                            format!("->B{:02}", active_bus + 1)
                        } else {
                            format!("Ch {:02}", ch_idx + 1)
                        };
                        if scribble_strip(
                            ui,
                            &console.channels[ch_idx].scribble,
                            &sub_lbl,
                            selected,
                            52.0,
                        )
                        .clicked()
                        {
                            console.selected = SelectedStrip::Input(ch_idx);
                        }
                        ui.add_space(2.0);
                        if soff {
                            let send_on = console.channels[ch_idx].sends[active_bus].on;
                            if led_button(
                                ui,
                                "SEND ON",
                                send_on,
                                LedColor::Green,
                                Vec2::new(50.0, 20.0),
                                false,
                            )
                            .clicked()
                            {
                                console.channels[ch_idx].sends[active_bus].on = !send_on;
                                changed = true;
                            }
                        } else {
                            let muted = console.channels[ch_idx].mute;
                            if led_button(
                                ui,
                                "MUTE",
                                muted,
                                LedColor::Red,
                                Vec2::new(50.0, 20.0),
                                false,
                            )
                            .clicked()
                            {
                                console.channels[ch_idx].mute = !muted;
                                changed = true;
                            }
                        }
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            level_meter_vertical(ui, meters.ch_pre_db[ch_idx], 9.0, 145.0);
                            if soff {
                                let cap_col = Color32::from_rgb(235, 175, 50);
                                changed |= motorized_fader(
                                    ui,
                                    ("left_send", ch_idx, active_bus),
                                    &mut console.channels[ch_idx].sends[active_bus].level,
                                    145.0,
                                    cap_col,
                                )
                                .changed();
                            } else {
                                changed |= motorized_fader(
                                    ui,
                                    ("left_ch", slot),
                                    &mut console.channels[ch_idx].fader,
                                    145.0,
                                    Color32::from_rgb(175, 182, 192),
                                )
                                .changed();
                            }
                        });
                    }
                    LeftFaderLayer::AuxUsb => {
                        let selected = console.selected == SelectedStrip::Aux(slot);
                        if led_button(ui, "SELECT", selected, LedColor::Amber, Vec2::new(50.0, 20.0), false)
                            .clicked()
                        {
                            console.selected = SelectedStrip::Aux(slot);
                        }
                        ui.add_space(2.0);
                        if led_button(
                            ui,
                            "SOLO",
                            console.aux_channels[slot].solo,
                            LedColor::Yellow,
                            Vec2::new(50.0, 18.0),
                            false,
                        )
                        .clicked()
                        {
                            console.aux_channels[slot].solo = !console.aux_channels[slot].solo;
                            changed = true;
                        }
                        ui.add_space(2.0);
                        scribble_strip(
                            ui,
                            &console.aux_channels[slot].scribble,
                            &format!("Aux {}", slot + 1),
                            selected,
                            52.0,
                        );
                        ui.add_space(2.0);
                        if led_button(
                            ui,
                            "MUTE",
                            console.aux_channels[slot].mute,
                            LedColor::Red,
                            Vec2::new(50.0, 20.0),
                            false,
                        )
                        .clicked()
                        {
                            console.aux_channels[slot].mute = !console.aux_channels[slot].mute;
                            changed = true;
                        }
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            level_meter_vertical(ui, meters.aux_db[slot], 9.0, 145.0);
                            changed |= motorized_fader(
                                ui,
                                ("left_aux", slot),
                                &mut console.aux_channels[slot].fader,
                                145.0,
                                Color32::from_rgb(95, 190, 225),
                            )
                            .changed();
                        });
                    }
                    LeftFaderLayer::FxRtn => {
                        let fx_idx = slot / 2;
                        let is_left = slot % 2 == 0;
                        if is_left && fx_idx < 4 {
                            let selected = console.selected == SelectedStrip::FxReturn(fx_idx);
                            if led_button(ui, "SELECT", selected, LedColor::Amber, Vec2::new(50.0, 20.0), false)
                                .clicked()
                            {
                                console.selected = SelectedStrip::FxReturn(fx_idx);
                            }
                            ui.add_space(2.0);
                            if led_button(
                                ui,
                                "SOLO",
                                console.fx_returns[fx_idx].solo,
                                LedColor::Yellow,
                                Vec2::new(50.0, 18.0),
                                false,
                            )
                            .clicked()
                            {
                                console.fx_returns[fx_idx].solo = !console.fx_returns[fx_idx].solo;
                                changed = true;
                            }
                            ui.add_space(2.0);
                            scribble_strip(
                                ui,
                                &console.fx_returns[fx_idx].scribble,
                                &format!("FX{} St", fx_idx + 1),
                                selected,
                                52.0,
                            );
                            ui.add_space(2.0);
                            if led_button(
                                ui,
                                "MUTE",
                                console.fx_returns[fx_idx].mute,
                                LedColor::Red,
                                Vec2::new(50.0, 20.0),
                                false,
                            )
                            .clicked()
                            {
                                console.fx_returns[fx_idx].mute = !console.fx_returns[fx_idx].mute;
                                changed = true;
                            }
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                level_meter_vertical(ui, meters.fx_rtn_db[fx_idx][0], 9.0, 145.0);
                                changed |= motorized_fader(
                                    ui,
                                    ("left_fx", fx_idx),
                                    &mut console.fx_returns[fx_idx].fader,
                                    145.0,
                                    Color32::from_rgb(205, 115, 225),
                                )
                                .changed();
                            });
                        } else {
                            ui.add_space(230.0);
                            ui.label(RichText::new("Stereo").size(9.0).color(Color32::GRAY));
                        }
                    }
                    LeftFaderLayer::Bus1_8 | LeftFaderLayer::Bus9_16 => {
                        let base = if layer == LeftFaderLayer::Bus1_8 { 0 } else { 8 };
                        let b_idx = base + slot;
                        changed |= render_bus_strip_body(ui, console, meters, b_idx, ("left_bus", slot));
                    }
                }
            });
        });

    changed
}

fn render_center_utility_column(ui: &mut Ui, console: &mut ConsoleState) -> bool {
    let mut changed = false;
    egui::Frame::new()
        .fill(Color32::from_rgb(24, 28, 34))
        .stroke(Stroke::new(1.0, Color32::from_rgb(48, 54, 64)))
        .corner_radius(6.0)
        .inner_margin(6.0)
        .show(ui, |ui| {
            ui.set_width(96.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("WORKFLOW").size(9.0).color(Color32::GRAY));
                ui.add_space(4.0);
                if led_button(
                    ui,
                    "SENDS ON\nFADER",
                    console.sends_on_fader,
                    LedColor::Amber,
                    Vec2::new(84.0, 38.0),
                    true,
                )
                .clicked()
                {
                    console.sends_on_fader = !console.sends_on_fader;
                    changed = true;
                }
                ui.add_space(4.0);
                if console.sends_on_fader {
                    ui.label(
                        RichText::new(format!(
                            "Ziel: Bus {:02}\n({})",
                            console.active_bus_for_sends + 1,
                            console.mix_buses[console.active_bus_for_sends].scribble.name
                        ))
                        .size(9.5)
                        .color(Color32::from_rgb(245, 195, 55)),
                    );
                }

                ui.add_space(6.0);
                if led_button(
                    ui,
                    "CLEAR SOLO",
                    console.any_solo_active(),
                    LedColor::Yellow,
                    Vec2::new(84.0, 26.0),
                    false,
                )
                .clicked()
                {
                    console.clear_all_solos();
                    changed = true;
                }

                ui.add_space(8.0);
                ui.label(RichText::new("MUTE GROUPS").size(9.0).color(Color32::GRAY));
                ui.add_space(4.0);
                for mg in 0..6 {
                    if led_button(
                        ui,
                        &format!("MUTE {}", mg + 1),
                        console.mute_groups[mg].active,
                        LedColor::Red,
                        Vec2::new(84.0, 22.0),
                        false,
                    )
                    .clicked()
                    {
                        console.mute_groups[mg].active = !console.mute_groups[mg].active;
                        changed = true;
                    }
                    ui.add_space(2.0);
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
) -> bool {
    let mut changed = false;

    egui::Frame::new()
        .fill(Color32::from_rgb(26, 30, 36))
        .stroke(Stroke::new(1.5, Color32::from_rgb(48, 54, 64)))
        .corner_radius(6.0)
        .inner_margin(8.0)
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                // Layer Buttons
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("GROUP / BUS")
                            .size(9.0)
                            .color(Color32::from_rgb(160, 168, 180)),
                    );
                    ui.add_space(4.0);
                    for (layer, label) in RightFaderLayer::ALL {
                        if led_button(
                            ui,
                            label,
                            ui_state.right_layer == layer,
                            LedColor::Amber,
                            Vec2::new(72.0, 28.0),
                            false,
                        )
                        .clicked()
                        {
                            ui_state.right_layer = layer;
                        }
                        ui.add_space(4.0);
                    }
                });

                ui.add_space(6.0);

                // 8 Group / Bus Faders
                for slot in 0..8 {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(34, 38, 45))
                        .stroke(Stroke::new(1.0, Color32::from_rgb(20, 22, 26)))
                        .corner_radius(4.0)
                        .inner_margin(4.0)
                        .show(ui, |ui| {
                            ui.set_width(58.0);
                            ui.vertical_centered(|ui| match ui_state.right_layer {
                                RightFaderLayer::Dca1_8 => {
                                    let selected = console.selected == SelectedStrip::Dca(slot);
                                    if led_button(
                                        ui,
                                        "SELECT",
                                        selected,
                                        LedColor::Amber,
                                        Vec2::new(50.0, 20.0),
                                        false,
                                    )
                                    .clicked()
                                    {
                                        console.selected = SelectedStrip::Dca(slot);
                                    }
                                    ui.add_space(22.0);
                                    scribble_strip(
                                        ui,
                                        &console.dcas[slot].scribble,
                                        &format!("DCA {}", slot + 1),
                                        selected,
                                        52.0,
                                    );
                                    ui.add_space(2.0);
                                    if led_button(
                                        ui,
                                        "MUTE",
                                        console.dcas[slot].mute,
                                        LedColor::Red,
                                        Vec2::new(50.0, 20.0),
                                        false,
                                    )
                                    .clicked()
                                    {
                                        console.dcas[slot].mute = !console.dcas[slot].mute;
                                        changed = true;
                                    }
                                    ui.add_space(4.0);
                                    changed |= motorized_fader(
                                        ui,
                                        ("right_dca", slot),
                                        &mut console.dcas[slot].fader,
                                        145.0,
                                        Color32::from_rgb(90, 145, 225),
                                    )
                                    .changed();
                                }
                                RightFaderLayer::Bus1_8 | RightFaderLayer::Bus9_16 => {
                                    let base = if ui_state.right_layer == RightFaderLayer::Bus1_8 {
                                        0
                                    } else {
                                        8
                                    };
                                    changed |= render_bus_strip_body(
                                        ui,
                                        console,
                                        meters,
                                        base + slot,
                                        ("right_bus", slot),
                                    );
                                }
                                RightFaderLayer::MatrixMainC => {
                                    if slot < 6 {
                                        let selected = console.selected == SelectedStrip::Matrix(slot);
                                        if led_button(
                                            ui,
                                            "SELECT",
                                            selected,
                                            LedColor::Amber,
                                            Vec2::new(50.0, 20.0),
                                            false,
                                        )
                                        .clicked()
                                        {
                                            console.selected = SelectedStrip::Matrix(slot);
                                        }
                                        ui.add_space(2.0);
                                        if led_button(
                                            ui,
                                            "SOLO",
                                            console.matrices[slot].solo,
                                            LedColor::Yellow,
                                            Vec2::new(50.0, 18.0),
                                            false,
                                        )
                                        .clicked()
                                        {
                                            console.matrices[slot].solo = !console.matrices[slot].solo;
                                            changed = true;
                                        }
                                        ui.add_space(2.0);
                                        scribble_strip(
                                            ui,
                                            &console.matrices[slot].scribble,
                                            &format!("Mtx {}", slot + 1),
                                            selected,
                                            52.0,
                                        );
                                        ui.add_space(2.0);
                                        if led_button(
                                            ui,
                                            "MUTE",
                                            console.matrices[slot].mute,
                                            LedColor::Red,
                                            Vec2::new(50.0, 20.0),
                                            false,
                                        )
                                        .clicked()
                                        {
                                            console.matrices[slot].mute = !console.matrices[slot].mute;
                                            changed = true;
                                        }
                                        ui.add_space(4.0);
                                        ui.horizontal(|ui| {
                                            level_meter_vertical(ui, meters.matrix_db[slot], 9.0, 145.0);
                                            changed |= motorized_fader(
                                                ui,
                                                ("right_mtx", slot),
                                                &mut console.matrices[slot].fader,
                                                145.0,
                                                Color32::from_rgb(205, 210, 220),
                                            )
                                            .changed();
                                        });
                                    } else if slot == 6 {
                                        let selected = console.selected == SelectedStrip::MainMc;
                                        if led_button(
                                            ui,
                                            "SELECT",
                                            selected,
                                            LedColor::Amber,
                                            Vec2::new(50.0, 20.0),
                                            false,
                                        )
                                        .clicked()
                                        {
                                            console.selected = SelectedStrip::MainMc;
                                        }
                                        ui.add_space(2.0);
                                        if led_button(
                                            ui,
                                            "SOLO",
                                            console.main_bus.mc_solo,
                                            LedColor::Yellow,
                                            Vec2::new(50.0, 18.0),
                                            false,
                                        )
                                        .clicked()
                                        {
                                            console.main_bus.mc_solo = !console.main_bus.mc_solo;
                                            changed = true;
                                        }
                                        ui.add_space(2.0);
                                        scribble_strip(
                                            ui,
                                            &console.main_bus.mc_scribble,
                                            "Mono/C",
                                            selected,
                                            52.0,
                                        );
                                        ui.add_space(2.0);
                                        if led_button(
                                            ui,
                                            "MUTE",
                                            console.main_bus.mc_mute,
                                            LedColor::Red,
                                            Vec2::new(50.0, 20.0),
                                            false,
                                        )
                                        .clicked()
                                        {
                                            console.main_bus.mc_mute = !console.main_bus.mc_mute;
                                            changed = true;
                                        }
                                        ui.add_space(4.0);
                                        ui.horizontal(|ui| {
                                            level_meter_vertical(ui, meters.main_mc_db, 9.0, 145.0);
                                            changed |= motorized_fader(
                                                ui,
                                                "right_mc",
                                                &mut console.main_bus.mc_fader,
                                                145.0,
                                                Color32::from_rgb(220, 220, 230),
                                            )
                                            .changed();
                                        });
                                    } else {
                                        ui.add_space(240.0);
                                    }
                                }
                            });
                        });
                    ui.add_space(4.0);
                }

                ui.add_space(4.0);

                // Dedicated 17th Motorized Fader: MAIN LR
                egui::Frame::new()
                    .fill(Color32::from_rgb(42, 34, 34))
                    .stroke(Stroke::new(1.5, Color32::from_rgb(165, 65, 65)))
                    .corner_radius(4.0)
                    .inner_margin(4.0)
                    .show(ui, |ui| {
                        ui.set_width(64.0);
                        ui.vertical_centered(|ui| {
                            let selected = console.selected == SelectedStrip::MainLr;
                            if led_button(
                                ui,
                                "SELECT",
                                selected,
                                LedColor::Amber,
                                Vec2::new(54.0, 20.0),
                                false,
                            )
                            .clicked()
                            {
                                console.selected = SelectedStrip::MainLr;
                            }
                            ui.add_space(2.0);
                            if led_button(
                                ui,
                                "SOLO",
                                console.main_bus.lr_solo,
                                LedColor::Yellow,
                                Vec2::new(54.0, 18.0),
                                false,
                            )
                            .clicked()
                            {
                                console.main_bus.lr_solo = !console.main_bus.lr_solo;
                                changed = true;
                            }
                            ui.add_space(2.0);
                            if scribble_strip(
                                ui,
                                &console.main_bus.lr_scribble,
                                "MASTER",
                                selected,
                                56.0,
                            )
                            .clicked()
                            {
                                console.selected = SelectedStrip::MainLr;
                            }
                            ui.add_space(2.0);
                            if led_button(
                                ui,
                                "MUTE",
                                console.main_bus.lr_mute,
                                LedColor::Red,
                                Vec2::new(54.0, 20.0),
                                false,
                            )
                            .clicked()
                            {
                                console.main_bus.lr_mute = !console.main_bus.lr_mute;
                                changed = true;
                            }
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                level_meter_vertical(ui, meters.main_lr_db[0], 7.0, 145.0);
                                level_meter_vertical(ui, meters.main_lr_db[1], 7.0, 145.0);
                                changed |= motorized_fader(
                                    ui,
                                    "main_lr_fader",
                                    &mut console.main_bus.lr_fader,
                                    145.0,
                                    Color32::from_rgb(215, 70, 70),
                                )
                                .changed();
                            });
                        });
                    });
            });
        });

    changed
}

fn render_bus_strip_body(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    b_idx: usize,
    fader_id: impl std::hash::Hash,
) -> bool {
    let mut changed = false;
    let is_send_target = console.sends_on_fader && console.active_bus_for_sends == b_idx;
    let selected = console.selected == SelectedStrip::MixBus(b_idx) || is_send_target;

    if led_button(
        ui,
        "SELECT",
        selected,
        LedColor::Amber,
        Vec2::new(50.0, 20.0),
        false,
    )
    .clicked()
    {
        console.selected = SelectedStrip::MixBus(b_idx);
        console.active_bus_for_sends = b_idx;
        changed = true;
    }
    ui.add_space(2.0);
    if led_button(
        ui,
        "SOLO",
        console.mix_buses[b_idx].solo,
        LedColor::Yellow,
        Vec2::new(50.0, 18.0),
        false,
    )
    .clicked()
    {
        console.mix_buses[b_idx].solo = !console.mix_buses[b_idx].solo;
        changed = true;
    }
    ui.add_space(2.0);
    if scribble_strip(
        ui,
        &console.mix_buses[b_idx].scribble,
        &format!("Bus {:02}", b_idx + 1),
        selected,
        52.0,
    )
    .clicked()
    {
        console.selected = SelectedStrip::MixBus(b_idx);
        console.active_bus_for_sends = b_idx;
        changed = true;
    }
    ui.add_space(2.0);
    if led_button(
        ui,
        "MUTE",
        console.mix_buses[b_idx].mute,
        LedColor::Red,
        Vec2::new(50.0, 20.0),
        false,
    )
    .clicked()
    {
        console.mix_buses[b_idx].mute = !console.mix_buses[b_idx].mute;
        changed = true;
    }
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        level_meter_vertical(ui, meters.bus_db[b_idx], 9.0, 145.0);
        changed |= motorized_fader(
            ui,
            fader_id,
            &mut console.mix_buses[b_idx].fader,
            145.0,
            Color32::from_rgb(230, 190, 75),
        )
        .changed();
    });
    changed
}
