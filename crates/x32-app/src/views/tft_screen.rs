use egui::{
    Align2, Color32, ComboBox, FontId, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2,
};
use x32_core::{
    fader_to_db, AuxInRemap, ChannelPreset, ConsoleState, DetMode, DynMode, EqBand, EqMode,
    FxType, GateMode, InputBlockSource, MeterSnapshot, OscillatorType, OutputSource, OutputTap,
    Scene, ScribbleColor, SelectedStrip, SendTapPoint, SoloMode, ISO_31_BANDS_HZ,
};
use x32_dsp::{biquad::Biquad, SAMPLE_RATE};

use crate::widgets::{led_button, level_meter_vertical, rotary_knob, LedColor};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TftMainPage {
    Home,
    Meters,
    Routing,
    Setup,
    Library,
    Effects,
    MuteGrp,
    Scenes,
}

impl TftMainPage {
    pub const ALL: [(Self, &'static str); 8] = [
        (Self::Home, "HOME"),
        (Self::Meters, "METERS"),
        (Self::Routing, "ROUTING"),
        (Self::Setup, "SETUP"),
        (Self::Library, "LIBRARY"),
        (Self::Effects, "EFFECTS"),
        (Self::MuteGrp, "MUTE GRP"),
        (Self::Scenes, "SCENES"),
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomeSubTab {
    Home,
    Config,
    Gate,
    Dyn,
    Eq,
    Sends,
    Main,
}

impl HomeSubTab {
    pub const ALL: [(Self, &'static str); 7] = [
        (Self::Home, "home"),
        (Self::Config, "config"),
        (Self::Gate, "gate"),
        (Self::Dyn, "dyn"),
        (Self::Eq, "eq"),
        (Self::Sends, "sends"),
        (Self::Main, "main"),
    ];
}

pub struct TftUiState {
    pub page: TftMainPage,
    pub home_tab: HomeSubTab,
    pub active_eq_band: usize,
    pub active_fx_slot: usize,
    pub routing_tab: usize, // 0=Home Blocks, 1=Out 1-16, 2=Card Out
    pub scene_name_buf: String,
}

impl Default for TftUiState {
    fn default() -> Self {
        Self {
            page: TftMainPage::Home,
            home_tab: HomeSubTab::Eq,
            active_eq_band: 0,
            active_fx_slot: 0,
            routing_tab: 0,
            scene_name_buf: "Live Set 1".to_string(),
        }
    }
}

/// Renders the 7" X32 Compact TFT display, right-hand navigation buttons, and 6 bottom encoders.
pub fn render_tft_section(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    tft: &mut TftUiState,
    scenes: &mut Vec<Scene>,
) -> bool {
    let mut changed = false;

    egui::Frame::new()
        .fill(Color32::from_rgb(20, 24, 30))
        .stroke(Stroke::new(2.0, Color32::from_rgb(48, 54, 64)))
        .corner_radius(6.0)
        .inner_margin(8.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                // Left: 7" TFT Screen
                ui.vertical(|ui| {
                    let screen_w = (ui.available_width() - 88.0).max(460.0);
                    egui::Frame::new()
                        .fill(Color32::from_rgb(12, 22, 38))
                        .stroke(Stroke::new(2.0, Color32::from_rgb(5, 8, 12)))
                        .corner_radius(4.0)
                        .inner_margin(8.0)
                        .show(ui, |ui| {
                            ui.set_width(screen_w);
                            ui.set_min_height(275.0);
                            ui.set_max_height(275.0);

                            changed |= render_tft_header(ui, console, tft);
                            ui.add_space(4.0);

                            egui::ScrollArea::vertical()
                                .id_salt("tft_body_scroll")
                                .max_height(235.0)
                                .show(ui, |ui| match tft.page {
                                    TftMainPage::Home => {
                                        changed |= render_home_page(ui, console, meters, tft);
                                    }
                                    TftMainPage::Meters => {
                                        render_meters_page(ui, console, meters);
                                    }
                                    TftMainPage::Routing => {
                                        changed |= render_routing_page(ui, console, tft);
                                    }
                                    TftMainPage::Setup => {
                                        changed |= render_setup_page(ui, console);
                                    }
                                    TftMainPage::Library => {
                                        changed |= render_library_page(ui, console);
                                    }
                                    TftMainPage::Effects => {
                                        changed |= render_effects_page(ui, console, tft);
                                    }
                                    TftMainPage::MuteGrp => {
                                        changed |= render_mute_grp_page(ui, console);
                                    }
                                    TftMainPage::Scenes => {
                                        changed |= render_scenes_page(ui, console, tft, scenes);
                                    }
                                });
                        });

                    ui.add_space(6.0);
                    // 6 Hardware Encoders directly below the TFT
                    changed |= render_tft_bottom_encoders(ui, console, tft, screen_w);
                });

                ui.add_space(6.0);

                // Right: 8 Hardware Navigation Buttons
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("DISPLAY")
                            .size(9.5)
                            .color(Color32::from_rgb(150, 160, 175)),
                    );
                    ui.add_space(4.0);
                    for (page, label) in TftMainPage::ALL {
                        let active = tft.page == page;
                        if led_button(
                            ui,
                            label,
                            active,
                            LedColor::Amber,
                            Vec2::new(72.0, 28.0),
                            false,
                        )
                        .clicked()
                        {
                            tft.page = page;
                        }
                        ui.add_space(4.0);
                    }
                });
            });
        });

    changed
}

