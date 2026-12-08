use egui::{
    Align2, Color32, ComboBox, FontId, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui,
    UiBuilder, Vec2,
};
use x32_core::{
    fader_to_db, AuxInRemap, ChannelPreset, ConsoleState, DetMode, DynMode, DynamicsConfig,
    EnvMode, EqBand, EqMode, FxCategory, GateConfig, GateMode, InputBlockSource, KeyFilterType,
    KeySource, MeterSnapshot, OscillatorType, OutputAssignment, OutputBlockSource, OutputSource,
    OutputTap, ParametricEq, Scene, ScribbleColor, SelectedStrip, SendTapPoint, SoloMode,
    XlrOutBlockSource, ISO_31_BANDS_HZ,
};
use x32_dsp::{biquad::Biquad, SAMPLE_RATE};

use crate::widgets::{
    discrete_knob, led_button, level_meter_vertical, rotary_knob, x32_compact_bar, x32_dial,
    x32_mini_fader, LedColor,
};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetersSubTab {
    Channel,
    MixBus,
    AuxFx,
    InOut,
    Rta,
}

impl MetersSubTab {
    pub const ALL: [(Self, &'static str); 5] = [
        (Self::Channel, "channel"),
        (Self::MixBus, "mixbus"),
        (Self::AuxFx, "aux/fx"),
        (Self::InOut, "in/out"),
        (Self::Rta, "rta"),
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoutingSubTab {
    Home,
    Out1_16,
    AuxOut,
    P16Out,
    CardOut,
    Aes50A,
    Aes50B,
    XlrOut,
}

impl RoutingSubTab {
    pub const ALL: [(Self, &'static str); 8] = [
        (Self::Home, "home"),
        (Self::Out1_16, "out 1-16"),
        (Self::AuxOut, "aux out"),
        (Self::P16Out, "p16 out"),
        (Self::CardOut, "card out"),
        (Self::Aes50A, "aes50-a"),
        (Self::Aes50B, "aes50-b"),
        (Self::XlrOut, "xlr out"),
    ];
}

pub struct TftUiState {
    pub page: TftMainPage,
    pub home_tab: HomeSubTab,
    pub meters_tab: MetersSubTab,
    pub routing_tab: RoutingSubTab,
    pub active_eq_band: usize,
    /// `0` = Aus, `1` = Balken, `2` = Spektrum-Kurve
    pub eq_rta_mode: u8,
    pub active_fx_slot: usize,
    pub fx_home_view: bool,
    pub fx_browser_open: bool,
    pub fx_search_query: String,
    pub fx_category_filter: Option<FxCategory>,
    pub geq_selected_band: usize,
    pub fx_preset_idx: [usize; 8],
    pub sends_encoder_bank: usize,
    pub scene_name_buf: String,
    pub active_scene_idx: Option<usize>,
}

impl Default for TftUiState {
    fn default() -> Self {
        Self {
            page: TftMainPage::Home,
            home_tab: HomeSubTab::Home,
            meters_tab: MetersSubTab::Channel,
            routing_tab: RoutingSubTab::Home,
            active_eq_band: 0,
            eq_rta_mode: 1,
            active_fx_slot: 0,
            fx_home_view: true,
            fx_browser_open: false,
            fx_search_query: String::new(),
            fx_category_filter: None,
            geq_selected_band: 17, // 1 kHz center band
            fx_preset_idx: [0; 8],
            sends_encoder_bank: 0,
            scene_name_buf: "Live Set 1".to_string(),
            active_scene_idx: None,
        }
    }
}

/// Renders the hard-clipped 7" X32 Compact TFT display, right-hand navigation buttons, and 6 bottom encoders.
pub fn render_tft_section(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    tft: &mut TftUiState,
    scenes: &mut Vec<Scene>,
    tft_rect: Rect,
) -> bool {
    let mut changed = false;

    let painter = ui.painter_at(tft_rect);
    painter.rect_filled(tft_rect, 6.0, Color32::from_rgb(20, 24, 30));
    painter.rect_stroke(
        tft_rect,
        6.0,
        Stroke::new(2.0, Color32::from_rgb(48, 54, 64)),
        StrokeKind::Inside,
    );

    let inner = tft_rect.shrink(6.0);
    let nav_w = 68.0_f32.min(inner.width() * 0.16);
    let screen_w = (inner.width() - nav_w - 6.0).max(200.0);
    let enc_row_h = 58.0;
    let screen_h = (inner.height() - enc_row_h - 4.0).max(160.0);

    let screen_rect = Rect::from_min_size(inner.min, Vec2::new(screen_w, screen_h));
    let enc_rect = Rect::from_min_size(
        Pos2::new(inner.left(), screen_rect.bottom() + 4.0),
        Vec2::new(screen_w, enc_row_h),
    );
    let nav_rect = Rect::from_min_size(
        Pos2::new(screen_rect.right() + 6.0, inner.top()),
        Vec2::new(nav_w, inner.height()),
    );

    // 1) 7" TFT Screen
    let screen_painter = ui.painter_at(screen_rect);
    screen_painter.rect_filled(screen_rect, 4.0, Color32::from_rgb(11, 20, 35));
    screen_painter.rect_stroke(
        screen_rect,
        4.0,
        Stroke::new(2.0, Color32::from_rgb(4, 7, 12)),
        StrokeKind::Inside,
    );

    let scr_inner = screen_rect.shrink(5.0);
    ui.scope_builder(UiBuilder::new().max_rect(scr_inner), |ui| {
        ui.set_clip_rect(scr_inner);
        let iw = scr_inner.width();
        let ih = scr_inner.height();

        render_tft_status_bar(ui, console, tft, scenes, iw);
        render_tft_folder_tabs(ui, tft, iw);
        ui.add_space(2.0);

        let body_h = (ih - 62.0).max(80.0);
        egui::ScrollArea::vertical()
            .id_salt("tft_body_scroll")
            .min_scrolled_height(body_h)
            .max_height(body_h)
            .show(ui, |ui| {
                ui.set_max_width(iw - 4.0);
                match tft.page {
                    TftMainPage::Home => {
                        changed |= render_home_page(ui, console, meters, tft, iw - 6.0, body_h - 4.0);
                    }
                    TftMainPage::Meters => {
                        render_meters_page(ui, console, meters, tft, iw - 6.0);
                    }
                    TftMainPage::Routing => {
                        changed |= render_routing_page(ui, console, tft, iw - 6.0);
                    }
                    TftMainPage::Setup => {
                        changed |= render_setup_page(ui, console);
                    }
                    TftMainPage::Library => {
                        changed |= render_library_page(ui, console);
                    }
                    TftMainPage::Effects => {
                        changed |= crate::views::fx_rack::render_effects_page(
                            ui,
                            console,
                            meters,
                            &mut tft.active_fx_slot,
                            &mut tft.fx_home_view,
                            &mut tft.fx_browser_open,
                            &mut tft.fx_search_query,
                            &mut tft.fx_category_filter,
                            &mut tft.geq_selected_band,
                            &mut tft.fx_preset_idx,
                            iw - 6.0,
                        );
                    }
                    TftMainPage::MuteGrp => {
                        changed |= render_mute_grp_page(ui, console);
                    }
                    TftMainPage::Scenes => {
                        changed |= render_scenes_page(ui, console, tft, scenes);
                    }
                }
            });

        render_tft_encoder_legend(ui, console, tft, iw);
    });

    // 2) 6 Hardware Encoders directly below TFT (hard-partitioned into 6 exact columns)
    ui.scope_builder(UiBuilder::new().max_rect(enc_rect), |ui| {
        ui.set_clip_rect(enc_rect);
        changed |= render_tft_bottom_encoders(ui, console, tft, enc_rect);
    });

    // 3) 8 Hardware Display Navigation Buttons on the right
    ui.scope_builder(UiBuilder::new().max_rect(nav_rect), |ui| {
        ui.set_clip_rect(nav_rect);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(
                RichText::new("DISPLAY")
                    .size(8.5)
                    .color(Color32::from_rgb(150, 160, 175)),
            );
            let btn_h = ((nav_rect.height() - 32.0) / 8.0).clamp(18.0, 30.0);
            for (page, label) in TftMainPage::ALL {
                if led_button(
                    ui,
                    label,
                    tft.page == page,
                    LedColor::Amber,
                    Vec2::new(nav_w - 2.0, btn_h),
                    false,
                )
                .clicked()
                {
                    tft.page = page;
                }
            }
        });
    });

    changed
}

fn render_tft_status_bar(
    ui: &mut Ui,
    console: &ConsoleState,
    tft: &TftUiState,
    scenes: &[Scene],
    width: f32,
) {
    let (badge_txt, ch_name, badge_rgb, src_txt) = match console.selected {
        SelectedStrip::Input(i) => {
            let blk = console.routing.input_blocks[i / 8];
            let src = format!("{} #{}", blk.label(), (i % 8) + 1);
            (
                format!("Ch {:02}", i + 1),
                console.channels[i].scribble.name.clone(),
                console.channels[i].scribble.color.rgb(),
                src,
            )
        }
        SelectedStrip::Aux(i) => (
            format!("Aux {}", i + 1),
            console.aux_channels[i].scribble.name.clone(),
            console.aux_channels[i].scribble.color.rgb(),
            console.routing.aux_in_remap.label().to_string(),
        ),
        SelectedStrip::FxReturn(i) => (
            format!("FX{}R", i + 1),
            console.fx_returns[i].scribble.name.clone(),
            console.fx_returns[i].scribble.color.rgb(),
            "FX Rack".to_string(),
        ),
        SelectedStrip::MixBus(i) => (
            format!("Bus{:02}", i + 1),
            console.mix_buses[i].scribble.name.clone(),
            console.mix_buses[i].scribble.color.rgb(),
            "MixBus".to_string(),
        ),
        SelectedStrip::Matrix(i) => (
            format!("Mtx {}", i + 1),
            console.matrices[i].scribble.name.clone(),
            console.matrices[i].scribble.color.rgb(),
            "Matrix".to_string(),
        ),
        SelectedStrip::MainLr => (
            "LR".to_string(),
            "Main LR".to_string(),
            [225, 230, 238],
            "Stereo".to_string(),
        ),
        SelectedStrip::MainMc => (
            "M/C".to_string(),
            "Main M/C".to_string(),
            [225, 230, 238],
            "Mono".to_string(),
        ),
        SelectedStrip::Dca(i) => (
            format!("DCA {}", i + 1),
            console.dcas[i].scribble.name.clone(),
            console.dcas[i].scribble.color.rgb(),
            "DCA".to_string(),
        ),
    };

    let scene_label = tft
        .active_scene_idx
        .and_then(|idx| scenes.get(idx))
        .map(|s| format!("{:02}: {}", tft.active_scene_idx.unwrap() + 1, s.name))
        .unwrap_or_else(|| "00: Init".to_string());

    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 19.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 2.0, Color32::from_rgb(18, 32, 54));

    let badge_rect = Rect::from_min_size(rect.min + Vec2::new(2.0, 2.0), Vec2::new(42.0, 15.0));
    p.rect_filled(
        badge_rect,
        2.0,
        Color32::from_rgb(badge_rgb[0], badge_rgb[1], badge_rgb[2]),
    );
    p.text(
        badge_rect.center(),
        Align2::CENTER_CENTER,
        badge_txt,
        FontId::monospace(9.5),
        Color32::from_rgb(15, 18, 22),
    );

    p.text(
        Pos2::new(badge_rect.right() + 5.0, rect.center().y),
        Align2::LEFT_CENTER,
        format!("{ch_name} [{src_txt}]"),
        FontId::proportional(10.5),
        Color32::from_rgb(240, 245, 252),
    );

    let solo_txt = if console.any_solo_active() {
        "SOLO "
    } else {
        ""
    };
    p.text(
        Pos2::new(rect.right() - 4.0, rect.center().y),
        Align2::RIGHT_CENTER,
        format!("{solo_txt}48kHz | {scene_label}"),
        FontId::monospace(9.0),
        if console.any_solo_active() {
            Color32::from_rgb(245, 200, 55)
        } else {
            Color32::from_rgb(135, 170, 210)
        },
    );
}

fn render_tft_folder_tabs(ui: &mut Ui, tft: &mut TftUiState, width: f32) {
    ui.horizontal_wrapped(|ui| {
        ui.set_max_width(width);
        ui.spacing_mut().item_spacing.x = 2.0;
        match tft.page {
            TftMainPage::Home => {
                for (tab, label) in HomeSubTab::ALL {
                    draw_folder_tab(ui, label, tft.home_tab == tab, || tft.home_tab = tab);
                }
            }
            TftMainPage::Meters => {
                for (tab, label) in MetersSubTab::ALL {
                    draw_folder_tab(ui, label, tft.meters_tab == tab, || tft.meters_tab = tab);
                }
            }
            TftMainPage::Routing => {
                for (tab, label) in RoutingSubTab::ALL {
                    draw_folder_tab(ui, label, tft.routing_tab == tab, || tft.routing_tab = tab);
                }
            }
            TftMainPage::Effects => {
                draw_folder_tab(ui, "home", tft.fx_home_view, || {
                    tft.fx_home_view = true;
                });
                for i in 0..8 {
                    let active = !tft.fx_home_view && tft.active_fx_slot == i;
                    draw_folder_tab(ui, &format!("FX{}", i + 1), active, || {
                        tft.active_fx_slot = i;
                        tft.fx_home_view = false;
                        tft.fx_browser_open = false;
                    });
                }
            }
            _ => {
                let page_title = TftMainPage::ALL
                    .iter()
                    .find(|(p, _)| *p == tft.page)
                    .map(|(_, l)| *l)
                    .unwrap_or("");
                draw_folder_tab(ui, page_title, true, || {});
            }
        }
    });
}

fn draw_folder_tab(ui: &mut Ui, label: &str, active: bool, mut on_click: impl FnMut()) {
    let btn = egui::Button::new(RichText::new(label).size(9.5).color(if active {
        Color32::from_rgb(12, 18, 28)
    } else {
        Color32::from_rgb(195, 215, 238)
    }))
    .fill(if active {
        Color32::from_rgb(90, 185, 245)
    } else {
        Color32::from_rgb(24, 42, 68)
    })
    .corner_radius(egui::CornerRadius {
        nw: 4,
        ne: 4,
        sw: 0,
        se: 0,
    })
    .min_size(Vec2::new(34.0, 16.0));
    if ui.add(btn).clicked() {
        on_click();
    }
}

fn render_home_page(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    tft: &mut TftUiState,
    avail_w: f32,
    avail_h: f32,
) -> bool {
    let mut changed = false;
    match tft.home_tab {
        HomeSubTab::Home => {
            changed |= render_home_overview(ui, console, meters, tft, avail_w);
        }
        HomeSubTab::Eq => {
            changed |= render_eq_graph_with_rta(ui, console, meters, tft, avail_w, avail_h);
        }
        HomeSubTab::Config => {
            if let SelectedStrip::Input(idx) = console.selected {
                let ch = &mut console.channels[idx];
                ui.horizontal_wrapped(|ui| {
                    changed |= x32_dial(
                        ui,
                        "GAIN",
                        &mut ch.preamp.gain_db,
                        -12.0,
                        60.0,
                        0.0,
                        "dB",
                        Color32::from_rgb(245, 175, 45),
                        38.0,
                        false,
                        false,
                    )
                    .changed();
                    changed |= x32_dial(
                        ui,
                        "LOW CUT",
                        &mut ch.preamp.low_cut_freq,
                        20.0,
                        400.0,
                        80.0,
                        "Hz",
                        Color32::from_rgb(80, 185, 250),
                        38.0,
                        true,
                        false,
                    )
                    .changed();
                    changed |= x32_dial(
                        ui,
                        "DELAY",
                        &mut ch.preamp.delay_ms,
                        0.0,
                        500.0,
                        0.0,
                        "ms",
                        Color32::from_rgb(80, 215, 140),
                        38.0,
                        false,
                        false,
                    )
                    .changed();
                });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.selectable_label(ch.preamp.phantom_48v, "+48V").clicked() {
                        ch.preamp.phantom_48v = !ch.preamp.phantom_48v;
                        changed = true;
                    }
                    if ui.selectable_label(ch.preamp.phase_invert, "Ø Phase").clicked() {
                        ch.preamp.phase_invert = !ch.preamp.phase_invert;
                        changed = true;
                    }
                    if ui.selectable_label(ch.preamp.low_cut_on, "LC ON").clicked() {
                        ch.preamp.low_cut_on = !ch.preamp.low_cut_on;
                        changed = true;
                    }
                    if ui.selectable_label(ch.preamp.delay_on, "DLY ON").clicked() {
                        ch.preamp.delay_on = !ch.preamp.delay_on;
                        changed = true;
                    }
                });
                ui.add_space(2.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.selectable_label(ch.insert.on, "INSERT ON").clicked() {
                        ch.insert.on = !ch.insert.on;
                        changed = true;
                    }
                    ui.label(RichText::new("Slot:").size(9.5));
                    for slot_i in 4..8 {
                        if ui
                            .selectable_label(ch.insert.fx_slot == slot_i, format!("FX{}", slot_i + 1))
                            .clicked()
                        {
                            ch.insert.fx_slot = slot_i;
                            changed = true;
                        }
                    }
                });
            } else {
                ui.label("Wähle einen Input-Kanal (Ch 1-32) für Preamp / Config.");
            }
        }
        HomeSubTab::Gate => {
            changed |= render_gate_tab(ui, console, meters, avail_w);
        }
        HomeSubTab::Dyn => {
            changed |= render_dyn_tab(ui, console, meters, tft, avail_w);
        }
        HomeSubTab::Sends => {
            let bus_names: [String; 16] =
                std::array::from_fn(|b| console.mix_buses[b].scribble.name.clone());
            let bus_links: [bool; 16] =
                std::array::from_fn(|b| console.mix_buses[b].stereo_link);
            let sends_slice: Option<&mut [x32_core::BusSend; 16]> = match console.selected {
                SelectedStrip::Input(idx) => Some(&mut console.channels[idx].sends),
                SelectedStrip::Aux(idx) => Some(&mut console.aux_channels[idx].sends),
                SelectedStrip::FxReturn(idx) => Some(&mut console.fx_returns[idx].sends),
                _ => None,
            };
            if let Some(sends) = sends_slice {
                let col_w = ((avail_w - 28.0) / 8.0).max(46.0);
                for row in 0..2 {
                    let b_start = row * 8;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        for offset in 0..8 {
                            let b = b_start + offset;
                            let s = &mut sends[b];
                            let is_sub = s.tap == SendTapPoint::SubGroup;
                            let is_pair_follower = b % 2 == 1 && bus_links[b];
                            let accent = if b >= 12 {
                                Color32::from_rgb(205, 115, 225)
                            } else if is_sub {
                                Color32::from_rgb(100, 175, 245)
                            } else {
                                Color32::from_rgb(245, 175, 45)
                            };
                            egui::Frame::new()
                                .fill(Color32::from_rgb(16, 24, 38))
                                .stroke(Stroke::new(1.0, Color32::from_rgb(36, 48, 68)))
                                .corner_radius(3.0)
                                .inner_margin(2.0)
                                .show(ui, |ui| {
                                    ui.set_width(col_w);
                                    ui.vertical_centered(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        let short_name: String = bus_names[b].chars().take(5).collect();
                                        ui.label(
                                            RichText::new(format!("B{:02} {short_name}", b + 1))
                                                .monospace()
                                                .size(8.5)
                                                .color(accent),
                                        );
                                        if is_pair_follower {
                                            ui.add_space(18.0);
                                            ui.label(
                                                RichText::new(format!("LINK\n<-B{b:02}"))
                                                    .monospace()
                                                    .size(8.5)
                                                    .color(Color32::from_rgb(130, 145, 165)),
                                            );
                                            ui.add_space(18.0);
                                            return;
                                        }
                                        if ui
                                            .selectable_label(s.on, RichText::new("ON").size(8.5))
                                            .clicked()
                                        {
                                            s.on = !s.on;
                                            changed = true;
                                        }
                                        if is_sub {
                                            ui.add_space(10.0);
                                            ui.label(
                                                RichText::new("SUB\n0dB")
                                                    .monospace()
                                                    .size(9.0)
                                                    .color(Color32::from_rgb(100, 175, 245)),
                                            );
                                            ui.add_space(10.0);
                                        } else {
                                            changed |= x32_mini_fader(
                                                ui,
                                                &mut s.level,
                                                0.0,
                                                accent,
                                                20.0,
                                                42.0,
                                            )
                                            .changed();
                                            let db = fader_to_db(s.level);
                                            let db_txt = if db.is_finite() {
                                                format!("{db:+.1}")
                                            } else {
                                                "-inf".to_string()
                                            };
                                            ui.label(
                                                RichText::new(db_txt)
                                                    .monospace()
                                                    .size(8.0)
                                                    .color(Color32::from_rgb(205, 215, 228)),
                                            );
                                        }
                                        if b % 2 == 0 && bus_links[b] {
                                            changed |= x32_compact_bar(
                                                ui,
                                                "",
                                                &mut s.pan,
                                                -1.0,
                                                1.0,
                                                0.0,
                                                "Pan",
                                                Color32::from_rgb(80, 185, 250),
                                                false,
                                                (col_w - 4.0).max(40.0),
                                            )
                                            .changed();
                                        }
                                        ComboBox::from_id_salt(("tft_tap", b))
                                            .width((col_w - 4.0).max(42.0))
                                            .selected_text(RichText::new(s.tap.label()).size(8.0))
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
                                });
                        }
                    });
                    if row == 0 {
                        ui.add_space(3.0);
                    }
                }
            } else {
                ui.label("Wähle einen Input-, Aux- oder FX-Return-Kanal für die Bus-Sends.");
            }
        }
        HomeSubTab::Main => {
            if let SelectedStrip::Input(idx) = console.selected {
                let ch = &mut console.channels[idx];
                ui.horizontal_wrapped(|ui| {
                    ui.vertical(|ui| {
                        if ui.selectable_label(ch.main_st, "Stereo Main LR").clicked() {
                            ch.main_st = !ch.main_st;
                            changed = true;
                        }
                        changed |= x32_dial(
                            ui,
                            "PAN",
                            &mut ch.pan,
                            -1.0,
                            1.0,
                            0.0,
                            "Pan",
                            Color32::from_rgb(80, 185, 250),
                            42.0,
                            false,
                            true,
                        )
                        .changed();
                    });
                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        if ui.selectable_label(ch.main_mono, "Mono / Center").clicked() {
                            ch.main_mono = !ch.main_mono;
                            changed = true;
                        }
                        changed |= x32_dial(
                            ui,
                            "M/C LVL",
                            &mut ch.mono_level,
                            0.0,
                            1.0,
                            0.75,
                            "dB_fader",
                            Color32::from_rgb(80, 215, 140),
                            42.0,
                            false,
                            false,
                        )
                        .changed();
                    });
                });
            }
        }
    }
    changed
}

