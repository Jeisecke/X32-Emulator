use std::time::Duration;

use crossbeam_channel::{bounded, Receiver, Sender};
use egui::{Color32, ComboBox, RichText, Vec2};
use x32_audio::{start_best_audio_backend, AudioBackend, MultitrackTransport};
use x32_core::{
    ConsoleCommand, ConsoleState, ListenPoint, MeterSnapshot, PatchbayState, Scene, ShowFile,
};
use x32_dsp::DspEngine;
use x32_learn::LearningSession;

use crate::views::{
    console::{render_console_view, ConsoleUiState},
    patchbay::{render_patchbay_view, PatchbayUiState},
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

        let (cmd_tx, cmd_rx) = bounded::<ConsoleCommand>(128);
        let (meter_tx, meter_rx) = bounded::<MeterSnapshot>(16);

        let engine = DspEngine::new(console.clone(), patchbay.clone(), cmd_rx, meter_tx);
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
            .set_file_name("x32_show.json")
            .add_filter("X32 Show JSON", &["json"])
            .save_file()
        {
            let mut show = ShowFile::new("X32 Compact Show", self.console.clone(), self.patchbay.clone());
            show.scenes = self.scenes.clone();
            match show.to_json_pretty() {
                Ok(json) => {
                    if let Err(e) = std::fs::write(&path, json) {
                        self.status_toast = Some(format!("Speichern fehlgeschlagen: {e}"));
                    } else {
                        self.status_toast = Some(format!("Show gespeichert: {}", path.display()));
                    }
                }
                Err(e) => {
                    self.status_toast = Some(format!("JSON-Fehler: {e}"));
                }
            }
        }
    }

    fn load_show_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("X32 Show JSON", &["json"])
            .pick_file()
        {
            match std::fs::read_to_string(&path)
                .map_err(|e| e.to_string())
                .and_then(|txt| ShowFile::from_json(&txt).map_err(|e| e.to_string()))
            {
                Ok(show) => {
                    self.console = *show.current_state;
                    self.patchbay = show.patchbay;
                    self.scenes = show.scenes;
                    self.sync_console();
                    self.sync_patchbay();
                    self.status_toast = Some(format!("Show geladen: {}", path.display()));
                }
                Err(e) => {
                    self.status_toast = Some(format!("Laden fehlgeschlagen: {e}"));
                }
            }
        }
    }
}

impl eframe::App for X32EmulatorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Drain all queued meter frames to keep the freshest one
        while let Ok(m) = self.meter_rx.try_recv() {
            self.meters = m;
        }

        // Keep meters & RTA alive at ~50 FPS
        ctx.request_repaint_after(Duration::from_millis(20));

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
                    "LERNMODUS",
                    self.tutor_open,
                    LedColor::Blue,
                    Vec2::new(92.0, 26.0),
                    false,
                )
                .clicked()
                {
                    self.tutor_open = !self.tutor_open;
                }

                if ui.button("Show speichern").clicked() {
                    self.save_show_dialog();
                }
                if ui.button("Show laden").clicked() {
                    self.load_show_dialog();
                }
            });

            // Status / Audio backend info bar
            ui.horizontal(|ui| {
                let backend_col = if self.audio_backend.is_live() {
                    Color32::from_rgb(80, 220, 125)
                } else {
                    Color32::from_rgb(245, 145, 55)
                };
                ui.label(
                    RichText::new(format!("Audio: {}", self.audio_backend.backend_name()))
                        .size(10.5)
                        .color(backend_col),
                );
                ui.label(
                    RichText::new(format!(
                        "| Geladene Stems: {} | Testsignal: {}",
                        self.transport.loaded_count(),
                        if self.transport.is_test_signal() {
                            "AN"
                        } else {
                            "AUS"
                        }
                    ))
                    .size(10.5)
                    .color(Color32::GRAY),
                );
                if let Some(ref warn) = self.audio_warning {
                    ui.label(
                        RichText::new(format!("| Hinweis: {warn}"))
                            .size(10.5)
                            .color(Color32::from_rgb(245, 195, 65)),
                    );
                }
                if let Some(ref toast) = self.status_toast {
                    ui.label(
                        RichText::new(format!("| {toast}"))
                            .size(10.5)
                            .color(Color32::LIGHT_BLUE),
                    );
                }
            });
            ui.add_space(2.0);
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
                ) {
                    self.sync_console();
                }
            }
            MainTab::Patchbay => {
                if render_patchbay_view(
                    ui,
                    &mut self.patchbay,
                    &self.meters,
                    &mut self.patchbay_ui,
                ) {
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
        self.audio_backend.stop();
    }
}
