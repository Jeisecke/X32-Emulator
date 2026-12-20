use egui::{
    Align2, Color32, ComboBox, FontId, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui,
    UiBuilder, Vec2,
};
use x32_audio::UsbRecorder;
use x32_core::{
    fader_to_db, AuxChannel, AuxInRemap, BusPreConfigPreset, ChannelPreset, ChannelSource,
    ConsoleState, DetMode, DynMode, DynamicsConfig, EnvMode, EqBand, EqMode, FxCategory, FxSlot,
    GateConfig, GateMode, InputBlockSource, InputChannel, InsertSide, KeyFilterType, KeySource,
    MatrixBus, MeterSnapshot, MixBus, OscillatorType, OutputAssignment, OutputBlockSource,
    OutputSource, OutputTap, ParametricEq, RoutingConfig, Scene, ScribbleColor, ScribbleIcon,
    ScribbleStrip, SelectedStrip, SendTapPoint, SoloMode, XlrOutBlockSource, ISO_31_BANDS_HZ,
};
use x32_dsp::{biquad::Biquad, SAMPLE_RATE};

use crate::remote::RemoteController;
use crate::views::tft_extra::{
    render_assign_page, render_chan_safes_tab, render_dca_groups_setup, render_monitor_page,
    render_param_safes_tab, render_recorder_page, render_remote_setup, AssignSubTab, MonitorSubTab,
    RecorderSubTab,
};
use crate::widgets::{
    discrete_knob_hardware_plain, led_button, level_meter_vertical, rotary_knob_hardware_plain,
    tft_main_meter_bridge, x32_compact_bar, x32_dial, x32_mini_fader, LedColor,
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
    Monitor,
    Assign,
    Recorder,
}