fn render_gate_tab(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let SelectedStrip::Input(idx) = console.selected else {
        ui.label("Gate ist auf Input-Kanälen (Ch 1-32) verfügbar.");
        return false;
    };
    let in_db = meters.ch_pre_db[idx];
    let gr_db = meters.ch_gate_gr_db[idx];
    let out_db = (in_db - gr_db).max(-120.0);
    let gate = &mut console.channels[idx].gate;

    let graph_sz = (avail_w * 0.25).clamp(90.0, 125.0);
    ui.horizontal_top(|ui| {
        draw_gate_curve(ui, gate, in_db, gr_db, graph_sz);
        ui.vertical(|ui| {
            ui.label(RichText::new("IN").size(8.0));
            level_meter_vertical(ui, in_db, 8.0, graph_sz - 24.0);
        });
        ui.vertical(|ui| {
            ui.label(RichText::new("GR").size(8.0).color(Color32::from_rgb(245, 165, 45)));
            draw_vertical_gr_bar(ui, gr_db, 8.0, graph_sz - 24.0, 40.0);
        });
        ui.vertical(|ui| {
            ui.label(RichText::new("OUT").size(8.0));
            level_meter_vertical(ui, out_db, 8.0, graph_sz - 24.0);
        });

        ui.vertical(|ui| {
            changed |= render_recessed_block(ui, "GATE / EXPANDER", |ui| {
                let mut inner_changed = false;
                ui.horizontal_wrapped(|ui| {
                    if ui.selectable_label(gate.on, "GATE").clicked() {
                        gate.on = !gate.on;
                        inner_changed = true;
                    }
                    for mode in GateMode::ALL {
                        if ui.selectable_label(gate.mode == mode, mode.label()).clicked() {
                            gate.mode = mode;
                            inner_changed = true;
                        }
                    }
                    ComboBox::from_id_salt(("gate_preset", idx))
                        .width(96.0)
                        .selected_text("Preset ▾")
                        .show_ui(ui, |ui| {
                            for (p_idx, name) in GATE_PRESETS.iter().enumerate() {
                                if ui.selectable_label(false, *name).clicked() {
                                    apply_gate_preset(gate, p_idx);
                                    inner_changed = true;
                                }
                            }
                        });
                    if ui
                        .small_button("↺")
                        .on_hover_text("Gate auf Standardwerte (Init) zurücksetzen")
                        .clicked()
                    {
                        *gate = GateConfig::default();
                        inner_changed = true;
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    inner_changed |= x32_dial(
                        ui,
                        "THRESH",
                        &mut gate.threshold_db,
                        -80.0,
                        0.0,
                        -50.0,
                        "dB",
                        Color32::from_rgb(245, 175, 45),
                        32.0,
                        false,
                        false,
                    )
                    .changed();
                    inner_changed |= x32_dial(
                        ui,
                        "RANGE",
                        &mut gate.range_db,
                        3.0,
                        60.0,
                        40.0,
                        "dB",
                        Color32::from_rgb(80, 185, 250),
                        32.0,
                        false,
                        false,
                    )
                    .changed();
                    inner_changed |= x32_dial(
                        ui,
                        "ATTACK",
                        &mut gate.attack_ms,
                        0.0,
                        120.0,
                        2.0,
                        "ms",
                        Color32::from_rgb(80, 215, 140),
                        32.0,
                        false,
                        false,
                    )
                    .changed();
                    inner_changed |= x32_dial(
                        ui,
                        "HOLD",
                        &mut gate.hold_ms,
                        0.02,
                        2000.0,
                        50.0,
                        "ms",
                        Color32::from_rgb(245, 175, 45),
                        32.0,
                        true,
                        false,
                    )
                    .changed();
                    inner_changed |= x32_dial(
                        ui,
                        "RELEASE",
                        &mut gate.release_ms,
                        5.0,
                        4000.0,
                        150.0,
                        "ms",
                        Color32::from_rgb(80, 185, 250),
                        32.0,
                        true,
                        false,
                    )
                    .changed();
                });
                inner_changed
            });
            ui.add_space(3.0);
            changed |= render_recessed_block(ui, "KEY / SIDECHAIN FILTER", |ui| {
                let mut inner_changed = false;
                ui.horizontal_wrapped(|ui| {
                    inner_changed |= x32_dial(
                        ui,
                        "KEY FLT",
                        &mut gate.filter_freq,
                        20.0,
                        20000.0,
                        1000.0,
                        "Hz",
                        Color32::from_rgb(200, 210, 224),
                        28.0,
                        true,
                        false,
                    )
                    .changed();
                    ui.vertical(|ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Source:").size(9.5));
                            ComboBox::from_id_salt(("gate_key", idx))
                                .width(68.0)
                                .selected_text(gate.key_source.label())
                                .show_ui(ui, |ui| {
                                    for src in KeySource::all_options() {
                                        if ui
                                            .selectable_value(&mut gate.key_source, src, src.label())
                                            .changed()
                                        {
                                            inner_changed = true;
                                        }
                                    }
                                });
                            if ui.selectable_label(gate.filter_on, "FLT ON").clicked() {
                                gate.filter_on = !gate.filter_on;
                                inner_changed = true;
                            }
                            ComboBox::from_id_salt(("gate_flt", idx))
                                .width(52.0)
                                .selected_text(gate.filter_type.label())
                                .show_ui(ui, |ui| {
                                    for ft in KeyFilterType::ALL {
                                        if ui
                                            .selectable_value(&mut gate.filter_type, ft, ft.label())
                                            .changed()
                                        {
                                            inner_changed = true;
                                        }
                                    }
                                });
                            if ui.selectable_label(gate.key_solo, "SOLO").clicked() {
                                gate.key_solo = !gate.key_solo;
                                inner_changed = true;
                            }
                        });
                    });
                });
                inner_changed
            });
        });
    });
    changed
}

