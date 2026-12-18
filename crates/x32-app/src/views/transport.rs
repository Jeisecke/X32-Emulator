use egui::{Color32, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};
use x32_audio::{load_audio_file, load_multitrack_folder, MultitrackTransport};
use x32_core::{ConsoleState, MeterSnapshot, PatchbayState};

use crate::widgets::{led_button, LedColor};

fn draw_horizontal_stem_meter(ui: &mut Ui, db: f32, width: f32, height: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let p = ui.painter();
    p.rect_filled(rect, 2.0_f32, Color32::from_rgb(12, 15, 20));
    p.rect_stroke(
        rect,
        2.0_f32,
        Stroke::new(0.8_f32, Color32::from_rgb(38, 44, 56)),
        StrokeKind::Inside,
    );

    const SEGS: usize = 16;
    let inner = rect.shrink2(Vec2::new(2.0_f32, 2.0_f32));
    let gap = 1.2_f32;
    let seg_w = ((inner.width() - gap * (SEGS as f32 - 1.0_f32)) / SEGS as f32).max(1.5_f32);
    let norm = ((db + 60.0_f32) / 60.0_f32).clamp(0.0_f32, 1.0_f32);
    let lit = (norm * SEGS as f32).round() as usize;

    for i in 0..SEGS {
        let x0 = inner.left() + i as f32 * (seg_w + gap);
        let seg_r = Rect::from_min_max(
            Pos2::new(x0, inner.top()),
            Pos2::new((x0 + seg_w).min(inner.right()), inner.bottom()),
        );
        let active = i < lit;
        let col = if i >= 14 {
            if active { Color32::from_rgb(245, 65, 65) } else { Color32::from_rgb(46, 20, 22) }
        } else if i >= 11 {
            if active { Color32::from_rgb(245, 190, 45) } else { Color32::from_rgb(46, 38, 18) }
        } else if active {
            Color32::from_rgb(55, 225, 105)
        } else {
            Color32::from_rgb(18, 38, 26)
        };
        p.rect_filled(seg_r, 1.0_f32, col);
    }
}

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
                                ui_state.status_msg = Some(
                                    "Keine WAV/AIFF/MP3/FLAC-Dateien im Ordner gefunden."
                                        .to_string(),
                                );
                            }
                            Err(e) => {
                                ui_state.status_msg = Some(format!("Fehler beim Laden: {e}"));
                            }
                        }
                    }
                }

                if ui.button("Einzelne Audiodateien hinzufügen...").clicked() {
                    if let Some(files) = rfd::FileDialog::new()
                        .add_filter("Audio", &["wav", "aiff", "aif", "mp3", "flac", "WAV", "AIFF", "AIF", "MP3", "FLAC"])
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
                        draw_horizontal_stem_meter(ui, meters.stage_stem_db[slot], 88.0_f32, 12.0_f32);
                        ui.horizontal(|ui| {
                            if ui.button("Datei...").clicked() {
                                if let Some(path) = rfd::FileDialog::new()
                                    .add_filter("Audio", &["wav", "aiff", "aif", "mp3", "flac"])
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