impl TftMainPage {
    pub const ALL: [(Self, &'static str); 11] = [
        (Self::Home, "HOME"),
        (Self::Meters, "METERS"),
        (Self::Routing, "ROUTING"),
        (Self::Setup, "SETUP"),
        (Self::Library, "LIBRARY"),
        (Self::Effects, "EFFECTS"),
        (Self::MuteGrp, "MUTE GRP"),
        (Self::Scenes, "SCENES"),
        (Self::Monitor, "MONITOR"),
        (Self::Assign, "ASSIGN"),
        (Self::Recorder, "USB REC"),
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupSubTab {
    Global,
    Config,
    Scribble,
    Preamps,
    DcaGroups,
    Remote,
}

impl SetupSubTab {
    pub const ALL: [(Self, &'static str); 6] = [
        (Self::Global, "global"),
        (Self::Config, "config"),
        (Self::Scribble, "scribble"),
        (Self::Preamps, "preamps"),
        (Self::DcaGroups, "dca grp"),
        (Self::Remote, "remote"),
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScenesSubTab {
    Scenes,
    ParamSafe,
    ChanSafe,
}

impl ScenesSubTab {
    pub const ALL: [(Self, &'static str); 3] = [
        (Self::Scenes, "scenes"),
        (Self::ParamSafe, "param safe"),
        (Self::ChanSafe, "chan safe"),
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibrarySubTab {
    Channel,
    Effects,
    Routing,
}

impl LibrarySubTab {
    pub const ALL: [(Self, &'static str); 3] = [
        (Self::Channel, "channel"),
        (Self::Effects, "effects"),
        (Self::Routing, "routing"),
    ];
}

#[derive(Debug, Clone, Copy)]
pub struct UtilityCopyScope {
    pub preamp: bool,
    pub config: bool,
    pub gate: bool,
    pub dyn_proc: bool,
    pub eq: bool,
    pub sends: bool,
    pub fader_pan: bool,
}

impl Default for UtilityCopyScope {
    fn default() -> Self {
        Self {
            preamp: true,
            config: true,
            gate: true,
            dyn_proc: true,
            eq: true,
            sends: false,
            fader_pan: false,
        }
    }
}

pub struct TftUiState {
    pub page: TftMainPage,
    pub home_tab: HomeSubTab,
    pub meters_tab: MetersSubTab,
    pub routing_tab: RoutingSubTab,
    pub setup_tab: SetupSubTab,
    pub scenes_tab: ScenesSubTab,
    pub library_tab: LibrarySubTab,
    pub monitor_tab: MonitorSubTab,
    pub assign_tab: AssignSubTab,
    pub recorder_tab: RecorderSubTab,
    pub active_eq_band: usize,
    /// `0` = Aus, `1` = Balken, `2` = Spektrum-Kurve
    pub eq_rta_mode: u8,
    pub active_fx_slot: usize,
    pub fx_home_view: bool,
    pub fx_browser_open: bool,
    pub fx_enc_layer: u8,
    pub fx_search_query: String,
    pub fx_category_filter: Option<FxCategory>,
    pub geq_selected_band: usize,
    pub geq_on_faders_slot: Option<usize>,
    pub geq_on_faders_ch_b: bool,
    pub geq_on_faders_bank: usize,
    pub fx_preset_idx: [usize; 8],
    pub sends_encoder_bank: usize,
    pub scene_name_buf: String,
    pub scene_note_buf: String,
    pub active_scene_idx: Option<usize>,
    pub utility_open: bool,
    pub clipboard_channel: Option<InputChannel>,
    pub edit_mute_group: usize,
    pub selected_library_preset: usize,
    pub user_presets: Vec<(String, InputChannel)>,
    pub user_preset_name_buf: String,
    pub lib_scope_preamp: bool,
    pub lib_scope_gate: bool,
    pub lib_scope_dyn: bool,
    pub lib_scope_eq: bool,
    pub lib_scope_sends: bool,
    pub confirm_init_console: bool,
    pub scenes_undo_snapshot: Option<Box<ConsoleState>>,
    pub routing_presets: Vec<(String, RoutingConfig)>,
    pub routing_preset_name_buf: String,
    pub user_fx_presets: Vec<(String, FxSlot)>,
    pub fx_preset_name_buf: String,
    pub rta_peak_hold: [f32; 31],
    pub rta_peak_hold_on: bool,
    pub rta_last_selected: Option<SelectedStrip>,
    pub utility_scope: UtilityCopyScope,
    pub clipboard_bus: Option<MixBus>,
    pub clipboard_mtx: Option<MatrixBus>,
    pub clipboard_aux: Option<AuxChannel>,
    pub last_rec_toast: Option<String>,
}

impl Default for TftUiState {
    fn default() -> Self {
        Self {
            page: TftMainPage::Home,
            home_tab: HomeSubTab::Home,
            meters_tab: MetersSubTab::Channel,
            routing_tab: RoutingSubTab::Home,
            setup_tab: SetupSubTab::Global,
            scenes_tab: ScenesSubTab::Scenes,
            library_tab: LibrarySubTab::Channel,
            monitor_tab: MonitorSubTab::Monitor,
            assign_tab: AssignSubTab::Home,
            recorder_tab: RecorderSubTab::Home,
            active_eq_band: 0,
            eq_rta_mode: 1,
            active_fx_slot: 0,
            fx_home_view: true,
            fx_browser_open: false,
            fx_enc_layer: 0,
            fx_search_query: String::new(),
            fx_category_filter: None,
            geq_selected_band: 17, // 1 kHz center band
            geq_on_faders_slot: None,
            geq_on_faders_ch_b: false,
            geq_on_faders_bank: 0,
            fx_preset_idx: [0; 8],
            sends_encoder_bank: 0,
            scene_name_buf: "Live Set 1".to_string(),
            scene_note_buf: String::new(),
            active_scene_idx: None,
            utility_open: false,
            clipboard_channel: None,
            edit_mute_group: 0,
            selected_library_preset: 0,
            user_presets: Vec::new(),
            user_preset_name_buf: "My Preset".to_string(),
            lib_scope_preamp: true,
            lib_scope_gate: true,
            lib_scope_dyn: true,
            lib_scope_eq: true,
            lib_scope_sends: false,
            confirm_init_console: false,
            scenes_undo_snapshot: None,
            routing_presets: Vec::new(),
            routing_preset_name_buf: "Live Routing".to_string(),
            user_fx_presets: Vec::new(),
            fx_preset_name_buf: "FX Preset".to_string(),
            rta_peak_hold: [-90.0_f32; 31],
            rta_peak_hold_on: true,
            rta_last_selected: None,
            utility_scope: UtilityCopyScope::default(),
            clipboard_bus: None,
            clipboard_mtx: None,
            clipboard_aux: None,
            last_rec_toast: None,
        }
    }
}

impl TftUiState {
    pub fn prev_subtab(&mut self) {
        self.step_subtab(-1);
    }

    pub fn next_subtab(&mut self) {
        self.step_subtab(1);
    }

    fn step_subtab(&mut self, delta: isize) {
        fn step<T: Copy + PartialEq>(all: &[(T, &str)], cur: &mut T, delta: isize) {
            if let Some(pos) = all.iter().position(|(t, _)| *t == *cur) {
                let len = all.len() as isize;
                let next = (pos as isize + delta).rem_euclid(len) as usize;
                *cur = all[next].0;
            }
        }
        match self.page {
            TftMainPage::Home => step(&HomeSubTab::ALL, &mut self.home_tab, delta),
            TftMainPage::Meters => step(&MetersSubTab::ALL, &mut self.meters_tab, delta),
            TftMainPage::Routing => step(&RoutingSubTab::ALL, &mut self.routing_tab, delta),
            TftMainPage::Setup => step(&SetupSubTab::ALL, &mut self.setup_tab, delta),
            TftMainPage::Library => step(&LibrarySubTab::ALL, &mut self.library_tab, delta),
            TftMainPage::Scenes => step(&ScenesSubTab::ALL, &mut self.scenes_tab, delta),
            TftMainPage::Effects => {
                let cur = if self.fx_home_view { 0 } else { self.active_fx_slot + 1 };
                let next = (cur as isize + delta).rem_euclid(9) as usize;
                if next == 0 {
                    self.fx_home_view = true;
                } else {
                    self.fx_home_view = false;
                    self.active_fx_slot = next - 1;
                    self.fx_browser_open = false;
                    self.fx_enc_layer = 0;
                }
            }
            TftMainPage::MuteGrp => {
                self.edit_mute_group =
                    (self.edit_mute_group as isize + delta).rem_euclid(6) as usize;
            }
            TftMainPage::Monitor => step(&MonitorSubTab::ALL, &mut self.monitor_tab, delta),
            TftMainPage::Assign => step(&AssignSubTab::ALL, &mut self.assign_tab, delta),
            TftMainPage::Recorder => step(&RecorderSubTab::ALL, &mut self.recorder_tab, delta),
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
    usb_recorder: &UsbRecorder,
    remote: &mut RemoteController,
    tft_rect: Rect,
) -> bool {
    let mut changed = false;

    if tft.rta_last_selected != Some(console.selected) {
        tft.rta_peak_hold = [-90.0_f32; 31];
        tft.rta_last_selected = Some(console.selected);
    }

    let painter = ui.painter_at(tft_rect);
    painter.rect_filled(tft_rect, 6.0_f32, Color32::from_rgb(24, 26, 30));
    painter.rect_stroke(
        tft_rect,
        6.0_f32,
        Stroke::new(2.0_f32, Color32::from_rgb(54, 58, 66)),
        StrokeKind::Inside,
    );

    let inner = tft_rect.shrink(6.0_f32);
    let nav_w = 68.0_f32.min(inner.width() * 0.16_f32);
    let screen_w = (inner.width() - nav_w - 6.0_f32).max(200.0_f32);
    let enc_row_h = 56.0_f32;
    let screen_h = (inner.height() - enc_row_h - 4.0_f32).max(160.0_f32);

    let screen_rect = Rect::from_min_size(inner.min, Vec2::new(screen_w, screen_h));
    let enc_rect = Rect::from_min_size(
        Pos2::new(inner.left(), screen_rect.bottom() + 4.0_f32),
        Vec2::new(screen_w, enc_row_h),
    );
    let nav_rect = Rect::from_min_size(
        Pos2::new(screen_rect.right() + 6.0_f32, inner.top()),
        Vec2::new(nav_w, inner.height()),
    );

    // 1) 7" TFT Screen
    let screen_painter = ui.painter_at(screen_rect);
    screen_painter.rect_filled(screen_rect, 4.0_f32, Color32::from_rgb(10, 16, 28));
    screen_painter.rect_stroke(
        screen_rect,
        4.0_f32,
        Stroke::new(2.0_f32, Color32::from_rgb(4, 6, 10)),
        StrokeKind::Inside,
    );

    let scr_inner = screen_rect.shrink(5.0_f32);
    let has_meter_bridge = scr_inner.width() >= 340.0_f32;
    let meter_w = 56.0_f32;
    let meter_gap = 3.0_f32;
    let content_rect = if has_meter_bridge {
        Rect::from_min_size(
            scr_inner.min,
            Vec2::new((scr_inner.width() - meter_w - meter_gap).max(200.0_f32), scr_inner.height()),
        )
    } else {
        scr_inner
    };

    ui.scope_builder(UiBuilder::new().max_rect(content_rect), |ui| {
        ui.set_clip_rect(content_rect);
        let iw = content_rect.width();

        render_tft_status_bar(ui, console, tft, scenes, iw);
        render_tft_folder_tabs(ui, tft, iw);
        ui.add_space(2.0_f32);

        let legend_h = 26.0_f32;
        let body_h = (ui.available_height() - legend_h).max(80.0_f32);
        egui::ScrollArea::vertical()
            .id_salt("tft_body_scroll")
            .min_scrolled_height(body_h)
            .max_height(body_h)
            .show(ui, |ui| {
                ui.set_max_width(iw - 4.0_f32);
                if tft.utility_open {
                    changed |= render_utility_overlay(ui, console, tft, iw - 6.0_f32);
                    ui.add_space(4.0_f32);
                }
                match tft.page {
                    TftMainPage::Home => {
                        changed |= render_home_page(ui, console, meters, tft, iw - 6.0_f32, body_h - 4.0_f32);
                    }
                    TftMainPage::Meters => {
                        render_meters_page(ui, console, meters, tft, iw - 6.0_f32);
                    }
                    TftMainPage::Routing => {
                        changed |= render_routing_page(ui, console, tft, iw - 6.0_f32);
                    }
                    TftMainPage::Setup => {
                        changed |= render_setup_page(ui, console, tft, scenes, remote, iw - 6.0_f32);
                    }
                    TftMainPage::Library => {
                        changed |= render_library_page(ui, console, tft, iw - 6.0_f32);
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
                            &mut tft.geq_on_faders_slot,
                            &mut tft.geq_on_faders_ch_b,
                            &mut tft.fx_preset_idx,
                            iw - 6.0_f32,
                        );
                    }
                    TftMainPage::MuteGrp => {
                        changed |= render_mute_grp_page(ui, console, tft, iw - 6.0_f32);
                    }
                    TftMainPage::Scenes => {
                        changed |= render_scenes_page(ui, console, tft, scenes, iw - 6.0_f32);
                    }
                    TftMainPage::Monitor => {
                        changed |= render_monitor_page(ui, console, tft.monitor_tab, iw - 6.0_f32);
                    }
                    TftMainPage::Assign => {
                        changed |= render_assign_page(ui, console, tft.assign_tab, iw - 6.0_f32);
                    }
                    TftMainPage::Recorder => {
                        changed |= render_recorder_page(
                            ui,
                            console,
                            usb_recorder,
                            tft.recorder_tab,
                            &mut tft.last_rec_toast,
                            iw - 6.0_f32,
                        );
                    }
                }
            });

        render_tft_encoder_legend(ui, console, tft, iw);
    });

    if has_meter_bridge {
        let meter_rect = Rect::from_min_size(
            Pos2::new(content_rect.right() + meter_gap, scr_inner.top()),
            Vec2::new(meter_w, scr_inner.height()),
        );
        ui.scope_builder(UiBuilder::new().max_rect(meter_rect), |ui| {
            ui.set_clip_rect(meter_rect);
            tft_main_meter_bridge(
                ui,
                meters.main_lr_db[0],
                meters.main_lr_db[1],
                meters.main_mc_db,
                console.any_solo_active(),
                meter_w,
                scr_inner.height(),
            );
        });
    }

    // 2) 6 Hardware Encoders directly below TFT (hard-partitioned into 6 exact columns)
    ui.scope_builder(UiBuilder::new().max_rect(enc_rect), |ui| {
        ui.set_clip_rect(enc_rect);
        changed |= render_tft_bottom_encoders(ui, console, tft, enc_rect);
    });

    // 3) 8 Hardware Display Navigation Buttons + UTILITY + PAGE SELECT on the right
    ui.scope_builder(UiBuilder::new().max_rect(nav_rect), |ui| {
        ui.set_clip_rect(nav_rect);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0_f32;
            ui.label(
                RichText::new("DISPLAY")
                    .size(8.0_f32)
                    .color(Color32::from_rgb(165, 172, 184)),
            );
            let page_ctrl_h = 18.0_f32;
            let util_h = 19.0_f32;
            let btn_h = ((nav_rect.height() - 64.0_f32 - page_ctrl_h - util_h) / TftMainPage::ALL.len() as f32)
                .clamp(12.5_f32, 20.0_f32);
            for (page, label) in TftMainPage::ALL {
                let led_col = match page {
                    TftMainPage::Home => LedColor::Green,
                    TftMainPage::MuteGrp | TftMainPage::Recorder => LedColor::Red,
                    TftMainPage::Monitor | TftMainPage::Assign => LedColor::Cyan,
                    _ => LedColor::Amber,
                };
                if led_button(
                    ui,
                    label,
                    tft.page == page,
                    led_col,
                    Vec2::new(nav_w - 2.0_f32, btn_h),
                    false,
                )
                .clicked()
                {
                    tft.page = page;
                    tft.utility_open = false;
                }
            }
            ui.add_space(1.5_f32);
            if led_button(
                ui,
                "UTILITY",
                tft.utility_open,
                LedColor::Green,
                Vec2::new(nav_w - 2.0_f32, util_h),
                false,
            )
            .on_hover_text("Kontext-Menü (Copy / Paste / Reset / Solo Clear) [Taste U]")
            .clicked()
            {
                tft.utility_open = !tft.utility_open;
            }
            ui.label(
                RichText::new("PAGE SELECT")
                    .size(7.0_f32)
                    .color(Color32::from_rgb(148, 155, 168)),
            );
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0_f32;
                let half_w = ((nav_w - 4.0_f32) * 0.5_f32).max(20.0_f32);
                if led_button(ui, "◀", false, LedColor::White, Vec2::new(half_w, page_ctrl_h), false)
                    .on_hover_text("Vorheriger Display-Reiter [Pfeil links]")
                    .clicked()
                {
                    tft.prev_subtab();
                }
                if led_button(ui, "▶", false, LedColor::White, Vec2::new(half_w, page_ctrl_h), false)
                    .on_hover_text("Nächster Display-Reiter [Pfeil rechts]")
                    .clicked()
                {
                    tft.next_subtab();
                }
            });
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
    let (badge_txt, ch_name, badge_rgb, _src_txt) = match console.selected {
        SelectedStrip::Input(i) => {
            let blk = console.routing.input_blocks[i / 8];
            let src = format!("{} #{}", blk.label(), (i % 8) + 1);
            (
                format!("Ch{:02}", i + 1),
                console.channels[i].scribble.name.clone(),
                console.channels[i].scribble.color.rgb(),
                src,
            )
        }
        SelectedStrip::Aux(i) => (
            format!("Aux{}", i + 1),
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
            format!("Mtx{}", i + 1),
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
            format!("DCA{}", i + 1),
            console.dcas[i].scribble.name.clone(),
            console.dcas[i].scribble.color.rgb(),
            "DCA".to_string(),
        ),
    };

    let cur_idx = tft.active_scene_idx;
    let scene_num = cur_idx.map(|i| format!("{:02}", i + 1)).unwrap_or_else(|| "00".to_string());
    let scene_name = cur_idx
        .and_then(|idx| scenes.get(idx))
        .map(|s| s.name.as_str())
        .unwrap_or("Init Console");
    let next_scene_str = if !scenes.is_empty() {
        let next_i = cur_idx.map(|i| (i + 1) % scenes.len()).unwrap_or(0);
        format!("{:02} {}", next_i + 1, scenes[next_i].name)
    } else {
        "01 (keine Szene)".to_string()
    };

    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 26.0_f32), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 2.0_f32, Color32::from_rgb(12, 22, 38));
    p.line_segment(
        [
            Pos2::new(rect.left(), rect.bottom()),
            Pos2::new(rect.right(), rect.bottom()),
        ],
        Stroke::new(1.0_f32, Color32::from_rgb(42, 82, 128)),
    );

    // 1) Left: 2-line colored channel badge
    let badge_rect = Rect::from_min_size(rect.min + Vec2::new(2.0_f32, 2.0_f32), Vec2::new(54.0_f32, 22.0_f32));
    let badge_fill = Color32::from_rgb(badge_rgb[0], badge_rgb[1], badge_rgb[2]);
    let badge_fg = if badge_rgb[0] < 45 && badge_rgb[1] < 45 && badge_rgb[2] < 55 {
        Color32::from_rgb(225, 232, 240)
    } else {
        Color32::from_rgb(14, 16, 20)
    };
    p.rect_filled(badge_rect, 2.0_f32, badge_fill);
    p.text(
        Pos2::new(badge_rect.center().x, badge_rect.top() + 6.5_f32),
        Align2::CENTER_CENTER,
        badge_txt,
        FontId::monospace(8.5_f32),
        badge_fg,
    );
    let short_name: String = ch_name.chars().take(7).collect();
    p.text(
        Pos2::new(badge_rect.center().x, badge_rect.bottom() - 6.0_f32),
        Align2::CENTER_CENTER,
        short_name,
        FontId::proportional(8.5_f32),
        badge_fg,
    );

    // 2) Next: Big amber scene number + current/next scene lines
    let sc_x = badge_rect.right() + 6.0_f32;
    p.text(
        Pos2::new(sc_x, rect.center().y),
        Align2::LEFT_CENTER,
        &scene_num,
        FontId::monospace(14.5_f32),
        Color32::from_rgb(248, 175, 48),
    );
    let name_x = sc_x + 22.0_f32;
    p.text(
        Pos2::new(name_x, rect.top() + 7.5_f32),
        Align2::LEFT_CENTER,
        scene_name,
        FontId::proportional(9.5_f32),
        Color32::from_rgb(248, 185, 62),
    );
    p.text(
        Pos2::new(name_x, rect.bottom() - 6.5_f32),
        Align2::LEFT_CENTER,
        next_scene_str,
        FontId::monospace(7.5_f32),
        Color32::from_rgb(135, 160, 188),
    );

    // 3) Far-right: Live digital clock HH:MM:SS in crisp orange-red monospace
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let hh = (secs / 3600) % 24;
    let mm = (secs / 60) % 60;
    let ss = secs % 60;
    let clock_txt = format!("{hh:02}:{mm:02}:{ss:02}");
    let mut right_x = rect.right() - 4.0_f32;
    let clock_g = p.layout_no_wrap(
        clock_txt,
        FontId::monospace(13.0_f32),
        Color32::from_rgb(245, 132, 52),
    );
    let clock_w = clock_g.size().x;
    p.galley(
        Pos2::new(right_x - clock_w, rect.center().y - clock_g.size().y * 0.5_f32),
        clock_g,
        Color32::from_rgb(245, 132, 52),
    );
    right_x -= clock_w + 8.0_f32;

    // 4) System status grid (A: S16 / L: 48K / X: CARD)
    if width >= 340.0_f32 {
        let grid_w = 78.0_f32;
        let gr = Rect::from_min_size(
            Pos2::new(right_x - grid_w, rect.top() + 2.0_f32),
            Vec2::new(grid_w, 22.0_f32),
        );
        p.rect_filled(gr, 2.0_f32, Color32::from_rgb(18, 32, 52));
        p.rect_stroke(gr, 2.0_f32, Stroke::new(0.8_f32, Color32::from_rgb(40, 72, 112)), StrokeKind::Inside);

        let top_tags = [("A:", "S16"), ("L:", "48K")];
        for (i, (k, v)) in top_tags.iter().enumerate() {
            let tx = gr.left() + 4.0_f32 + i as f32 * 38.0_f32;
            p.circle_filled(Pos2::new(tx, gr.top() + 6.0_f32), 1.8_f32, Color32::from_rgb(65, 225, 110));
            p.text(
                Pos2::new(tx + 4.0_f32, gr.top() + 6.0_f32),
                Align2::LEFT_CENTER,
                format!("{k}{v}"),
                FontId::monospace(7.0_f32),
                Color32::from_rgb(195, 215, 238),
            );
        }
        p.circle_filled(Pos2::new(gr.left() + 4.0_f32, gr.bottom() - 6.0_f32), 1.8_f32, Color32::from_rgb(65, 225, 110));
        p.text(
            Pos2::new(gr.left() + 8.0_f32, gr.bottom() - 6.0_f32),
            Align2::LEFT_CENTER,
            "X: CARD INT",
            FontId::monospace(7.0_f32),
            Color32::from_rgb(155, 215, 175),
        );
        right_x -= grid_w + 6.0_f32;
    }

    if console.any_solo_active() {
        let blink_on = (ui.input(|i| i.time) * 3.0_f64).sin() > -0.2_f64;
        let sr = Rect::from_min_size(
            Pos2::new(right_x - 34.0_f32, rect.top() + 6.0_f32),
            Vec2::new(34.0_f32, 14.0_f32),
        );
        p.rect_filled(
            sr,
            2.0_f32,
            if blink_on {
                Color32::from_rgb(248, 205, 54)
            } else {
                Color32::from_rgb(90, 72, 22)
            },
        );
        p.text(
            sr.center(),
            Align2::CENTER_CENTER,
            "SOLO",
            FontId::monospace(8.0_f32),
            Color32::from_rgb(16, 18, 22),
        );
    }
}

fn render_tft_folder_tabs(ui: &mut Ui, tft: &mut TftUiState, width: f32) {
    ui.horizontal_wrapped(|ui| {
        ui.set_max_width(width);
        ui.spacing_mut().item_spacing.x = 2.0_f32;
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
            TftMainPage::Setup => {
                for (tab, label) in SetupSubTab::ALL {
                    draw_folder_tab(ui, label, tft.setup_tab == tab, || tft.setup_tab = tab);
                }
            }
            TftMainPage::Library => {
                for (tab, label) in LibrarySubTab::ALL {
                    draw_folder_tab(ui, label, tft.library_tab == tab, || tft.library_tab = tab);
                }
            }
            TftMainPage::Scenes => {
                for (tab, label) in ScenesSubTab::ALL {
                    draw_folder_tab(ui, label, tft.scenes_tab == tab, || tft.scenes_tab = tab);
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
            TftMainPage::MuteGrp => {
                draw_folder_tab(ui, "mute groups", true, || {});
            }
            TftMainPage::Monitor => {
                for (tab, label) in MonitorSubTab::ALL {
                    draw_folder_tab(ui, label, tft.monitor_tab == tab, || tft.monitor_tab = tab);
                }
            }
            TftMainPage::Assign => {
                for (tab, label) in AssignSubTab::ALL {
                    draw_folder_tab(ui, label, tft.assign_tab == tab, || tft.assign_tab = tab);
                }
            }
            TftMainPage::Recorder => {
                for (tab, label) in RecorderSubTab::ALL {
                    draw_folder_tab(ui, label, tft.recorder_tab == tab, || tft.recorder_tab = tab);
                }
            }
        }
    });
    // Characteristic X32 cyan base line directly under folder tabs
    let (line_rect, _) = ui.allocate_exact_size(Vec2::new(width, 2.0_f32), Sense::hover());
    ui.painter().line_segment(
        [
            Pos2::new(line_rect.left(), line_rect.top()),
            Pos2::new(line_rect.right(), line_rect.top()),
        ],
        Stroke::new(1.5_f32, Color32::from_rgb(70, 168, 232)),
    );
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
            let selected_strip = console.selected;
            match selected_strip {
                SelectedStrip::Input(idx) => {
                    let pair_idx = idx / 2;
                    let linked = console.channels[idx].stereo_link;
                    let conflict = if console.channels[idx].insert.on {
                        console.insert_conflicts(
                            console.channels[idx].insert.fx_slot,
                            console.channels[idx].insert.side,
                            selected_strip,
                        )
                    } else {
                        None
                    };
                    let ch = &mut console.channels[idx];
                    ui.horizontal_wrapped(|ui| {
                        changed |= x32_dial(
                            ui,
                            "GAIN",
                            &mut ch.preamp.gain_db,
                            -12.0_f32,
                            60.0_f32,
                            0.0_f32,
                            "dB",
                            Color32::from_rgb(245, 175, 45),
                            38.0_f32,
                            false,
                            false,
                        )
                        .changed();
                        changed |= x32_dial(
                            ui,
                            "LOW CUT",
                            &mut ch.preamp.low_cut_freq,
                            20.0_f32,
                            400.0_f32,
                            80.0_f32,
                            "Hz",
                            Color32::from_rgb(80, 185, 250),
                            38.0_f32,
                            true,
                            false,
                        )
                        .changed();
                        changed |= x32_dial(
                            ui,
                            "DELAY",
                            &mut ch.preamp.delay_ms,
                            0.0_f32,
                            500.0_f32,
                            0.0_f32,
                            "ms",
                            Color32::from_rgb(80, 215, 140),
                            38.0_f32,
                            false,
                            false,
                        )
                        .changed();
                        let d_m = ch.preamp.delay_ms * 0.3432_f32;
                        let d_ft = d_m * 3.28084_f32;
                        ui.label(
                            RichText::new(format!("{d_m:.1} m\n{d_ft:.1} ft"))
                                .monospace()
                                .size(8.5_f32)
                                .color(Color32::from_rgb(145, 215, 175)),
                        );
                    });
                    ui.add_space(3.0_f32);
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
                        ui.separator();
                        ui.label(RichText::new("Source:").size(9.0_f32));
                        ComboBox::from_id_salt(("ch_src_override", idx))
                            .width(96.0_f32)
                            .selected_text(ch.source_override.label())
                            .show_ui(ui, |ui| {
                                for opt in ChannelSource::common_options() {
                                    if ui
                                        .selectable_value(&mut ch.source_override, opt, opt.label())
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                }
                            });
                    });
                    ui.horizontal_wrapped(|ui| {
                        if ui.selectable_label(ch.insert.on, "INS ON").clicked() {
                            ch.insert.on = !ch.insert.on;
                            changed = true;
                        }
                        if ui
                            .selectable_label(ch.insert.post_eq, if ch.insert.post_eq { "POST" } else { "PRE" })
                            .clicked()
                        {
                            ch.insert.post_eq = !ch.insert.post_eq;
                            changed = true;
                        }
                        for side in InsertSide::ALL {
                            if ui.selectable_label(ch.insert.side == side, side.label()).clicked() {
                                ch.insert.side = side;
                                changed = true;
                            }
                        }
                        for slot_i in 0..8 {
                            if ui
                                .selectable_label(ch.insert.fx_slot == slot_i, format!("F{}", slot_i + 1))
                                .clicked()
                            {
                                ch.insert.fx_slot = slot_i;
                                changed = true;
                            }
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .selectable_label(linked, format!("LINK Ch {:02}/{:02}", pair_idx * 2 + 1, pair_idx * 2 + 2))
                            .clicked()
                        {
                            console.set_channel_pair_link(pair_idx, !linked);
                            changed = true;
                        }
                        if let Some(c_lbl) = conflict {
                            ui.label(
                                RichText::new(format!("⚠ Konflikt: {c_lbl}"))
                                    .size(9.0_f32)
                                    .color(Color32::from_rgb(245, 110, 80)),
                            );
                        }
                    });
                }
                SelectedStrip::Aux(idx) => {
                    let aux = &mut console.aux_channels[idx];
                    ui.horizontal_wrapped(|ui| {
                        changed |= x32_compact_bar(
                            ui,
                            "Trim",
                            &mut aux.trim_db,
                            -12.0_f32,
                            12.0_f32,
                            0.0_f32,
                            "dB",
                            Color32::from_rgb(80, 185, 250),
                            true,
                            110.0_f32,
                        )
                        .changed();
                        ui.label("Source:");
                        ComboBox::from_id_salt(("aux_src_override", idx))
                            .width(105.0_f32)
                            .selected_text(aux.source_override.label())
                            .show_ui(ui, |ui| {
                                for opt in ChannelSource::common_options() {
                                    if ui
                                        .selectable_value(&mut aux.source_override, opt, opt.label())
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                }
                            });
                    });
                }
                SelectedStrip::MixBus(idx) => {
                    let pair_idx = idx / 2;
                    let linked = console.mix_buses[idx].stereo_link;
                    let conflict = if console.mix_buses[idx].insert.on {
                        console.insert_conflicts(
                            console.mix_buses[idx].insert.fx_slot,
                            console.mix_buses[idx].insert.side,
                            selected_strip,
                        )
                    } else {
                        None
                    };
                    let bus = &mut console.mix_buses[idx];
                    ui.horizontal_wrapped(|ui| {
                        if ui.selectable_label(bus.insert.on, "INS ON").clicked() {
                            bus.insert.on = !bus.insert.on;
                            changed = true;
                        }
                        if ui
                            .selectable_label(bus.insert.post_eq, if bus.insert.post_eq { "POST" } else { "PRE" })
                            .clicked()
                        {
                            bus.insert.post_eq = !bus.insert.post_eq;
                            changed = true;
                        }
                        for side in InsertSide::ALL {
                            if ui.selectable_label(bus.insert.side == side, side.label()).clicked() {
                                bus.insert.side = side;
                                changed = true;
                            }
                        }
                        for slot_i in 0..8 {
                            if ui
                                .selectable_label(bus.insert.fx_slot == slot_i, format!("F{}", slot_i + 1))
                                .clicked()
                            {
                                bus.insert.fx_slot = slot_i;
                                changed = true;
                            }
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .selectable_label(linked, format!("LINK Bus {:02}/{:02}", pair_idx * 2 + 1, pair_idx * 2 + 2))
                            .clicked()
                        {
                            console.set_bus_pair_link(pair_idx, !linked);
                            changed = true;
                        }
                        if let Some(c_lbl) = conflict {
                            ui.label(
                                RichText::new(format!("⚠ Konflikt: {c_lbl}"))
                                    .size(9.0_f32)
                                    .color(Color32::from_rgb(245, 110, 80)),
                            );
                        }
                    });
                }
                SelectedStrip::Matrix(idx) => {
                    let mtx = &mut console.matrices[idx];
                    ui.horizontal_wrapped(|ui| {
                        if ui.selectable_label(mtx.insert.on, "INS ON").clicked() {
                            mtx.insert.on = !mtx.insert.on;
                            changed = true;
                        }
                        if ui
                            .selectable_label(mtx.insert.post_eq, if mtx.insert.post_eq { "POST" } else { "PRE" })
                            .clicked()
                        {
                            mtx.insert.post_eq = !mtx.insert.post_eq;
                            changed = true;
                        }
                        for side in InsertSide::ALL {
                            if ui.selectable_label(mtx.insert.side == side, side.label()).clicked() {
                                mtx.insert.side = side;
                                changed = true;
                            }
                        }
                        for slot_i in 0..8 {
                            if ui
                                .selectable_label(mtx.insert.fx_slot == slot_i, format!("F{}", slot_i + 1))
                                .clicked()
                            {
                                mtx.insert.fx_slot = slot_i;
                                changed = true;
                            }
                        }
                    });
                }
                SelectedStrip::MainLr | SelectedStrip::MainMc => {
                    let is_mc = selected_strip == SelectedStrip::MainMc;
                    let ins = if is_mc {
                        &mut console.main_bus.mc_insert
                    } else {
                        &mut console.main_bus.lr_insert
                    };
                    ui.horizontal_wrapped(|ui| {
                        ui.label(if is_mc { "Main M/C Insert:" } else { "Main LR Insert:" });
                        if ui.selectable_label(ins.on, "INS ON").clicked() {
                            ins.on = !ins.on;
                            changed = true;
                        }
                        if ui
                            .selectable_label(ins.post_eq, if ins.post_eq { "POST" } else { "PRE" })
                            .clicked()
                        {
                            ins.post_eq = !ins.post_eq;
                            changed = true;
                        }
                        for side in InsertSide::ALL {
                            if ui.selectable_label(ins.side == side, side.label()).clicked() {
                                ins.side = side;
                                changed = true;
                            }
                        }
                        for slot_i in 0..8 {
                            if ui
                                .selectable_label(ins.fx_slot == slot_i, format!("F{}", slot_i + 1))
                                .clicked()
                            {
                                ins.fx_slot = slot_i;
                                changed = true;
                            }
                        }
                    });
                }
                _ => {
                    ui.label("Config / Insert für gewählten Strip nicht verfügbar.");
                }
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
                                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(36, 48, 68)))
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
            match console.selected {
                SelectedStrip::Input(idx) => {
                    let ch = &mut console.channels[idx];
                    ui.horizontal_wrapped(|ui| {
                        ui.vertical(|ui| {
                            if ui.selectable_label(ch.main_st, if console.lcr_pan_mode { "LCR Main Bus" } else { "Stereo Main LR" }).clicked() {
                                ch.main_st = !ch.main_st;
                                changed = true;
                            }
                            changed |= x32_dial(
                                ui,
                                if console.lcr_pan_mode { "LCR PAN" } else { "PAN" },
                                &mut ch.pan,
                                -1.0_f32,
                                1.0_f32,
                                0.0_f32,
                                "Pan",
                                Color32::from_rgb(80, 185, 250),
                                42.0_f32,
                                false,
                                true,
                            )
                            .changed();
                        });
                        ui.add_space(12.0_f32);
                        ui.vertical(|ui| {
                            if ui.selectable_label(ch.main_mono, "Mono / Center").clicked() {
                                ch.main_mono = !ch.main_mono;
                                changed = true;
                            }
                            changed |= x32_dial(
                                ui,
                                "M/C LVL",
                                &mut ch.mono_level,
                                0.0_f32,
                                1.0_f32,
                                0.75_f32,
                                "dB_fader",
                                Color32::from_rgb(80, 215, 140),
                                42.0_f32,
                                false,
                                false,
                            )
                            .changed();
                        });
                    });
                }
                SelectedStrip::Aux(idx) => {
                    let aux = &mut console.aux_channels[idx];
                    ui.horizontal_wrapped(|ui| {
                        if ui.selectable_label(aux.main_st, "Main LR").clicked() {
                            aux.main_st = !aux.main_st;
                            changed = true;
                        }
                        if ui.selectable_label(aux.main_mono, "Main M/C").clicked() {
                            aux.main_mono = !aux.main_mono;
                            changed = true;
                        }
                        changed |= x32_dial(ui, "PAN", &mut aux.pan, -1.0_f32, 1.0_f32, 0.0_f32, "Pan", Color32::from_rgb(80, 185, 250), 40.0_f32, false, true).changed();
                    });
                }
                SelectedStrip::MixBus(idx) => {
                    let bus = &mut console.mix_buses[idx];
                    ui.horizontal_wrapped(|ui| {
                        if ui.selectable_label(bus.main_st, "Main LR").clicked() {
                            bus.main_st = !bus.main_st;
                            changed = true;
                        }
                        if ui.selectable_label(bus.main_mono, "Main M/C").clicked() {
                            bus.main_mono = !bus.main_mono;
                            changed = true;
                        }
                        changed |= x32_dial(ui, "PAN", &mut bus.pan, -1.0_f32, 1.0_f32, 0.0_f32, "Pan", Color32::from_rgb(80, 185, 250), 40.0_f32, false, true).changed();
                    });
                }
                SelectedStrip::FxReturn(idx) => {
                    let rtn = &mut console.fx_returns[idx];
                    ui.horizontal_wrapped(|ui| {
                        if ui.selectable_label(rtn.main_st, "Main LR").clicked() {
                            rtn.main_st = !rtn.main_st;
                            changed = true;
                        }
                        changed |= x32_dial(ui, "PAN", &mut rtn.pan, -1.0_f32, 1.0_f32, 0.0_f32, "Pan", Color32::from_rgb(80, 185, 250), 40.0_f32, false, true).changed();
                    });
                }
                _ => {
                    ui.label("Main-Bus-Zuweisung für gewählten Strip nicht aktiv.");
                }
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
        return render_non_input_overview(ui, console, tft);
    };

    let busses_w = (avail_w * 0.21_f32).clamp(68.0_f32, 108.0_f32);
    let flow_w = (avail_w - busses_w - 6.0_f32).max(200.0_f32);
    let block_gap = 4.0_f32;
    let block_w = ((flow_w - block_gap * 5.0_f32) / 6.0_f32).max(34.0_f32);
    let block_h = 78.0_f32;

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0_f32;

        // Left: 6 connected signal-flow blocks + SAFE/DCA/Mute Group strip + Scribble editor
        ui.vertical(|ui| {
            ui.set_width(flow_w);
            ui.spacing_mut().item_spacing.y = 4.0_f32;

            {
                let ch = &console.channels[idx];
                let gain_txt = format!("{:+.1}", ch.preamp.gain_db);
                let gate_txt = format!("{:.1}", ch.gate.threshold_db);
                let dyn_txt = format!("{:.1}", ch.dynamics.threshold_db);
                let pan_p = (ch.pan * 100.0_f32).round() as i32;
                let pan_txt = if pan_p == 0 {
                    "LR C".to_string()
                } else if pan_p < 0 {
                    format!("L{}", -pan_p)
                } else {
                    format!("R{pan_p}")
                };

                let row_resp = ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = block_gap;
                    let painter = ui.painter();
                    let cy = ui.cursor().top() + 27.0_f32;
                    painter.line_segment(
                        [Pos2::new(ui.cursor().left() + 8.0_f32, cy), Pos2::new(ui.cursor().left() + flow_w - 8.0_f32, cy)],
                        Stroke::new(1.5_f32, Color32::from_rgb(76, 92, 114)),
                    );

                    if draw_signal_flow_block(
                        ui,
                        "In",
                        &gain_txt,
                        Color32::from_rgb(102, 112, 126),
                        block_w,
                        block_h,
                        |p, r| {
                            let flags = [
                                ("48V", ch.preamp.phantom_48v, Color32::from_rgb(235, 72, 68)),
                                ("Ø", ch.preamp.phase_invert, Color32::from_rgb(245, 175, 45)),
                                ("Dly", ch.preamp.delay_on, Color32::from_rgb(70, 215, 120)),
                                ("LC", ch.preamp.low_cut_on, Color32::from_rgb(80, 195, 250)),
                            ];
                            for (fi, (lbl, on, col)) in flags.iter().enumerate() {
                                let y = r.top() + 7.0_f32 + fi as f32 * 11.0_f32;
                                p.circle_filled(
                                    Pos2::new(r.left() + 7.0_f32, y),
                                    2.3_f32,
                                    if *on { *col } else { Color32::from_rgb(38, 44, 54) },
                                );
                                p.text(
                                    Pos2::new(r.left() + 13.0_f32, y),
                                    Align2::LEFT_CENTER,
                                    *lbl,
                                    FontId::monospace(7.5_f32),
                                    if *on { Color32::from_rgb(230, 236, 245) } else { Color32::from_rgb(108, 118, 134) },
                                );
                            }
                        },
                    ) {
                        tft.home_tab = HomeSubTab::Config;
                    }

                    if draw_signal_flow_block(
                        ui,
                        "Gate",
                        &gate_txt,
                        if ch.gate.on {
                            Color32::from_rgb(56, 152, 216)
                        } else {
                            Color32::from_rgb(66, 82, 102)
                        },
                        block_w,
                        block_h,
                        |p, r| {
                            let plot = r.shrink(5.0_f32);
                            let col = if ch.gate.on {
                                Color32::from_rgb(85, 225, 140)
                            } else {
                                Color32::from_rgb(100, 114, 132)
                            };
                            let th_norm = ((ch.gate.threshold_db + 80.0_f32) / 80.0_f32).clamp(0.12_f32, 0.88_f32);
                            let p0 = Pos2::new(plot.left(), plot.bottom());
                            let p1 = Pos2::new(
                                plot.left() + th_norm * plot.width(),
                                plot.bottom() - th_norm * 0.35_f32 * plot.height(),
                            );
                            let p2 = Pos2::new(
                                plot.left() + th_norm * plot.width(),
                                plot.bottom() - th_norm * plot.height(),
                            );
                            let p3 = Pos2::new(plot.right(), plot.top());
                            p.add(egui::Shape::line(vec![p0, p1, p2, p3], Stroke::new(1.6_f32, col)));
                        },
                    ) {
                        tft.home_tab = HomeSubTab::Gate;
                    }

                    if draw_signal_flow_block(
                        ui,
                        "Ins",
                        if ch.insert.on { "ON" } else { "OFF" },
                        if ch.insert.on {
                            Color32::from_rgb(68, 156, 172)
                        } else {
                            Color32::from_rgb(66, 82, 102)
                        },
                        block_w,
                        block_h,
                        |p, r| {
                            p.text(
                                Pos2::new(r.center().x, r.top() + 14.0_f32),
                                Align2::CENTER_CENTER,
                                format!("FX{}", ch.insert.fx_slot + 1),
                                FontId::monospace(9.5_f32),
                                if ch.insert.on {
                                    Color32::from_rgb(95, 215, 235)
                                } else {
                                    Color32::from_rgb(115, 126, 142)
                                },
                            );
                            p.text(
                                Pos2::new(r.center().x, r.bottom() - 12.0_f32),
                                Align2::CENTER_CENTER,
                                if ch.insert.on { "ACTIVE" } else { "BYP" },
                                FontId::monospace(7.5_f32),
                                Color32::from_rgb(160, 175, 195),
                            );
                        },
                    ) {
                        tft.home_tab = HomeSubTab::Config;
                    }

                    if draw_signal_flow_block(
                        ui,
                        "EQ",
                        if ch.eq.on { "ON" } else { "OFF" },
                        if ch.eq.on {
                            Color32::from_rgb(232, 162, 42)
                        } else {
                            Color32::from_rgb(66, 82, 102)
                        },
                        block_w,
                        block_h,
                        |p, r| {
                            let plot = r.shrink(4.0_f32);
                            let mid_y = plot.center().y;
                            p.line_segment(
                                [Pos2::new(plot.left(), mid_y), Pos2::new(plot.right(), mid_y)],
                                Stroke::new(1.0_f32, Color32::from_rgb(48, 66, 92)),
                            );
                            let fill_col = if ch.eq.on {
                                Color32::from_rgba_unmultiplied(238, 138, 42, 120)
                            } else {
                                Color32::from_rgba_unmultiplied(120, 130, 145, 70)
                            };
                            let line_col = if ch.eq.on {
                                Color32::from_rgb(248, 175, 58)
                            } else {
                                Color32::from_rgb(125, 135, 150)
                            };
                            let steps = 22usize;
                            let mut pts = Vec::with_capacity(steps);
                            let w_step = (plot.width() / steps as f32).max(1.5_f32);
                            for i in 0..steps {
                                let t = i as f32 / (steps - 1) as f32;
                                let f = 20.0_f32 * (1000.0_f32).powf(t);
                                let mut db = 0.0_f32;
                                if ch.eq.on {
                                    for b in &ch.eq.bands {
                                        db += Biquad::magnitude_db_at(b, f, SAMPLE_RATE);
                                    }
                                }
                                let x = plot.left() + t * plot.width();
                                let y = mid_y - (db.clamp(-15.0_f32, 15.0_f32) / 15.0_f32) * (plot.height() * 0.45_f32);
                                p.line_segment([Pos2::new(x, mid_y), Pos2::new(x, y)], Stroke::new(w_step, fill_col));
                                pts.push(Pos2::new(x, y));
                            }
                            p.add(egui::Shape::line(pts, Stroke::new(1.5_f32, line_col)));
                        },
                    ) {
                        tft.home_tab = HomeSubTab::Eq;
                    }

                    if draw_signal_flow_block(
                        ui,
                        "Dynamics",
                        &dyn_txt,
                        if ch.dynamics.on {
                            Color32::from_rgb(56, 178, 218)
                        } else {
                            Color32::from_rgb(66, 82, 102)
                        },
                        block_w,
                        block_h,
                        |p, r| {
                            let plot = r.shrink(5.0_f32);
                            let col = if ch.dynamics.on {
                                Color32::from_rgb(248, 185, 58)
                            } else {
                                Color32::from_rgb(100, 114, 132)
                            };
                            let th_norm = ((ch.dynamics.threshold_db + 60.0_f32) / 60.0_f32).clamp(0.15_f32, 0.85_f32);
                            let p0 = Pos2::new(plot.left(), plot.bottom());
                            let p1 = Pos2::new(
                                plot.left() + th_norm * plot.width(),
                                plot.bottom() - th_norm * plot.height(),
                            );
                            let slope = 1.0_f32 / ch.dynamics.ratio.max(1.0_f32);
                            let p2 = Pos2::new(
                                plot.right(),
                                p1.y - (1.0_f32 - th_norm) * plot.height() * slope,
                            );
                            p.add(egui::Shape::line(vec![p0, p1, p2], Stroke::new(1.6_f32, col)));
                            let gr = (meters.ch_comp_gr_db[idx].clamp(0.0_f32, 24.0_f32) / 24.0_f32) * plot.height();
                            if gr > 0.5_f32 {
                                p.rect_filled(
                                    Rect::from_min_max(
                                        Pos2::new(plot.right() - 4.0_f32, plot.top()),
                                        Pos2::new(plot.right(), plot.top() + gr),
                                    ),
                                    1.0_f32,
                                    Color32::from_rgb(245, 130, 42),
                                );
                            }
                        },
                    ) {
                        tft.home_tab = HomeSubTab::Dyn;
                    }

                    if draw_signal_flow_block(
                        ui,
                        "Out",
                        &pan_txt,
                        Color32::from_rgb(225, 122, 42),
                        block_w,
                        block_h,
                        |p, r| {
                            let db = fader_to_db(ch.fader);
                            p.text(
                                Pos2::new(r.center().x, r.top() + 14.0_f32),
                                Align2::CENTER_CENTER,
                                if db.is_finite() { format!("{db:+.1}") } else { "-inf".into() },
                                FontId::monospace(9.5_f32),
                                Color32::WHITE,
                            );
                            p.text(
                                Pos2::new(r.center().x, r.bottom() - 12.0_f32),
                                Align2::CENTER_CENTER,
                                if ch.main_mono { "ST+MC" } else if ch.main_st { "MAIN LR" } else { "NO LR" },
                                FontId::monospace(7.5_f32),
                                Color32::from_rgb(165, 200, 235),
                            );
                        },
                    ) {
                        tft.home_tab = HomeSubTab::Main;
                    }
                });
                let _ = row_resp;
            }

            // SAFE / DCA 1-8 / Mute Groups 1-6 horizontal bar (photo match)
            let ch = &mut console.channels[idx];
            egui::Frame::new()
                .fill(Color32::from_rgb(16, 26, 42))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(38, 58, 88)))
                .corner_radius(2.5_f32)
                .inner_margin(egui::Margin::symmetric(4, 3))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0_f32;
                        let s = &console.recall_safes;
                        let is_safe = s.routing
                            || s.main_lr
                            || s.fx_rack
                            || s.monitor
                            || s.bus_masters
                            || s.dcas
                            || s.mute_groups;
                        let safe_btn = egui::Button::new(
                            RichText::new("SAFE").monospace().size(8.0_f32).color(if is_safe {
                                Color32::from_rgb(14, 16, 20)
                            } else {
                                Color32::from_rgb(175, 188, 204)
                            }),
                        )
                        .fill(if is_safe {
                            Color32::from_rgb(245, 180, 48)
                        } else {
                            Color32::from_rgb(30, 44, 68)
                        })
                        .min_size(Vec2::new(34.0_f32, 15.0_f32));
                        if ui.add(safe_btn).on_hover_text("Recall Safes öffnen (SCENES -> param safe)").clicked() {
                            tft.page = TftMainPage::Scenes;
                            tft.scenes_tab = ScenesSubTab::ParamSafe;
                        }

                        ui.label(RichText::new("DCA").size(8.0_f32).color(Color32::from_rgb(160, 178, 200)));
                        for d in 0..8 {
                            let on = (ch.dca_mask & (1 << d)) != 0;
                            let b = egui::Button::new(
                                RichText::new(format!("{}", d + 1)).monospace().size(8.0_f32).color(if on {
                                    Color32::from_rgb(14, 16, 20)
                                } else {
                                    Color32::from_rgb(165, 180, 200)
                                }),
                            )
                            .fill(if on {
                                Color32::from_rgb(242, 150, 44)
                            } else {
                                Color32::from_rgb(28, 42, 64)
                            })
                            .min_size(Vec2::new(14.0_f32, 15.0_f32));
                            if ui.add(b).clicked() {
                                ch.dca_mask ^= 1 << d;
                                changed = true;
                            }
                        }

                        ui.add_space(4.0_f32);
                        ui.label(RichText::new("MG").size(8.0_f32).color(Color32::from_rgb(160, 178, 200)));
                        for m in 0..6 {
                            let on = (ch.mute_group_mask & (1 << m)) != 0;
                            let b = egui::Button::new(
                                RichText::new(format!("{}", m + 1)).monospace().size(8.0_f32).color(if on {
                                    Color32::WHITE
                                } else {
                                    Color32::from_rgb(165, 180, 200)
                                }),
                            )
                            .fill(if on {
                                Color32::from_rgb(225, 72, 68)
                            } else {
                                Color32::from_rgb(28, 42, 64)
                            })
                            .min_size(Vec2::new(14.0_f32, 15.0_f32));
                            if ui.add(b).clicked() {
                                ch.mute_group_mask ^= 1 << m;
                                changed = true;
                            }
                        }
                    });
                });

            // Scribble name + color swatches
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Name:").size(9.0_f32));
                if ui
                    .add(egui::TextEdit::singleline(&mut ch.scribble.name).desired_width(72.0_f32))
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
                            Stroke::new(1.5_f32, Color32::WHITE)
                        } else {
                            Stroke::NONE
                        })
                        .min_size(Vec2::new(12.0_f32, 12.0_f32));
                    if ui.add(btn).clicked() {
                        ch.scribble.color = col;
                        changed = true;
                    }
                }
                changed |= ui.checkbox(&mut ch.scribble.inverted, "Inv").changed();
            });
        });

        // Right: Busses 1-16 live horizontal send stack
        let (b_rect, b_resp) = ui.allocate_exact_size(Vec2::new(busses_w, 124.0_f32), Sense::click());
        if ui.is_rect_visible(b_rect) {
            let p = ui.painter();
            p.rect_filled(b_rect, 2.5_f32, Color32::from_rgb(14, 24, 40));
            p.rect_stroke(
                b_rect,
                2.5_f32,
                Stroke::new(
                    1.0_f32,
                    if b_resp.hovered() {
                        Color32::from_rgb(95, 185, 245)
                    } else {
                        Color32::from_rgb(38, 60, 90)
                    },
                ),
                StrokeKind::Inside,
            );
            p.text(
                Pos2::new(b_rect.center().x, b_rect.top() + 7.0_f32),
                Align2::CENTER_CENTER,
                "Busses",
                FontId::proportional(8.5_f32),
                Color32::from_rgb(200, 218, 240),
            );
            let ch = &console.channels[idx];
            let list_top = b_rect.top() + 14.0_f32;
            let row_h = ((b_rect.height() - 16.0_f32) / 16.0_f32).max(5.5_f32);
            for b in 0..16 {
                let y = list_top + b as f32 * row_h;
                let row_r = Rect::from_min_size(
                    Pos2::new(b_rect.left() + 3.0_f32, y),
                    Vec2::new(b_rect.width() - 6.0_f32, row_h - 1.0_f32),
                );
                p.text(
                    Pos2::new(row_r.left() + 8.0_f32, row_r.center().y),
                    Align2::RIGHT_CENTER,
                    format!("{}", b + 1),
                    FontId::monospace(6.0_f32),
                    Color32::from_rgb(140, 160, 184),
                );
                let bar_bg = Rect::from_min_max(
                    Pos2::new(row_r.left() + 11.0_f32, row_r.top() + 0.5_f32),
                    Pos2::new(row_r.right(), row_r.bottom() - 0.5_f32),
                );
                p.rect_filled(bar_bg, 0.5_f32, Color32::from_rgb(24, 38, 58));
                let s = &ch.sends[b];
                if s.on && s.level > 0.01_f32 {
                    let fill_w = (bar_bg.width() * s.level.clamp(0.0_f32, 1.0_f32)).max(2.0_f32);
                    let fill_r = Rect::from_min_size(bar_bg.min, Vec2::new(fill_w, bar_bg.height()));
                    p.rect_filled(fill_r, 0.5_f32, Color32::from_rgb(245, 168, 44));
                }
            }
        }
        if b_resp.on_hover_text("Bus Sends 1-16 öffnen").clicked() {
            tft.home_tab = HomeSubTab::Sends;
        }
    });

    changed
}