fn render_dyn_tab(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    _tft: &mut TftUiState,
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let (in_db, gr_db, show_pre_post) = match console.selected {
        SelectedStrip::Input(i) => (meters.ch_pre_db[i], meters.ch_comp_gr_db[i], true),
        SelectedStrip::MixBus(i) => (meters.bus_db[i], meters.bus_comp_gr_db[i], false),
        SelectedStrip::Matrix(i) => (meters.matrix_db[i], 0.0, false),
        SelectedStrip::MainLr => (
            meters.main_lr_db[0].max(meters.main_lr_db[1]),
            meters.main_comp_gr_db,
            false,
        ),
        SelectedStrip::MainMc => (meters.main_mc_db, 0.0, false),
        _ => {
            ui.label("Kompressor ist auf Input-Kanälen, Mix-Bussen, Matrizen & Main verfügbar.");
            return false;
        }
    };

    let Some(dyn_cfg) = get_dynamics_mut(console) else {
        return false;
    };
    let out_db = (in_db - gr_db + dyn_cfg.makeup_db + dyn_cfg.auto_gain_db()).max(-120.0);
    let graph_sz = (avail_w * 0.24).clamp(88.0, 122.0);

    ui.horizontal_top(|ui| {
        draw_comp_curve(ui, dyn_cfg, in_db, gr_db, graph_sz);
        ui.vertical(|ui| {
            ui.label(RichText::new("IN").size(8.0));
            level_meter_vertical(ui, in_db, 8.0, graph_sz - 24.0);
        });
        ui.vertical(|ui| {
            ui.label(RichText::new("GR").size(8.0).color(Color32::from_rgb(245, 165, 45)));
            draw_vertical_gr_bar(ui, gr_db, 8.0, graph_sz - 24.0, 24.0);
        });
        ui.vertical(|ui| {
            ui.label(RichText::new("OUT").size(8.0));
            level_meter_vertical(ui, out_db, 8.0, graph_sz - 24.0);
        });

        ui.vertical(|ui| {
            changed |= render_recessed_block(ui, "DYNAMICS (COMPRESSOR / EXPANDER)", |ui| {
                let mut inner_changed = false;
                ui.horizontal_wrapped(|ui| {
                    inner_changed |= ui.checkbox(&mut dyn_cfg.on, "DYN").changed();
                    if ui.selectable_label(dyn_cfg.mode == DynMode::Comp, "COMP").clicked() {
                        dyn_cfg.mode = DynMode::Comp;
                        inner_changed = true;
                    }
                    if ui.selectable_label(dyn_cfg.mode == DynMode::Exp, "EXP").clicked() {
                        dyn_cfg.mode = DynMode::Exp;
                        inner_changed = true;
                    }
                    if ui.selectable_label(dyn_cfg.det_mode == DetMode::Peak, "PEAK").clicked() {
                        dyn_cfg.det_mode = DetMode::Peak;
                        inner_changed = true;
                    }
                    if ui.selectable_label(dyn_cfg.det_mode == DetMode::Rms, "RMS").clicked() {
                        dyn_cfg.det_mode = DetMode::Rms;
                        inner_changed = true;
                    }
                    if ui.selectable_label(dyn_cfg.env_mode == EnvMode::Lin, "LIN").clicked() {
                        dyn_cfg.env_mode = EnvMode::Lin;
                        inner_changed = true;
                    }
                    if ui.selectable_label(dyn_cfg.env_mode == EnvMode::Log, "LOG").clicked() {
                        dyn_cfg.env_mode = EnvMode::Log;
                        inner_changed = true;
                    }
                    if show_pre_post {
                        if ui
                            .selectable_label(
                                dyn_cfg.post_eq,
                                if dyn_cfg.post_eq { "POST EQ" } else { "PRE EQ" },
                            )
                            .clicked()
                        {
                            dyn_cfg.post_eq = !dyn_cfg.post_eq;
                            inner_changed = true;
                        }
                    }
                    inner_changed |= ui.checkbox(&mut dyn_cfg.auto_gain, "AUTO GAIN").changed();
                    ComboBox::from_id_salt("dyn_preset")
                        .width(96.0)
                        .selected_text("Preset ▾")
                        .show_ui(ui, |ui| {
                            for (p_idx, name) in DYN_PRESETS.iter().enumerate() {
                                if ui.selectable_label(false, *name).clicked() {
                                    apply_dyn_preset(dyn_cfg, p_idx);
                                    inner_changed = true;
                                }
                            }
                        });
                    if ui
                        .small_button("↺")
                        .on_hover_text("Dynamics auf Standardwerte (Init) zurücksetzen")
                        .clicked()
                    {
                        *dyn_cfg = DynamicsConfig::default();
                        inner_changed = true;
                    }
                });

                ui.horizontal_wrapped(|ui| {
                    inner_changed |= x32_dial(
                        ui,
                        "THRESH",
                        &mut dyn_cfg.threshold_db,
                        -60.0,
                        0.0,
                        -18.0,
                        "dB",
                        Color32::from_rgb(245, 175, 45),
                        29.0,
                        false,
                        false,
                    )
                    .changed();
                    inner_changed |= x32_dial(
                        ui,
                        "RATIO",
                        &mut dyn_cfg.ratio,
                        1.1,
                        100.0,
                        3.0,
                        ":1",
                        Color32::from_rgb(80, 185, 250),
                        29.0,
                        true,
                        false,
                    )
                    .changed();
                    inner_changed |= x32_dial(
                        ui,
                        "KNEE",
                        &mut dyn_cfg.knee,
                        0.0,
                        5.0,
                        2.0,
                        "",
                        Color32::from_rgb(80, 215, 140),
                        29.0,
                        false,
                        false,
                    )
                    .on_hover_text(format!(
                        "Soft-Knee Breite: {:.0} dB (X32 Skala 0 = Hard .. 5 = 40 dB)",
                        dyn_cfg.knee_width_db()
                    ))
                    .changed();
                    inner_changed |= x32_dial(
                        ui,
                        "GAIN",
                        &mut dyn_cfg.makeup_db,
                        0.0,
                        24.0,
                        0.0,
                        "dB",
                        Color32::from_rgb(245, 175, 45),
                        29.0,
                        false,
                        false,
                    )
                    .changed();
                    inner_changed |= x32_dial(
                        ui,
                        "MIX",
                        &mut dyn_cfg.mix_pct,
                        0.0,
                        100.0,
                        100.0,
                        "%",
                        Color32::from_rgb(205, 115, 225),
                        29.0,
                        false,
                        false,
                    )
                    .changed();
                    inner_changed |= x32_dial(
                        ui,
                        "ATTACK",
                        &mut dyn_cfg.attack_ms,
                        0.0,
                        120.0,
                        10.0,
                        "ms",
                        Color32::from_rgb(80, 215, 140),
                        29.0,
                        false,
                        false,
                    )
                    .changed();
                    inner_changed |= x32_dial(
                        ui,
                        "HOLD",
                        &mut dyn_cfg.hold_ms,
                        0.02,
                        2000.0,
                        10.0,
                        "ms",
                        Color32::from_rgb(245, 175, 45),
                        29.0,
                        true,
                        false,
                    )
                    .changed();
                    inner_changed |= x32_dial(
                        ui,
                        "RELEASE",
                        &mut dyn_cfg.release_ms,
                        5.0,
                        4000.0,
                        120.0,
                        "ms",
                        Color32::from_rgb(80, 185, 250),
                        29.0,
                        true,
                        false,
                    )
                    .changed();
                });
                inner_changed
            });
            ui.add_space(3.0);
            changed |= render_recessed_block(ui, "KEY / SIDECHAIN FILTER", |ui| {
                let mut inner_changed = false;
                ui.horizontal_wrapped(|ui| {
                    inner_changed |= x32_dial(
                        ui,
                        "KEY FLT",
                        &mut dyn_cfg.filter_freq,
                        20.0,
                        20000.0,
                        1000.0,
                        "Hz",
                        Color32::from_rgb(200, 210, 224),
                        28.0,
                        true,
                        false,
                    )
                    .changed();
                    ui.vertical(|ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Source:").size(9.5));
                            ComboBox::from_id_salt("dyn_key_src")
                                .width(66.0)
                                .selected_text(dyn_cfg.key_source.label())
                                .show_ui(ui, |ui| {
                                    for src in KeySource::all_options() {
                                        if ui
                                            .selectable_value(
                                                &mut dyn_cfg.key_source,
                                                src,
                                                src.label(),
                                            )
                                            .changed()
                                        {
                                            inner_changed = true;
                                        }
                                    }
                                });
                            if ui.selectable_label(dyn_cfg.filter_on, "FLT ON").clicked() {
                                dyn_cfg.filter_on = !dyn_cfg.filter_on;
                                inner_changed = true;
                            }
                            ComboBox::from_id_salt("dyn_flt_type")
                                .width(50.0)
                                .selected_text(dyn_cfg.filter_type.label())
                                .show_ui(ui, |ui| {
                                    for ft in KeyFilterType::ALL {
                                        if ui
                                            .selectable_value(
                                                &mut dyn_cfg.filter_type,
                                                ft,
                                                ft.label(),
                                            )
                                            .changed()
                                        {
                                            inner_changed = true;
                                        }
                                    }
                                });
                            if ui.selectable_label(dyn_cfg.key_solo, "SOLO").clicked() {
                                dyn_cfg.key_solo = !dyn_cfg.key_solo;
                                inner_changed = true;
                            }
                            ui.label(
                                RichText::new(format!("Knee: {:.0}dB", dyn_cfg.knee_width_db()))
                                    .size(9.0)
                                    .color(Color32::from_rgb(130, 215, 160)),
                            );
                        });
                    });
                });
                inner_changed
            });
        });
    });

    changed
}

fn draw_vertical_gr_bar(ui: &mut Ui, gr_db: f32, width: f32, height: f32, max_db: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let p = ui.painter();
    p.rect_filled(rect, 2.0, Color32::from_rgb(14, 16, 20));
    let norm = (gr_db / max_db).clamp(0.0, 1.0);
    let fill_h = norm * rect.height();
    let bar = Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.top() + fill_h));
    p.rect_filled(bar, 1.0, Color32::from_rgb(245, 145, 35));
}

/// Authentic X32 Firmware 4.x HOME overview screen with 6 visual mini-blocks.
fn render_home_overview(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    tft: &mut TftUiState,
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let SelectedStrip::Input(idx) = console.selected else {
        ui.label("Kanal-Übersicht für Input-Kanäle (Ch 1-32). Wechsle oben auf DYN / EQ für Bus & Main.");
        return false;
    };

    let tile_w = ((avail_w - 22.0) / 6.0).max(46.0);
    let tile_h = 76.0;
    let ch = &console.channels[idx];

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        if draw_overview_tile(ui, "config", tile_w, tile_h, |p, r| {
            p.text(
                Pos2::new(r.center().x, r.top() + 25.0),
                Align2::CENTER_CENTER,
                format!("{:+.1}dB", ch.preamp.gain_db),
                FontId::monospace(10.0),
                Color32::from_rgb(245, 190, 55),
            );
            p.text(
                Pos2::new(r.center().x, r.top() + 42.0),
                Align2::CENTER_CENTER,
                if ch.preamp.phantom_48v { "+48V" } else { "48V-" },
                FontId::monospace(9.0),
                if ch.preamp.phantom_48v {
                    Color32::from_rgb(245, 85, 85)
                } else {
                    Color32::GRAY
                },
            );
            p.text(
                Pos2::new(r.center().x, r.top() + 58.0),
                Align2::CENTER_CENTER,
                if ch.preamp.low_cut_on {
                    format!("LC{:.0}", ch.preamp.low_cut_freq)
                } else {
                    "LC-".to_string()
                },
                FontId::monospace(9.0),
                Color32::from_rgb(100, 195, 250),
            );
        }) {
            tft.home_tab = HomeSubTab::Config;
        }

        if draw_overview_tile(ui, "gate", tile_w, tile_h, |p, r| {
            let plot = r.shrink2(Vec2::new(5.0, 14.0)).translate(Vec2::new(0.0, 6.0));
            let col = if ch.gate.on {
                Color32::from_rgb(80, 225, 130)
            } else {
                Color32::GRAY
            };
            let th_norm = ((ch.gate.threshold_db + 80.0) / 80.0).clamp(0.1, 0.9);
            let p0 = Pos2::new(plot.left(), plot.bottom());
            let p1 = Pos2::new(
                plot.left() + th_norm * plot.width(),
                plot.bottom() - th_norm * 0.35 * plot.height(),
            );
            let p2 = Pos2::new(
                plot.left() + th_norm * plot.width(),
                plot.bottom() - th_norm * plot.height(),
            );
            let p3 = Pos2::new(plot.right(), plot.top());
            p.add(egui::Shape::line(vec![p0, p1, p2, p3], Stroke::new(1.5, col)));
        }) {
            tft.home_tab = HomeSubTab::Gate;
        }

        if draw_overview_tile(ui, "dyn", tile_w, tile_h, |p, r| {
            let plot = r.shrink2(Vec2::new(5.0, 14.0)).translate(Vec2::new(0.0, 6.0));
            let col = if ch.dynamics.on {
                Color32::from_rgb(245, 185, 55)
            } else {
                Color32::GRAY
            };
            let th_norm = ((ch.dynamics.threshold_db + 60.0) / 60.0).clamp(0.15, 0.85);
            let p0 = Pos2::new(plot.left(), plot.bottom());
            let p1 = Pos2::new(
                plot.left() + th_norm * plot.width(),
                plot.bottom() - th_norm * plot.height(),
            );
            let slope = 1.0 / ch.dynamics.ratio.max(1.0);
            let p2 = Pos2::new(
                plot.right(),
                p1.y - (1.0 - th_norm) * plot.height() * slope,
            );
            p.add(egui::Shape::line(vec![p0, p1, p2], Stroke::new(1.5, col)));
        }) {
            tft.home_tab = HomeSubTab::Dyn;
        }

        if draw_overview_tile(ui, "eq", tile_w, tile_h, |p, r| {
            let plot = r.shrink2(Vec2::new(4.0, 14.0)).translate(Vec2::new(0.0, 6.0));
            p.line_segment(
                [Pos2::new(plot.left(), plot.center().y), Pos2::new(plot.right(), plot.center().y)],
                Stroke::new(1.0, Color32::from_rgb(40, 60, 85)),
            );
            let mut pts = Vec::with_capacity(24);
            for i in 0..24 {
                let t = i as f32 / 23.0;
                let f = 20.0 * (1000.0_f32).powf(t);
                let mut db = 0.0_f32;
                if ch.eq.on {
                    for b in &ch.eq.bands {
                        db += Biquad::magnitude_db_at(b, f, SAMPLE_RATE);
                    }
                }
                let y = plot.center().y - (db.clamp(-15.0, 15.0) / 15.0) * (plot.height() * 0.45);
                pts.push(Pos2::new(plot.left() + t * plot.width(), y));
            }
            let col = if ch.eq.on {
                Color32::from_rgb(80, 195, 250)
            } else {
                Color32::GRAY
            };
            p.add(egui::Shape::line(pts, Stroke::new(1.5, col)));
        }) {
            tft.home_tab = HomeSubTab::Eq;
        }

        if draw_overview_tile(ui, "sends", tile_w, tile_h, |p, r| {
            let plot = r.shrink2(Vec2::new(4.0, 14.0)).translate(Vec2::new(0.0, 6.0));
            let bw = plot.width() / 16.0;
            for b in 0..16 {
                let lv = if ch.sends[b].on { ch.sends[b].level } else { 0.0 };
                let bh = lv * plot.height();
                let bar = Rect::from_min_max(
                    Pos2::new(plot.left() + b as f32 * bw + 0.5, plot.bottom() - bh),
                    Pos2::new(plot.left() + (b + 1) as f32 * bw - 0.5, plot.bottom()),
                );
                p.rect_filled(bar, 0.5, Color32::from_rgb(245, 175, 45));
            }
        }) {
            tft.home_tab = HomeSubTab::Sends;
        }

        if draw_overview_tile(ui, "main", tile_w, tile_h, |p, r| {
            let db = fader_to_db(ch.fader);
            p.text(
                Pos2::new(r.center().x, r.top() + 26.0),
                Align2::CENTER_CENTER,
                if db.is_finite() {
                    format!("{db:+.1}")
                } else {
                    "-inf".to_string()
                },
                FontId::monospace(10.0),
                Color32::WHITE,
            );
            p.text(
                Pos2::new(r.center().x, r.top() + 43.0),
                Align2::CENTER_CENTER,
                format!("P{:+.0}%", ch.pan * 100.0),
                FontId::monospace(8.5),
                Color32::from_rgb(130, 200, 250),
            );
            p.text(
                Pos2::new(r.center().x, r.top() + 58.0),
                Align2::CENTER_CENTER,
                format!("{:.0}dB", meters.ch_pre_db[idx]),
                FontId::monospace(8.5),
                Color32::from_rgb(80, 220, 130),
            );
        }) {
            tft.home_tab = HomeSubTab::Main;
        }
    });

    ui.add_space(4.0);
    let ch = &mut console.channels[idx];
    ui.horizontal_wrapped(|ui| {
        ui.label("Name:");
        if ui
            .add(egui::TextEdit::singleline(&mut ch.scribble.name).desired_width(76.0))
            .changed()
        {
            changed = true;
        }
        for col in ScribbleColor::ALL {
            let [r, g, b] = col.rgb();
            let active = ch.scribble.color == col;
            let btn = egui::Button::new(" ")
                .fill(Color32::from_rgb(r, g, b))
                .stroke(if active {
                    Stroke::new(1.5, Color32::WHITE)
                } else {
                    Stroke::NONE
                })
                .min_size(Vec2::new(13.0, 13.0));
            if ui.add(btn).clicked() {
                ch.scribble.color = col;
                changed = true;
            }
        }
        changed |= ui.checkbox(&mut ch.scribble.inverted, "Inv").changed();
    });
    ui.horizontal_wrapped(|ui| {
        ui.label("DCA:");
        for d in 0..8 {
            let on = (ch.dca_mask & (1 << d)) != 0;
            if ui.selectable_label(on, format!("{}", d + 1)).clicked() {
                ch.dca_mask ^= 1 << d;
                changed = true;
            }
        }
        ui.separator();
        ui.label("MG:");
        for m in 0..6 {
            let on = (ch.mute_group_mask & (1 << m)) != 0;
            if ui.selectable_label(on, format!("{}", m + 1)).clicked() {
                ch.mute_group_mask ^= 1 << m;
                changed = true;
            }
        }
    });

    changed
}