fn render_tft_header(ui: &mut Ui, console: &ConsoleState, tft: &mut TftUiState) -> bool {
    let strip_label = match console.selected {
        SelectedStrip::Input(i) => format!("Ch {:02} [{}]", i + 1, console.channels[i].scribble.name),
        SelectedStrip::Aux(i) => format!("Aux {} [{}]", i + 1, console.aux_channels[i].scribble.name),
        SelectedStrip::FxReturn(i) => format!("FX{} Rtn", i + 1),
        SelectedStrip::MixBus(i) => {
            format!("Bus {:02} [{}]", i + 1, console.mix_buses[i].scribble.name)
        }
        SelectedStrip::Matrix(i) => format!("Mtx {}", i + 1),
        SelectedStrip::MainLr => "Main LR".to_string(),
        SelectedStrip::MainMc => "Main M/C".to_string(),
        SelectedStrip::Dca(i) => format!("DCA {}", i + 1),
    };

    ui.horizontal(|ui| {
        ui.label(
            RichText::new(strip_label)
                .strong()
                .size(13.0)
                .color(Color32::from_rgb(245, 195, 65)),
        );
        ui.separator();
        if tft.page == TftMainPage::Home {
            for (tab, label) in HomeSubTab::ALL {
                let active = tft.home_tab == tab;
                let btn = egui::Button::new(RichText::new(label).size(11.0).color(if active {
                    Color32::BLACK
                } else {
                    Color32::from_rgb(200, 215, 235)
                }))
                .fill(if active {
                    Color32::from_rgb(80, 175, 245)
                } else {
                    Color32::from_rgb(22, 36, 58)
                })
                .min_size(Vec2::new(42.0, 20.0));
                if ui.add(btn).clicked() {
                    tft.home_tab = tab;
                }
            }
        } else {
            let page_title = TftMainPage::ALL
                .iter()
                .find(|(p, _)| *p == tft.page)
                .map(|(_, l)| *l)
                .unwrap_or("");
            ui.label(
                RichText::new(page_title)
                    .strong()
                    .size(12.0)
                    .color(Color32::from_rgb(100, 195, 250)),
            );
        }
    });
    false
}

