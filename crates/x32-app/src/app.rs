use std::time::Duration;

use crossbeam_channel::{bounded, Receiver, Sender};
use egui::{Color32, ComboBox, RichText, Vec2};
use x32_audio::{
    load_show_file, save_show_file, start_best_audio_backend, AudioBackend, LiveAudioInput,
    MultitrackTransport, UsbRecorder,
};
use x32_core::{
    ConsoleCommand, ConsoleState, ListenPoint, MeterSnapshot, PatchbayState, Scene,
    SelectedStrip, ShowFile,
};
use x32_dsp::DspEngine;
use x32_learn::LearningSession;

use crate::remote::RemoteController;

use crate::views::{
    console::{render_console_view, ConsoleUiState, LeftFaderLayer},
    patchbay::{render_patchbay_view, PatchbayUiState},
    tft_screen::TftMainPage,
    transport::{render_transport_view, TransportUiState},
    tutor::render_tutor_panel,
};
use crate::widgets::{led_button, x32_compact_bar, LedColor};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainTab {
    Console,
    Patchbay,
    Transport,
}

pub struct X32EmulatorApp {
    console: ConsoleState,
    patchbay: PatchbayState,
    scenes: Vec<Scene>,
    meters: MeterSnapshot,
    master_output_gain: f32,

    cmd_tx: Sender<ConsoleCommand>,
    meter_rx: Receiver<MeterSnapshot>,
    transport: MultitrackTransport,
    usb_recorder: UsbRecorder,
    live_input: LiveAudioInput,
    remote: RemoteController,
    audio_backend: Box<dyn AudioBackend>,
    audio_warning: Option<String>,

    active_tab: MainTab,
    tutor_open: bool,
    console_ui: ConsoleUiState,
    patchbay_ui: PatchbayUiState,
    transport_ui: TransportUiState,
    learning: LearningSession,
    status_toast: Option<String>,
}