fn draw_overview_tile(
    ui: &mut Ui,
    title: &str,
    w: f32,
    h: f32,
    draw_body: impl FnOnce(&egui::Painter, Rect),
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        p.rect_filled(rect, 3.0, Color32::from_rgb(16, 28, 48));
        p.rect_stroke(
            rect,
            3.0,
            Stroke::new(
                1.0,
                if resp.hovered() {
                    Color32::from_rgb(95, 185, 245)
                } else {
                    Color32::from_rgb(42, 65, 98)
                },
            ),
            StrokeKind::Inside,
        );
        let hdr = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 14.0));
        p.rect_filled(hdr, 2.0, Color32::from_rgb(28, 48, 78));
        p.text(
            hdr.center(),
            Align2::CENTER_CENTER,
            title,
            FontId::monospace(9.0),
            Color32::from_rgb(210, 225, 245),
        );
        draw_body(p, rect);
    }
    resp.clicked()
}

fn draw_gate_curve(ui: &mut Ui, gate: &x32_core::GateConfig, in_db: f32, gr_db: f32, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(size, size), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 3.0, Color32::from_rgb(8, 15, 26));
    p.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0, Color32::from_rgb(42, 66, 98)),
        StrokeKind::Inside,
    );

    let db_to_p = |in_v: f32, out_v: f32| -> Pos2 {
        let nx = ((in_v + 80.0) / 80.0).clamp(0.0, 1.0);
        let ny = ((out_v + 80.0) / 80.0).clamp(0.0, 1.0);
        Pos2::new(
            rect.left() + 6.0 + nx * (rect.width() - 12.0),
            rect.bottom() - 6.0 - ny * (rect.height() - 12.0),
        )
    };

    p.line_segment(
        [db_to_p(-80.0, -80.0), db_to_p(0.0, 0.0)],
        Stroke::new(1.0, Color32::from_rgb(40, 58, 82)),
    );

    let thx = db_to_p(gate.threshold_db, 0.0).x;
    p.line_segment(
        [Pos2::new(thx, rect.top() + 4.0), Pos2::new(thx, rect.bottom() - 4.0)],
        Stroke::new(1.0, Color32::from_rgb(90, 140, 190)),
    );

    let mut pts = Vec::with_capacity(121);
    for i in 0..=120 {
        let x_db = -80.0 + (i as f32 / 120.0) * 80.0;
        let att_db = match gate.mode {
            GateMode::Gate => {
                if x_db < gate.threshold_db {
                    gate.range_db
                } else {
                    0.0
                }
            }
            GateMode::Exp2 | GateMode::Exp3 | GateMode::Exp4 => {
                if x_db < gate.threshold_db {
                    let ratio = match gate.mode {
                        GateMode::Exp2 => 2.0,
                        GateMode::Exp3 => 3.0,
                        _ => 4.0,
                    };
                    ((gate.threshold_db - x_db) * (ratio - 1.0)).min(gate.range_db)
                } else {
                    0.0
                }
            }
            GateMode::Ducker => {
                if x_db > gate.threshold_db {
                    gate.range_db
                } else {
                    0.0
                }
            }
        };
        pts.push(db_to_p(x_db, (x_db - att_db).clamp(-80.0, 0.0)));
    }
    let col = if gate.on {
        Color32::from_rgb(80, 225, 130)
    } else {
        Color32::GRAY
    };
    p.add(egui::Shape::line(pts, Stroke::new(2.0, col)));

    let dot_pos = db_to_p(in_db.clamp(-80.0, 0.0), (in_db - gr_db).clamp(-80.0, 0.0));
    p.circle_filled(dot_pos, 3.5, Color32::from_rgb(245, 195, 55));
}

fn draw_comp_curve(
    ui: &mut Ui,
    dyn_cfg: &DynamicsConfig,
    in_db: f32,
    gr_db: f32,
    size: f32,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(size, size), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 3.0, Color32::from_rgb(8, 15, 26));
    p.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0, Color32::from_rgb(42, 66, 98)),
        StrokeKind::Inside,
    );

    let db_to_p = |in_v: f32, out_v: f32| -> Pos2 {
        let nx = ((in_v + 60.0) / 60.0).clamp(0.0, 1.0);
        let ny = ((out_v + 60.0) / 60.0).clamp(0.0, 1.0);
        Pos2::new(
            rect.left() + 6.0 + nx * (rect.width() - 12.0),
            rect.bottom() - 6.0 - ny * (rect.height() - 12.0),
        )
    };

    // Grid lines every 15 dB
    for db in [-45.0, -30.0, -15.0] {
        let p_x = db_to_p(db, 0.0).x;
        let p_y = db_to_p(0.0, db).y;
        p.line_segment(
            [Pos2::new(p_x, rect.top() + 4.0), Pos2::new(p_x, rect.bottom() - 4.0)],
            Stroke::new(0.8, Color32::from_rgb(20, 34, 54)),
        );
        p.line_segment(
            [Pos2::new(rect.left() + 4.0, p_y), Pos2::new(rect.right() - 4.0, p_y)],
            Stroke::new(0.8, Color32::from_rgb(20, 34, 54)),
        );
    }

    p.line_segment(
        [db_to_p(-60.0, -60.0), db_to_p(0.0, 0.0)],
        Stroke::new(1.0, Color32::from_rgb(46, 68, 96)),
    );

    let knee_w = dyn_cfg.knee_width_db();
    if knee_w > 0.5 && dyn_cfg.on {
        let k_lo_x = db_to_p((dyn_cfg.threshold_db - knee_w * 0.5).clamp(-60.0, 0.0), 0.0).x;
        let k_hi_x = db_to_p((dyn_cfg.threshold_db + knee_w * 0.5).clamp(-60.0, 0.0), 0.0).x;
        if k_hi_x > k_lo_x {
            let knee_rect = Rect::from_min_max(
                Pos2::new(k_lo_x, rect.top() + 4.0),
                Pos2::new(k_hi_x, rect.bottom() - 4.0),
            );
            p.rect_filled(knee_rect, 0.0, Color32::from_rgba_unmultiplied(245, 185, 55, 22));
        }
    }
    let thx = db_to_p(dyn_cfg.threshold_db.clamp(-60.0, 0.0), 0.0).x;
    p.line_segment(
        [Pos2::new(thx, rect.top() + 4.0), Pos2::new(thx, rect.bottom() - 4.0)],
        Stroke::new(1.0, Color32::from_rgb(90, 140, 190)),
    );

    let mut pts = Vec::with_capacity(121);
    for i in 0..=120 {
        let x_db = -60.0 + (i as f32 / 120.0) * 60.0;
        let out_db = dyn_cfg.transfer_out_db(x_db);
        pts.push(db_to_p(x_db, out_db.clamp(-60.0, 0.0)));
    }
    let col = if dyn_cfg.on {
        Color32::from_rgb(245, 185, 55)
    } else {
        Color32::GRAY
    };
    p.add(egui::Shape::line(pts, Stroke::new(2.0, col)));

    let dot_pos = db_to_p(
        in_db.clamp(-60.0, 0.0),
        (in_db - gr_db + dyn_cfg.makeup_db + dyn_cfg.auto_gain_db()).clamp(-60.0, 0.0),
    );
    p.circle_filled(dot_pos, 3.5, Color32::from_rgb(80, 225, 130));
}

const EQ_BAND_COLORS: [Color32; 6] = [
    Color32::from_rgb(75, 185, 252),  // B1: Sky Blue
    Color32::from_rgb(75, 220, 140),  // B2: Emerald
    Color32::from_rgb(248, 182, 48),  // B3: Amber
    Color32::from_rgb(245, 110, 125), // B4: Coral
    Color32::from_rgb(185, 130, 250), // B5: Violet
    Color32::from_rgb(80, 225, 220),  // B6: Teal
];