fn render_home_page(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    tft: &mut TftUiState,
) -> bool {
    let mut changed = false;
    match tft.home_tab {
        HomeSubTab::Eq => {
            changed |= render_eq_graph_with_rta(ui, console, meters, tft);
        }
        HomeSubTab::Home => {
            if let SelectedStrip::Input(idx) = console.selected {
                let ch = &mut console.channels[idx];
                ui.horizontal(|ui| {
                    ui.label("Name:");
                    if ui
                        .add(egui::TextEdit::singleline(&mut ch.scribble.name).desired_width(110.0))
                        .changed()
                    {
                        changed = true;
                    }
                    ui.label("Farbe:");
                    for col in ScribbleColor::ALL {
                        let [r, g, b] = col.rgb();
                        let active = ch.scribble.color == col;
                        let btn = egui::Button::new(" ")
                            .fill(Color32::from_rgb(r, g, b))
                            .stroke(if active {
                                Stroke::new(2.0, Color32::WHITE)
                            } else {
                                Stroke::NONE
                            })
                            .min_size(Vec2::new(18.0, 18.0));
                        if ui.add(btn).clicked() {
                            ch.scribble.color = col;
                            changed = true;
                        }
                    }
                    if ui.checkbox(&mut ch.scribble.inverted, "Invert").changed() {
                        changed = true;
                    }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label("DCA-Zuweisung:");
                    for d in 0..8 {
                        let on = (ch.dca_mask & (1 << d)) != 0;
                        if ui.selectable_label(on, format!("DCA {}", d + 1)).clicked() {
                            ch.dca_mask ^= 1 << d;
                            changed = true;
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Mute-Gruppen:");
                    for m in 0..6 {
                        let on = (ch.mute_group_mask & (1 << m)) != 0;
                        if ui.selectable_label(on, format!("MG {}", m + 1)).clicked() {
                            ch.mute_group_mask ^= 1 << m;
                            changed = true;
                        }
                    }
                });
                ui.horizontal(|ui| {
                    if ui.checkbox(&mut ch.main_st, "Main LR (Stereo)").changed() {
                        changed = true;
                    }
                    if ui.checkbox(&mut ch.main_mono, "Main M/C (Mono)").changed() {
                        changed = true;
                    }
                    ui.label(format!(
                        "Pre: {:.1} dBFS | Post: {:.1} dBFS",
                        meters.ch_pre_db[idx], meters.ch_post_db[idx]
                    ));
                });
            } else {
                ui.label("Wähle einen Input-Kanal (Ch 1-32) für erweiterte Kanal-Zuweisungen.");
            }
        }
        HomeSubTab::Config => {
            if let SelectedStrip::Input(idx) = console.selected {
                let ch = &mut console.channels[idx];
                ui.horizontal(|ui| {
                    changed |= ui
                        .add(egui::Slider::new(&mut ch.preamp.gain_db, -12.0..=60.0).text("Gain dB"))
                        .changed();
                    changed |= ui.checkbox(&mut ch.preamp.phantom_48v, "+48V").changed();
                    changed |= ui.checkbox(&mut ch.preamp.phase_invert, "Ø Phase").changed();
                });
                ui.horizontal(|ui| {
                    changed |= ui.checkbox(&mut ch.preamp.low_cut_on, "Low Cut").changed();
                    changed |= ui
                        .add(egui::Slider::new(&mut ch.preamp.low_cut_freq, 20.0..=400.0).text("LC Hz"))
                        .changed();
                    changed |= ui.checkbox(&mut ch.preamp.delay_on, "Delay").changed();
                    changed |= ui
                        .add(egui::Slider::new(&mut ch.preamp.delay_ms, 0.0..=500.0).text("ms"))
                        .changed();
                });
                ui.horizontal(|ui| {
                    changed |= ui.checkbox(&mut ch.insert.on, "Insert ON").changed();
                    ui.label("Insert Slot:");
                    for slot_i in 4..8 {
                        if ui
                            .selectable_label(ch.insert.fx_slot == slot_i, format!("FX {}", slot_i + 1))
                            .clicked()
                        {
                            ch.insert.fx_slot = slot_i;
                            changed = true;
                        }
                    }
                });
            }
        }
        HomeSubTab::Gate => {
            if let SelectedStrip::Input(idx) = console.selected {
                let gate = &mut console.channels[idx].gate;
                ui.horizontal(|ui| {
                    changed |= ui.checkbox(&mut gate.on, "Gate Active").changed();
                    for mode in GateMode::ALL {
                        if ui.selectable_label(gate.mode == mode, mode.label()).clicked() {
                            gate.mode = mode;
                            changed = true;
                        }
                    }
                });
                ui.horizontal(|ui| {
                    changed |= ui
                        .add(egui::Slider::new(&mut gate.threshold_db, -80.0..=0.0).text("Thresh dB"))
                        .changed();
                    changed |= ui
                        .add(egui::Slider::new(&mut gate.range_db, 3.0..=60.0).text("Range dB"))
                        .changed();
                });
                ui.horizontal(|ui| {
                    changed |= ui
                        .add(egui::Slider::new(&mut gate.attack_ms, 0.1..=120.0).text("Attack ms"))
                        .changed();
                    changed |= ui
                        .add(egui::Slider::new(&mut gate.hold_ms, 0.1..=2000.0).text("Hold ms"))
                        .changed();
                    changed |= ui
                        .add(egui::Slider::new(&mut gate.release_ms, 5.0..=4000.0).text("Release ms"))
                        .changed();
                });
                ui.label(format!(
                    "Aktive Gate Gain-Reduction: {:.1} dB",
                    meters.ch_gate_gr_db[idx]
                ));
            }
        }
        HomeSubTab::Dyn => {
            if let SelectedStrip::Input(idx) = console.selected {
                let dyn_cfg = &mut console.channels[idx].dynamics;
                ui.horizontal(|ui| {
                    changed |= ui.checkbox(&mut dyn_cfg.on, "Dynamics Active").changed();
                    if ui
                        .selectable_label(dyn_cfg.mode == DynMode::Comp, "COMP")
                        .clicked()
                    {
                        dyn_cfg.mode = DynMode::Comp;
                        changed = true;
                    }
                    if ui
                        .selectable_label(dyn_cfg.mode == DynMode::Exp, "EXP")
                        .clicked()
                    {
                        dyn_cfg.mode = DynMode::Exp;
                        changed = true;
                    }
                    if ui
                        .selectable_label(dyn_cfg.det_mode == DetMode::Peak, "PEAK")
                        .clicked()
                    {
                        dyn_cfg.det_mode = DetMode::Peak;
                        changed = true;
                    }
                    if ui
                        .selectable_label(dyn_cfg.det_mode == DetMode::Rms, "RMS")
                        .clicked()
                    {
                        dyn_cfg.det_mode = DetMode::Rms;
                        changed = true;
                    }
                });
                ui.horizontal(|ui| {
                    changed |= ui
                        .add(egui::Slider::new(&mut dyn_cfg.threshold_db, -60.0..=0.0).text("Thresh dB"))
                        .changed();
                    changed |= ui
                        .add(egui::Slider::new(&mut dyn_cfg.ratio, 1.0..=20.0).text("Ratio"))
                        .changed();
                    changed |= ui
                        .add(egui::Slider::new(&mut dyn_cfg.knee, 0.0..=5.0).text("Knee"))
                        .changed();
                });
                ui.horizontal(|ui| {
                    changed |= ui
                        .add(egui::Slider::new(&mut dyn_cfg.makeup_db, 0.0..=24.0).text("Gain dB"))
                        .changed();
                    changed |= ui
                        .add(egui::Slider::new(&mut dyn_cfg.attack_ms, 0.1..=120.0).text("Attack ms"))
                        .changed();
                    changed |= ui
                        .add(egui::Slider::new(&mut dyn_cfg.release_ms, 5.0..=4000.0).text("Release ms"))
                        .changed();
                    changed |= ui
                        .add(egui::Slider::new(&mut dyn_cfg.mix_pct, 0.0..=100.0).text("Mix %"))
                        .changed();
                });
                ui.label(format!(
                    "Aktive Kompressor Gain-Reduction: {:.1} dB",
                    meters.ch_comp_gr_db[idx]
                ));
            }
        }
        HomeSubTab::Sends => {
            if let SelectedStrip::Input(idx) = console.selected {
                let ch = &mut console.channels[idx];
                egui::Grid::new("tft_sends_grid")
                    .num_columns(4)
                    .spacing([12.0, 4.0])
                    .show(ui, |ui| {
                        for b in 0..16 {
                            let s = &mut ch.sends[b];
                            ui.horizontal(|ui| {
                                changed |= ui.checkbox(&mut s.on, format!("B{:02}", b + 1)).changed();
                                changed |= ui
                                    .add(egui::Slider::new(&mut s.level, 0.0..=1.0).show_value(false))
                                    .changed();
                                ComboBox::from_id_salt(format!("tap_{idx}_{b}"))
                                    .width(56.0)
                                    .selected_text(s.tap.label())
                                    .show_ui(ui, |ui| {
                                        for tap in SendTapPoint::ALL {
                                            if ui
                                                .selectable_value(&mut s.tap, tap, tap.label())
                                                .changed()
                                            {
                                                changed = true;
                                            }
                                        }
                                    });
                            });
                            if b % 2 == 1 {
                                ui.end_row();
                            }
                        }
                    });
            } else {
                ui.label("Wähle einen Input-Kanal (Ch 1-32), um die 16 Bus-Sends zu bearbeiten.");
            }
        }
        HomeSubTab::Main => {
            if let SelectedStrip::Input(idx) = console.selected {
                let ch = &mut console.channels[idx];
                ui.horizontal(|ui| {
                    changed |= ui.checkbox(&mut ch.main_st, "Stereo Main LR").changed();
                    changed |= ui
                        .add(egui::Slider::new(&mut ch.pan, -1.0..=1.0).text("Pan"))
                        .changed();
                });
                ui.horizontal(|ui| {
                    changed |= ui.checkbox(&mut ch.main_mono, "Mono / Center Bus").changed();
                    changed |= ui
                        .add(egui::Slider::new(&mut ch.mono_level, 0.0..=1.0).text("M/C Level"))
                        .changed();
                });
            }
        }
    }
    changed
}

fn render_eq_graph_with_rta(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    tft: &mut TftUiState,
) -> bool {
    let mut changed = false;

    // Extract active EQ slice (4 bands for Input/Aux/FxRtn, 6 bands for MixBus/Matrix/Main)
    let (eq_on, band_count) = match console.selected {
        SelectedStrip::Input(i) => (console.channels[i].eq.on, 4usize),
        SelectedStrip::Aux(i) => (console.aux_channels[i].eq.on, 4usize),
        SelectedStrip::FxReturn(i) => (console.fx_returns[i].eq.on, 4usize),
        SelectedStrip::MixBus(i) => (console.mix_buses[i].eq.on, 6usize),
        SelectedStrip::Matrix(i) => (console.matrices[i].eq.on, 6usize),
        SelectedStrip::MainLr => (console.main_bus.lr_eq.on, 6usize),
        SelectedStrip::MainMc => (console.main_bus.mc_eq.on, 6usize),
        SelectedStrip::Dca(_) => (false, 0usize),
    };

    if band_count == 0 {
        ui.label("DCAs haben keinen eigenen EQ. Wähle einen Kanal, Bus oder Main LR.");
        return false;
    }

    tft.active_eq_band = tft.active_eq_band.min(band_count - 1);

    let plot_w = ui.available_width();
    let plot_h = 165.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(plot_w, plot_h), Sense::click_and_drag());
    let painter = ui.painter_at(rect);

    painter.rect_filled(rect, 3.0, Color32::from_rgb(8, 15, 26));
    painter.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0, Color32::from_rgb(38, 60, 92)),
        StrokeKind::Inside,
    );

    let freq_to_x = |f: f32| -> f32 {
        let norm = (f.clamp(20.0, 20_000.0).log10() - 20.0_f32.log10())
            / (20_000.0_f32.log10() - 20.0_f32.log10());
        rect.left() + 8.0 + norm * (rect.width() - 16.0)
    };
    let x_to_freq = |x: f32| -> f32 {
        let norm = ((x - rect.left() - 8.0) / (rect.width() - 16.0)).clamp(0.0, 1.0);
        let log_f = 20.0_f32.log10() + norm * (20_000.0_f32.log10() - 20.0_f32.log10());
        10.0_f32.powf(log_f)
    };
    let db_to_y = |db: f32| -> f32 {
        let norm = (db.clamp(-18.0, 18.0) + 18.0) / 36.0;
        rect.bottom() - 8.0 - norm * (rect.height() - 16.0)
    };
    let y_to_db = |y: f32| -> f32 {
        let norm = 1.0 - ((y - rect.top() - 8.0) / (rect.height() - 16.0)).clamp(0.0, 1.0);
        (norm * 36.0 - 18.0).clamp(-15.0, 15.0)
    };

    // Grid lines
    for f in [50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10000.0] {
        let x = freq_to_x(f);
        painter.line_segment(
            [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
            Stroke::new(1.0, Color32::from_rgb(20, 34, 54)),
        );
    }
    for db in [-12.0, -6.0, 0.0, 6.0, 12.0] {
        let y = db_to_y(db);
        let col = if db == 0.0 {
            Color32::from_rgb(48, 72, 104)
        } else {
            Color32::from_rgb(20, 34, 54)
        };
        painter.line_segment(
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
            Stroke::new(1.0, col),
        );
    }

    // Live 31-band RTA bars in background
    let bar_w = ((rect.width() - 16.0) / 31.0).max(2.0);
    for (i, &freq) in ISO_31_BANDS_HZ.iter().enumerate() {
        let x = freq_to_x(freq);
        let rta_db = meters.rta_bins_db[i];
        let norm = ((rta_db + 75.0) / 75.0).clamp(0.0, 1.0);
        let bar_h = norm * (rect.height() - 14.0);
        let bar_rect = Rect::from_min_max(
            Pos2::new(x - bar_w * 0.4, rect.bottom() - 4.0 - bar_h),
            Pos2::new(x + bar_w * 0.4, rect.bottom() - 4.0),
        );
        painter.rect_filled(bar_rect, 1.0, Color32::from_rgba_unmultiplied(45, 195, 220, 70));
    }

    // Read bands & optional LowCut
    let bands: Vec<EqBand> = match console.selected {
        SelectedStrip::Input(i) => console.channels[i].eq.bands.clone(),
        SelectedStrip::Aux(i) => console.aux_channels[i].eq.bands.clone(),
        SelectedStrip::FxReturn(i) => console.fx_returns[i].eq.bands.clone(),
        SelectedStrip::MixBus(i) => console.mix_buses[i].eq.bands.clone(),
        SelectedStrip::Matrix(i) => console.matrices[i].eq.bands.clone(),
        SelectedStrip::MainLr => console.main_bus.lr_eq.bands.clone(),
        SelectedStrip::MainMc => console.main_bus.mc_eq.bands.clone(),
        SelectedStrip::Dca(_) => Vec::new(),
    };
    let lc_opt = match console.selected {
        SelectedStrip::Input(i) if console.channels[i].preamp.low_cut_on => {
            Some(console.channels[i].preamp.low_cut_freq)
        }
        _ => None,
    };

    // Draw summed EQ curve
    let steps = 96;
    let mut pts = Vec::with_capacity(steps);
    for i in 0..steps {
        let t = i as f32 / (steps - 1) as f32;
        let f = 20.0 * (1000.0_f32).powf(t);
        let mut total_db = 0.0_f32;
        if let Some(lc_f) = lc_opt {
            let lc_band = EqBand {
                mode: EqMode::LCut,
                freq: lc_f,
                gain_db: 0.0,
                q: 0.707,
            };
            total_db += Biquad::magnitude_db_at(&lc_band, f, SAMPLE_RATE);
        }
        if eq_on {
            for b in &bands {
                total_db += Biquad::magnitude_db_at(b, f, SAMPLE_RATE);
            }
        }
        pts.push(Pos2::new(freq_to_x(f), db_to_y(total_db)));
    }
    let curve_col = if eq_on {
        Color32::from_rgb(245, 190, 55)
    } else {
        Color32::from_rgb(110, 125, 145)
    };
    painter.add(egui::Shape::line(pts, Stroke::new(2.2, curve_col)));

    // Draw draggable band nodes
    for (idx, b) in bands.iter().enumerate() {
        let p = Pos2::new(freq_to_x(b.freq), db_to_y(b.gain_db));
        let is_sel = idx == tft.active_eq_band;
        let col = if is_sel {
            Color32::from_rgb(255, 165, 35)
        } else {
            Color32::from_rgb(80, 185, 250)
        };
        painter.circle_filled(p, if is_sel { 6.5 } else { 5.0 }, col);
        painter.text(
            p,
            Align2::CENTER_CENTER,
            format!("{}", idx + 1),
            FontId::monospace(9.0),
            Color32::BLACK,
        );
    }

    // Handle click/drag directly on EQ curve
    if response.clicked() || response.drag_started() {
        if let Some(ptr) = response.interact_pointer_pos() {
            let mut best_idx = tft.active_eq_band;
            let mut best_dist = f32::MAX;
            for (idx, b) in bands.iter().enumerate() {
                let p = Pos2::new(freq_to_x(b.freq), db_to_y(b.gain_db));
                let d = p.distance(ptr);
                if d < best_dist {
                    best_dist = d;
                    best_idx = idx;
                }
            }
            tft.active_eq_band = best_idx;
        }
    }
    if response.dragged() {
        if let Some(ptr) = response.interact_pointer_pos() {
            let new_f = x_to_freq(ptr.x).clamp(20.0, 20_000.0);
            let new_g = y_to_db(ptr.y).clamp(-15.0, 15.0);
            let band_idx = tft.active_eq_band;
            if let Some(b) = get_eq_band_mut(console, band_idx) {
                b.freq = new_f;
                b.gain_db = new_g;
                changed = true;
            }
        }
    }

    ui.add_space(4.0);
    // Band selector + EQ On toggle
    ui.horizontal(|ui| {
        let mut on_val = eq_on;
        if ui.checkbox(&mut on_val, "EQ ON").changed() {
            set_eq_on(console, on_val);
            changed = true;
        }
        for i in 0..band_count {
            if ui
                .selectable_label(tft.active_eq_band == i, format!("Band {}", i + 1))
                .clicked()
            {
                tft.active_eq_band = i;
            }
        }
        if let Some(b) = get_eq_band_mut(console, tft.active_eq_band) {
            ui.label(format!(
                "{} | {:.0} Hz | {:+.1} dB | Q {:.1}",
                b.mode.label(),
                b.freq,
                b.gain_db,
                b.q
            ));
        }
    });

    changed
}