fn render_non_input_overview(
    ui: &mut Ui,
    console: &mut ConsoleState,
    tft: &mut TftUiState,
) -> bool {
    let mut changed = false;
    let (title, scrib, fader_val, pan_opt, has_eq, has_dyn, has_sends) = match console.selected {
        SelectedStrip::Aux(i) => (
            format!("AUX IN {}", i + 1),
            &mut console.aux_channels[i].scribble,
            console.aux_channels[i].fader,
            Some(console.aux_channels[i].pan),
            true,
            false,
            true,
        ),
        SelectedStrip::FxReturn(i) => (
            format!("FX RETURN {}", i + 1),
            &mut console.fx_returns[i].scribble,
            console.fx_returns[i].fader,
            Some(console.fx_returns[i].pan),
            true,
            false,
            true,
        ),
        SelectedStrip::MixBus(i) => (
            format!("MIX BUS {:02}", i + 1),
            &mut console.mix_buses[i].scribble,
            console.mix_buses[i].fader,
            Some(console.mix_buses[i].pan),
            true,
            true,
            false,
        ),
        SelectedStrip::Matrix(i) => (
            format!("MATRIX {}", i + 1),
            &mut console.matrices[i].scribble,
            console.matrices[i].fader,
            None,
            true,
            true,
            false,
        ),
        SelectedStrip::MainLr => (
            "MAIN LR".to_string(),
            &mut console.main_bus.lr_scribble,
            console.main_bus.lr_fader,
            Some(console.main_bus.lr_pan),
            true,
            true,
            false,
        ),
        SelectedStrip::MainMc => (
            "MAIN M/C".to_string(),
            &mut console.main_bus.mc_scribble,
            console.main_bus.mc_fader,
            None,
            true,
            true,
            false,
        ),
        SelectedStrip::Dca(i) => (
            format!("DCA GROUP {}", i + 1),
            &mut console.dcas[i].scribble,
            console.dcas[i].fader,
            None,
            false,
            false,
            false,
        ),
        SelectedStrip::Input(_) => return false,
    };

    changed |= render_recessed_block(ui, &title, |ui| {
        let mut inner_changed = false;
        let db = fader_to_db(fader_val);
        let db_str = if db.is_finite() { format!("{db:+.1} dB") } else { "-inf dB".to_string() };
        let pan_str = pan_opt
            .map(|p| format!(" | Pan {:+.0}%", p * 100.0_f32))
            .unwrap_or_default();
        ui.label(
            RichText::new(format!("Fader: {db_str}{pan_str}"))
                .monospace()
                .size(10.5_f32)
                .color(Color32::from_rgb(240, 195, 70)),
        );
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Name:").size(9.5_f32));
            if ui
                .add(egui::TextEdit::singleline(&mut scrib.name).desired_width(88.0_f32))
                .changed()
            {
                inner_changed = true;
            }
            for col in ScribbleColor::ALL {
                let [r, g, b] = col.rgb();
                let active = scrib.color == col;
                let btn = egui::Button::new(" ")
                    .fill(Color32::from_rgb(r, g, b))
                    .stroke(if active { Stroke::new(1.5_f32, Color32::WHITE) } else { Stroke::NONE })
                    .min_size(Vec2::new(13.0_f32, 13.0_f32));
                if ui.add(btn).clicked() {
                    scrib.color = col;
                    inner_changed = true;
                }
            }
            inner_changed |= ui.checkbox(&mut scrib.inverted, "Inv").changed();
        });
        ui.horizontal_wrapped(|ui| {
            if has_eq && ui.button("EQ öffnen").clicked() {
                tft.home_tab = HomeSubTab::Eq;
            }
            if has_dyn && ui.button("Dynamics öffnen").clicked() {
                tft.home_tab = HomeSubTab::Dyn;
            }
            if has_sends && ui.button("Sends öffnen").clicked() {
                tft.home_tab = HomeSubTab::Sends;
            }
        });
        inner_changed
    });
    changed
}