fn render_eq_graph_with_rta(
    ui: &mut Ui,
    console: &mut ConsoleState,
    meters: &MeterSnapshot,
    tft: &mut TftUiState,
    avail_w: f32,
    avail_h: f32,
) -> bool {
    let mut changed = false;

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

    let plot_w = avail_w.max(200.0);
    let plot_h = (avail_h - 24.0).clamp(90.0, 195.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(plot_w, plot_h), Sense::click_and_drag());
    let painter = ui.painter_at(rect);

    painter.rect_filled(rect, 4.0, Color32::from_rgb(7, 13, 22));
    painter.rect_stroke(
        rect,
        4.0,
        Stroke::new(1.0, Color32::from_rgb(42, 68, 102)),
        StrokeKind::Inside,
    );

    let pad_l = 22.0;
    let pad_r = 10.0;
    let pad_t = 8.0;
    let pad_b = 14.0;
    let freq_to_x = |f: f32| -> f32 {
        let norm = (f.clamp(20.0, 20_000.0).log10() - 20.0_f32.log10())
            / (20_000.0_f32.log10() - 20.0_f32.log10());
        rect.left() + pad_l + norm * (rect.width() - pad_l - pad_r).max(40.0)
    };
    let x_to_freq = |x: f32| -> f32 {
        let norm = ((x - rect.left() - pad_l) / (rect.width() - pad_l - pad_r).max(40.0))
            .clamp(0.0, 1.0);
        let log_f = 20.0_f32.log10() + norm * (20_000.0_f32.log10() - 20.0_f32.log10());
        10.0_f32.powf(log_f)
    };
    let db_to_y = |db: f32| -> f32 {
        let norm = (db.clamp(-18.0, 18.0) + 18.0) / 36.0;
        rect.bottom() - pad_b - norm * (rect.height() - pad_t - pad_b).max(30.0)
    };
    let y_to_db = |y: f32| -> f32 {
        let norm = 1.0
            - ((y - rect.top() - pad_t) / (rect.height() - pad_t - pad_b).max(30.0))
                .clamp(0.0, 1.0);
        (norm * 36.0 - 18.0).clamp(-15.0, 15.0)
    };

    // High-resolution logarithmic frequency grid + labels
    for (f, lbl) in [
        (50.0, "50"),
        (100.0, "100"),
        (200.0, "200"),
        (500.0, "500"),
        (1000.0, "1k"),
        (2000.0, "2k"),
        (5000.0, "5k"),
        (10000.0, "10k"),
    ] {
        let x = freq_to_x(f);
        painter.line_segment(
            [Pos2::new(x, rect.top() + pad_t), Pos2::new(x, rect.bottom() - pad_b)],
            Stroke::new(0.8, Color32::from_rgb(20, 34, 54)),
        );
        painter.text(
            Pos2::new(x, rect.bottom() - 6.0),
            Align2::CENTER_CENTER,
            lbl,
            FontId::monospace(7.5),
            Color32::from_rgb(100, 128, 162),
        );
    }
    for db in [-12.0, -6.0, 0.0, 6.0, 12.0] {
        let y = db_to_y(db);
        let col = if db == 0.0 {
            Color32::from_rgb(62, 92, 130)
        } else {
            Color32::from_rgb(20, 34, 54)
        };
        painter.line_segment(
            [Pos2::new(rect.left() + pad_l, y), Pos2::new(rect.right() - pad_r, y)],
            Stroke::new(if db == 0.0 { 1.1 } else { 0.8 }, col),
        );
        if db == 12.0 || db == 0.0 || db == -12.0 {
            painter.text(
                Pos2::new(rect.left() + 10.0, y),
                Align2::CENTER_CENTER,
                format!("{db:+.0}"),
                FontId::monospace(7.5),
                Color32::from_rgb(105, 132, 165),
            );
        }
    }

    // Optional live 31-band RTA spectrum (0 = Aus, 1 = Balken, 2 = Spektrum-Kurve)
    let plot_bot = rect.bottom() - pad_b;
    let plot_h_inner = (plot_bot - (rect.top() + pad_t)).max(20.0);
    if tft.eq_rta_mode == 1 {
        let bar_w = ((rect.width() - pad_l - pad_r) / 31.0).max(2.0);
        for (i, &freq) in ISO_31_BANDS_HZ.iter().enumerate() {
            let x = freq_to_x(freq);
            let rta_db = meters.rta_bins_db[i];
            let norm = ((rta_db + 75.0) / 75.0).clamp(0.0, 1.0);
            let bar_h = norm * plot_h_inner;
            if bar_h > 1.0 {
                let bar_rect = Rect::from_min_max(
                    Pos2::new(x - bar_w * 0.42, plot_bot - bar_h),
                    Pos2::new(x + bar_w * 0.42, plot_bot),
                );
                painter.rect_filled(
                    bar_rect,
                    1.0,
                    Color32::from_rgba_unmultiplied(45, 200, 225, 62),
                );
            }
        }
    } else if tft.eq_rta_mode == 2 {
        let mut spec_pts = Vec::with_capacity(61);
        for k in 0..=60 {
            let u = k as f32 / 60.0 * 30.0;
            let i0 = (u.floor() as usize).min(30);
            let i1 = (i0 + 1).min(30);
            let frac = u - i0 as f32;
            let f_interp = ISO_31_BANDS_HZ[i0] * (1.0 - frac) + ISO_31_BANDS_HZ[i1] * frac;
            let db_interp = meters.rta_bins_db[i0] * (1.0 - frac) + meters.rta_bins_db[i1] * frac;
            let norm = ((db_interp + 75.0) / 75.0).clamp(0.0, 1.0);
            let x = freq_to_x(f_interp);
            let y = plot_bot - norm * plot_h_inner;
            spec_pts.push(Pos2::new(x, y));
            if k > 0 && norm > 0.02 {
                let prev = spec_pts[k - 1];
                painter.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(prev.x, y.min(prev.y)),
                        Pos2::new(x, plot_bot),
                    ),
                    0.0,
                    Color32::from_rgba_unmultiplied(40, 210, 235, 36),
                );
            }
        }
        painter.add(egui::Shape::line(
            spec_pts,
            Stroke::new(1.5, Color32::from_rgb(65, 220, 245)),
        ));
    }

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

    // High-resolution 240-point curve + color-coded per-band response fill & traces
    const STEPS: usize = 240;
    let zero_y = db_to_y(0.0);
    let mut sum_pts = Vec::with_capacity(STEPS);
    let mut band_pts: Vec<Vec<Pos2>> = (0..bands.len()).map(|_| Vec::with_capacity(STEPS)).collect();
    let mut lc_pts = Vec::with_capacity(STEPS);

    for i in 0..STEPS {
        let t = i as f32 / (STEPS - 1) as f32;
        let f = 20.0 * (1000.0_f32).powf(t);
        let x = freq_to_x(f);
        let mut total_db = 0.0_f32;

        if let Some(lc_f) = lc_opt {
            let lc_band = EqBand {
                mode: EqMode::LCut,
                freq: lc_f,
                gain_db: 0.0,
                q: 0.707,
            };
            let lc_db = Biquad::magnitude_db_at(&lc_band, f, SAMPLE_RATE);
            total_db += lc_db;
            lc_pts.push(Pos2::new(x, db_to_y(lc_db)));
        }

        if eq_on {
            for (b_idx, b) in bands.iter().enumerate() {
                let b_db = Biquad::magnitude_db_at(b, f, SAMPLE_RATE);
                total_db += b_db;
                let by = db_to_y(b_db);
                band_pts[b_idx].push(Pos2::new(x, by));
                if b_db.abs() > 0.15 {
                    let bc = EQ_BAND_COLORS[b_idx % EQ_BAND_COLORS.len()];
                    let alpha = if b_idx == tft.active_eq_band { 46 } else { 22 };
                    let (y0, y1) = if by < zero_y { (by, zero_y) } else { (zero_y, by) };
                    let dx = (rect.width() - pad_l - pad_r) / STEPS as f32 + 0.6;
                    painter.rect_filled(
                        Rect::from_min_max(Pos2::new(x - dx * 0.5, y0), Pos2::new(x + dx * 0.5, y1)),
                        0.0,
                        Color32::from_rgba_unmultiplied(bc.r(), bc.g(), bc.b(), alpha),
                    );
                }
            }
        }
        sum_pts.push(Pos2::new(x, db_to_y(total_db)));
    }

    if lc_opt.is_some() {
        painter.add(egui::Shape::line(
            lc_pts,
            Stroke::new(1.3, Color32::from_rgba_unmultiplied(120, 210, 245, 175)),
        ));
    }
    if eq_on {
        for (b_idx, pts) in band_pts.into_iter().enumerate() {
            let bc = EQ_BAND_COLORS[b_idx % EQ_BAND_COLORS.len()];
            let is_sel = b_idx == tft.active_eq_band;
            let a = if is_sel { 215 } else { 115 };
            painter.add(egui::Shape::line(
                pts,
                Stroke::new(
                    if is_sel { 1.4 } else { 1.0 },
                    Color32::from_rgba_unmultiplied(bc.r(), bc.g(), bc.b(), a),
                ),
            ));
        }
    }

    let curve_col = if eq_on {
        Color32::from_rgb(252, 232, 138)
    } else {
        Color32::from_rgb(110, 125, 145)
    };
    painter.add(egui::Shape::line(sum_pts, Stroke::new(2.3, curve_col)));

    for (idx, b) in bands.iter().enumerate() {
        let p = Pos2::new(freq_to_x(b.freq), db_to_y(b.gain_db));
        let is_sel = idx == tft.active_eq_band;
        let col = EQ_BAND_COLORS[idx % EQ_BAND_COLORS.len()];
        if is_sel {
            painter.circle_stroke(
                p,
                8.5,
                Stroke::new(1.5, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 180)),
            );
        }
        painter.circle_filled(p, if is_sel { 6.5 } else { 5.0 }, col);
        painter.text(
            p,
            Align2::CENTER_CENTER,
            format!("{}", idx + 1),
            FontId::monospace(8.5),
            Color32::BLACK,
        );
    }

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

    ui.horizontal_wrapped(|ui| {
        let mut on_val = eq_on;
        if ui.checkbox(&mut on_val, "EQ ON").changed() {
            set_eq_on(console, on_val);
            changed = true;
        }
        for i in 0..band_count {
            let bc = EQ_BAND_COLORS[i % EQ_BAND_COLORS.len()];
            let txt = RichText::new(format!("B{}", i + 1)).color(if tft.active_eq_band == i {
                Color32::BLACK
            } else {
                bc
            });
            if ui.selectable_label(tft.active_eq_band == i, txt).clicked() {
                tft.active_eq_band = i;
            }
        }
        let rta_lbl = match tft.eq_rta_mode {
            0 => "RTA: Aus",
            1 => "RTA: Balken",
            _ => "RTA: Spektrum",
        };
        if ui
            .button(RichText::new(rta_lbl).size(9.5).color(Color32::from_rgb(100, 225, 245)))
            .on_hover_text("Live-Spektrumanalysator umschalten: Aus / Balken / Echtzeit-Kurve")
            .clicked()
        {
            tft.eq_rta_mode = (tft.eq_rta_mode + 1) % 3;
        }
        ComboBox::from_id_salt("eq_preset")
            .width(96.0)
            .selected_text("Preset ▾")
            .show_ui(ui, |ui| {
                for (p_idx, name) in EQ_PRESETS.iter().enumerate() {
                    if ui.selectable_label(false, *name).clicked() {
                        apply_eq_preset(console, p_idx);
                        changed = true;
                    }
                }
            });
        if let Some(b) = get_eq_band_mut(console, tft.active_eq_band) {
            ui.label(
                RichText::new(format!(
                    "{} | {:.0}Hz | {:+.1}dB | Q {:.1}",
                    b.mode.label(),
                    b.freq,
                    b.gain_db,
                    b.q
                ))
                .size(10.0)
                .color(EQ_BAND_COLORS[tft.active_eq_band % EQ_BAND_COLORS.len()]),
            );
        }
    });

    changed
}

fn render_meters_page(
    ui: &mut Ui,
    _console: &ConsoleState,
    meters: &MeterSnapshot,
    tft: &TftUiState,
    avail_w: f32,
) {
    match tft.meters_tab {
        MetersSubTab::Channel => {
            ui.label(RichText::new("Input Channels 1 - 16").size(10.0));
            ui.horizontal(|ui| {
                let mw = ((avail_w - 50.0) / 16.0).clamp(7.0, 14.0);
                for i in 0..16 {
                    ui.vertical(|ui| {
                        level_meter_vertical(ui, meters.ch_post_db[i], mw, 80.0);
                        ui.label(RichText::new(format!("{:02}", i + 1)).size(8.0));
                    });
                }
            });
        }
        MetersSubTab::MixBus => {
            ui.label(RichText::new("Mix Bus 1 - 16 & Matrix 1 - 6").size(10.0));
            ui.horizontal_wrapped(|ui| {
                for b in 0..16 {
                    ui.vertical(|ui| {
                        level_meter_vertical(ui, meters.bus_db[b], 10.0, 76.0);
                        ui.label(RichText::new(format!("B{}", b + 1)).size(8.0));
                    });
                }
                ui.separator();
                for m in 0..6 {
                    ui.vertical(|ui| {
                        level_meter_vertical(ui, meters.matrix_db[m], 10.0, 76.0);
                        ui.label(RichText::new(format!("M{}", m + 1)).size(8.0));
                    });
                }
            });
        }
        MetersSubTab::AuxFx => {
            ui.label(RichText::new("Aux 1-8 & FX Returns 1-4").size(10.0));
            ui.horizontal_wrapped(|ui| {
                for a in 0..8 {
                    ui.vertical(|ui| {
                        level_meter_vertical(ui, meters.aux_db[a], 11.0, 76.0);
                        ui.label(RichText::new(format!("A{}", a + 1)).size(8.0));
                    });
                }
                ui.separator();
                for f in 0..4 {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            level_meter_vertical(ui, meters.fx_rtn_db[f][0], 9.0, 76.0);
                            level_meter_vertical(ui, meters.fx_rtn_db[f][1], 9.0, 76.0);
                        });
                        ui.label(RichText::new(format!("FX{}", f + 1)).size(8.0));
                    });
                }
            });
        }
        MetersSubTab::InOut => {
            ui.label(RichText::new("Main LR, PA & Stage Wedges 1 - 4").size(10.0));
            ui.horizontal_wrapped(|ui| {
                for (lbl, db) in [
                    ("MainL", meters.main_lr_db[0]),
                    ("MainR", meters.main_lr_db[1]),
                    ("PA L", meters.main_pa_db[0]),
                    ("PA R", meters.main_pa_db[1]),
                    ("Wdg1", meters.wedge_db[0]),
                    ("Wdg2", meters.wedge_db[1]),
                    ("Wdg3", meters.wedge_db[2]),
                    ("Wdg4", meters.wedge_db[3]),
                ] {
                    ui.vertical(|ui| {
                        level_meter_vertical(ui, db, 12.0, 76.0);
                        ui.label(RichText::new(lbl).size(8.0));
                    });
                }
            });
        }
        MetersSubTab::Rta => {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 118.0), Sense::hover());
            let p = ui.painter_at(rect);
            p.rect_filled(rect, 3.0, Color32::from_rgb(8, 15, 26));
            let bw = (rect.width() - 10.0) / 31.0;
            for i in 0..31 {
                let norm = ((meters.rta_bins_db[i] + 75.0) / 75.0).clamp(0.0, 1.0);
                let bh = norm * (rect.height() - 10.0);
                let bar = Rect::from_min_max(
                    Pos2::new(rect.left() + 5.0 + i as f32 * bw + 1.0, rect.bottom() - 5.0 - bh),
                    Pos2::new(rect.left() + 5.0 + (i + 1) as f32 * bw - 1.0, rect.bottom() - 5.0),
                );
                let col = if norm > 0.82 {
                    Color32::from_rgb(240, 75, 65)
                } else {
                    Color32::from_rgb(55, 205, 230)
                };
                p.rect_filled(bar, 1.0, col);
            }
        }
    }
}