fn render_meters_page(ui: &mut Ui, console: &ConsoleState, meters: &MeterSnapshot) {
    ui.label(
        RichText::new("Input Channels 1 - 16")
            .size(11.0)
            .color(Color32::from_rgb(130, 195, 250)),
    );
    ui.horizontal(|ui| {
        for i in 0..16 {
            ui.vertical(|ui| {
                level_meter_vertical(ui, meters.ch_post_db[i], 14.0, 72.0);
                ui.label(RichText::new(format!("{:02}", i + 1)).size(9.0));
            });
        }
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new("Mix Bus 1 - 16")
                    .size(10.5)
                    .color(Color32::from_rgb(235, 195, 65)),
            );
            ui.horizontal(|ui| {
                for b in 0..16 {
                    ui.vertical(|ui| {
                        level_meter_vertical(ui, meters.bus_db[b], 12.0, 62.0);
                        ui.label(RichText::new(format!("B{}", b + 1)).size(8.5));
                    });
                }
            });
        });
        ui.separator();
        ui.vertical(|ui| {
            ui.label(
                RichText::new("Main LR / PA")
                    .size(10.5)
                    .color(Color32::from_rgb(80, 225, 130)),
            );
            ui.horizontal(|ui| {
                level_meter_vertical(ui, meters.main_lr_db[0], 14.0, 62.0);
                level_meter_vertical(ui, meters.main_lr_db[1], 14.0, 62.0);
                ui.add_space(6.0);
                level_meter_vertical(ui, meters.main_pa_db[0], 14.0, 62.0);
                level_meter_vertical(ui, meters.main_pa_db[1], 14.0, 62.0);
            });
            ui.label(
                RichText::new(format!(
                    "Main: {:.1} dB | PA: {:.1} dB",
                    meters.main_lr_db[0].max(meters.main_lr_db[1]),
                    meters.main_pa_db[0].max(meters.main_pa_db[1])
                ))
                .size(9.5),
            );
            let _ = console;
        });
    });
}

