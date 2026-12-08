use egui::{Color32, RichText, Stroke, Ui, Vec2};
use x32_audio::{load_audio_file, load_multitrack_folder, MultitrackTransport};
use x32_core::{ConsoleState, MeterSnapshot, PatchbayState};

use crate::widgets::{led_button, level_meter_vertical, LedColor};

pub struct TransportUiState {
    pub split_stereo: bool,
    pub status_msg: Option<String>,
}

impl Default for TransportUiState {
    fn default() -> Self {
        Self {
            split_stereo: false,
            status_msg: None,
        }
    }
}

/// Renders the Multitrack Stem Loader & Synchronized Transport view.
pub fn render_transport_view(
    ui: &mut Ui,
    transport: &MultitrackTransport,
    console: &mut ConsoleState,
    patchbay: &mut PatchbayState,
    meters: &MeterSnapshot,
    ui_state: &mut TransportUiState,
) -> bool {
    let mut changed = false;

    egui::Frame::new()
        .fill(Color32::from_rgb(24, 28, 34))
        .stroke(Stroke::new(1.5, Color32::from_rgb(48, 56, 68)))
        .corner_radius(6.0)
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Ordner mit Stems laden...").clicked() {
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                        match load_multitrack_folder(&dir, ui_state.split_stereo) {
                            Ok(stems) if !stems.is_empty() => {
                                transport.clear_all();
                                for (idx, stem) in stems.into_iter().take(32).enumerate() {
                                    patchbay.stage_stem_labels[idx] = stem.name.clone();
                                    console.channels[idx].scribble.name =
                                        stem.name.chars().take(10).collect();
                                    transport.set_stem(idx, stem);
                                }
                                ui_state.status_msg = Some(format!(
                                    "{} Stems erfolgreich geladen.",
                                    transport.loaded_count()
                                ));
                                changed = true;
                            }
                            Ok(_) => {
                                ui_state.status_msg =
                                    Some("Keine WAV/MP3/FLAC-Dateien im Ordner gefunden.".to_string());
                            }
                            Err(e) => {
                                ui_state.status_msg = Some(format!("Fehler beim Laden: {e}"));
                            }
                        }
                    }
                }

                if ui.button("Einzelne Audiodateien hinzufügen...").clicked() {
                    if let Some(files) = rfd::FileDialog::new()
                        .add_filter("Audio", &["wav", "mp3", "flac", "WAV", "MP3", "FLAC"])
                        .pick_files()
                    {
                        let mut next_slot = transport
                            .stem_names()
                            .iter()
                            .position(|s| s.is_none())
                            .unwrap_or(0);
                        let mut loaded = 0usize;
                        for path in files {
                            if let Ok(stems) = load_audio_file(&path, ui_state.split_stereo) {
                                for stem in stems {
                                    if next_slot < 32 {
                                        patchbay.stage_stem_labels[next_slot] = stem.name.clone();
                                        console.channels[next_slot].scribble.name =
                                            stem.name.chars().take(10).collect();
                                        transport.set_stem(next_slot, stem);
                                        next_slot += 1;
                                        loaded += 1;
                                    }
                                }
                            }
                        }
                        ui_state.status_msg = Some(format!("{loaded} Spur(en) geladen."));
                        changed = true;
                    }
                }

                ui.checkbox(&mut ui_state.split_stereo, "Stereo in L/R aufteilen");

                if ui.button("Alle Stems leeren").clicked() {
                    transport.clear_all();
                    for i in 0..32 {
                        patchbay.stage_stem_labels[i] = format!("Track {:02}", i + 1);
                    }
                    ui_state.status_msg = Some("Alle Stems entfernt.".to_string());
                    changed = true;
                }
            });

            if let Some(ref msg) = ui_state.status_msg {
                ui.label(RichText::new(msg).color(Color32::from_rgb(110, 205, 250)));
            }

            ui.separator();

            // Transport Bar
            ui.horizontal(|ui| {
                let playing = transport.is_playing();
                if led_button(
                    ui,
                    if playing { "PAUSE" } else { "PLAY" },
                    playing,
                    LedColor::Green,
                    Vec2::new(72.0, 32.0),
                    false,
                )
                .clicked()
                {
                    transport.set_playing(!playing);
                }

                if led_button(ui, "STOP", false, LedColor::Red, Vec2::new(62.0, 32.0), false)
                    .clicked()
                {
                    transport.stop();
                }

                let loop_on = transport.is_loop();
                if led_button(
                    ui,
                    "LOOP",
                    loop_on,
                    LedColor::Amber,
                    Vec2::new(62.0, 32.0),
                    false,
                )
                .clicked()
                {
                    transport.set_loop(!loop_on);
                }

                ui.separator();

                let test_on = transport.is_test_signal();
                if led_button(
                    ui,
                    "Testsignal (4-Spur)",
                    test_on,
                    LedColor::Cyan,
                    Vec2::new(140.0, 32.0),
                    false,
                )
                .clicked()
                {
                    transport.set_test_signal(!test_on);
                }
            });

            ui.add_space(6.0);
            let max_s = transport.max_duration_seconds().max(0.1);
            let mut pos_s = transport.position_seconds().min(max_s);
            ui.horizontal(|ui| {
                ui.label(format!("{:05.1}s / {:05.1}s", pos_s, transport.max_duration_seconds()));
                if ui
                    .add_sized(
                        Vec2::new((ui.available_width() - 20.0).max(200.0), 20.0),
                        egui::Slider::new(&mut pos_s, 0.0..=max_s).show_value(false),
                    )
                    .changed()
                {
                    transport.seek_seconds(pos_s);
                }
            });
        });

    ui.add_space(8.0);

    // Stem Slot Table
    let names = transport.stem_names();
    egui::ScrollArea::vertical()
        .id_salt("stem_list_scroll")
        .show(ui, |ui| {
            egui::Grid::new("stem_slots_grid")
                .num_columns(5)
                .striped(true)
                .spacing([14.0, 6.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("Spur").strong());
                    ui.label(RichText::new("Geladene Datei / Name").strong());
                    ui.label(RichText::new("Dauer").strong());
                    ui.label(RichText::new("Pegel").strong());
                    ui.label(RichText::new("Aktion").strong());
                    ui.end_row();

                    for slot in 0..32 {
                        ui.label(format!("Stage {:02}", slot + 1));
                        match &names[slot] {
                            Some((name, dur)) => {
                                ui.label(RichText::new(name).color(Color32::from_rgb(130, 225, 160)));
                                ui.label(format!("{dur:.1} s"));
                            }
                            None => {
                                ui.label(RichText::new("(leer)").color(Color32::DARK_GRAY));
                                ui.label("-");
                            }
                        }
                        level_meter_vertical(ui, meters.stage_stem_db[slot], 10.0, 18.0);
                        ui.horizontal(|ui| {
                            if ui.button("Datei...").clicked() {
                                if let Some(path) = rfd::FileDialog::new()
                                    .add_filter("Audio", &["wav", "mp3", "flac"])
                                    .pick_file()
                                {
                                    if let Ok(mut stems) = load_audio_file(&path, false) {
                                        if let Some(stem) = stems.pop() {
                                            patchbay.stage_stem_labels[slot] = stem.name.clone();
                                            console.channels[slot].scribble.name =
                                                stem.name.chars().take(10).collect();
                                            transport.set_stem(slot, stem);
                                            changed = true;
                                        }
                                    }
                                }
                            }
                            if names[slot].is_some() && ui.button("X").clicked() {
                                transport.clear_stem(slot);
                                patchbay.stage_stem_labels[slot] = format!("Track {:02}", slot + 1);
                                changed = true;
                            }
                        });
                        ui.end_row();
                    }
                });
        });

    changed
}