fn render_routing_page(
    ui: &mut Ui,
    console: &mut ConsoleState,
    tft: &TftUiState,
    avail_w: f32,
) -> bool {
    let mut changed = false;

    match tft.routing_tab {
        RoutingSubTab::Home => {
            let col_w = ((avail_w - 20.0) / 5.0).max(58.0);
            ui.horizontal(|ui| {
                for title in ["In 1-8", "In 9-16", "In 17-24", "In 25-32", "Aux Remap"] {
                    ui.allocate_ui(Vec2::new(col_w, 15.0), |ui| {
                        ui.label(
                            RichText::new(title)
                                .strong()
                                .size(9.0)
                                .color(Color32::from_rgb(130, 195, 250)),
                        );
                    });
                }
            });
            ui.horizontal_top(|ui| {
                for blk in 0..4 {
                    ui.vertical(|ui| {
                        ui.set_width(col_w);
                        for src in InputBlockSource::ALL {
                            let active = console.routing.input_blocks[blk] == src;
                            if matrix_cell(ui, src.label(), active, col_w - 3.0) {
                                console.routing.input_blocks[blk] = src;
                                changed = true;
                            }
                        }
                    });
                }
                ui.vertical(|ui| {
                    ui.set_width(col_w);
                    for remap in AuxInRemap::ALL {
                        let active = console.routing.aux_in_remap == remap;
                        if matrix_cell(ui, remap.label(), active, col_w - 3.0) {
                            console.routing.aux_in_remap = remap;
                            changed = true;
                        }
                    }
                });
            });
        }
        RoutingSubTab::Out1_16 => {
            changed |= render_output_assignment_table(
                ui,
                "out16",
                &mut console.routing.outputs,
                |i| {
                    if i < 8 {
                        format!("Out {:02}*", i + 1)
                    } else {
                        format!("Out {:02}", i + 1)
                    }
                },
            );
        }
        RoutingSubTab::AuxOut => {
            changed |= render_output_assignment_table(
                ui,
                "auxout",
                &mut console.routing.aux_outputs,
                |i| format!("Aux {}", i + 1),
            );
        }
        RoutingSubTab::P16Out => {
            changed |= render_output_assignment_table(
                ui,
                "p16out",
                &mut console.routing.p16_outputs,
                |i| format!("P16 {:02}", i + 1),
            );
        }
        RoutingSubTab::CardOut => {
            changed |= render_output_block_matrix(
                ui,
                &mut console.routing.card_out_blocks,
                &["Card 1-8", "Card 9-16", "Card 17-24", "Card 25-32"],
                avail_w,
            );
        }
        RoutingSubTab::Aes50A => {
            changed |= render_output_block_matrix(
                ui,
                &mut console.routing.aes50a_out_blocks,
                &["A 1-8", "A 9-16", "A 17-24", "A 25-32", "A 33-40", "A 41-48"],
                avail_w,
            );
        }
        RoutingSubTab::Aes50B => {
            changed |= render_output_block_matrix(
                ui,
                &mut console.routing.aes50b_out_blocks,
                &["B 1-8", "B 9-16", "B 17-24", "B 25-32", "B 33-40", "B 41-48"],
                avail_w,
            );
        }
        RoutingSubTab::XlrOut => {
            let col_w = ((avail_w - 14.0) / 2.0).max(100.0);
            ui.horizontal_top(|ui| {
                for (blk, title) in [(0usize, "XLR Out 1-4"), (1usize, "XLR Out 5-8")] {
                    ui.vertical(|ui| {
                        ui.set_width(col_w);
                        ui.label(RichText::new(title).strong().size(10.0));
                        for src in XlrOutBlockSource::ALL {
                            let active = console.routing.xlr_out_blocks[blk] == src;
                            if matrix_cell(ui, src.label(), active, col_w - 4.0) {
                                console.routing.xlr_out_blocks[blk] = src;
                                changed = true;
                            }
                        }
                    });
                }
            });
        }
    }
    changed
}

fn matrix_cell(ui: &mut Ui, label: &str, active: bool, width: f32) -> bool {
    let btn = egui::Button::new(RichText::new(label).size(9.0).color(if active {
        Color32::from_rgb(12, 16, 22)
    } else {
        Color32::from_rgb(195, 210, 230)
    }))
    .fill(if active {
        Color32::from_rgb(245, 180, 45)
    } else {
        Color32::from_rgb(20, 34, 56)
    })
    .min_size(Vec2::new(width, 17.0));
    ui.add(btn).clicked()
}

fn render_output_block_matrix(
    ui: &mut Ui,
    blocks: &mut [OutputBlockSource],
    titles: &[&str],
    avail_w: f32,
) -> bool {
    let mut changed = false;
    let cols = titles.len().max(1);
    let col_w = ((avail_w - (cols as f32 * 4.0)) / cols as f32).max(52.0);
    ui.horizontal(|ui| {
        for title in titles {
            ui.allocate_ui(Vec2::new(col_w, 15.0), |ui| {
                ui.label(
                    RichText::new(*title)
                        .strong()
                        .size(9.0)
                        .color(Color32::from_rgb(130, 195, 250)),
                );
            });
        }
    });
    ui.horizontal_top(|ui| {
        for blk in 0..cols {
            ui.vertical(|ui| {
                ui.set_width(col_w);
                for src in OutputBlockSource::ALL {
                    let active = blocks[blk] == src;
                    if matrix_cell(ui, src.label(), active, col_w - 3.0) {
                        blocks[blk] = src;
                        changed = true;
                    }
                }
            });
        }
    });
    changed
}

fn render_output_assignment_table(
    ui: &mut Ui,
    id_prefix: &str,
    outputs: &mut [OutputAssignment],
    row_label: impl Fn(usize) -> String,
) -> bool {
    let mut changed = false;
    let common = OutputSource::common_sources();
    for (o, out) in outputs.iter_mut().enumerate() {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(row_label(o)).monospace().size(9.5));
            ComboBox::from_id_salt((id_prefix, "src", o))
                .width(96.0)
                .selected_text(out.source.label())
                .show_ui(ui, |ui| {
                    for &src in &common {
                        if ui.selectable_value(&mut out.source, src, src.label()).changed() {
                            changed = true;
                        }
                    }
                });
            ComboBox::from_id_salt((id_prefix, "tap", o))
                .width(68.0)
                .selected_text(out.tap.label())
                .show_ui(ui, |ui| {
                    for tap in OutputTap::ALL {
                        if ui.selectable_value(&mut out.tap, tap, tap.label()).changed() {
                            changed = true;
                        }
                    }
                });
            changed |= ui.checkbox(&mut out.phase_invert, "Ø").changed();
            changed |= ui.checkbox(&mut out.delay_on, "Dly").changed();
            if out.delay_on {
                changed |= ui
                    .add(egui::DragValue::new(&mut out.delay_ms).range(0.0..=500.0).suffix("ms"))
                    .changed();
            }
        });
    }
    changed
}

fn render_setup_page(ui: &mut Ui, console: &mut ConsoleState) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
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
            .checkbox(&mut console.monitor.exclusive_solo, "Excl Solo")
            .changed();
        changed |= ui.checkbox(&mut console.monitor.mono_on, "Mono").changed();
        changed |= ui.checkbox(&mut console.monitor.dim_on, "Dim").changed();
    });
    ui.separator();
    ui.label(RichText::new("Interner Test-Oszillator").strong());
    ui.horizontal_wrapped(|ui| {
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
    ui.horizontal_wrapped(|ui| {
        changed |= x32_dial(
            ui,
            "OSC FREQ",
            &mut console.monitor.osc_freq_hz,
            20.0,
            16000.0,
            1000.0,
            "Hz",
            Color32::from_rgb(80, 185, 250),
            36.0,
            true,
            false,
        )
        .changed();
        changed |= x32_dial(
            ui,
            "OSC LVL",
            &mut console.monitor.osc_level_db,
            -60.0,
            -6.0,
            -20.0,
            "dB",
            Color32::from_rgb(245, 175, 45),
            36.0,
            false,
            false,
        )
        .changed();
    });
    ui.separator();
    ui.label(
        RichText::new("Mix Bus Paar-Konfiguration (Global Tap & Stereo-Link)")
            .strong()
            .color(Color32::from_rgb(130, 195, 250)),
    );
    for pair in 0..8 {
        let b0 = pair * 2;
        let b1 = b0 + 1;
        let cur_tap = console.channels[0].sends[b0].tap;
        let linked = console.mix_buses[b0].stereo_link;
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!("Bus {:02}/{:02}:", b0 + 1, b1 + 1))
                    .monospace()
                    .size(9.5),
            );
            for tap in [
                SendTapPoint::InLc,
                SendTapPoint::PreEq,
                SendTapPoint::PostEq,
                SendTapPoint::PreFader,
                SendTapPoint::PostFader,
                SendTapPoint::SubGroup,
            ] {
                if ui
                    .selectable_label(cur_tap == tap, RichText::new(tap.label()).size(9.0))
                    .clicked()
                {
                    console.set_bus_pair_tap(pair, tap);
                    changed = true;
                }
            }
            if ui
                .selectable_label(linked, RichText::new("LINK").size(9.0))
                .on_hover_text("Bus-Paar als Stereo-Bus verlinken")
                .clicked()
            {
                console.set_bus_pair_link(pair, !linked);
                changed = true;
            }
        });
    }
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

fn render_mute_grp_page(ui: &mut Ui, console: &mut ConsoleState) -> bool {
    let mut changed = false;
    ui.label("Mute-Gruppen 1 - 6 umschalten:");
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        for m in 0..6 {
            let active = console.mute_groups[m].active;
            if led_button(
                ui,
                &format!("MUTE GRP {}", m + 1),
                active,
                LedColor::Red,
                Vec2::new(78.0, 32.0),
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
    ui.horizontal_wrapped(|ui| {
        ui.label("Szene:");
        ui.add(egui::TextEdit::singleline(&mut tft.scene_name_buf).desired_width(130.0));
        if ui.button("Speichern").clicked() {
            scenes.push(Scene {
                name: tft.scene_name_buf.clone(),
                notes: String::new(),
                state: Box::new(console.clone()),
            });
            tft.active_scene_idx = Some(scenes.len() - 1);
        }
    });
    ui.separator();
    let mut recall_idx = None;
    for (idx, sc) in scenes.iter().enumerate() {
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{:02}: {}", idx + 1, sc.name)).strong());
            if ui.button("Recall").clicked() {
                recall_idx = Some(idx);
            }
        });
    }
    if let Some(i) = recall_idx {
        *console = (*scenes[i].state).clone();
        tft.active_scene_idx = Some(i);
        changed = true;
    }
    changed
}

fn current_encoder_labels(console: &ConsoleState, tft: &TftUiState) -> [String; 6] {
    if tft.page == TftMainPage::Home {
        match tft.home_tab {
            HomeSubTab::Config => {
                if let SelectedStrip::Input(i) = console.selected {
                    let p = &console.channels[i].preamp;
                    return [
                        format!("Gain {:+.1}", p.gain_db),
                        format!("LC {:.0}Hz", p.low_cut_freq),
                        format!("Dly {:.0}ms", p.delay_ms),
                        if p.phase_invert { "Ø INV".into() } else { "Ø NORM".into() },
                        if p.phantom_48v { "+48V ON".into() } else { "+48V OFF".into() },
                        format!("Ins FX{}", console.channels[i].insert.fx_slot + 1),
                    ];
                }
            }
            HomeSubTab::Gate => {
                if let SelectedStrip::Input(i) = console.selected {
                    let g = &console.channels[i].gate;
                    return [
                        format!("Mode {}", g.mode.label()),
                        format!("Src {}", g.key_source.label()),
                        if g.filter_on { "Flt ON".into() } else { "Flt OFF".into() },
                        if g.key_solo { "SOLO".into() } else { "Solo-".into() },
                        "Init Reset".into(),
                        if g.on { "GATE ON".into() } else { "GATE OFF".into() },
                    ];
                }
            }
            HomeSubTab::Dyn => {
                if let Some(d) = get_dynamics_ref(console) {
                    return [
                        if d.mode == DynMode::Comp { "COMP".into() } else { "EXP".into() },
                        if d.det_mode == DetMode::Peak { "PEAK".into() } else { "RMS".into() },
                        d.env_mode.label().to_string(),
                        if d.post_eq { "POST EQ".into() } else { "PRE EQ".into() },
                        if d.auto_gain { "AUTO ON".into() } else { "AUTO OFF".into() },
                        if d.on { "DYN ON".into() } else { "DYN OFF".into() },
                    ];
                }
            }
            HomeSubTab::Eq => {
                if let Some(b) = get_eq_band_ref(console, tft.active_eq_band) {
                    return [
                        format!("Band {}", tft.active_eq_band + 1),
                        format!("{}", b.mode.label()),
                        format!("{:.0} Hz", b.freq),
                        format!("{:+.1} dB", b.gain_db),
                        format!("Q {:.1}", b.q),
                        if get_eq_on(console) { "EQ ON".into() } else { "EQ OFF".into() },
                    ];
                }
            }
            HomeSubTab::Sends => {
                let base = tft.sends_encoder_bank * 4;
                if let SelectedStrip::Input(i) = console.selected {
                    let s = &console.channels[i].sends;
                    return [
                        format!("B{}: {:.0}%", base + 1, s[base].level * 100.0),
                        format!("B{}: {:.0}%", base + 2, s[base + 1].level * 100.0),
                        format!("B{}: {:.0}%", base + 3, s[base + 2].level * 100.0),
                        format!("B{}: {:.0}%", base + 4, s[base + 3].level * 100.0),
                        format!("Bank {}-{}", base + 1, base + 4),
                        s[base].tap.label().to_string(),
                    ];
                }
            }
            HomeSubTab::Main => {
                if let SelectedStrip::Input(i) = console.selected {
                    let ch = &console.channels[i];
                    return [
                        format!("Pan {:+.0}%", ch.pan * 100.0),
                        format!("Fdr {:.0}%", ch.fader * 100.0),
                        format!("M/C {:.0}%", ch.mono_level * 100.0),
                        if ch.main_st { "LR ON".into() } else { "LR OFF".into() },
                        if ch.main_mono { "MC ON".into() } else { "MC OFF".into() },
                        if ch.solo { "SOLO".into() } else { "Solo-".into() },
                    ];
                }
            }
            HomeSubTab::Home => {}
        }
    } else if tft.page == TftMainPage::Effects {
        return crate::views::fx_rack::fx_encoder_labels(
            console,
            tft.active_fx_slot,
            &tft.fx_preset_idx,
            tft.fx_home_view,
        );
    }

    let m_db = fader_to_db(console.main_bus.lr_fader);
    [
        format!("Mon {:.0}%", console.monitor.monitor_level * 100.0),
        if m_db.is_finite() {
            format!("Main {m_db:+.1}")
        } else {
            "Main -inf".into()
        },
        if console.sends_on_fader {
            format!("SoF B{}", console.active_bus_for_sends + 1)
        } else {
            "SoF OFF".into()
        },
        if console.monitor.dim_on { "DIM ON".into() } else { "DIM OFF".into() },
        if console.monitor.mono_on { "MONO".into() } else { "STEREO".into() },
        if console.monitor.osc_on { "OSC ON".into() } else { "OSC OFF".into() },
    ]
}

