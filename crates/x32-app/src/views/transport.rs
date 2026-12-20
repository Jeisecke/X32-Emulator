use egui::{Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};
use x32_audio::{
    generate_demo_band, load_audio_file, load_multitrack_folder, LiveInputController,
    MultitrackTransport,
};
use x32_core::{ConsoleState, MeterSnapshot, MicType, PatchbayState};

use crate::widgets::{led_button, level_meter_vertical, LedColor};

fn format_time_mmss(secs: f32) -> String {
    let s = secs.max(0.0_f32);
    let mins = (s / 60.0_f32).floor() as u32;
    let rem = s - mins as f32 * 60.0_f32;
    format!("{mins:02}:{rem:04.1}")
}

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
            if active {
                Color32::from_rgb(245, 65, 65)
            } else {
                Color32::from_rgb(46, 20, 22)
            }
        } else if i >= 11 {
            if active {
                Color32::from_rgb(245, 190, 45)
            } else {
                Color32::from_rgb(46, 38, 18)
            }
        } else if active {
            Color32::from_rgb(55, 225, 105)
        } else {
            Color32::from_rgb(18, 38, 26)
        };
        p.rect_filled(seg_r, 1.0_f32, col);
    }
}

/// Interactive DAW-style timeline with scrubbable playhead and draggable A/B loop markers.
fn draw_loop_timeline(
    ui: &mut Ui,
    transport: &MultitrackTransport,
    max_s: f32,
    pos_s: f32,
    loop_a: f32,
    loop_b: f32,
    loop_on: bool,
) {
    let w = (ui.available_width() - 8.0_f32).max(220.0_f32);
    let h = 34.0_f32;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click_and_drag());
    let track = rect.shrink2(Vec2::new(6.0_f32, 4.0_f32));
    let span = max_s.max(0.1_f32);

    let x_for_t = |t: f32| -> f32 {
        track.left() + (t.clamp(0.0_f32, span) / span) * track.width()
    };
    let t_for_x = |x: f32| -> f32 {
        (((x - track.left()) / track.width().max(1.0_f32)).clamp(0.0_f32, 1.0_f32)) * span
    };

    let ax = x_for_t(loop_a);
    let bx = x_for_t(loop_b);
    let px = x_for_t(pos_s);

    // Drag mode stored in egui temp memory: 0 = playhead, 1 = loop A, 2 = loop B
    let mode_id = ui.make_persistent_id("transport_timeline_drag_mode");
    if resp.drag_started() || resp.clicked() {
        if let Some(p) = resp.interact_pointer_pos() {
            let dist_a = (p.x - ax).abs();
            let dist_b = (p.x - bx).abs();
            let mode = if dist_a <= 10.0_f32 && dist_a <= dist_b {
                1_u8
            } else if dist_b <= 10.0_f32 {
                2_u8
            } else {
                0_u8
            };
            ui.data_mut(|d| d.insert_temp(mode_id, mode));
            if resp.clicked() && mode == 0 {
                transport.seek_seconds(t_for_x(p.x));
            }
        }
    }
    if resp.dragged() {
        let mode = ui.data_mut(|d| d.get_temp::<u8>(mode_id).unwrap_or(0));
        if let Some(p) = resp.interact_pointer_pos() {
            let t = t_for_x(p.x);
            match mode {
                1 => {
                    let min_gap = (span * 0.01_f32).clamp(0.1_f32, 1.0_f32);
                    let new_a = t.min((loop_b - min_gap).max(0.0_f32));
                    transport.set_loop_range_seconds(new_a, loop_b);
                }
                2 => {
                    let min_gap = (span * 0.01_f32).clamp(0.1_f32, 1.0_f32);
                    let new_b = t.max((loop_a + min_gap).min(span));
                    transport.set_loop_range_seconds(loop_a, new_b);
                }
                _ => {
                    transport.seek_seconds(t);
                }
            }
        }
    }

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        // Background track
        p.rect_filled(rect, 4.0_f32, Color32::from_rgb(14, 18, 24));
        p.rect_stroke(
            rect,
            4.0_f32,
            Stroke::new(1.0_f32, Color32::from_rgb(48, 56, 70)),
            StrokeKind::Inside,
        );

        // Subtle time grid ticks
        let ticks = 10usize;
        for i in 1..ticks {
            let tx = track.left() + (i as f32 / ticks as f32) * track.width();
            p.line_segment(
                [Pos2::new(tx, track.top() + 2.0_f32), Pos2::new(tx, track.bottom() - 2.0_f32)],
                Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(120, 136, 160, 36)),
            );
        }

        // Loop A..B shaded region
        let loop_rect = Rect::from_min_max(
            Pos2::new(ax, track.top()),
            Pos2::new(bx.max(ax + 2.0_f32), track.bottom()),
        );
        let (fill_c, edge_c, lbl_c) = if loop_on {
            (
                Color32::from_rgba_unmultiplied(245, 175, 45, 58),
                Color32::from_rgb(245, 185, 55),
                Color32::from_rgb(20, 16, 10),
            )
        } else {
            (
                Color32::from_rgba_unmultiplied(120, 130, 148, 30),
                Color32::from_rgb(115, 125, 142),
                Color32::from_rgb(220, 224, 232),
            )
        };
        p.rect_filled(loop_rect, 2.0_f32, fill_c);
        p.line_segment(
            [Pos2::new(loop_rect.left(), loop_rect.top()), Pos2::new(loop_rect.right(), loop_rect.top())],
            Stroke::new(2.0_f32, edge_c),
        );

        // Draggable [A and B] flags
        let flag_w = 13.0_f32;
        let flag_h = 13.0_f32;
        let a_flag = Rect::from_min_size(Pos2::new(ax, track.top()), Vec2::new(flag_w, flag_h));
        let b_flag = Rect::from_min_size(Pos2::new((bx - flag_w).max(track.left()), track.top()), Vec2::new(flag_w, flag_h));
        p.line_segment([Pos2::new(ax, track.top()), Pos2::new(ax, track.bottom())], Stroke::new(1.8_f32, edge_c));
        p.line_segment([Pos2::new(bx, track.top()), Pos2::new(bx, track.bottom())], Stroke::new(1.8_f32, edge_c));
        p.rect_filled(a_flag, 2.0_f32, edge_c);
        p.rect_filled(b_flag, 2.0_f32, edge_c);
        p.text(a_flag.center(), Align2::CENTER_CENTER, "A", FontId::proportional(9.0_f32), lbl_c);
        p.text(b_flag.center(), Align2::CENTER_CENTER, "B", FontId::proportional(9.0_f32), lbl_c);

        // Playhead bar
        p.line_segment(
            [Pos2::new(px, rect.top() + 1.0_f32), Pos2::new(px, rect.bottom() - 1.0_f32)],
            Stroke::new(2.2_f32, Color32::from_rgb(95, 225, 255)),
        );
        p.circle_filled(Pos2::new(px, rect.bottom() - 4.0_f32), 3.5_f32, Color32::WHITE);
    }

    let _ = resp.on_hover_text(
        "Timeline: Klicken/Ziehen zum Spulen • Marker [A] & [B] direkt ziehen für den Loop-Bereich",
    );
}