fn render_routing_page(ui: &mut Ui, console: &mut ConsoleState, tft: &mut TftUiState) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        for (idx, name) in [(0, "Home (8er Blöcke)"), (1, "Out 1-16"), (2, "Card Out")] {
            if ui.selectable_label(tft.routing_tab == idx, name).clicked() {
                tft.routing_tab = idx;
            }
        }
    });
    ui.separator();

    match tft.routing_tab {
        0 => {
            let block_names = ["Ch 1-8", "Ch 9-16", "Ch 17-24", "Ch 25-32"];
            egui::Grid::new("routing_home_grid")
                .num_columns(2)
                .spacing([18.0, 8.0])
                .show(ui, |ui| {
                    for b in 0..4 {
                        ui.label(RichText::new(block_names[b]).strong());
                        ComboBox::from_id_salt(format!("in_blk_{b}"))
                            .selected_text(console.routing.input_blocks[b].label())
                            .show_ui(ui, |ui| {
                                for src in InputBlockSource::ALL {
                                    if ui
                                        .selectable_value(
                                            &mut console.routing.input_blocks[b],
                                            src,
                                            src.label(),
                                        )
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                }
                            });
                        ui.end_row();
                    }
                    ui.label(RichText::new("Aux In Remap").strong());
                    ComboBox::from_id_salt("aux_remap_box")
                        .selected_text(console.routing.aux_in_remap.label())
                        .show_ui(ui, |ui| {
                            for remap in AuxInRemap::ALL {
                                if ui
                                    .selectable_value(
                                        &mut console.routing.aux_in_remap,
                                        remap,
                                        remap.label(),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            }
                        });
                    ui.end_row();
                });
        }
        1 => {
            let common = OutputSource::common_sources();
            for o in 0..8 {
                let out = &mut console.routing.outputs[o];
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("XLR Out {:02}:", o + 1)).monospace());
                    ComboBox::from_id_salt(format!("out_src_{o}"))
                        .width(120.0)
                        .selected_text(out.source.label())
                        .show_ui(ui, |ui| {
                            for &src in &common {
                                if ui
                                    .selectable_value(&mut out.source, src, src.label())
                                    .changed()
                                {
                                    changed = true;
                                }
                            }
                        });
                    ComboBox::from_id_salt(format!("out_tap_{o}"))
                        .width(85.0)
                        .selected_text(out.tap.label())
                        .show_ui(ui, |ui| {
                            for tap in OutputTap::ALL {
                                if ui
                                    .selectable_value(&mut out.tap, tap, tap.label())
                                    .changed()
                                {
                                    changed = true;
                                }
                            }
                        });
                    changed |= ui.checkbox(&mut out.delay_on, "Dly").changed();
                    if out.delay_on {
                        changed |= ui
                            .add(egui::DragValue::new(&mut out.delay_ms).range(0.0..=500.0).suffix(" ms"))
                            .changed();
                    }
                });
            }
        }
        _ => {
            let block_names = ["Card Out 1-8", "Card Out 9-16", "Card Out 17-24", "Card Out 25-32"];
            for b in 0..4 {
                ui.horizontal(|ui| {
                    ui.label(block_names[b]);
                    ComboBox::from_id_salt(format!("card_blk_{b}"))
                        .selected_text(console.routing.card_out_blocks[b].label())
                        .show_ui(ui, |ui| {
                            for src in InputBlockSource::ALL {
                                if ui
                                    .selectable_value(
                                        &mut console.routing.card_out_blocks[b],
                                        src,
                                        src.label(),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            }
                        });
                });
            }
        }
    }
    changed
}