fn draw_signal_flow_block(
    ui: &mut Ui,
    title: &str,
    value_txt: &str,
    footer_col: Color32,
    w: f32,
    h: f32,
    draw_body: impl FnOnce(&egui::Painter, Rect),
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        p.rect_filled(rect, 3.0_f32, Color32::from_rgb(13, 22, 38));
        p.rect_stroke(
            rect,
            3.0_f32,
            Stroke::new(
                1.0_f32,
                if resp.hovered() {
                    Color32::from_rgb(105, 195, 250)
                } else {
                    Color32::from_rgb(48, 68, 96)
                },
            ),
            StrokeKind::Inside,
        );

        let footer_h = 22.0_f32;
        let top_rect = Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.bottom() - footer_h));
        draw_body(p, top_rect);

        let hdr_rect = Rect::from_min_size(
            Pos2::new(rect.left(), rect.bottom() - footer_h),
            Vec2::new(rect.width(), 10.5_f32),
        );
        p.rect_filled(hdr_rect, 0.0_f32, footer_col);
        p.text(
            hdr_rect.center(),
            Align2::CENTER_CENTER,
            title,
            FontId::proportional(7.5_f32),
            Color32::from_rgb(14, 16, 20),
        );

        let val_rect = Rect::from_min_max(
            Pos2::new(rect.left(), hdr_rect.bottom()),
            rect.max,
        );
        p.rect_filled(val_rect, 1.0_f32, Color32::from_rgb(26, 40, 62));
        p.text(
            val_rect.center(),
            Align2::CENTER_CENTER,
            value_txt,
            FontId::monospace(8.0_f32),
            Color32::from_rgb(232, 240, 250),
        );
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
        Stroke::new(1.0_f32, Color32::from_rgb(42, 66, 98)),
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
        Stroke::new(1.0_f32, Color32::from_rgb(40, 58, 82)),
    );

    let thx = db_to_p(gate.threshold_db, 0.0).x;
    p.line_segment(
        [Pos2::new(thx, rect.top() + 4.0), Pos2::new(thx, rect.bottom() - 4.0)],
        Stroke::new(1.0_f32, Color32::from_rgb(90, 140, 190)),
    );

    let mut pts = Vec::with_capacity(49);
    for i in 0..=48 {
        let x_db = -80.0 + (i as f32 / 48.0) * 80.0;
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
    p.add(egui::Shape::line(pts, Stroke::new(2.0_f32, col)));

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
        Stroke::new(1.0_f32, Color32::from_rgb(42, 66, 98)),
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
            Stroke::new(0.8_f32, Color32::from_rgb(20, 34, 54)),
        );
        p.line_segment(
            [Pos2::new(rect.left() + 4.0, p_y), Pos2::new(rect.right() - 4.0, p_y)],
            Stroke::new(0.8_f32, Color32::from_rgb(20, 34, 54)),
        );
    }

    p.line_segment(
        [db_to_p(-60.0, -60.0), db_to_p(0.0, 0.0)],
        Stroke::new(1.0_f32, Color32::from_rgb(46, 68, 96)),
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
        Stroke::new(1.0_f32, Color32::from_rgb(90, 140, 190)),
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
    p.add(egui::Shape::line(pts, Stroke::new(2.0_f32, col)));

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
        Stroke::new(1.0_f32, Color32::from_rgb(42, 68, 102)),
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
            Stroke::new(0.8_f32, Color32::from_rgb(20, 34, 54)),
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
            Stroke::new(if db == 0.0 { 1.1 } else { 0.8_f32 }, col),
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
    let plot_h_inner = (plot_bot - (rect.top() + pad_t)).max(20.0_f32);
    if tft.eq_rta_mode != 0 {
        let src_lbl = if !console.rta_follow_selected {
            "RTA: AUS (Follow)".to_string()
        } else {
            match console.selected {
                SelectedStrip::Input(i) => format!("RTA: CH {:02}", i + 1),
                SelectedStrip::Aux(i) => format!("RTA: AUX {}", i + 1),
                SelectedStrip::FxReturn(i) => format!("RTA: FX{} RTN", i + 1),
                SelectedStrip::MixBus(i) => format!("RTA: BUS {:02}", i + 1),
                SelectedStrip::Matrix(i) => format!("RTA: MTX {}", i + 1),
                SelectedStrip::MainLr => "RTA: MAIN LR".to_string(),
                SelectedStrip::MainMc => "RTA: MAIN M/C".to_string(),
                SelectedStrip::Dca(i) => format!("RTA: DCA {}", i + 1),
            }
        };
        painter.text(
            Pos2::new(rect.right() - pad_r - 2.0_f32, rect.top() + pad_t + 1.0_f32),
            Align2::RIGHT_TOP,
            src_lbl,
            FontId::monospace(8.0_f32),
            Color32::from_rgba_unmultiplied(110, 225, 245, 200),
        );
    }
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
            Stroke::new(1.5_f32, Color32::from_rgb(65, 220, 245)),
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

    // High-resolution 120-point curve + color-coded per-band response fill & traces
    const STEPS: usize = 120;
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
            Stroke::new(1.3_f32, Color32::from_rgba_unmultiplied(120, 210, 245, 175)),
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
                    if is_sel { 1.4 } else { 1.0_f32 },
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
    painter.add(egui::Shape::line(sum_pts, Stroke::new(2.3_f32, curve_col)));

    for (idx, b) in bands.iter().enumerate() {
        let p = Pos2::new(freq_to_x(b.freq), db_to_y(b.gain_db));
        let is_sel = idx == tft.active_eq_band;
        let col = EQ_BAND_COLORS[idx % EQ_BAND_COLORS.len()];
        if is_sel {
            painter.circle_stroke(
                p,
                8.5,
                Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 180)),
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
    console: &ConsoleState,
    meters: &MeterSnapshot,
    tft: &mut TftUiState,
    avail_w: f32,
) {
    match tft.meters_tab {
        MetersSubTab::Channel => {
            let mw = ((avail_w - 50.0_f32) / 16.0_f32).clamp(6.0_f32, 13.0_f32);
            for bank in 0..2 {
                let start = bank * 16;
                ui.label(RichText::new(format!("Input Channels {:02} - {:02} (Pre/Post + GR)", start + 1, start + 16)).size(9.0_f32));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0_f32;
                    for offset in 0..16 {
                        let i = start + offset;
                        ui.vertical(|ui| {
                            level_meter_vertical(ui, meters.ch_post_db[i], mw, 48.0_f32);
                            let gr = meters.ch_comp_gr_db[i] + meters.ch_gate_gr_db[i];
                            let col = if gr > 0.5_f32 {
                                Color32::from_rgb(245, 120, 45)
                            } else {
                                Color32::from_rgb(165, 180, 200)
                            };
                            ui.label(RichText::new(format!("{:02}", i + 1)).monospace().size(7.5_f32).color(col));
                        });
                    }
                });
            }
        }
        MetersSubTab::MixBus => {
            ui.label(RichText::new("Mix Bus 1 - 16 & Matrix 1 - 6").size(10.0_f32));
            ui.horizontal_wrapped(|ui| {
                for b in 0..16 {
                    ui.vertical(|ui| {
                        level_meter_vertical(ui, meters.bus_db[b], 10.0_f32, 76.0_f32);
                        ui.label(RichText::new(format!("B{}", b + 1)).size(8.0_f32));
                    });
                }
                ui.separator();
                for m in 0..6 {
                    ui.vertical(|ui| {
                        level_meter_vertical(ui, meters.matrix_db[m], 10.0_f32, 76.0_f32);
                        let col = if meters.matrix_comp_gr_db[m] > 0.5_f32 {
                            Color32::from_rgb(245, 130, 50)
                        } else {
                            Color32::from_rgb(180, 195, 215)
                        };
                        ui.label(RichText::new(format!("M{}", m + 1)).size(8.0_f32).color(col));
                    });
                }
            });
        }
        MetersSubTab::AuxFx => {
            ui.label(RichText::new("Aux 1-8 & FX Returns 1-4").size(10.0_f32));
            ui.horizontal_wrapped(|ui| {
                for a in 0..8 {
                    ui.vertical(|ui| {
                        level_meter_vertical(ui, meters.aux_db[a], 11.0_f32, 76.0_f32);
                        ui.label(RichText::new(format!("A{}", a + 1)).size(8.0_f32));
                    });
                }
                ui.separator();
                for f in 0..4 {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            level_meter_vertical(ui, meters.fx_rtn_db[f][0], 9.0_f32, 76.0_f32);
                            level_meter_vertical(ui, meters.fx_rtn_db[f][1], 9.0_f32, 76.0_f32);
                        });
                        ui.label(RichText::new(format!("FX{}", f + 1)).size(8.0_f32));
                    });
                }
            });
        }
        MetersSubTab::InOut => {
            ui.label(RichText::new("Out 1–16, Aux Out 1–6, Main LR/MC, PA & Wedges").size(9.0_f32));
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0_f32;
                for i in 0..16 {
                    ui.vertical(|ui| {
                        level_meter_vertical(ui, meters.out16_db[i], 8.5_f32, 46.0_f32);
                        ui.label(RichText::new(format!("O{:02}", i + 1)).monospace().size(7.0_f32));
                    });
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0_f32;
                for i in 0..6 {
                    ui.vertical(|ui| {
                        level_meter_vertical(ui, meters.aux_out_db[i], 9.0_f32, 46.0_f32);
                        ui.label(RichText::new(format!("AX{}", i + 1)).monospace().size(7.0_f32));
                    });
                }
                ui.separator();
                for (lbl, db) in [
                    ("L", meters.main_lr_db[0]),
                    ("R", meters.main_lr_db[1]),
                    ("M/C", meters.main_mc_db),
                    ("PAL", meters.main_pa_db[0]),
                    ("PAR", meters.main_pa_db[1]),
                    ("W1", meters.wedge_db[0]),
                    ("W2", meters.wedge_db[1]),
                    ("W3", meters.wedge_db[2]),
                    ("W4", meters.wedge_db[3]),
                ] {
                    ui.vertical(|ui| {
                        level_meter_vertical(ui, db, 9.5_f32, 46.0_f32);
                        ui.label(RichText::new(lbl).monospace().size(7.0_f32));
                    });
                }
            });
        }
        MetersSubTab::Rta => {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("Source: {:?} {}", console.selected, if tft.rta_peak_hold_on { "| Peak Hold AN" } else { "" })).size(8.5_f32).color(Color32::from_rgb(160, 200, 230)));
                ui.checkbox(&mut tft.rta_peak_hold_on, "Peak Hold");
                if ui.small_button("Reset Peaks").clicked() {
                    tft.rta_peak_hold = [-90.0_f32; 31];
                }
            });
            for i in 0..31 {
                if meters.rta_bins_db[i] > tft.rta_peak_hold[i] {
                    tft.rta_peak_hold[i] = meters.rta_bins_db[i];
                } else {
                    tft.rta_peak_hold[i] = (tft.rta_peak_hold[i] - 0.15_f32).max(meters.rta_bins_db[i]);
                }
            }
            let (rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 108.0_f32), Sense::hover());
            let p = ui.painter_at(rect);
            p.rect_filled(rect, 3.0_f32, Color32::from_rgb(8, 15, 26));
            let bw = (rect.width() - 10.0_f32) / 31.0_f32;
            for i in 0..31 {
                let norm = ((meters.rta_bins_db[i] + 75.0_f32) / 75.0_f32).clamp(0.0_f32, 1.0_f32);
                let bh = norm * (rect.height() - 10.0_f32);
                let bar = Rect::from_min_max(
                    Pos2::new(rect.left() + 5.0_f32 + i as f32 * bw + 1.0_f32, rect.bottom() - 5.0_f32 - bh),
                    Pos2::new(rect.left() + 5.0_f32 + (i + 1) as f32 * bw - 1.0_f32, rect.bottom() - 5.0_f32),
                );
                let col = if norm > 0.82_f32 {
                    Color32::from_rgb(240, 75, 65)
                } else {
                    Color32::from_rgb(55, 205, 230)
                };
                p.rect_filled(bar, 1.0_f32, col);
                if tft.rta_peak_hold_on {
                    let pn = ((tft.rta_peak_hold[i] + 75.0_f32) / 75.0_f32).clamp(0.0_f32, 1.0_f32);
                    let py = rect.bottom() - 5.0_f32 - pn * (rect.height() - 10.0_f32);
                    p.line_segment(
                        [Pos2::new(bar.left(), py), Pos2::new(bar.right(), py)],
                        Stroke::new(1.5_f32, Color32::from_rgb(255, 215, 70)),
                    );
                }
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

fn selected_scribble_mut(console: &mut ConsoleState) -> Option<&mut ScribbleStrip> {
    match console.selected {
        SelectedStrip::Input(i) => Some(&mut console.channels[i].scribble),
        SelectedStrip::Aux(i) => Some(&mut console.aux_channels[i].scribble),
        SelectedStrip::FxReturn(i) => Some(&mut console.fx_returns[i].scribble),
        SelectedStrip::MixBus(i) => Some(&mut console.mix_buses[i].scribble),
        SelectedStrip::Matrix(i) => Some(&mut console.matrices[i].scribble),
        SelectedStrip::MainLr => Some(&mut console.main_bus.lr_scribble),
        SelectedStrip::MainMc => Some(&mut console.main_bus.mc_scribble),
        SelectedStrip::Dca(i) => Some(&mut console.dcas[i].scribble),
    }
}

fn render_utility_overlay(
    ui: &mut Ui,
    console: &mut ConsoleState,
    tft: &mut TftUiState,
    _avail_w: f32,
) -> bool {
    render_recessed_block(ui, "UTILITY — KONTEXT & SELECTIVE COPY/PASTE", |ui| {
        let mut changed = false;
        let sc = &mut tft.utility_scope;
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Scope:").size(8.5_f32).color(Color32::GRAY));
            ui.checkbox(&mut sc.preamp, "Pre");
            ui.checkbox(&mut sc.config, "Cfg");
            ui.checkbox(&mut sc.gate, "Gate");
            ui.checkbox(&mut sc.dyn_proc, "Dyn");
            ui.checkbox(&mut sc.eq, "EQ");
            ui.checkbox(&mut sc.sends, "Sends");
            ui.checkbox(&mut sc.fader_pan, "Fdr/Pan");
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(5.0_f32, 4.0_f32);
            match console.selected {
                SelectedStrip::Input(idx) => {
                    if ui.button("Copy Ch").clicked() {
                        tft.clipboard_channel = Some(console.channels[idx].clone());
                    }
                    let can_paste = tft.clipboard_channel.is_some();
                    if ui.add_enabled(can_paste, egui::Button::new("Paste Ch")).clicked() {
                        if let Some(ref src) = tft.clipboard_channel {
                            let dst = &mut console.channels[idx];
                            if sc.preamp { dst.preamp = src.preamp.clone(); }
                            if sc.config { dst.scribble = src.scribble.clone(); dst.source_override = src.source_override; }
                            if sc.gate { dst.gate = src.gate.clone(); }
                            if sc.dyn_proc { dst.dynamics = src.dynamics.clone(); }
                            if sc.eq { dst.eq = src.eq.clone(); }
                            if sc.sends { dst.sends = src.sends.clone(); }
                            if sc.fader_pan { dst.fader = src.fader; dst.pan = src.pan; dst.mute = src.mute; }
                            changed = true;
                        }
                    }
                    if ui.button("Reset Gate & Dyn").clicked() {
                        console.channels[idx].gate = GateConfig::default();
                        console.channels[idx].dynamics = DynamicsConfig::default();
                        changed = true;
                    }
                    if ui.button("Reset Ch").clicked() {
                        let sends = console.channels[idx].sends.clone();
                        console.channels[idx] = InputChannel::new(idx);
                        console.channels[idx].sends = sends;
                        changed = true;
                    }
                }
                SelectedStrip::MixBus(idx) => {
                    if ui.button("Copy Bus").clicked() {
                        tft.clipboard_bus = Some(console.mix_buses[idx].clone());
                    }
                    let can_paste = tft.clipboard_bus.is_some();
                    if ui.add_enabled(can_paste, egui::Button::new("Paste Bus")).clicked() {
                        if let Some(ref src) = tft.clipboard_bus {
                            let dst = &mut console.mix_buses[idx];
                            if sc.config { dst.scribble = src.scribble.clone(); }
                            if sc.dyn_proc { dst.dynamics = src.dynamics.clone(); }
                            if sc.eq { dst.eq = src.eq.clone(); }
                            if sc.fader_pan { dst.fader = src.fader; dst.pan = src.pan; dst.mute = src.mute; }
                            changed = true;
                        }
                    }
                }
                SelectedStrip::Matrix(idx) => {
                    if ui.button("Copy Mtx").clicked() {
                        tft.clipboard_mtx = Some(console.matrices[idx].clone());
                    }
                    let can_paste = tft.clipboard_mtx.is_some();
                    if ui.add_enabled(can_paste, egui::Button::new("Paste Mtx")).clicked() {
                        if let Some(ref src) = tft.clipboard_mtx {
                            let dst = &mut console.matrices[idx];
                            if sc.dyn_proc { dst.dynamics = src.dynamics.clone(); }
                            if sc.eq { dst.eq = src.eq.clone(); }
                            if sc.fader_pan { dst.fader = src.fader; dst.mute = src.mute; }
                            changed = true;
                        }
                    }
                }
                SelectedStrip::Aux(idx) => {
                    if ui.button("Copy Aux").clicked() {
                        tft.clipboard_aux = Some(console.aux_channels[idx].clone());
                    }
                    let can_paste = tft.clipboard_aux.is_some();
                    if ui.add_enabled(can_paste, egui::Button::new("Paste Aux")).clicked() {
                        if let Some(ref src) = tft.clipboard_aux {
                            let dst = &mut console.aux_channels[idx];
                            if sc.eq { dst.eq = src.eq.clone(); }
                            if sc.sends { dst.sends = src.sends.clone(); }
                            if sc.fader_pan { dst.fader = src.fader; dst.pan = src.pan; dst.mute = src.mute; }
                            changed = true;
                        }
                    }
                }
                _ => {}
            }
            if ui.button("Reset EQ (Flat)").clicked() {
                set_eq_on(console, false);
                for b in 0..6 {
                    if let Some(band) = get_eq_band_mut(console, b) {
                        band.gain_db = 0.0_f32;
                    }
                }
                changed = true;
            }
            if ui.button("Clear All Solos").clicked() {
                console.clear_all_solos();
                changed = true;
            }
            if ui.button("Schließen (Esc)").clicked() {
                tft.utility_open = false;
            }
        });
        changed
    })
}