fn render_tft_encoder_legend(
    ui: &mut Ui,
    console: &ConsoleState,
    tft: &TftUiState,
    width: f32,
) {
    let labels = current_encoder_labels(console, tft);
    let cell_w = ((width - 10.0) / 6.0).max(30.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 16.0), Sense::hover());
    let p = ui.painter();
    for (i, txt) in labels.iter().enumerate() {
        let cell = Rect::from_min_size(
            Pos2::new(rect.left() + i as f32 * (cell_w + 2.0), rect.top()),
            Vec2::new(cell_w, 15.0),
        );
        p.rect_filled(cell, 2.0, Color32::from_rgb(20, 40, 70));
        p.text(
            cell.center(),
            Align2::CENTER_CENTER,
            txt,
            FontId::monospace(8.0),
            Color32::from_rgb(175, 215, 250),
        );
    }
}

/// 6 Hardware Encoders placed inside 6 exact non-overflowing columns within `enc_rect`.
fn render_tft_bottom_encoders(
    ui: &mut Ui,
    console: &mut ConsoleState,
    tft: &mut TftUiState,
    enc_rect: Rect,
) -> bool {
    let mut changed = false;
    let col_w = enc_rect.width() / 6.0;
    let knob_size = (col_w - 14.0).clamp(24.0, 34.0);

    let col_rect = |idx: usize| -> Rect {
        Rect::from_min_size(
            Pos2::new(enc_rect.left() + idx as f32 * col_w, enc_rect.top()),
            Vec2::new(col_w, enc_rect.height()),
        )
    };

    let btn_sz = Vec2::new((col_w - 6.0).clamp(32.0, 62.0), 26.0);

    if tft.page == TftMainPage::Home {
        match tft.home_tab {
            HomeSubTab::Eq => {
                let band_count = match console.selected {
                    SelectedStrip::MixBus(_)
                    | SelectedStrip::Matrix(_)
                    | SelectedStrip::MainLr
                    | SelectedStrip::MainMc => 6,
                    SelectedStrip::Dca(_) => 0,
                    _ => 4,
                };
                if band_count > 0 {
                    let band_labels: &[&str] = if band_count == 6 {
                        &["Band 1", "Band 2", "Band 3", "Band 4", "Band 5", "Band 6"]
                    } else {
                        &["Band 1", "Band 2", "Band 3", "Band 4"]
                    };
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
                        ui.vertical_centered(|ui| {
                            discrete_knob(
                                ui,
                                "tft_eq_band",
                                "Band",
                                &mut tft.active_eq_band,
                                band_labels,
                                Color32::from_rgb(210, 215, 225),
                                knob_size,
                            );
                        });
                    });
                    let band_idx = tft.active_eq_band.min(band_count - 1);
                    if let Some(b) = get_eq_band_mut(console, band_idx) {
                        let mode_labels = ["LCut", "LShv", "PEQ", "VEQ", "HShv", "HCut"];
                        let mut mode_idx = EqMode::ALL
                            .iter()
                            .position(|&m| m == b.mode)
                            .unwrap_or(2);
                        ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                            ui.vertical_centered(|ui| {
                                if discrete_knob(
                                    ui,
                                    "tft_eq_mode",
                                    "Mode",
                                    &mut mode_idx,
                                    &mode_labels,
                                    Color32::from_rgb(245, 175, 45),
                                    knob_size,
                                )
                                .changed()
                                {
                                    b.mode = EqMode::ALL[mode_idx.min(5)];
                                    changed = true;
                                }
                            });
                        });
                        ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                            ui.vertical_centered(|ui| {
                                changed |= rotary_knob(
                                    ui, "Freq", &mut b.freq, 20.0, 20000.0, 1000.0, "Hz",
                                    Color32::from_rgb(80, 185, 250), knob_size,
                                ).changed();
                            });
                        });
                        ui.scope_builder(UiBuilder::new().max_rect(col_rect(3)), |ui| {
                            ui.vertical_centered(|ui| {
                                changed |= rotary_knob(
                                    ui, "Gain", &mut b.gain_db, -15.0, 15.0, 0.0, "dB",
                                    Color32::from_rgb(245, 175, 45), knob_size,
                                ).changed();
                            });
                        });
                        ui.scope_builder(UiBuilder::new().max_rect(col_rect(4)), |ui| {
                            ui.vertical_centered(|ui| {
                                changed |= rotary_knob(
                                    ui, "Q", &mut b.q, 0.3, 10.0, 1.5, "",
                                    Color32::from_rgb(80, 215, 140), knob_size,
                                ).changed();
                            });
                        });
                    }
                    let eq_on = get_eq_on(console);
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(5)), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(10.0);
                            if led_button(
                                ui,
                                if eq_on { "EQ ON" } else { "EQ OFF" },
                                eq_on,
                                LedColor::Green,
                                btn_sz,
                                false,
                            )
                            .clicked()
                            {
                                set_eq_on(console, !eq_on);
                                changed = true;
                            }
                        });
                    });
                    return changed;
                }
            }
            HomeSubTab::Dyn => {
                if let Some(d) = get_dynamics_mut(console) {
                    let mut mode_i = if d.mode == DynMode::Comp { 0 } else { 1 };
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
                        ui.vertical_centered(|ui| {
                            if discrete_knob(ui, "dyn_m", "Mode", &mut mode_i, &["COMP", "EXP"], Color32::from_rgb(245, 175, 45), knob_size).changed() {
                                d.mode = if mode_i == 0 { DynMode::Comp } else { DynMode::Exp };
                                changed = true;
                            }
                        });
                    });
                    let mut det_i = if d.det_mode == DetMode::Peak { 0 } else { 1 };
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                        ui.vertical_centered(|ui| {
                            if discrete_knob(ui, "dyn_d", "Det", &mut det_i, &["PEAK", "RMS"], Color32::from_rgb(80, 185, 250), knob_size).changed() {
                                d.det_mode = if det_i == 0 { DetMode::Peak } else { DetMode::Rms };
                                changed = true;
                            }
                        });
                    });
                    let mut env_i = if d.env_mode == EnvMode::Lin { 0 } else { 1 };
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                        ui.vertical_centered(|ui| {
                            if discrete_knob(ui, "dyn_e", "Env", &mut env_i, &["LIN", "LOG"], Color32::from_rgb(80, 215, 140), knob_size).changed() {
                                d.env_mode = if env_i == 0 { EnvMode::Lin } else { EnvMode::Log };
                                changed = true;
                            }
                        });
                    });
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(3)), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(10.0);
                            if led_button(
                                ui,
                                if d.post_eq { "POST EQ" } else { "PRE EQ" },
                                d.post_eq,
                                LedColor::Amber,
                                btn_sz,
                                false,
                            )
                            .clicked()
                            {
                                d.post_eq = !d.post_eq;
                                changed = true;
                            }
                        });
                    });
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(4)), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(10.0);
                            if led_button(ui, "AUTO GN", d.auto_gain, LedColor::Green, btn_sz, false).clicked() {
                                d.auto_gain = !d.auto_gain;
                                changed = true;
                            }
                        });
                    });
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(5)), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(10.0);
                            if led_button(ui, "DYN ON", d.on, LedColor::Amber, btn_sz, false).clicked() {
                                d.on = !d.on;
                                changed = true;
                            }
                        });
                    });
                    return changed;
                }
            }
            HomeSubTab::Gate => {
                if let SelectedStrip::Input(i) = console.selected {
                    let g = &mut console.channels[i].gate;
                    let mut gm_idx = GateMode::ALL.iter().position(|m| *m == g.mode).unwrap_or(3);
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
                        ui.vertical_centered(|ui| {
                            if discrete_knob(ui, "gt_m", "Mode", &mut gm_idx, &["EXP2", "EXP3", "EXP4", "GATE", "DUCK"], Color32::from_rgb(245, 175, 45), knob_size).changed() {
                                g.mode = GateMode::ALL[gm_idx];
                                changed = true;
                            }
                        });
                    });
                    let key_opts = KeySource::all_options();
                    let key_strs: Vec<String> = key_opts.iter().map(|k| k.label()).collect();
                    let key_lbls: Vec<&str> = key_strs.iter().map(String::as_str).collect();
                    let mut ks_idx = key_opts.iter().position(|k| *k == g.key_source).unwrap_or(0);
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                        ui.vertical_centered(|ui| {
                            if discrete_knob(ui, "gt_ks", "KeySrc", &mut ks_idx, &key_lbls, Color32::from_rgb(80, 185, 250), knob_size).changed() {
                                g.key_source = key_opts[ks_idx];
                                changed = true;
                            }
                        });
                    });
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(10.0);
                            if led_button(ui, "FLT ON", g.filter_on, LedColor::Amber, btn_sz, false).clicked() {
                                g.filter_on = !g.filter_on;
                                changed = true;
                            }
                        });
                    });
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(3)), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(10.0);
                            if led_button(ui, "SOLO", g.key_solo, LedColor::Yellow, btn_sz, false).clicked() {
                                g.key_solo = !g.key_solo;
                                changed = true;
                            }
                        });
                    });
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(4)), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(10.0);
                            if led_button(ui, "RESET", false, LedColor::Red, btn_sz, false).clicked() {
                                *g = GateConfig::default();
                                changed = true;
                            }
                        });
                    });
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(5)), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(10.0);
                            if led_button(ui, "GATE ON", g.on, LedColor::Amber, btn_sz, false).clicked() {
                                g.on = !g.on;
                                changed = true;
                            }
                        });
                    });
                    return changed;
                }
            }
            HomeSubTab::Config => {
                if let SelectedStrip::Input(i) = console.selected {
                    let ch = &mut console.channels[i];
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
                        ui.vertical_centered(|ui| {
                            changed |= rotary_knob(ui, "Gain", &mut ch.preamp.gain_db, -12.0, 60.0, 0.0, "dB", Color32::from_rgb(245, 175, 45), knob_size).changed();
                        });
                    });
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                        ui.vertical_centered(|ui| {
                            changed |= rotary_knob(ui, "LC", &mut ch.preamp.low_cut_freq, 20.0, 400.0, 80.0, "Hz", Color32::from_rgb(80, 185, 250), knob_size).changed();
                        });
                    });
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                        ui.vertical_centered(|ui| {
                            changed |= rotary_knob(ui, "Delay", &mut ch.preamp.delay_ms, 0.0, 500.0, 0.0, "ms", Color32::from_rgb(80, 215, 140), knob_size).changed();
                        });
                    });
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(3)), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(10.0);
                            if led_button(ui, "Ø INV", ch.preamp.phase_invert, LedColor::Amber, btn_sz, false).clicked() {
                                ch.preamp.phase_invert = !ch.preamp.phase_invert;
                                changed = true;
                            }
                        });
                    });
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(4)), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(10.0);
                            if led_button(ui, "+48V", ch.preamp.phantom_48v, LedColor::Red, btn_sz, false).clicked() {
                                ch.preamp.phantom_48v = !ch.preamp.phantom_48v;
                                changed = true;
                            }
                        });
                    });
                    let mut slot_i = (ch.insert.fx_slot.saturating_sub(4)).min(3);
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(5)), |ui| {
                        ui.vertical_centered(|ui| {
                            if discrete_knob(ui, "cfg_ins", "Insert", &mut slot_i, &["FX5", "FX6", "FX7", "FX8"], Color32::from_rgb(205, 115, 225), knob_size).changed() {
                                ch.insert.fx_slot = 4 + slot_i;
                                changed = true;
                            }
                        });
                    });
                    return changed;
                }
            }
            HomeSubTab::Sends => {
                if let SelectedStrip::Input(i) = console.selected {
                    let base = tft.sends_encoder_bank * 4;
                    let ch = &mut console.channels[i];
                    for offset in 0..4 {
                        let b = base + offset;
                        ui.scope_builder(UiBuilder::new().max_rect(col_rect(offset)), |ui| {
                            ui.vertical_centered(|ui| {
                                changed |= rotary_knob(
                                    ui, &format!("Bus{}", b + 1), &mut ch.sends[b].level, 0.0, 1.0, 0.0, "",
                                    Color32::from_rgb(245, 175, 45), knob_size,
                                ).changed();
                            });
                        });
                    }
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(4)), |ui| {
                        ui.vertical_centered(|ui| {
                            discrete_knob(
                                ui, "snd_bank", "Bank", &mut tft.sends_encoder_bank,
                                &["1-4", "5-8", "9-12", "13-16"], Color32::from_rgb(80, 185, 250), knob_size,
                            );
                        });
                    });
                    let mut tap_i = SendTapPoint::ALL.iter().position(|&t| t == ch.sends[base].tap).unwrap_or(3);
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(5)), |ui| {
                        ui.vertical_centered(|ui| {
                            if discrete_knob(
                                ui, "snd_tap", "Tap", &mut tap_i,
                                &["IN/LC", "PreEQ", "PostEQ", "PreFdr", "PostFdr", "SubGrp"],
                                Color32::from_rgb(80, 215, 140), knob_size,
                            ).changed() {
                                let new_tap = SendTapPoint::ALL[tap_i.min(5)];
                                for k in 0..4 {
                                    ch.sends[base + k].tap = new_tap;
                                }
                                changed = true;
                            }
                        });
                    });
                    return changed;
                }
            }
            HomeSubTab::Main => {
                if let SelectedStrip::Input(i) = console.selected {
                    let is_solo = console.channels[i].solo;
                    {
                        let ch = &mut console.channels[i];
                        ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
                            ui.vertical_centered(|ui| {
                                changed |= rotary_knob(ui, "Pan", &mut ch.pan, -1.0, 1.0, 0.0, "", Color32::from_rgb(245, 175, 45), knob_size).changed();
                            });
                        });
                        ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                            ui.vertical_centered(|ui| {
                                changed |= rotary_knob(ui, "Fader", &mut ch.fader, 0.0, 1.0, 0.75, "", Color32::from_rgb(80, 185, 250), knob_size).changed();
                            });
                        });
                        ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                            ui.vertical_centered(|ui| {
                                changed |= rotary_knob(ui, "M/C", &mut ch.mono_level, 0.0, 1.0, 0.75, "", Color32::from_rgb(80, 215, 140), knob_size).changed();
                            });
                        });
                        ui.scope_builder(UiBuilder::new().max_rect(col_rect(3)), |ui| {
                            ui.vertical_centered(|ui| {
                                ui.add_space(10.0);
                                if led_button(ui, "MAIN LR", ch.main_st, LedColor::Amber, btn_sz, false).clicked() {
                                    ch.main_st = !ch.main_st;
                                    changed = true;
                                }
                            });
                        });
                        ui.scope_builder(UiBuilder::new().max_rect(col_rect(4)), |ui| {
                            ui.vertical_centered(|ui| {
                                ui.add_space(10.0);
                                if led_button(ui, "M/C", ch.main_mono, LedColor::Amber, btn_sz, false).clicked() {
                                    ch.main_mono = !ch.main_mono;
                                    changed = true;
                                }
                            });
                        });
                    }
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(5)), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(10.0);
                            if led_button(ui, "SOLO", is_solo, LedColor::Yellow, btn_sz, false).clicked() {
                                console.set_solo_input(i, !is_solo);
                                changed = true;
                            }
                        });
                    });
                    return changed;
                }
            }
            HomeSubTab::Home => {}
        }
    } else if tft.page == TftMainPage::Effects {
        return crate::views::fx_rack::render_fx_bottom_encoders(
            ui,
            console,
            &mut tft.active_fx_slot,
            &mut tft.fx_home_view,
            &mut tft.fx_browser_open,
            &mut tft.fx_preset_idx,
            col_rect,
            knob_size,
            btn_sz,
        );
    }

    // Default fallback encoders (Monitor, Main, SoF, Dim, Mono, Osc)
    ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
        ui.vertical_centered(|ui| {
            changed |= rotary_knob(ui, "Mon", &mut console.monitor.monitor_level, 0.0, 1.0, 0.75, "", Color32::from_rgb(80, 185, 250), knob_size).changed();
        });
    });
    ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
        ui.vertical_centered(|ui| {
            changed |= rotary_knob(ui, "Main", &mut console.main_bus.lr_fader, 0.0, 1.0, 0.75, "", Color32::from_rgb(215, 70, 70), knob_size).changed();
        });
    });
    ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(10.0);
            if led_button(ui, "SoF", console.sends_on_fader, LedColor::Amber, btn_sz, true).clicked() {
                console.sends_on_fader = !console.sends_on_fader;
                changed = true;
            }
        });
    });
    ui.scope_builder(UiBuilder::new().max_rect(col_rect(3)), |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(10.0);
            if led_button(ui, "DIM", console.monitor.dim_on, LedColor::Amber, btn_sz, false).clicked() {
                console.monitor.dim_on = !console.monitor.dim_on;
                changed = true;
            }
        });
    });
    ui.scope_builder(UiBuilder::new().max_rect(col_rect(4)), |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(10.0);
            if led_button(ui, "MONO", console.monitor.mono_on, LedColor::Amber, btn_sz, false).clicked() {
                console.monitor.mono_on = !console.monitor.mono_on;
                changed = true;
            }
        });
    });
    ui.scope_builder(UiBuilder::new().max_rect(col_rect(5)), |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(10.0);
            if led_button(ui, "OSC", console.monitor.osc_on, LedColor::Red, btn_sz, false).clicked() {
                console.monitor.osc_on = !console.monitor.osc_on;
                changed = true;
            }
        });
    });

    changed
}