/// Keeps `patchbay.stage_stem_labels` and (optionally) `console.channels[i].scribble.name` in sync with stem order.
fn sync_labels_from_transport(
    transport: &MultitrackTransport,
    console: &mut ConsoleState,
    patchbay: &mut PatchbayState,
    sync_channel_names: bool,
) {
    let names = transport.stem_names();
    for slot in 0..32 {
        match &names[slot] {
            Some((name, _)) => {
                patchbay.stage_stem_labels[slot] = name.clone();
                if sync_channel_names {
                    console.channels[slot].scribble.name = name.chars().take(10).collect();
                }
            }
            None => {
                patchbay.stage_stem_labels[slot] = format!("Track {:02}", slot + 1);
                if sync_channel_names {
                    console.channels[slot].scribble.name = format!("Ch {:02}", slot + 1);
                }
            }
        }
    }
}

pub struct TransportUiState {
    pub split_stereo: bool,
    pub sync_channel_names: bool,
    pub drag_source_slot: Option<usize>,
    pub status_msg: Option<String>,
}

impl Default for TransportUiState {
    fn default() -> Self {
        Self {
            split_stereo: false,
            sync_channel_names: true,
            drag_source_slot: None,
            status_msg: None,
        }
    }
}

/// Renders the Multitrack Stem Loader, Demo-Band Generator, Live-Input & Synchronized Transport view.
pub fn render_transport_view(
    ui: &mut Ui,
    transport: &MultitrackTransport,
    live_input: &mut LiveInputController,
    console: &mut ConsoleState,
    patchbay: &mut PatchbayState,
    meters: &MeterSnapshot,
    ui_state: &mut TransportUiState,
) -> bool {
    let mut changed = false;

    egui::Frame::new()
        .fill(Color32::from_rgb(24, 28, 34))
        .stroke(Stroke::new(1.5_f32, Color32::from_rgb(48, 56, 68)))
        .corner_radius(6.0_f32)
        .inner_margin(10.0_f32)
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
                        .add_filter(
                            "Audio",
                            &["wav", "aiff", "aif", "mp3", "flac", "WAV", "AIFF", "AIF", "MP3", "FLAC"],
                        )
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
                ui.checkbox(
                    &mut ui_state.sync_channel_names,
                    "Kanal-Namen mitsortieren",
                )
                .on_hover_text(
                    "Aktualisiert beim Umsortieren automatisch auch die Kanal-Beschriftungen (Scribble Strips) auf der Konsole.",
                );

                if ui
                    .button("Sortieren A→Z")
                    .on_hover_text("Sortiert alle geladenen Stems alphabetisch nach Namen (leere Slots ans Ende).")
                    .clicked()
                {
                    let names = transport.stem_names();
                    let mut loaded_idx: Vec<(usize, String)> = names
                        .iter()
                        .enumerate()
                        .filter_map(|(i, s)| s.as_ref().map(|(n, _)| (i, n.to_lowercase())))
                        .collect();
                    loaded_idx.sort_by(|a, b| a.1.cmp(&b.1));
                    let mut order = [0usize; 32];
                    let mut pos = 0usize;
                    for (i, _) in loaded_idx {
                        order[pos] = i;
                        pos += 1;
                    }
                    for (i, s) in names.iter().enumerate() {
                        if s.is_none() && pos < 32 {
                            order[pos] = i;
                            pos += 1;
                        }
                    }
                    transport.reorder_stems(&order);
                    sync_labels_from_transport(transport, console, patchbay, ui_state.sync_channel_names);
                    ui_state.status_msg = Some("Stems alphabetisch (A→Z) sortiert.".to_string());
                    changed = true;
                }

                if ui
                    .button("Lücken schließen")
                    .on_hover_text("Rückt alle geladenen Stems ohne Lücken nach oben (ab Stage 01).")
                    .clicked()
                {
                    let names = transport.stem_names();
                    let mut order = [0usize; 32];
                    let mut pos = 0usize;
                    for (i, s) in names.iter().enumerate() {
                        if s.is_some() {
                            order[pos] = i;
                            pos += 1;
                        }
                    }
                    for (i, s) in names.iter().enumerate() {
                        if s.is_none() && pos < 32 {
                            order[pos] = i;
                            pos += 1;
                        }
                    }
                    transport.reorder_stems(&order);
                    sync_labels_from_transport(transport, console, patchbay, ui_state.sync_channel_names);
                    ui_state.status_msg = Some("Leere Lücken zwischen Stems geschlossen.".to_string());
                    changed = true;
                }

                if ui.button("Alle Stems leeren").clicked() {
                    transport.clear_all();
                    sync_labels_from_transport(transport, console, patchbay, ui_state.sync_channel_names);
                    ui_state.status_msg = Some("Alle Stems entfernt.".to_string());
                    changed = true;
                }

                ui.separator();

                if led_button(
                    ui,
                    "🎸 Demo-Band laden (9 Stems)",
                    false,
                    LedColor::Amber,
                    Vec2::new(198.0, 26.0),
                    false,
                )
                .on_hover_text("Erzeugt eine komplette 9-Spur Live-Band (Kick, Snare, HiHat, OH L/R, Bass, E-Gitarre, Keys, Lead Vox) zum sofortigen Losmischen")
                .clicked()
                {
                    let tracks = generate_demo_band();
                    let count = tracks.len();
                    transport.clear_all();
                    transport.set_test_signal(false);
                    for (idx, tr) in tracks.into_iter().enumerate() {
                        patchbay.stage_stem_labels[idx] = tr.stem.name.clone();
                        patchbay.stage_mic_types[idx] = tr.mic_type;
                        console.channels[idx].scribble.name = tr.scribble_name.to_string();
                        console.channels[idx].scribble.color = tr.color;
                        console.channels[idx].preamp.phantom_48v = tr.mic_type == MicType::Condenser48V;
                        console.channels[idx].fader = tr.default_fader;
                        console.channels[idx].pan = tr.default_pan;
                        transport.set_stem(idx, tr.stem);
                    }
                    transport.set_loop(true);
                    transport.set_playing(true);
                    ui_state.status_msg = Some(format!(
                        "Demo-Band ({count} Stems, 120 BPM Loop) geladen & gestartet!"
                    ));
                    changed = true;
                }
            });

            if let Some(ref msg) = ui_state.status_msg {
                ui.label(RichText::new(msg).color(Color32::from_rgb(110, 205, 250)));
            }

            ui.separator();

            // Transport Bar
            ui.horizontal_wrapped(|ui| {
                let playing = transport.is_playing();
                if led_button(
                    ui,
                    if playing { "PAUSE" } else { "PLAY" },
                    playing,
                    LedColor::Green,
                    Vec2::new(72.0_f32, 32.0_f32),
                    false,
                )
                .clicked()
                {
                    transport.set_playing(!playing);
                }

                if led_button(
                    ui,
                    "STOP",
                    false,
                    LedColor::Red,
                    Vec2::new(62.0_f32, 32.0_f32),
                    false,
                )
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
                    Vec2::new(62.0_f32, 32.0_f32),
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
                    Vec2::new(140.0_f32, 32.0_f32),
                    false,
                )
                .clicked()
                {
                    transport.set_test_signal(!test_on);
                }

                ui.separator();
                let total_s = transport.max_duration_seconds();
                let pos_s = transport.position_seconds().min(total_s);
                ui.label(
                    RichText::new(format!(
                        "{} / {}",
                        format_time_mmss(pos_s),
                        format_time_mmss(total_s)
                    ))
                    .monospace()
                    .size(13.0_f32)
                    .color(Color32::from_rgb(130, 225, 255)),
                );
            });

            ui.add_space(6.0_f32);

            // Interactive DAW-style A-B Loop & Scrub Timeline
            let max_s = transport.max_duration_seconds();
            let pos_s = transport.position_seconds().min(max_s);
            let (mut loop_a, mut loop_b) = transport.loop_range_seconds();
            if loop_b <= loop_a || loop_b > max_s {
                loop_b = max_s;
            }
            let loop_on = transport.is_loop();
            draw_loop_timeline(ui, transport, max_s, pos_s, loop_a, loop_b, loop_on);

            ui.add_space(4.0_f32);

            // Loop Control Strip (In A / Set A / Out B / Set B / Jump to A / Reset)
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("LOOP CONTROL:")
                        .strong()
                        .size(10.5_f32)
                        .color(Color32::from_rgb(245, 190, 65)),
                );

                ui.label("In (A):");
                let max_a = (loop_b - 0.1_f32).max(0.0_f32);
                if ui
                    .add(
                        egui::DragValue::new(&mut loop_a)
                            .speed(0.1_f32)
                            .range(0.0_f32..=max_a)
                            .suffix(" s")
                            .fixed_decimals(1),
                    )
                    .changed()
                {
                    transport.set_loop_range_seconds(loop_a, loop_b);
                }
                if ui
                    .small_button("Set A")
                    .on_hover_text("Setzt Loop-Start (A) auf die aktuelle Abspielposition")
                    .clicked()
                {
                    let new_a = pos_s.min((loop_b - 0.1_f32).max(0.0_f32));
                    transport.set_loop_range_seconds(new_a, loop_b);
                }

                ui.add_space(6.0_f32);
                ui.label("Out (B):");
                let min_b = (loop_a + 0.1_f32).min(max_s);
                if ui
                    .add(
                        egui::DragValue::new(&mut loop_b)
                            .speed(0.1_f32)
                            .range(min_b..=max_s)
                            .suffix(" s")
                            .fixed_decimals(1),
                    )
                    .changed()
                {
                    transport.set_loop_range_seconds(loop_a, loop_b);
                }
                if ui
                    .small_button("Set B")
                    .on_hover_text("Setzt Loop-Ende (B) auf die aktuelle Abspielposition")
                    .clicked()
                {
                    let new_b = pos_s.max((loop_a + 0.1_f32).min(max_s));
                    transport.set_loop_range_seconds(loop_a, new_b);
                }

                ui.add_space(6.0_f32);
                if ui
                    .small_button("⏮ Zu A")
                    .on_hover_text("Springt sofort zum Loop-Start (A)")
                    .clicked()
                {
                    transport.seek_to_loop_start();
                }
                if ui
                    .small_button("Reset Loop")
                    .on_hover_text("Setzt den Loop auf die gesamte Songlänge zurück")
                    .clicked()
                {
                    transport.reset_loop_range();
                }

                ui.label(
                    RichText::new(format!("(Länge: {:.1} s)", (loop_b - loop_a).max(0.0_f32)))
                        .size(10.5_f32)
                        .color(Color32::from_rgb(165, 178, 196)),
                );
            });

            ui.separator();

            // Live Audio Interface / Microphone Input
            ui.horizontal_wrapped(|ui| {
                let live_on = live_input.is_active();
                if led_button(
                    ui,
                    if live_on { "🎙 LIVE INPUT: AN" } else { "🎙 LIVE INPUT: AUS" },
                    live_on,
                    LedColor::Green,
                    Vec2::new(150.0, 26.0),
                    false,
                )
                .on_hover_text("Öffnet den Standard-Mikrofon-/Audio-Interface-Eingang über PipeWire/PulseAudio (48 kHz Stereo)")
                .clicked()
                {
                    if live_on {
                        live_input.stop();
                        ui_state.status_msg = Some("Live-Audio-Input gestoppt.".to_string());
                    } else {
                        match live_input.start() {
                            Ok(()) => {
                                ui_state.status_msg = Some("Live-Audio-Input aktiv (Patchbar in Patchbay / Ch 15-16).".to_string());
                            }
                            Err(e) => {
                                ui_state.status_msg = Some(format!("Live-Input Fehler: {e}"));
                            }
                        }
                    }
                }

                ui.label("L:");
                level_meter_vertical(ui, meters.live_in_db[0], 9.0, 22.0);
                ui.label("R:");
                level_meter_vertical(ui, meters.live_in_db[1], 9.0, 22.0);

                if ui.button("Quick-Patch → Ch 15/16").clicked() {
                    patchbay.quick_patch_live_mic();
                    console.channels[14].scribble.name = "Live In L".to_string();
                    console.channels[15].scribble.name = "Live In R".to_string();
                    ui_state.status_msg = Some("Live Mic/Line L/R auf Local In 15/16 gepatcht.".to_string());
                    changed = true;
                }

                ui.label(
                    RichText::new(live_input.status_text())
                        .size(10.5)
                        .color(Color32::GRAY),
                );
            });
        });

    ui.add_space(8.0_f32);

    // Stem Slot Table with Drag & Drop + Up/Down sorting
    let names = transport.stem_names();
    let mut pending_move: Option<(usize, usize)> = None;
    let mut pending_swap: Option<(usize, usize)> = None;
    let pointer_pos = ui.input(|i| i.pointer.hover_pos());
    let pointer_released = ui.input(|i| i.pointer.any_released());
    let mut row_rects: [Option<Rect>; 32] = [None; 32];

    egui::ScrollArea::vertical()
        .id_salt("stem_list_scroll")
        .show(ui, |ui| {
            egui::Grid::new("stem_slots_grid")
                .num_columns(6)
                .striped(true)
                .spacing([12.0_f32, 6.0_f32])
                .show(ui, |ui| {
                    ui.label(RichText::new("Reihenfolge").strong());
                    ui.label(RichText::new("Spur").strong());
                    ui.label(RichText::new("Geladene Datei / Name").strong());
                    ui.label(RichText::new("Dauer").strong());
                    ui.label(RichText::new("Pegel").strong());
                    ui.label(RichText::new("Aktion").strong());
                    ui.end_row();

                    for slot in 0..32 {
                        let row_top = ui.cursor().top();
                        // Column 1: Drag handle + Up/Down buttons
                        ui.horizontal(|ui| {
                            let (h_rect, h_resp) = ui.allocate_exact_size(
                                Vec2::new(20.0_f32, 18.0_f32),
                                Sense::click_and_drag(),
                            );
                            let is_dragging_this = ui_state.drag_source_slot == Some(slot);
                            let bg = if is_dragging_this {
                                Color32::from_rgb(245, 175, 45)
                            } else if h_resp.hovered() {
                                Color32::from_rgb(65, 76, 94)
                            } else {
                                Color32::from_rgb(36, 42, 52)
                            };
                            ui.painter().rect_filled(h_rect, 3.0_f32, bg);
                            ui.painter().text(
                                h_rect.center(),
                                Align2::CENTER_CENTER,
                                "☰",
                                FontId::proportional(11.0_f32),
                                if is_dragging_this { Color32::BLACK } else { Color32::LIGHT_GRAY },
                            );
                            if h_resp.drag_started() {
                                ui_state.drag_source_slot = Some(slot);
                            }
                            let _ = h_resp.on_hover_text(
                                "Ziehen, um diesen Stem auf einen anderen Slot (Stage 01..32) zu verschieben",
                            );

                            if ui
                                .add_enabled(slot > 0, egui::Button::new("▲").small())
                                .on_hover_text("Eine Spur nach oben verschieben")
                                .clicked()
                            {
                                pending_swap = Some((slot, slot - 1));
                            }
                            if ui
                                .add_enabled(slot < 31, egui::Button::new("▼").small())
                                .on_hover_text("Eine Spur nach unten verschieben")
                                .clicked()
                            {
                                pending_swap = Some((slot, slot + 1));
                            }
                        });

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
                        let row_bot = ui.cursor().top();
                        row_rects[slot] = Some(Rect::from_min_max(
                            Pos2::new(ui.min_rect().left(), row_top),
                            Pos2::new(ui.max_rect().right().max(ui.min_rect().left() + 400.0_f32), row_bot),
                        ));
                    }
                });

            // Highlight drop target while dragging a stem row
            if let Some(src) = ui_state.drag_source_slot {
                if let Some(pos) = pointer_pos {
                    let mut target = None;
                    for (slot, rr) in row_rects.iter().enumerate() {
                        if let Some(r) = rr {
                            if pos.y >= r.top() && pos.y <= r.bottom() {
                                target = Some((slot, *r));
                                break;
                            }
                        }
                    }
                    if let Some((dst, r)) = target {
                        if dst != src {
                            ui.painter().rect_stroke(
                                r,
                                2.0_f32,
                                Stroke::new(2.0_f32, Color32::from_rgb(245, 185, 55)),
                                StrokeKind::Inside,
                            );
                        }
                        if pointer_released {
                            if dst != src {
                                pending_move = Some((src, dst));
                            }
                            ui_state.drag_source_slot = None;
                        }
                    } else if pointer_released {
                        ui_state.drag_source_slot = None;
                    }
                } else if pointer_released {
                    ui_state.drag_source_slot = None;
                }
            }
        });

    if let Some((a, b)) = pending_swap {
        transport.swap_stems(a, b);
        sync_labels_from_transport(transport, console, patchbay, ui_state.sync_channel_names);
        changed = true;
    } else if let Some((from, to)) = pending_move {
        transport.move_stem(from, to);
        sync_labels_from_transport(transport, console, patchbay, ui_state.sync_channel_names);
        ui_state.status_msg = Some(format!(
            "Stem von Stage {:02} nach Stage {:02} verschoben.",
            from + 1,
            to + 1
        ));
        changed = true;
    }

    changed
}