fn render_setup_page(
    ui: &mut Ui,
    console: &mut ConsoleState,
    tft: &mut TftUiState,
    scenes: &[Scene],
    remote: &mut RemoteController,
    avail_w: f32,
) -> bool {
    let mut changed = false;
    match tft.setup_tab {
        SetupSubTab::Global => {
            changed |= render_recessed_block(ui, "CLOCK / SAMPLE RATE & SYSTEM", |ui| {
                let mut chg = false;
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Sample Rate: 48.0 kHz (Internal)").monospace().size(9.5_f32).color(Color32::from_rgb(120, 220, 150)));
                    ui.separator();
                    ui.label(RichText::new("Firmware Style: X32 Compact 4.x").size(9.5_f32).color(Color32::from_rgb(180, 200, 225)));
                    ui.separator();
                    if !tft.confirm_init_console {
                        if ui.button("Initialize Console...").clicked() {
                            tft.confirm_init_console = true;
                        }
                    } else {
                        ui.label(RichText::new("Wirklich zurücksetzen?").color(Color32::from_rgb(245, 165, 55)));
                        if ui.button("JA, RESET").clicked() {
                            *console = ConsoleState::default();
                            tft.confirm_init_console = false;
                            chg = true;
                        }
                        if ui.button("Abbrechen").clicked() {
                            tft.confirm_init_console = false;
                        }
                    }
                    ui.separator();
                    chg |= ui
                        .checkbox(&mut console.lcr_pan_mode, "LCR Pan Mode (statt LR+M)")
                        .changed();
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Stereo Link Prefs:").size(9.0_f32).color(Color32::GRAY));
                    chg |= ui.checkbox(&mut console.stereo_link_prefs.preamp_ha, "HA").changed();
                    chg |= ui.checkbox(&mut console.stereo_link_prefs.delay, "Delay").changed();
                    chg |= ui.checkbox(&mut console.stereo_link_prefs.eq, "EQ").changed();
                    chg |= ui.checkbox(&mut console.stereo_link_prefs.dynamics, "Dyn").changed();
                    chg |= ui.checkbox(&mut console.stereo_link_prefs.fader_mute, "Fader/Mute").changed();
                });
                chg
            });
            ui.add_space(4.0_f32);
            changed |= render_recessed_block(ui, "BUS PRE-CONFIG PRESETS & PAAR-KONFIGURATION", |ui| {
                let mut chg = false;
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Preset:").size(9.0_f32).color(Color32::from_rgb(170, 205, 240)));
                    for preset in BusPreConfigPreset::ALL {
                        if ui.small_button(preset.label()).clicked() {
                            console.apply_bus_pre_config(preset);
                            chg = true;
                        }
                    }
                });
                ui.separator();
                for pair in 0..8 {
                    let b0 = pair * 2;
                    let b1 = b0 + 1;
                    let cur_tap = console.channels[0].sends[b0].tap;
                    let linked = console.mix_buses[b0].stereo_link;
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(format!("Bus {:02}/{:02}:", b0 + 1, b1 + 1))
                                .monospace()
                                .size(9.5_f32),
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
                                .selectable_label(cur_tap == tap, RichText::new(tap.label()).size(9.0_f32))
                                .clicked()
                            {
                                console.set_bus_pair_tap(pair, tap);
                                chg = true;
                            }
                        }
                        if ui
                            .selectable_label(linked, RichText::new("LINK").size(9.0_f32))
                            .on_hover_text("Bus-Paar als Stereo-Bus verlinken")
                            .clicked()
                        {
                            console.set_bus_pair_link(pair, !linked);
                            chg = true;
                        }
                    });
                }
                chg
            });
        }
        SetupSubTab::Config => {
            changed |= render_recessed_block(ui, "MONITOR / SOLO KONFIGURATION", |ui| {
                let mut chg = false;
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .selectable_label(console.monitor.channel_solo_mode == SoloMode::Pfl, "Ch: PFL")
                        .clicked()
                    {
                        console.monitor.channel_solo_mode = SoloMode::Pfl;
                        chg = true;
                    }
                    if ui
                        .selectable_label(console.monitor.channel_solo_mode == SoloMode::Afl, "Ch: AFL")
                        .clicked()
                    {
                        console.monitor.channel_solo_mode = SoloMode::Afl;
                        chg = true;
                    }
                    chg |= ui
                        .checkbox(&mut console.monitor.exclusive_solo, "Excl Solo")
                        .changed();
                    chg |= ui.checkbox(&mut console.monitor.mono_on, "Mono").changed();
                    chg |= ui.checkbox(&mut console.monitor.dim_on, "Dim").changed();
                });
                chg
            });
            ui.add_space(4.0_f32);
            changed |= render_recessed_block(ui, "INTERNER TEST-OSZILLATOR", |ui| {
                let mut chg = false;
                ui.horizontal_wrapped(|ui| {
                    chg |= ui.checkbox(&mut console.monitor.osc_on, "Oscillator ON").changed();
                    for t in OscillatorType::ALL {
                        if ui
                            .selectable_label(console.monitor.osc_type == t, t.label())
                            .clicked()
                        {
                            console.monitor.osc_type = t;
                            chg = true;
                        }
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    chg |= x32_dial(
                        ui,
                        "OSC FREQ",
                        &mut console.monitor.osc_freq_hz,
                        20.0,
                        16000.0,
                        1000.0,
                        "Hz",
                        Color32::from_rgb(80, 185, 250),
                        34.0,
                        true,
                        false,
                    )
                    .changed();
                    chg |= x32_dial(
                        ui,
                        "OSC LVL",
                        &mut console.monitor.osc_level_db,
                        -60.0,
                        -6.0,
                        -20.0,
                        "dB",
                        Color32::from_rgb(245, 175, 45),
                        34.0,
                        false,
                        false,
                    )
                    .changed();
                });
                chg
            });
        }
        SetupSubTab::Scribble => {
            changed |= render_recessed_block(ui, "SCRIBBLE STRIP EDITOR (SELEKTIERTER KANAL)", |ui| {
                let mut chg = false;
                if let Some(scrib) = selected_scribble_mut(console) {
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Name:");
                        if ui
                            .add(egui::TextEdit::singleline(&mut scrib.name).desired_width(120.0_f32))
                            .changed()
                        {
                            chg = true;
                        }
                        chg |= ui.checkbox(&mut scrib.inverted, "Invertiert").changed();
                    });
                    ui.add_space(4.0_f32);
                    ui.horizontal_wrapped(|ui| {
                        ui.label("LCD-Farbe:");
                        for col in ScribbleColor::ALL {
                            let [r, g, b] = col.rgb();
                            let active = scrib.color == col;
                            let btn = egui::Button::new(
                                RichText::new(col.label()).size(8.5_f32).color(
                                    if matches!(col, ScribbleColor::Off) {
                                        Color32::WHITE
                                    } else {
                                        Color32::from_rgb(14, 16, 20)
                                    },
                                ),
                            )
                            .fill(Color32::from_rgb(r, g, b))
                            .stroke(if active {
                                Stroke::new(2.0_f32, Color32::from_rgb(245, 185, 45))
                            } else {
                                Stroke::new(1.0_f32, Color32::from_rgb(28, 32, 38))
                            })
                            .min_size(Vec2::new(42.0_f32, 20.0_f32));
                            if ui.add(btn).clicked() {
                                scrib.color = col;
                                chg = true;
                            }
                        }
                    });
                    ui.add_space(4.0_f32);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Icon:").size(9.0_f32).color(Color32::GRAY));
                        for ic in ScribbleIcon::ALL {
                            if ui
                                .selectable_label(scrib.icon == ic, RichText::new(ic.label()).size(8.0_f32))
                                .clicked()
                            {
                                scrib.icon = ic;
                                chg = true;
                            }
                        }
                    });
                    ui.add_space(4.0_f32);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Vorlagen:").size(9.0_f32).color(Color32::GRAY));
                        for preset_name in [
                            "Kick", "Snare", "HiHat", "Tom 1", "OH L", "OH R", "Bass", "Gtr",
                            "Keys", "Lead Vox", "Back Vox", "Wedge",
                        ] {
                            if ui.small_button(preset_name).clicked() {
                                scrib.name = preset_name.to_string();
                                chg = true;
                            }
                        }
                    });
                }
                chg
            });
        }
        SetupSubTab::Preamps => {
            changed |= render_recessed_block(ui, "LOCAL MIC PREAMPS (CH 1-16 ÜBERSICHT)", |ui| {
                let mut chg = false;
                let cols = 4usize;
                let cell_w = ((avail_w - 28.0_f32) / cols as f32).max(110.0_f32);
                egui::Grid::new("setup_preamp_grid")
                    .num_columns(cols)
                    .spacing([6.0_f32, 4.0_f32])
                    .show(ui, |ui| {
                        for ch_idx in 0..16 {
                            let ch = &mut console.channels[ch_idx];
                            ui.allocate_ui(Vec2::new(cell_w, 36.0_f32), |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 3.0_f32;
                                    ui.label(
                                        RichText::new(format!("{:02}", ch_idx + 1))
                                            .monospace()
                                            .size(9.0_f32)
                                            .color(Color32::from_rgb(130, 195, 250)),
                                    );
                                    chg |= x32_compact_bar(
                                        ui,
                                        "",
                                        &mut ch.preamp.gain_db,
                                        -12.0,
                                        60.0,
                                        0.0,
                                        "dB",
                                        Color32::from_rgb(245, 175, 45),
                                        false,
                                        (cell_w - 72.0_f32).max(40.0_f32),
                                    )
                                    .changed();
                                    if led_button(
                                        ui,
                                        "48",
                                        ch.preamp.phantom_48v,
                                        LedColor::Red,
                                        Vec2::new(22.0_f32, 16.0_f32),
                                        false,
                                    )
                                    .clicked()
                                    {
                                        ch.preamp.phantom_48v = !ch.preamp.phantom_48v;
                                        chg = true;
                                    }
                                    if led_button(
                                        ui,
                                        "Ø",
                                        ch.preamp.phase_invert,
                                        LedColor::Amber,
                                        Vec2::new(18.0_f32, 16.0_f32),
                                        false,
                                    )
                                    .clicked()
                                    {
                                        ch.preamp.phase_invert = !ch.preamp.phase_invert;
                                        chg = true;
                                    }
                                });
                            });
                            if ch_idx % cols == cols - 1 {
                                ui.end_row();
                            }
                        }
                    });
                chg
            });
        }
        SetupSubTab::DcaGroups => {
            changed |= render_dca_groups_setup(ui, console, avail_w);
        }
        SetupSubTab::Remote => {
            changed |= render_remote_setup(ui, console, scenes, remote);
        }
    }
    changed
}