impl X32EmulatorApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());

        let console = ConsoleState::default();
        let patchbay = PatchbayState::default();
        let transport = MultitrackTransport::new();
        let usb_recorder = UsbRecorder::new();
        let live_input = LiveAudioInput::new();
        let remote = RemoteController::new();

        let (cmd_tx, cmd_rx) = bounded::<ConsoleCommand>(128);
        let (meter_tx, meter_rx) = bounded::<MeterSnapshot>(16);

        let mut engine = DspEngine::new(console.clone(), patchbay.clone(), cmd_rx, meter_tx);
        engine.set_usb_tape_hook(usb_recorder.audio_hook());
        engine.set_live_input_hook(live_input.audio_hook());
        let provider = Box::new(transport.provider());
        let (audio_backend, audio_warning) = start_best_audio_backend(engine, provider);

        Self {
            console,
            patchbay,
            scenes: Vec::new(),
            meters: MeterSnapshot::default(),
            master_output_gain: 0.85,
            cmd_tx,
            meter_rx,
            transport,
            usb_recorder,
            live_input,
            remote,
            audio_backend,
            audio_warning,
            active_tab: MainTab::Console,
            tutor_open: false,
            console_ui: ConsoleUiState::default(),
            patchbay_ui: PatchbayUiState::default(),
            transport_ui: TransportUiState::default(),
            learning: LearningSession::default(),
            status_toast: None,
        }
    }

    fn sync_console(&self) {
        let _ = self
            .cmd_tx
            .try_send(ConsoleCommand::UpdateConsole(Box::new(self.console.clone())));
    }

    fn sync_patchbay(&self) {
        let _ = self
            .cmd_tx
            .try_send(ConsoleCommand::UpdatePatchbay(Box::new(self.patchbay.clone())));
    }

    fn save_show_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name("x32_show.x32show")
            .add_filter("X32 Show inkl. Audio (.x32show)", &["x32show"])
            .add_filter("X32 Show JSON ohne Audio (.json)", &["json"])
            .save_file()
        {
            let mut show = ShowFile::new("X32 Compact Show", self.console.clone(), self.patchbay.clone());
            show.scenes = self.scenes.clone();
            match save_show_file(&path, &mut show, &self.transport, &self.usb_recorder) {
                Ok(summary) => {
                    if summary.is_bundle {
                        let usb_note = if summary.embedded_usb_track {
                            " + USB-Track"
                        } else {
                            ""
                        };
                        self.status_toast = Some(format!(
                            "Show gespeichert ({} Stems{usb_note}): {}",
                            summary.embedded_stems,
                            path.display()
                        ));
                    } else {
                        self.status_toast = Some(format!(
                            "Show JSON (ohne eingebettetes Audio) gespeichert: {}",
                            path.display()
                        ));
                    }
                }
                Err(e) => {
                    self.status_toast = Some(format!("Speichern fehlgeschlagen: {e}"));
                }
            }
        }
    }

    fn load_show_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("X32 Show (.x32show, .json)", &["x32show", "json"])
            .pick_file()
        {
            match load_show_file(&path, &self.transport, &self.usb_recorder) {
                Ok(loaded) => {
                    self.console = *loaded.show.current_state;
                    self.patchbay = loaded.show.patchbay;
                    self.scenes = loaded.show.scenes;
                    self.sync_console();
                    self.sync_patchbay();
                    if loaded.is_bundle {
                        let usb_note = if loaded.loaded_usb_track {
                            " + USB-Track"
                        } else {
                            ""
                        };
                        self.status_toast = Some(format!(
                            "Show geladen ({} Stems{usb_note}): {}",
                            loaded.loaded_stems,
                            path.display()
                        ));
                    } else if loaded.loaded_stems > 0 {
                        self.status_toast = Some(format!(
                            "Show JSON geladen ({} Stems nachgeladen): {}",
                            loaded.loaded_stems,
                            path.display()
                        ));
                    } else {
                        self.status_toast = Some(format!("Show geladen: {}", path.display()));
                    }
                }
                Err(e) => {
                    self.status_toast = Some(format!("Laden fehlgeschlagen: {e}"));
                }
            }
        }
    }

    fn handle_keyboard_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        let mut sync_needed = false;
        ctx.input(|i| {
            if i.key_pressed(egui::Key::Space) {
                let playing = self.transport.is_playing();
                self.transport.set_playing(!playing);
            }
            if i.key_pressed(egui::Key::ArrowLeft) {
                self.console_ui.tft.prev_subtab();
            }
            if i.key_pressed(egui::Key::ArrowRight) {
                self.console_ui.tft.next_subtab();
            }
            if i.key_pressed(egui::Key::S) {
                self.console.sends_on_fader = !self.console.sends_on_fader;
                sync_needed = true;
            }
            if i.key_pressed(egui::Key::U) {
                self.console_ui.tft.utility_open = !self.console_ui.tft.utility_open;
            }
            if i.key_pressed(egui::Key::Escape) {
                if self.console_ui.tft.utility_open {
                    self.console_ui.tft.utility_open = false;
                } else if self.console.any_solo_active() {
                    self.console.clear_all_solos();
                    sync_needed = true;
                }
            }
            if i.key_pressed(egui::Key::M) {
                match self.console.selected {
                    SelectedStrip::Input(idx) => {
                        self.console.channels[idx].mute = !self.console.channels[idx].mute;
                        sync_needed = true;
                    }
                    SelectedStrip::Aux(idx) => {
                        self.console.aux_channels[idx].mute = !self.console.aux_channels[idx].mute;
                        sync_needed = true;
                    }
                    SelectedStrip::FxReturn(idx) => {
                        self.console.fx_returns[idx].mute = !self.console.fx_returns[idx].mute;
                        sync_needed = true;
                    }
                    SelectedStrip::MixBus(idx) => {
                        self.console.mix_buses[idx].mute = !self.console.mix_buses[idx].mute;
                        sync_needed = true;
                    }
                    SelectedStrip::Matrix(idx) => {
                        self.console.matrices[idx].mute = !self.console.matrices[idx].mute;
                        sync_needed = true;
                    }
                    SelectedStrip::MainLr => {
                        self.console.main_bus.lr_mute = !self.console.main_bus.lr_mute;
                        sync_needed = true;
                    }
                    SelectedStrip::MainMc => {
                        self.console.main_bus.mc_mute = !self.console.main_bus.mc_mute;
                        sync_needed = true;
                    }
                    SelectedStrip::Dca(idx) => {
                        self.console.dcas[idx].mute = !self.console.dcas[idx].mute;
                        sync_needed = true;
                    }
                }
            }

            let fn_pages = [
                (egui::Key::F1, TftMainPage::Home),
                (egui::Key::F2, TftMainPage::Meters),
                (egui::Key::F3, TftMainPage::Routing),
                (egui::Key::F4, TftMainPage::Setup),
                (egui::Key::F5, TftMainPage::Library),
                (egui::Key::F6, TftMainPage::Effects),
                (egui::Key::F7, TftMainPage::MuteGrp),
                (egui::Key::F8, TftMainPage::Scenes),
            ];
            for (key, page) in fn_pages {
                if i.key_pressed(key) {
                    self.console_ui.tft.page = page;
                    self.console_ui.tft.utility_open = false;
                }
            }

            let num_keys = [
                egui::Key::Num1,
                egui::Key::Num2,
                egui::Key::Num3,
                egui::Key::Num4,
                egui::Key::Num5,
                egui::Key::Num6,
                egui::Key::Num7,
                egui::Key::Num8,
            ];
            for (slot, key) in num_keys.into_iter().enumerate() {
                if i.key_pressed(key) {
                    let next_strip = match self.console_ui.left_layer {
                        LeftFaderLayer::Ch1_8 => SelectedStrip::Input(slot),
                        LeftFaderLayer::Ch9_16 => SelectedStrip::Input(8 + slot),
                        LeftFaderLayer::Ch17_24 => SelectedStrip::Input(16 + slot),
                        LeftFaderLayer::Ch25_32 => SelectedStrip::Input(24 + slot),
                        LeftFaderLayer::AuxUsb => SelectedStrip::Aux(slot),
                        LeftFaderLayer::FxRtn => SelectedStrip::FxReturn(slot / 2),
                        LeftFaderLayer::Bus1_8 => SelectedStrip::MixBus(slot),
                        LeftFaderLayer::Bus9_16 => SelectedStrip::MixBus(8 + slot),
                    };
                    self.console.select_strip(next_strip);
                    sync_needed = true;
                }
            }
        });
        if sync_needed {
            self.sync_console();
        }
    }
}