fn get_dynamics_ref(console: &ConsoleState) -> Option<&DynamicsConfig> {
    match console.selected {
        SelectedStrip::Input(i) => Some(&console.channels[i].dynamics),
        SelectedStrip::MixBus(i) => Some(&console.mix_buses[i].dynamics),
        SelectedStrip::Matrix(i) => Some(&console.matrices[i].dynamics),
        SelectedStrip::MainLr => Some(&console.main_bus.lr_dynamics),
        SelectedStrip::MainMc => Some(&console.main_bus.mc_dynamics),
        _ => None,
    }
}

fn get_dynamics_mut(console: &mut ConsoleState) -> Option<&mut DynamicsConfig> {
    match console.selected {
        SelectedStrip::Input(i) => Some(&mut console.channels[i].dynamics),
        SelectedStrip::MixBus(i) => Some(&mut console.mix_buses[i].dynamics),
        SelectedStrip::Matrix(i) => Some(&mut console.matrices[i].dynamics),
        SelectedStrip::MainLr => Some(&mut console.main_bus.lr_dynamics),
        SelectedStrip::MainMc => Some(&mut console.main_bus.mc_dynamics),
        _ => None,
    }
}

fn get_eq_band_ref(console: &ConsoleState, band_idx: usize) -> Option<&EqBand> {
    match console.selected {
        SelectedStrip::Input(i) => console.channels[i].eq.bands.get(band_idx),
        SelectedStrip::Aux(i) => console.aux_channels[i].eq.bands.get(band_idx),
        SelectedStrip::FxReturn(i) => console.fx_returns[i].eq.bands.get(band_idx),
        SelectedStrip::MixBus(i) => console.mix_buses[i].eq.bands.get(band_idx),
        SelectedStrip::Matrix(i) => console.matrices[i].eq.bands.get(band_idx),
        SelectedStrip::MainLr => console.main_bus.lr_eq.bands.get(band_idx),
        SelectedStrip::MainMc => console.main_bus.mc_eq.bands.get(band_idx),
        SelectedStrip::Dca(_) => None,
    }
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

fn get_eq_on(console: &ConsoleState) -> bool {
    match console.selected {
        SelectedStrip::Input(i) => console.channels[i].eq.on,
        SelectedStrip::Aux(i) => console.aux_channels[i].eq.on,
        SelectedStrip::FxReturn(i) => console.fx_returns[i].eq.on,
        SelectedStrip::MixBus(i) => console.mix_buses[i].eq.on,
        SelectedStrip::Matrix(i) => console.matrices[i].eq.on,
        SelectedStrip::MainLr => console.main_bus.lr_eq.on,
        SelectedStrip::MainMc => console.main_bus.mc_eq.on,
        SelectedStrip::Dca(_) => false,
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

/// X32-Edit style recessed dark container block with mini section title.
fn render_recessed_block(
    ui: &mut Ui,
    title: &str,
    add_contents: impl FnOnce(&mut Ui) -> bool,
) -> bool {
    let mut changed = false;
    egui::Frame::new()
        .fill(Color32::from_rgb(13, 21, 34))
        .stroke(Stroke::new(1.0, Color32::from_rgb(38, 60, 90)))
        .corner_radius(3.0)
        .inner_margin(egui::Margin::symmetric(6, 4))
        .show(ui, |ui| {
            ui.label(
                RichText::new(title)
                    .size(8.5)
                    .strong()
                    .color(Color32::from_rgb(135, 165, 200)),
            );
            changed = add_contents(ui);
        });
    changed
}

const GATE_PRESETS: &[&str] = &[
    "Standard (Init)",
    "Kick Tight Gate",
    "Snare Gate",
    "Tom Expander",
    "Vocal Soft Exp2",
    "Moderator Ducker",
];

fn apply_gate_preset(gate: &mut GateConfig, idx: usize) {
    *gate = GateConfig::default();
    match idx {
        1 => {
            gate.on = true;
            gate.mode = GateMode::Gate;
            gate.threshold_db = -34.0;
            gate.range_db = 45.0;
            gate.attack_ms = 0.5;
            gate.hold_ms = 28.0;
            gate.release_ms = 95.0;
            gate.filter_on = true;
            gate.filter_type = KeyFilterType::Bp3;
            gate.filter_freq = 85.0;
        }
        2 => {
            gate.on = true;
            gate.mode = GateMode::Gate;
            gate.threshold_db = -30.0;
            gate.range_db = 32.0;
            gate.attack_ms = 0.5;
            gate.hold_ms = 18.0;
            gate.release_ms = 130.0;
            gate.filter_on = true;
            gate.filter_type = KeyFilterType::Bp5;
            gate.filter_freq = 220.0;
        }
        3 => {
            gate.on = true;
            gate.mode = GateMode::Exp3;
            gate.threshold_db = -38.0;
            gate.range_db = 30.0;
            gate.attack_ms = 1.5;
            gate.hold_ms = 35.0;
            gate.release_ms = 260.0;
            gate.filter_on = true;
            gate.filter_type = KeyFilterType::Bp3;
            gate.filter_freq = 140.0;
        }
        4 => {
            gate.on = true;
            gate.mode = GateMode::Exp2;
            gate.threshold_db = -46.0;
            gate.range_db = 18.0;
            gate.attack_ms = 4.0;
            gate.hold_ms = 45.0;
            gate.release_ms = 220.0;
            gate.filter_on = true;
            gate.filter_type = KeyFilterType::Hc12;
            gate.filter_freq = 220.0;
        }
        5 => {
            gate.on = true;
            gate.mode = GateMode::Ducker;
            gate.threshold_db = -36.0;
            gate.range_db = 18.0;
            gate.attack_ms = 8.0;
            gate.hold_ms = 180.0;
            gate.release_ms = 450.0;
        }
        _ => {}
    }
}

const DYN_PRESETS: &[&str] = &[
    "Standard (Init)",
    "Lead Vocal",
    "Kick Drum",
    "Snare Punch",
    "E-Bass",
    "Akustikgitarre",
    "Master Bus Glue",
    "Limiter",
];

fn apply_dyn_preset(d: &mut DynamicsConfig, idx: usize) {
    *d = DynamicsConfig::default();
    match idx {
        1 => {
            d.on = true;
            d.mode = DynMode::Comp;
            d.det_mode = DetMode::Rms;
            d.env_mode = EnvMode::Log;
            d.threshold_db = -18.0;
            d.ratio = 3.5;
            d.knee = 3.0;
            d.makeup_db = 3.5;
            d.attack_ms = 10.0;
            d.hold_ms = 10.0;
            d.release_ms = 110.0;
        }
        2 => {
            d.on = true;
            d.mode = DynMode::Comp;
            d.det_mode = DetMode::Peak;
            d.env_mode = EnvMode::Lin;
            d.threshold_db = -16.0;
            d.ratio = 4.0;
            d.knee = 1.5;
            d.makeup_db = 3.0;
            d.attack_ms = 18.0;
            d.hold_ms = 12.0;
            d.release_ms = 95.0;
        }
        3 => {
            d.on = true;
            d.mode = DynMode::Comp;
            d.det_mode = DetMode::Peak;
            d.env_mode = EnvMode::Lin;
            d.threshold_db = -15.0;
            d.ratio = 4.5;
            d.knee = 1.0;
            d.makeup_db = 3.5;
            d.attack_ms = 14.0;
            d.hold_ms = 8.0;
            d.release_ms = 110.0;
            d.mix_pct = 85.0;
        }
        4 => {
            d.on = true;
            d.mode = DynMode::Comp;
            d.det_mode = DetMode::Rms;
            d.env_mode = EnvMode::Log;
            d.threshold_db = -17.0;
            d.ratio = 5.0;
            d.knee = 2.5;
            d.makeup_db = 4.0;
            d.attack_ms = 12.0;
            d.hold_ms = 15.0;
            d.release_ms = 150.0;
        }
        5 => {
            d.on = true;
            d.mode = DynMode::Comp;
            d.det_mode = DetMode::Rms;
            d.env_mode = EnvMode::Log;
            d.threshold_db = -20.0;
            d.ratio = 3.0;
            d.knee = 3.5;
            d.makeup_db = 2.5;
            d.attack_ms = 16.0;
            d.hold_ms = 10.0;
            d.release_ms = 140.0;
        }
        6 => {
            d.on = true;
            d.mode = DynMode::Comp;
            d.det_mode = DetMode::Rms;
            d.env_mode = EnvMode::Log;
            d.threshold_db = -12.0;
            d.ratio = 2.0;
            d.knee = 4.0;
            d.makeup_db = 1.5;
            d.attack_ms = 25.0;
            d.hold_ms = 10.0;
            d.release_ms = 220.0;
        }
        7 => {
            d.on = true;
            d.mode = DynMode::Comp;
            d.det_mode = DetMode::Peak;
            d.env_mode = EnvMode::Lin;
            d.threshold_db = -6.0;
            d.ratio = 60.0;
            d.knee = 0.0;
            d.makeup_db = 0.0;
            d.attack_ms = 0.5;
            d.hold_ms = 5.0;
            d.release_ms = 80.0;
        }
        _ => {}
    }
}

const EQ_PRESETS: &[&str] = &[
    "Flat (Standard)",
    "Lead Vocal Klar",
    "Kick Punch",
    "Snare Crack",
    "E-Bass Aufgeräumt",
    "Akustikgitarre",
];

fn apply_eq_preset(console: &mut ConsoleState, idx: usize) {
    let default_bands = match console.selected {
        SelectedStrip::MixBus(_)
        | SelectedStrip::Matrix(_)
        | SelectedStrip::MainLr
        | SelectedStrip::MainMc => ParametricEq::<6>::default_6band().bands,
        _ => ParametricEq::<4>::default_4band().bands,
    };
    for (b_i, def_b) in default_bands.into_iter().enumerate() {
        if let Some(b) = get_eq_band_mut(console, b_i) {
            *b = def_b;
        }
    }
    if idx == 0 {
        set_eq_on(console, false);
        return;
    }
    set_eq_on(console, true);
    let specs: [(EqMode, f32, f32, f32); 4] = match idx {
        1 => [
            (EqMode::LCut, 100.0, 0.0, 1.5),
            (EqMode::PEQ, 280.0, -2.5, 1.6),
            (EqMode::PEQ, 3200.0, 2.5, 1.4),
            (EqMode::HShv, 10000.0, 2.0, 1.2),
        ],
        2 => [
            (EqMode::LCut, 32.0, 0.0, 1.5),
            (EqMode::PEQ, 62.0, 4.0, 2.0),
            (EqMode::PEQ, 340.0, -5.0, 2.2),
            (EqMode::PEQ, 3800.0, 4.0, 2.0),
        ],
        3 => [
            (EqMode::LCut, 110.0, 0.0, 1.5),
            (EqMode::PEQ, 200.0, 3.0, 1.8),
            (EqMode::PEQ, 520.0, -3.5, 2.0),
            (EqMode::HShv, 4500.0, 3.0, 1.2),
        ],
        4 => [
            (EqMode::LCut, 38.0, 0.0, 1.5),
            (EqMode::PEQ, 90.0, 3.0, 1.6),
            (EqMode::PEQ, 260.0, -3.0, 1.8),
            (EqMode::PEQ, 1800.0, 2.5, 1.5),
        ],
        _ => [
            (EqMode::LCut, 90.0, 0.0, 1.5),
            (EqMode::PEQ, 220.0, -3.0, 1.8),
            (EqMode::PEQ, 3500.0, 2.0, 1.5),
            (EqMode::HShv, 9500.0, 2.5, 1.2),
        ],
    };
    for (b_i, (mode, freq, gain_db, q)) in specs.into_iter().enumerate() {
        if let Some(b) = get_eq_band_mut(console, b_i) {
            b.mode = mode;
            b.freq = freq;
            b.gain_db = gain_db;
            b.q = q;
        }
    }
}