fn render_library_page(
    ui: &mut Ui,
    console: &mut ConsoleState,
    tft: &mut TftUiState,
    avail_w: f32,
) -> bool {
    let mut changed = false;
    match tft.library_tab {
        LibrarySubTab::Channel => {
            let SelectedStrip::Input(idx) = console.selected else {
                ui.label("Wähle einen Input-Kanal (Ch 1-32), um Channel-Presets zu laden oder zu speichern.");
                return false;
            };
            let total_factory = ChannelPreset::ALL.len();
            let total_presets = total_factory + tft.user_presets.len();
            if tft.selected_library_preset >= total_presets {
                tft.selected_library_preset = 0;
            }

            let left_w = (avail_w * 0.42_f32).clamp(140.0_f32, 230.0_f32);
            let right_w = (avail_w - left_w - 8.0_f32).max(160.0_f32);

            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(left_w);
                    render_recessed_block(ui, "CHANNEL PRESETS", |ui| {
                        for (i, preset) in ChannelPreset::ALL.iter().enumerate() {
                            if ui
                                .selectable_label(tft.selected_library_preset == i, preset.label())
                                .clicked()
                            {
                                tft.selected_library_preset = i;
                            }
                        }
                        for (u, (uname, _)) in tft.user_presets.iter().enumerate() {
                            let idx_u = total_factory + u;
                            if ui
                                .selectable_label(
                                    tft.selected_library_preset == idx_u,
                                    format!("* {uname}"),
                                )
                                .clicked()
                            {
                                tft.selected_library_preset = idx_u;
                            }
                        }
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut tft.user_preset_name_buf)
                                    .desired_width((left_w - 68.0_f32).max(60.0_f32)),
                            );
                            if ui.small_button("Save").clicked() {
                                let name = if tft.user_preset_name_buf.trim().is_empty() {
                                    format!("User {}", tft.user_presets.len() + 1)
                                } else {
                                    tft.user_preset_name_buf.trim().to_string()
                                };
                                tft.user_presets.push((name, console.channels[idx].clone()));
                                tft.selected_library_preset = total_factory + tft.user_presets.len() - 1;
                            }
                        });
                        false
                    });
                });

                ui.vertical(|ui| {
                    ui.set_width(right_w);
                    changed |= render_recessed_block(
                        ui,
                        &format!("VORSCHAU & RECALL SCOPE -> Ch {:02}", idx + 1),
                        |ui| {
                            let mut chg = false;
                            let mut preview = console.channels[idx].clone();
                            if tft.selected_library_preset < total_factory {
                                ChannelPreset::ALL[tft.selected_library_preset].apply(&mut preview);
                            } else if let Some((_, user_ch)) =
                                tft.user_presets.get(tft.selected_library_preset - total_factory)
                            {
                                preview = user_ch.clone();
                            }

                            ui.label(
                                RichText::new(format!(
                                    "Preamp: {:+.1} dB | LC: {} ({:.0} Hz) | Gate: {} | Dyn: {} | EQ: {}",
                                    preview.preamp.gain_db,
                                    if preview.preamp.low_cut_on { "ON" } else { "OFF" },
                                    preview.preamp.low_cut_freq,
                                    if preview.gate.on { "ON" } else { "OFF" },
                                    if preview.dynamics.on { "ON" } else { "OFF" },
                                    if preview.eq.on { "ON" } else { "OFF" },
                                ))
                                .monospace()
                                .size(9.0_f32)
                                .color(Color32::from_rgb(175, 215, 250)),
                            );
                            ui.add_space(4.0_f32);
                            ui.horizontal_wrapped(|ui| {
                                ui.checkbox(&mut tft.lib_scope_preamp, "Preamp");
                                ui.checkbox(&mut tft.lib_scope_gate, "Gate");
                                ui.checkbox(&mut tft.lib_scope_dyn, "Dynamics");
                                ui.checkbox(&mut tft.lib_scope_eq, "EQ");
                                ui.checkbox(&mut tft.lib_scope_sends, "Sends");
                            });
                            ui.add_space(4.0_f32);
                            if led_button(
                                ui,
                                &format!("LOAD AUF CH {:02}", idx + 1),
                                true,
                                LedColor::Amber,
                                Vec2::new(140.0_f32, 24.0_f32),
                                false,
                            )
                            .clicked()
                            {
                                let dst = &mut console.channels[idx];
                                dst.scribble = preview.scribble;
                                if tft.lib_scope_preamp {
                                    dst.preamp = preview.preamp;
                                }
                                if tft.lib_scope_gate {
                                    dst.gate = preview.gate;
                                }
                                if tft.lib_scope_dyn {
                                    dst.dynamics = preview.dynamics;
                                }
                                if tft.lib_scope_eq {
                                    dst.eq = preview.eq;
                                }
                                if tft.lib_scope_sends {
                                    dst.sends = preview.sends;
                                }
                                chg = true;
                            }
                            chg
                        },
                    );
                });
            });
        }
        LibrarySubTab::Effects => {
            changed |= render_recessed_block(ui, "EFFECTS PRESET-SCHNELLZUGRIFF & USER-PRESETS", |ui| {
                let mut chg = false;
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut tft.fx_preset_name_buf).desired_width(120.0_f32));
                    if ui.small_button(format!("Save FX{}", tft.active_fx_slot + 1)).clicked() {
                        let name = tft.fx_preset_name_buf.trim().to_string();
                        if !name.is_empty() {
                            tft.user_fx_presets.push((name, console.fx_rack.slots[tft.active_fx_slot].clone()));
                        }
                    }
                });
                if !tft.user_fx_presets.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        for (name, preset) in &tft.user_fx_presets {
                            if ui.small_button(format!("Load: {name}")).clicked() {
                                console.fx_rack.slots[tft.active_fx_slot] = preset.clone();
                                chg = true;
                            }
                        }
                    });
                }
                ui.separator();
                for slot in 0..8 {
                    let fx_type = console.fx_rack.slots[slot].fx_type;
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("FX {}: {}", slot + 1, fx_type.label()))
                                .monospace()
                                .size(9.5_f32),
                        );
                        if ui.small_button("Im FX-Rack öffnen").clicked() {
                            tft.active_fx_slot = slot;
                            tft.fx_home_view = false;
                            tft.page = TftMainPage::Effects;
                        }
                    });
                }
                chg
            });
        }
        LibrarySubTab::Routing => {
            changed |= render_recessed_block(ui, "ROUTING PRESETS SPEICHERN / LADEN", |ui| {
                let mut chg = false;
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut tft.routing_preset_name_buf).desired_width(140.0_f32));
                    if ui.button("Save Routing").clicked() {
                        let name = if tft.routing_preset_name_buf.trim().is_empty() {
                            format!("Routing {}", tft.routing_presets.len() + 1)
                        } else {
                            tft.routing_preset_name_buf.trim().to_string()
                        };
                        tft.routing_presets.push((name, console.routing.clone()));
                    }
                });
                ui.separator();
                if tft.routing_presets.is_empty() {
                    ui.label(RichText::new("Noch keine Routing-Presets gespeichert.").size(9.0_f32).color(Color32::GRAY));
                }
                for (name, cfg) in &tft.routing_presets {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(name).strong().size(9.5_f32));
                        if ui.small_button("Laden").clicked() {
                            console.routing = cfg.clone();
                            chg = true;
                        }
                    });
                }
                chg
            });
        }
    }
    changed
}