impl eframe::App for X32EmulatorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_keyboard_shortcuts(ctx);
        self.usb_recorder.poll();
        if self.remote.poll(&mut self.console, &self.scenes) {
            self.sync_console();
        }
        // Drain all queued meter frames to keep the freshest one
        while let Ok(m) = self.meter_rx.try_recv() {
            self.meters = m;
        }

        // Adaptive refresh: ~30 FPS when audio/meters are active, ~4 FPS when idle
        let audio_active = self.transport.is_playing()
            || self.transport.is_test_signal()
            || self.usb_recorder.is_recording()
            || self.usb_recorder.is_playing()
            || self.live_input.is_running()
            || self.remote.is_osc_running()
            || self.remote.midi_running
            || self.console.monitor.osc_on
            || self.meters.main_lr_db[0] > -85.0
            || self.meters.main_lr_db[1] > -85.0
            || self.meters.ch_pre_db.iter().any(|&d| d > -85.0)
            || self.meters.bus_db.iter().any(|&d| d > -85.0);
        let interval_ms = if audio_active { 33 } else { 250 };
        ctx.request_repaint_after(Duration::from_millis(interval_ms));

        // Top Navigation & Monitor Bar
        egui::TopBottomPanel::top("top_toolbar").show(ctx, |ui| {
            ui.add_space(3.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("BEHRINGER X32 COMPACT")
                        .strong()
                        .size(14.0)
                        .color(Color32::from_rgb(245, 180, 45)),
                );
                ui.separator();

                if led_button(
                    ui,
                    "KONSOLE",
                    self.active_tab == MainTab::Console,
                    LedColor::Amber,
                    Vec2::new(84.0, 26.0),
                    false,
                )
                .clicked()
                {
                    self.active_tab = MainTab::Console;
                }
                if led_button(
                    ui,
                    "PATCHBAY / RÜCKSEITE",
                    self.active_tab == MainTab::Patchbay,
                    LedColor::Cyan,
                    Vec2::new(158.0, 26.0),
                    false,
                )
                .clicked()
                {
                    self.active_tab = MainTab::Patchbay;
                }
                if led_button(
                    ui,
                    "STEMS / TRANSPORT",
                    self.active_tab == MainTab::Transport,
                    LedColor::Green,
                    Vec2::new(140.0, 26.0),
                    false,
                )
                .clicked()
                {
                    self.active_tab = MainTab::Transport;
                }

                ui.separator();

                if self.transport.loaded_count() == 0
                    && ui
                        .button(RichText::new("Demo-Band").color(Color32::from_rgb(245, 195, 65)))
                        .on_hover_text("12-Spur Live-Band sofort laden (120 BPM Loop)")
                        .clicked()
                {
                    let specs = self.transport.load_demo_band();
                    for (idx, spec) in specs.into_iter().take(32).enumerate() {
                        self.patchbay.stage_stem_labels[idx] = spec.stem.name.clone();
                        self.patchbay.stage_mic_types[idx] = spec.mic_type;
                        let ch = &mut self.console.channels[idx];
                        ch.scribble.name = spec.stem.name.chars().take(10).collect();
                        ch.scribble.color = spec.color;
                        ch.scribble.icon = spec.icon;
                        ch.preamp.phantom_48v = spec.mic_type == x32_core::MicType::Condenser48V;
                        ch.pan = spec.default_pan;
                        ch.fader = spec.default_fader;
                        ch.mute = false;
                        ch.main_st = true;
                    }
                    self.sync_console();
                    self.sync_patchbay();
                    self.status_toast = Some("Demo-Band (12 Spuren) geladen — Play drücken!".to_string());
                }

                // Quick Play/Pause right in top bar
                let playing = self.transport.is_playing();
                if ui
                    .button(if playing { "⏸ Pause" } else { "▶ Play" })
                    .clicked()
                {
                    self.transport.set_playing(!playing);
                }

                ui.separator();

                // Listen Point selector
                ui.label(RichText::new("Hörpunkt:").strong());
                let lp_options = [
                    ListenPoint::MainPa,
                    ListenPoint::HeadphonesSolo,
                    ListenPoint::StageWedge(0),
                    ListenPoint::StageWedge(1),
                    ListenPoint::StageWedge(2),
                    ListenPoint::StageWedge(3),
                ];
                let mut pb_changed = false;
                ComboBox::from_id_salt("listen_point_combo")
                    .selected_text(self.patchbay.listen_point.label())
                    .show_ui(ui, |ui| {
                        for opt in lp_options {
                            if ui
                                .selectable_value(&mut self.patchbay.listen_point, opt, opt.label())
                                .changed()
                            {
                                pb_changed = true;
                            }
                        }
                    });
                if pb_changed {
                    self.sync_patchbay();
                }

                if x32_compact_bar(
                    ui,
                    "Abhör",
                    &mut self.master_output_gain,
                    0.0,
                    1.5,
                    1.0,
                    "%",
                    Color32::from_rgb(80, 185, 250),
                    false,
                    96.0,
                )
                .changed()
                {
                    let _ = self
                        .cmd_tx
                        .try_send(ConsoleCommand::SetMasterOutputGain(self.master_output_gain));
                }

                ui.separator();

                if led_button(
                    ui,
                    "TALK A",
                    self.console.monitor.talkback.talk_a_on,
                    LedColor::Amber,
                    Vec2::new(56.0_f32, 24.0_f32),
                    false,
                )
                .on_hover_text("Talkback A umschalten (Bus 1–8 Standard)")
                .clicked()
                {
                    self.console.monitor.talkback.talk_a_on =
                        !self.console.monitor.talkback.talk_a_on;
                    self.sync_console();
                }
                if led_button(
                    ui,
                    "TALK B",
                    self.console.monitor.talkback.talk_b_on,
                    LedColor::Amber,
                    Vec2::new(56.0_f32, 24.0_f32),
                    false,
                )
                .on_hover_text("Talkback B umschalten (Main LR Standard)")
                .clicked()
                {
                    self.console.monitor.talkback.talk_b_on =
                        !self.console.monitor.talkback.talk_b_on;
                    self.sync_console();
                }
                if led_button(
                    ui,
                    "MON",
                    self.active_tab == MainTab::Console
                        && self.console_ui.tft.page == TftMainPage::Monitor,
                    LedColor::Cyan,
                    Vec2::new(44.0_f32, 24.0_f32),
                    false,
                )
                .on_hover_text("Monitor / Talkback / Oscillator im TFT öffnen")
                .clicked()
                {
                    self.active_tab = MainTab::Console;
                    self.console_ui.tft.page = TftMainPage::Monitor;
                }
                if led_button(
                    ui,
                    "USB",
                    self.active_tab == MainTab::Console
                        && self.console_ui.tft.page == TftMainPage::Recorder
                        || self.usb_recorder.is_recording(),
                    LedColor::Red,
                    Vec2::new(44.0_f32, 24.0_f32),
                    false,
                )
                .on_hover_text("USB 2-Track WAV Recorder im TFT öffnen")
                .clicked()
                {
                    self.active_tab = MainTab::Console;
                    self.console_ui.tft.page = TftMainPage::Recorder;
                }

                ui.separator();

                if led_button(
                    ui,
                    "LERNMODUS",
                    self.tutor_open,
                    LedColor::Blue,
                    Vec2::new(86.0_f32, 24.0_f32),
                    false,
                )
                .clicked()
                {
                    self.tutor_open = !self.tutor_open;
                }
            });

            // Status / Audio backend info bar + right-aligned show/shortcut actions
            ui.horizontal(|ui| {
                let backend_col = if self.audio_backend.is_live() {
                    Color32::from_rgb(80, 220, 125)
                } else {
                    Color32::from_rgb(245, 145, 55)
                };
                ui.label(
                    RichText::new(format!("Audio: {}", self.audio_backend.backend_name()))
                        .size(10.0_f32)
                        .color(backend_col),
                );
                ui.label(
                    RichText::new(format!(
                        "| Stems: {} | Test: {}",
                        self.transport.loaded_count(),
                        if self.transport.is_test_signal() {
                            "AN"
                        } else {
                            "AUS"
                        }
                    ))
                    .size(10.0_f32)
                    .color(Color32::GRAY),
                );
                if let Some(ref warn) = self.audio_warning {
                    ui.label(
                        RichText::new(format!("| Hinweis: {warn}"))
                            .size(10.0_f32)
                            .color(Color32::from_rgb(245, 195, 65)),
                    );
                }
                if let Some(ref toast) = self.status_toast {
                    ui.label(
                        RichText::new(format!("| {toast}"))
                            .size(10.0_f32)
                            .color(Color32::LIGHT_BLUE),
                    );
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0_f32;
                    ui.small_button("? Shortcuts").on_hover_text(
                        "Tastatur & Haptik:\n\
                         • Space: Play / Pause\n\
                         • 1-8: Kanal 1-8 der linken Bank selektieren (SEL)\n\
                         • F1-F8: TFT-Hauptmenü (HOME..SCENES)\n\
                         • Pfeil links/rechts: TFT-Unterreiter blättern\n\
                         • S: Sends on Fader | M: Mute | U: Utility | Esc: Clear Solo\n\
                         • ASSIGN 1-8: Linksklick = Aktion / Tap Tempo | Rechtsklick = Funktion wechseln\n\
                         • Shift + Klick auf linke Layer-Taste: Page auf rechte Fader-Bank legen\n\
                         • Shift + Ziehen: Feinregelung | Doppelklick: 0 dB / Reset",
                    );
                    if ui.small_button("Show laden").clicked() {
                        self.load_show_dialog();
                    }
                    if ui.small_button("Show speichern").clicked() {
                        self.save_show_dialog();
                    }
                });
            });
            ui.add_space(1.0_f32);
        });

        // Optional Right Dock: Learning Mode
        if self.tutor_open {
            egui::SidePanel::right("tutor_side_panel")
                .resizable(true)
                .default_width(310.0)
                .min_width(250.0)
                .show(ctx, |ui| {
                    render_tutor_panel(
                        ui,
                        &mut self.learning,
                        &self.console,
                        &self.patchbay,
                        &self.meters,
                    );
                });
        }

        // Main Workspace Area
        egui::CentralPanel::default().show(ctx, |ui| match self.active_tab {
            MainTab::Console => {
                if render_console_view(
                    ui,
                    &mut self.console,
                    &self.meters,
                    &mut self.console_ui,
                    &mut self.scenes,
                    &self.usb_recorder,
                    &mut self.remote,
                    self.transport.is_playing(),
                ) {
                    self.sync_console();
                }
            }
            MainTab::Patchbay => {
                if render_patchbay_view(
                    ui,
                    &mut self.console,
                    &mut self.patchbay,
                    &self.meters,
                    &self.live_input,
                    &mut self.patchbay_ui,
                ) {
                    self.sync_console();
                    self.sync_patchbay();
                }
            }
            MainTab::Transport => {
                if render_transport_view(
                    ui,
                    &self.transport,
                    &mut self.console,
                    &mut self.patchbay,
                    &self.meters,
                    &mut self.transport_ui,
                ) {
                    self.sync_console();
                    self.sync_patchbay();
                }
            }
        });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.live_input.stop();
        self.remote.stop_all();
        self.audio_backend.stop();
    }
}