fn render_setup_page(ui: &mut Ui, console: &mut ConsoleState) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new("Monitor / Solo").strong());
        if ui
            .selectable_label(console.monitor.channel_solo_mode == SoloMode::Pfl, "Ch: PFL")
            .clicked()
        {
            console.monitor.channel_solo_mode = SoloMode::Pfl;
            changed = true;
        }
        if ui
            .selectable_label(console.monitor.channel_solo_mode == SoloMode::Afl, "Ch: AFL")
            .clicked()
        {
            console.monitor.channel_solo_mode = SoloMode::Afl;
            changed = true;
        }
        changed |= ui
            .checkbox(&mut console.monitor.exclusive_solo, "Exclusive Solo")
            .changed();
        changed |= ui.checkbox(&mut console.monitor.mono_on, "Mono").changed();
        changed |= ui.checkbox(&mut console.monitor.dim_on, "Dim").changed();
    });
    ui.separator();
    ui.label(RichText::new("Interner Test-Oszillator").strong());
    ui.horizontal(|ui| {
        changed |= ui.checkbox(&mut console.monitor.osc_on, "Oscillator ON").changed();
        for t in OscillatorType::ALL {
            if ui
                .selectable_label(console.monitor.osc_type == t, t.label())
                .clicked()
            {
                console.monitor.osc_type = t;
                changed = true;
            }
        }
    });
    ui.horizontal(|ui| {
        changed |= ui
            .add(egui::Slider::new(&mut console.monitor.osc_freq_hz, 20.0..=16000.0).logarithmic(true).text("Hz"))
            .changed();
        changed |= ui
            .add(egui::Slider::new(&mut console.monitor.osc_level_db, -60.0..=-6.0).text("Level dB"))
            .changed();
    });
    ui.separator();
    if ui.button("Initialize Console (Werksreset)").clicked() {
        *console = ConsoleState::default();
        changed = true;
    }
    changed
}