fn render_mute_grp_page(
    ui: &mut Ui,
    console: &mut ConsoleState,
    tft: &mut TftUiState,
    _avail_w: f32,
) -> bool {
    render_recessed_block(ui, "MUTE-GRUPPEN 1-6 (MASTER & ZUWEISUNGS-MATRIX)", |ui| {
        let mut chg = false;
        ui.horizontal_wrapped(|ui| {
            for m in 0..6 {
                let mask = 1_u8 << m;
                let members = console.channels.iter().filter(|c| (c.mute_group_mask & mask) != 0).count()
                    + console.aux_channels.iter().filter(|c| (c.mute_group_mask & mask) != 0).count()
                    + console.fx_returns.iter().filter(|c| (c.mute_group_mask & mask) != 0).count()
                    + console.mix_buses.iter().filter(|c| (c.mute_group_mask & mask) != 0).count();
                let active = console.mute_groups[m].active;
                if led_button(
                    ui,
                    &format!("MG {} ({members})", m + 1),
                    active,
                    LedColor::Red,
                    Vec2::new(72.0_f32, 26.0_f32),
                    false,
                )
                .clicked()
                {
                    console.mute_groups[m].active = !active;
                    chg = true;
                }
            }
        });
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Zuweisung bearbeiten:").strong().size(9.5_f32));
            for m in 0..6 {
                if ui
                    .selectable_label(tft.edit_mute_group == m, format!("MG {}", m + 1))
                    .clicked()
                {
                    tft.edit_mute_group = m;
                }
            }
        });
        let bit = 1_u8 << tft.edit_mute_group;
        ui.add_space(3.0_f32);
        ui.label(RichText::new("Input Channels 1-32:").size(8.5_f32).color(Color32::GRAY));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(2.0_f32, 2.0_f32);
            for i in 0..32 {
                let assigned = (console.channels[i].mute_group_mask & bit) != 0;
                if matrix_cell(ui, &format!("{:02}", i + 1), assigned, 24.0_f32) {
                    console.channels[i].mute_group_mask ^= bit;
                    chg = true;
                }
            }
        });
        ui.label(RichText::new("Aux 1-8 & FX Rtn 1-4:").size(8.5_f32).color(Color32::GRAY));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(2.0_f32, 2.0_f32);
            for i in 0..8 {
                let assigned = (console.aux_channels[i].mute_group_mask & bit) != 0;
                if matrix_cell(ui, &format!("A{}", i + 1), assigned, 26.0_f32) {
                    console.aux_channels[i].mute_group_mask ^= bit;
                    chg = true;
                }
            }
            for i in 0..4 {
                let assigned = (console.fx_returns[i].mute_group_mask & bit) != 0;
                if matrix_cell(ui, &format!("FX{}", i + 1), assigned, 30.0_f32) {
                    console.fx_returns[i].mute_group_mask ^= bit;
                    chg = true;
                }
            }
        });
        ui.label(RichText::new("MixBus 1-16:").size(8.5_f32).color(Color32::GRAY));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(2.0_f32, 2.0_f32);
            for i in 0..16 {
                let assigned = (console.mix_buses[i].mute_group_mask & bit) != 0;
                if matrix_cell(ui, &format!("B{:02}", i + 1), assigned, 28.0_f32) {
                    console.mix_buses[i].mute_group_mask ^= bit;
                    chg = true;
                }
            }
        });
        chg
    })
}