fn render_library_page(ui: &mut Ui, console: &mut ConsoleState) -> bool {
    let mut changed = false;
    if let SelectedStrip::Input(idx) = console.selected {
        ui.label(format!(
            "Kanal-Preset auf Ch {:02} ({}) anwenden:",
            idx + 1,
            console.channels[idx].scribble.name
        ));
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for preset in ChannelPreset::ALL {
                if ui.button(preset.label()).clicked() {
                    preset.apply(&mut console.channels[idx]);
                    changed = true;
                }
            }
        });
    } else {
        ui.label("Wähle einen Input-Kanal (Ch 1-32), um Channel-Presets zu laden.");
    }
    changed
}

fn render_effects_page(ui: &mut Ui, console: &mut ConsoleState, tft: &mut TftUiState) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        for i in 0..8 {
            if ui
                .selectable_label(tft.active_fx_slot == i, format!("FX {}", i + 1))
                .clicked()
            {
                tft.active_fx_slot = i;
            }
        }
    });
    ui.separator();

    let slot = &mut console.fx_rack.slots[tft.active_fx_slot];
    ui.horizontal(|ui| {
        ui.label("Effekt-Typ:");
        ComboBox::from_id_salt("fx_type_combo")
            .selected_text(slot.fx_type.label())
            .show_ui(ui, |ui| {
                for t in FxType::ALL {
                    if ui.selectable_value(&mut slot.fx_type, t, t.label()).changed() {
                        slot.insert_mode = !t.is_send_effect();
                        changed = true;
                    }
                }
            });
        if ui.checkbox(&mut slot.insert_mode, "Insert Mode").changed() {
            changed = true;
        }
    });

    match slot.fx_type {
        FxType::VintageReverb | FxType::HallReverb => {
            ui.horizontal(|ui| {
                changed |= ui
                    .add(egui::Slider::new(&mut slot.rev_pre_delay_ms, 0.0..=150.0).text("PreDelay ms"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut slot.rev_decay_s, 0.3..=6.0).text("Decay s"))
                    .changed();
            });
            ui.horizontal(|ui| {
                changed |= ui
                    .add(egui::Slider::new(&mut slot.rev_damp_hz, 1000.0..=18000.0).text("HiDamp Hz"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut slot.rev_low_cut_hz, 20.0..=500.0).text("LowCut Hz"))
                    .changed();
            });
        }
        FxType::StereoDelay => {
            ui.horizontal(|ui| {
                changed |= ui
                    .add(egui::Slider::new(&mut slot.dly_time_l_ms, 10.0..=1500.0).text("Time L ms"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut slot.dly_time_r_ms, 10.0..=1500.0).text("Time R ms"))
                    .changed();
            });
            ui.horizontal(|ui| {
                changed |= ui
                    .add(egui::Slider::new(&mut slot.dly_feedback, 0.0..=0.88).text("Feedback"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut slot.dly_cross_fb, 0.0..=0.5).text("Cross FB"))
                    .changed();
            });
        }
        FxType::VintageChorus => {
            changed |= ui
                .add(egui::Slider::new(&mut slot.cho_rate_hz, 0.1..=5.0).text("Rate Hz"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut slot.cho_depth, 0.0..=1.0).text("Depth"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut slot.cho_mix, 0.0..=1.0).text("Mix"))
                .changed();
        }
        FxType::DualGeq31 => {
            ui.horizontal(|ui| {
                ui.label("31-Band Grafik-EQ (Links / Insert):");
                if ui.button("Flat").clicked() {
                    slot.geq_left = [0.0; 31];
                    slot.geq_right = [0.0; 31];
                    changed = true;
                }
            });
            egui::ScrollArea::horizontal()
                .id_salt("geq_scroll")
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for i in 0..31 {
                            ui.vertical(|ui| {
                                let slider = egui::Slider::new(&mut slot.geq_left[i], -15.0..=15.0)
                                    .vertical()
                                    .show_value(false);
                                if ui.add(slider).changed() {
                                    slot.geq_right[i] = slot.geq_left[i];
                                    changed = true;
                                }
                                let f = ISO_31_BANDS_HZ[i];
                                let lbl = if f >= 1000.0 {
                                    format!("{:.0}k", f / 1000.0)
                                } else {
                                    format!("{:.0}", f)
                                };
                                ui.label(RichText::new(lbl).size(8.5));
                            });
                        }
                    });
                });
        }
        FxType::PrecisionLimiter | FxType::UltimoComp => {
            changed |= ui
                .add(egui::Slider::new(&mut slot.dyn_input_db, -12.0..=24.0).text("Input dB"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut slot.dyn_threshold_db, -30.0..=0.0).text("Threshold dB"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut slot.dyn_output_db, -12.0..=12.0).text("Output dB"))
                .changed();
        }
        FxType::Bypass => {
            ui.label("Dieser Effekt-Slot steht auf Bypass.");
        }
    }
    changed
}