fn render_scenes_page(
    ui: &mut Ui,
    console: &mut ConsoleState,
    tft: &mut TftUiState,
    scenes: &mut Vec<Scene>,
    _avail_w: f32,
) -> bool {
    let mut changed = false;
    match tft.scenes_tab {
        ScenesSubTab::Scenes => {
            changed |= render_recessed_block(ui, "SZENEN-SPEICHER & CUE-STEUERUNG", |ui| {
                let mut chg = false;
                ui.horizontal_wrapped(|ui| {
                    ui.label("Name:");
                    ui.add(egui::TextEdit::singleline(&mut tft.scene_name_buf).desired_width(110.0_f32));
                    ui.label("Notiz:");
                    ui.add(egui::TextEdit::singleline(&mut tft.scene_note_buf).desired_width(110.0_f32));
                    if ui.button("SAVE NEW").clicked() {
                        scenes.push(Scene {
                            name: tft.scene_name_buf.clone(),
                            notes: tft.scene_note_buf.clone(),
                            skip: false,
                            state: Box::new(console.clone()),
                        });
                        tft.active_scene_idx = Some(scenes.len() - 1);
                    }
                    if let Some(cur) = tft.active_scene_idx {
                        if cur < scenes.len() && ui.button("OVERWRITE").clicked() {
                            scenes[cur].name = tft.scene_name_buf.clone();
                            scenes[cur].notes = tft.scene_note_buf.clone();
                            scenes[cur].state = Box::new(console.clone());
                        }
                    }
                    if ui
                        .add_enabled(tft.scenes_undo_snapshot.is_some(), egui::Button::new("UNDO"))
                        .clicked()
                    {
                        if let Some(prev) = tft.scenes_undo_snapshot.take() {
                            *console = *prev;
                            chg = true;
                        }
                    }
                });
                ui.separator();
                if scenes.is_empty() {
                    ui.label(
                        RichText::new("Noch keine Szenen gespeichert. Oben Namen eingeben und 'SAVE NEW' klicken.")
                            .size(9.5_f32)
                            .color(Color32::GRAY),
                    );
                }
                let mut recall_idx = None;
                let mut delete_idx = None;
                for (idx, sc) in scenes.iter_mut().enumerate() {
                    let is_active = tft.active_scene_idx == Some(idx);
                    ui.horizontal(|ui| {
                        let title = format!("{:02}: {}", idx + 1, sc.name);
                        let lbl_col = if sc.skip {
                            Color32::from_rgb(130, 138, 150)
                        } else if is_active {
                            Color32::from_rgb(245, 195, 55)
                        } else {
                            Color32::from_rgb(220, 230, 242)
                        };
                        ui.label(RichText::new(title).strong().color(lbl_col));
                        if !sc.notes.is_empty() {
                            ui.label(RichText::new(format!("({})", sc.notes)).size(9.0_f32).color(Color32::GRAY));
                        }
                        ui.checkbox(&mut sc.skip, "Skip");
                        if ui.small_button("LOAD (GO)").clicked() {
                            recall_idx = Some(idx);
                        }
                        if ui.small_button("X").clicked() {
                            delete_idx = Some(idx);
                        }
                    });
                }
                if let Some(i) = recall_idx {
                    tft.scenes_undo_snapshot = Some(Box::new(console.clone()));
                    let safes = console.recall_safes;
                    scenes[i].recall_into(console, &safes);
                    tft.active_scene_idx = Some(i);
                    chg = true;
                }
                if let Some(i) = delete_idx {
                    scenes.remove(i);
                    if tft.active_scene_idx == Some(i) {
                        tft.active_scene_idx = None;
                    } else if let Some(cur) = tft.active_scene_idx {
                        if cur > i {
                            tft.active_scene_idx = Some(cur - 1);
                        }
                    }
                }
                chg
            });
        }
        ScenesSubTab::ParamSafe => {
            changed |= render_param_safes_tab(ui, console);
        }
        ScenesSubTab::ChanSafe => {
            changed |= render_chan_safes_tab(ui, console);
        }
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
            tft.fx_enc_layer,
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
    let accents = [
        Color32::from_rgb(80, 175, 232),
        Color32::from_rgb(232, 118, 46),
        Color32::from_rgb(236, 172, 48),
        Color32::from_rgb(232, 168, 48),
        Color32::from_rgb(232, 118, 46),
        Color32::from_rgb(80, 175, 232),
    ];
    let cell_w = ((width - 10.0_f32) / 6.0_f32).max(30.0_f32);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 24.0_f32), Sense::hover());
    let p = ui.painter();
    for (i, txt) in labels.iter().enumerate() {
        let cell = Rect::from_min_size(
            Pos2::new(rect.left() + i as f32 * (cell_w + 2.0_f32), rect.top()),
            Vec2::new(cell_w, 23.0_f32),
        );
        p.rect_filled(cell, 2.0_f32, Color32::from_rgb(16, 30, 52));
        p.rect_stroke(
            cell,
            2.0_f32,
            Stroke::new(0.8_f32, Color32::from_rgb(44, 78, 120)),
            StrokeKind::Inside,
        );
        let top_r = Rect::from_min_max(cell.min, Pos2::new(cell.right(), cell.bottom() - 8.0_f32));
        let bot_r = Rect::from_min_max(Pos2::new(cell.left(), top_r.bottom()), cell.max);
        p.text(
            top_r.center(),
            Align2::CENTER_CENTER,
            txt,
            FontId::monospace(7.8_f32),
            Color32::from_rgb(218, 234, 250),
        );
        p.rect_filled(bot_r.shrink2(Vec2::new(1.0_f32, 0.5_f32)), 1.0_f32, accents[i]);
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
                            discrete_knob_hardware_plain(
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
                                if discrete_knob_hardware_plain(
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
                                changed |= rotary_knob_hardware_plain(
                                    ui, "Freq", &mut b.freq, 20.0, 20000.0, 1000.0, "Hz",
                                    Color32::from_rgb(80, 185, 250), knob_size,
                                ).changed();
                            });
                        });
                        ui.scope_builder(UiBuilder::new().max_rect(col_rect(3)), |ui| {
                            ui.vertical_centered(|ui| {
                                changed |= rotary_knob_hardware_plain(
                                    ui, "Gain", &mut b.gain_db, -15.0, 15.0, 0.0, "dB",
                                    Color32::from_rgb(245, 175, 45), knob_size,
                                ).changed();
                            });
                        });
                        ui.scope_builder(UiBuilder::new().max_rect(col_rect(4)), |ui| {
                            ui.vertical_centered(|ui| {
                                changed |= rotary_knob_hardware_plain(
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
                            if discrete_knob_hardware_plain(ui, "dyn_m", "Mode", &mut mode_i, &["COMP", "EXP"], Color32::from_rgb(245, 175, 45), knob_size).changed() {
                                d.mode = if mode_i == 0 { DynMode::Comp } else { DynMode::Exp };
                                changed = true;
                            }
                        });
                    });
                    let mut det_i = if d.det_mode == DetMode::Peak { 0 } else { 1 };
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                        ui.vertical_centered(|ui| {
                            if discrete_knob_hardware_plain(ui, "dyn_d", "Det", &mut det_i, &["PEAK", "RMS"], Color32::from_rgb(80, 185, 250), knob_size).changed() {
                                d.det_mode = if det_i == 0 { DetMode::Peak } else { DetMode::Rms };
                                changed = true;
                            }
                        });
                    });
                    let mut env_i = if d.env_mode == EnvMode::Lin { 0 } else { 1 };
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                        ui.vertical_centered(|ui| {
                            if discrete_knob_hardware_plain(ui, "dyn_e", "Env", &mut env_i, &["LIN", "LOG"], Color32::from_rgb(80, 215, 140), knob_size).changed() {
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
                            if discrete_knob_hardware_plain(ui, "gt_m", "Mode", &mut gm_idx, &["EXP2", "EXP3", "EXP4", "GATE", "DUCK"], Color32::from_rgb(245, 175, 45), knob_size).changed() {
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
                            if discrete_knob_hardware_plain(ui, "gt_ks", "KeySrc", &mut ks_idx, &key_lbls, Color32::from_rgb(80, 185, 250), knob_size).changed() {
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
                            changed |= rotary_knob_hardware_plain(ui, "Gain", &mut ch.preamp.gain_db, -12.0, 60.0, 0.0, "dB", Color32::from_rgb(245, 175, 45), knob_size).changed();
                        });
                    });
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                        ui.vertical_centered(|ui| {
                            changed |= rotary_knob_hardware_plain(ui, "LC", &mut ch.preamp.low_cut_freq, 20.0, 400.0, 80.0, "Hz", Color32::from_rgb(80, 185, 250), knob_size).changed();
                        });
                    });
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                        ui.vertical_centered(|ui| {
                            changed |= rotary_knob_hardware_plain(ui, "Delay", &mut ch.preamp.delay_ms, 0.0, 500.0, 0.0, "ms", Color32::from_rgb(80, 215, 140), knob_size).changed();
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
                            if discrete_knob_hardware_plain(ui, "cfg_ins", "Insert", &mut slot_i, &["FX5", "FX6", "FX7", "FX8"], Color32::from_rgb(205, 115, 225), knob_size).changed() {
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
                                changed |= rotary_knob_hardware_plain(
                                    ui, &format!("Bus{}", b + 1), &mut ch.sends[b].level, 0.0, 1.0, 0.0, "",
                                    Color32::from_rgb(245, 175, 45), knob_size,
                                ).changed();
                            });
                        });
                    }
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(4)), |ui| {
                        ui.vertical_centered(|ui| {
                            discrete_knob_hardware_plain(
                                ui, "snd_bank", "Bank", &mut tft.sends_encoder_bank,
                                &["1-4", "5-8", "9-12", "13-16"], Color32::from_rgb(80, 185, 250), knob_size,
                            );
                        });
                    });
                    let mut tap_i = SendTapPoint::ALL.iter().position(|&t| t == ch.sends[base].tap).unwrap_or(3);
                    ui.scope_builder(UiBuilder::new().max_rect(col_rect(5)), |ui| {
                        ui.vertical_centered(|ui| {
                            if discrete_knob_hardware_plain(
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
                                changed |= rotary_knob_hardware_plain(ui, "Pan", &mut ch.pan, -1.0, 1.0, 0.0, "", Color32::from_rgb(245, 175, 45), knob_size).changed();
                            });
                        });
                        ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
                            ui.vertical_centered(|ui| {
                                changed |= rotary_knob_hardware_plain(ui, "Fader", &mut ch.fader, 0.0, 1.0, 0.75, "", Color32::from_rgb(80, 185, 250), knob_size).changed();
                            });
                        });
                        ui.scope_builder(UiBuilder::new().max_rect(col_rect(2)), |ui| {
                            ui.vertical_centered(|ui| {
                                changed |= rotary_knob_hardware_plain(ui, "M/C", &mut ch.mono_level, 0.0, 1.0, 0.75, "", Color32::from_rgb(80, 215, 140), knob_size).changed();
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
            &mut tft.fx_enc_layer,
            &mut tft.fx_preset_idx,
            col_rect,
            knob_size,
            btn_sz,
        );
    }

    // Default fallback encoders (Monitor, Main, SoF, Dim, Mono, Osc)
    ui.scope_builder(UiBuilder::new().max_rect(col_rect(0)), |ui| {
        ui.vertical_centered(|ui| {
            changed |= rotary_knob_hardware_plain(ui, "Mon", &mut console.monitor.monitor_level, 0.0, 1.0, 0.75, "", Color32::from_rgb(80, 185, 250), knob_size).changed();
        });
    });
    ui.scope_builder(UiBuilder::new().max_rect(col_rect(1)), |ui| {
        ui.vertical_centered(|ui| {
            changed |= rotary_knob_hardware_plain(ui, "Main", &mut console.main_bus.lr_fader, 0.0, 1.0, 0.75, "", Color32::from_rgb(215, 70, 70), knob_size).changed();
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
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(38, 60, 90)))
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