fn render_mute_grp_page(ui: &mut Ui, console: &mut ConsoleState) -> bool {
    let mut changed = false;
    ui.label("Mute-Gruppen 1 - 6 umschalten:");
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        for m in 0..6 {
            let active = console.mute_groups[m].active;
            if led_button(
                ui,
                &format!("MUTE GRP {}", m + 1),
                active,
                LedColor::Red,
                Vec2::new(78.0, 36.0),
                false,
            )
            .clicked()
            {
                console.mute_groups[m].active = !active;
                changed = true;
            }
        }
    });
    changed
}

fn render_scenes_page(
    ui: &mut Ui,
    console: &mut ConsoleState,
    tft: &mut TftUiState,
    scenes: &mut Vec<Scene>,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label("Szenen-Name:");
        ui.add(egui::TextEdit::singleline(&mut tft.scene_name_buf).desired_width(150.0));
        if ui.button("Szene speichern").clicked() {
            scenes.push(Scene {
                name: tft.scene_name_buf.clone(),
                notes: String::new(),
                state: Box::new(console.clone()),
            });
        }
    });
    ui.separator();
    let mut recall_idx = None;
    for (idx, sc) in scenes.iter().enumerate() {
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{:02}: {}", idx + 1, sc.name)).strong());
            if ui.button("Recall (Laden)").clicked() {
                recall_idx = Some(idx);
            }
        });
    }
    if let Some(i) = recall_idx {
        *console = (*scenes[i].state).clone();
        changed = true;
    }
    changed
}

fn render_tft_bottom_encoders(
    ui: &mut Ui,
    console: &mut ConsoleState,
    tft: &mut TftUiState,
    _width: f32,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        if tft.page == TftMainPage::Home && tft.home_tab == HomeSubTab::Eq {
            let band_idx = tft.active_eq_band;
            if let Some(b) = get_eq_band_mut(console, band_idx) {
                let mut mode_idx = EqMode::ALL.iter().position(|&m| m == b.mode).unwrap_or(2) as f32;
                if rotary_knob(
                    ui,
                    "Mode",
                    &mut mode_idx,
                    0.0,
                    5.0,
                    2.0,
                    "",
                    Color32::from_rgb(245, 175, 45),
                    36.0,
                )
                .changed()
                {
                    b.mode = EqMode::ALL[(mode_idx.round() as usize).min(5)];
                    changed = true;
                }
                changed |= rotary_knob(
                    ui,
                    "Freq",
                    &mut b.freq,
                    20.0,
                    20000.0,
                    1000.0,
                    "Hz",
                    Color32::from_rgb(80, 185, 250),
                    36.0,
                )
                .changed();
                changed |= rotary_knob(
                    ui,
                    "Gain",
                    &mut b.gain_db,
                    -15.0,
                    15.0,
                    0.0,
                    "dB",
                    Color32::from_rgb(245, 175, 45),
                    36.0,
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
                    36.0,
                )
                .changed();
                let mut band_sel = band_idx as f32;
                if rotary_knob(
                    ui,
                    "Band",
                    &mut band_sel,
                    0.0,
                    3.0,
                    0.0,
                    "",
                    Color32::from_rgb(210, 215, 225),
                    36.0,
                )
                .changed()
                {
                    tft.active_eq_band = band_sel.round() as usize;
                }
            }
        } else {
            // General Monitor / Main display info encoders
            changed |= rotary_knob(
                ui,
                "Mon Lvl",
                &mut console.monitor.monitor_level,
                0.0,
                1.0,
                0.75,
                "",
                Color32::from_rgb(80, 185, 250),
                36.0,
            )
            .changed();
            let main_db = fader_to_db(console.main_bus.lr_fader);
            ui.label(
                RichText::new(format!(
                    "Main LR: {:.1} dB | SendsOnFader: {}",
                    if main_db.is_finite() { main_db } else { -90.0 },
                    if console.sends_on_fader { "AN" } else { "AUS" }
                ))
                .size(11.0)
                .color(Color32::from_rgb(160, 175, 195)),
            );
        }
    });
    changed
}

fn get_eq_band_mut(console: &mut ConsoleState, band_idx: usize) -> Option<&mut EqBand> {
    match console.selected {
        SelectedStrip::Input(i) => console.channels[i].eq.bands.get_mut(band_idx),
        SelectedStrip::Aux(i) => console.aux_channels[i].eq.bands.get_mut(band_idx),
        SelectedStrip::FxReturn(i) => console.fx_returns[i].eq.bands.get_mut(band_idx),
        SelectedStrip::MixBus(i) => console.mix_buses[i].eq.bands.get_mut(band_idx),
        SelectedStrip::Matrix(i) => console.matrices[i].eq.bands.get_mut(band_idx),
        SelectedStrip::MainLr => console.main_bus.lr_eq.bands.get_mut(band_idx),
        SelectedStrip::MainMc => console.main_bus.mc_eq.bands.get_mut(band_idx),
        SelectedStrip::Dca(_) => None,
    }
}

fn set_eq_on(console: &mut ConsoleState, on: bool) {
    match console.selected {
        SelectedStrip::Input(i) => console.channels[i].eq.on = on,
        SelectedStrip::Aux(i) => console.aux_channels[i].eq.on = on,
        SelectedStrip::FxReturn(i) => console.fx_returns[i].eq.on = on,
        SelectedStrip::MixBus(i) => console.mix_buses[i].eq.on = on,
        SelectedStrip::Matrix(i) => console.matrices[i].eq.on = on,
        SelectedStrip::MainLr => console.main_bus.lr_eq.on = on,
        SelectedStrip::MainMc => console.main_bus.mc_eq.on = on,
        SelectedStrip::Dca(_) => {}
    }
}
