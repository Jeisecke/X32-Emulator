use egui::{Color32, ComboBox, Pos2, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};
use x32_audio::UsbRecorder;
use x32_core::{
    AssignButtonTarget, AssignEncoderTarget, ConsoleState, MonitorSource, OscillatorType,
    OutputSource, ScribbleColor, ScribbleIcon, SoloMode, UsbRecSource,
};

use crate::widgets::{led_button, level_meter_vertical, x32_compact_bar, LedColor};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MonitorSubTab {
    Monitor,
    Talkback,
    Oscillator,
}

impl MonitorSubTab {
    pub const ALL: [(Self, &'static str); 3] = [
        (Self::Monitor, "monitor"),
        (Self::Talkback, "talkback"),
        (Self::Oscillator, "oscillator"),
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignSubTab {
    Home,
    SetA,
    SetB,
    SetC,
}

impl AssignSubTab {
    pub const ALL: [(Self, &'static str); 4] = [
        (Self::Home, "home"),
        (Self::SetA, "set A"),
        (Self::SetB, "set B"),
        (Self::SetC, "set C"),
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecorderSubTab {
    Home,
    Config,
}

impl RecorderSubTab {
    pub const ALL: [(Self, &'static str); 2] =
        [(Self::Home, "home"), (Self::Config, "config")];
}

fn section_box<R>(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(Color32::from_rgb(13, 21, 35))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(38, 54, 78)))
        .corner_radius(4.0_f32)
        .inner_margin(6.0_f32)
        .show(ui, |ui| {
            ui.label(
                RichText::new(title)
                    .size(9.0_f32)
                    .strong()
                    .color(Color32::from_rgb(115, 195, 245)),
            );
            ui.add_space(3.0_f32);
            body(ui)
        })
        .inner
}

pub fn render_monitor_page(
    ui: &mut Ui,
    console: &mut ConsoleState,
    tab: MonitorSubTab,
    avail_w: f32,
) -> bool {
    let mut changed = false;
    match tab {
        MonitorSubTab::Monitor => {
            changed |= section_box(ui, "MONITOR MATRIX & SOURCE (MANUAL S. 58)", |ui| {
                let mut chg = false;
                ui.horizontal_wrapped(|ui| {
                    ui.label("Source:");
                    ComboBox::from_id_salt("mon_source_combo")
                        .selected_text(console.monitor.monitor_source.label())
                        .show_ui(ui, |ui| {
                            for src in MonitorSource::ALL {
                                if ui
                                    .selectable_value(
                                        &mut console.monitor.monitor_source,
                                        src,
                                        src.label(),
                                    )
                                    .changed()
                                {
                                    chg = true;
                                }
                            }
                        });
                    chg |= x32_compact_bar(
                        ui,
                        "Trim",
                        &mut console.monitor.source_trim_db,
                        -20.0_f32,
                        20.0_f32,
                        0.0_f32,
                        "dB",
                        Color32::from_rgb(80, 185, 250),
                        true,
                        98.0_f32,
                    )
                    .changed();
                    chg |= x32_compact_bar(
                        ui,
                        "Level",
                        &mut console.monitor.monitor_level,
                        0.0_f32,
                        1.0_f32,
                        0.75_f32,
                        "",
                        Color32::from_rgb(245, 175, 45),
                        false,
                        98.0_f32,
                    )
                    .changed();
                });
                ui.horizontal_wrapped(|ui| {
                    chg |= ui
                        .checkbox(&mut console.monitor.use_master_fader, "Use Master Fader")
                        .changed();
                    chg |= ui.checkbox(&mut console.monitor.mono_on, "Mono").changed();
                    chg |= ui.checkbox(&mut console.monitor.dim_on, "Dim").changed();
                    chg |= x32_compact_bar(
                        ui,
                        "Dim Att",
                        &mut console.monitor.dim_att_db,
                        0.0_f32,
                        40.0_f32,
                        20.0_f32,
                        "dB",
                        Color32::from_rgb(245, 130, 55),
                        false,
                        98.0_f32,
                    )
                    .changed();
                });
                ui.horizontal_wrapped(|ui| {
                    chg |= ui
                        .checkbox(&mut console.monitor.monitor_delay_on, "Monitor Delay")
                        .changed();
                    chg |= x32_compact_bar(
                        ui,
                        "Delay",
                        &mut console.monitor.monitor_delay_ms,
                        0.3_f32,
                        500.0_f32,
                        0.3_f32,
                        "ms",
                        Color32::from_rgb(80, 215, 140),
                        false,
                        110.0_f32,
                    )
                    .changed();
                    let d_m = console.monitor.monitor_delay_ms * 0.3432_f32;
                    let d_ft = d_m * 3.28084_f32;
                    ui.label(
                        RichText::new(format!("{d_m:.1} m / {d_ft:.1} ft"))
                            .monospace()
                            .size(9.0_f32)
                            .color(Color32::from_rgb(160, 200, 180)),
                    );
                });
                chg
            });
            ui.add_space(4.0_f32);
            changed |= section_box(ui, "SOLO OPTIONS", |ui| {
                let mut chg = false;
                ui.horizontal_wrapped(|ui| {
                    ui.label("Ch:");
                    for (m, lbl) in [(SoloMode::Pfl, "PFL"), (SoloMode::Afl, "AFL")] {
                        if ui
                            .selectable_label(console.monitor.channel_solo_mode == m, lbl)
                            .clicked()
                        {
                            console.monitor.channel_solo_mode = m;
                            chg = true;
                        }
                    }
                    ui.separator();
                    ui.label("Bus:");
                    for (m, lbl) in [(SoloMode::Pfl, "PFL"), (SoloMode::Afl, "AFL")] {
                        if ui
                            .selectable_label(console.monitor.bus_solo_mode == m, lbl)
                            .clicked()
                        {
                            console.monitor.bus_solo_mode = m;
                            chg = true;
                        }
                    }
                    ui.separator();
                    ui.label("Aux:");
                    for (m, lbl) in [(SoloMode::Pfl, "PFL"), (SoloMode::Afl, "AFL")] {
                        if ui
                            .selectable_label(console.monitor.aux_solo_mode == m, lbl)
                            .clicked()
                        {
                            console.monitor.aux_solo_mode = m;
                            chg = true;
                        }
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    chg |= ui
                        .checkbox(&mut console.monitor.exclusive_solo, "Exclusive Solo")
                        .changed();
                    chg |= ui
                        .checkbox(&mut console.monitor.solo_follows_select, "Solo Follows Select")
                        .changed();
                    chg |= ui
                        .checkbox(&mut console.monitor.select_follows_solo, "Select Follows Solo")
                        .changed();
                    chg |= ui
                        .checkbox(&mut console.monitor.dca_group_afl, "DCA Group AFL")
                        .changed();
                });
                chg
            });
        }
        MonitorSubTab::Talkback => {
            changed |= section_box(ui, "TALKBACK A / B KONFIGURATION (MANUAL S. 59)", |ui| {
                let mut chg = false;
                let tb = &mut console.monitor.talkback;
                ui.horizontal_wrapped(|ui| {
                    chg |= ui.checkbox(&mut tb.internal_mic, "Internal Mic").changed();
                    chg |= ui.checkbox(&mut tb.auto_dim, "Auto Dim").changed();
                    chg |= x32_compact_bar(
                        ui,
                        "TB Gain",
                        &mut tb.gain_db,
                        0.0_f32,
                        48.0_f32,
                        18.0_f32,
                        "dB",
                        Color32::from_rgb(245, 175, 45),
                        false,
                        105.0_f32,
                    )
                    .changed();
                });
                ui.separator();
                let col_w = ((avail_w - 28.0_f32) * 0.5_f32).max(150.0_f32);
                ui.horizontal_top(|ui| {
                    for (is_b, title) in [(false, "TALK A"), (true, "TALK B")] {
                        ui.vertical(|ui| {
                            ui.set_width(col_w);
                            let (on, latch, mask) = if is_b {
                                (&mut tb.talk_b_on, &mut tb.talk_b_latch, &mut tb.talk_b_dest_mask)
                            } else {
                                (&mut tb.talk_a_on, &mut tb.talk_a_latch, &mut tb.talk_a_dest_mask)
                            };
                            ui.horizontal(|ui| {
                                if led_button(
                                    ui,
                                    title,
                                    *on,
                                    LedColor::Amber,
                                    Vec2::new(62.0_f32, 20.0_f32),
                                    false,
                                )
                                .clicked()
                                {
                                    *on = !*on;
                                    chg = true;
                                }
                                chg |= ui.checkbox(latch, "Latch").changed();
                            });
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(2.0_f32, 2.0_f32);
                                for b in 0..16 {
                                    let bit = 1_u32 << b;
                                    let active = (*mask & bit) != 0;
                                    if ui
                                        .selectable_label(active, RichText::new(format!("B{:02}", b + 1)).size(8.5_f32))
                                        .clicked()
                                    {
                                        *mask ^= bit;
                                        chg = true;
                                    }
                                }
                                for (bit_idx, lbl) in [(16, "LR"), (17, "M/C")] {
                                    let bit = 1_u32 << bit_idx;
                                    let active = (*mask & bit) != 0;
                                    if ui
                                        .selectable_label(active, RichText::new(lbl).size(8.5_f32))
                                        .clicked()
                                    {
                                        *mask ^= bit;
                                        chg = true;
                                    }
                                }
                            });
                        });
                    }
                });
                chg
            });
        }
        MonitorSubTab::Oscillator => {
            changed |= section_box(ui, "DUAL-FREQUENZ TEST-OSZILLATOR (MANUAL S. 59)", |ui| {
                let mut chg = false;
                let mon = &mut console.monitor;
                ui.horizontal_wrapped(|ui| {
                    if led_button(
                        ui,
                        if mon.osc_on { "OSC ON" } else { "OSC OFF" },
                        mon.osc_on,
                        LedColor::Red,
                        Vec2::new(72.0_f32, 22.0_f32),
                        false,
                    )
                    .clicked()
                    {
                        mon.osc_on = !mon.osc_on;
                        chg = true;
                    }
                    for t in OscillatorType::ALL {
                        if ui.selectable_label(mon.osc_type == t, t.label()).clicked() {
                            mon.osc_type = t;
                            chg = true;
                        }
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    chg |= x32_compact_bar(
                        ui,
                        "Level",
                        &mut mon.osc_level_db,
                        -60.0_f32,
                        -3.0_f32,
                        -20.0_f32,
                        "dB",
                        Color32::from_rgb(245, 130, 55),
                        false,
                        115.0_f32,
                    )
                    .changed();
                    chg |= x32_compact_bar(
                        ui,
                        "Freq 1",
                        &mut mon.osc_freq_hz,
                        20.0_f32,
                        20000.0_f32,
                        1000.0_f32,
                        "Hz",
                        Color32::from_rgb(80, 185, 250),
                        true,
                        115.0_f32,
                    )
                    .changed();
                    chg |= x32_compact_bar(
                        ui,
                        "Freq 2",
                        &mut mon.osc_freq_alt_hz,
                        20.0_f32,
                        20000.0_f32,
                        100.0_f32,
                        "Hz",
                        Color32::from_rgb(80, 215, 140),
                        true,
                        115.0_f32,
                    )
                    .changed();
                    if ui.selectable_label(mon.osc_use_alt, "USE F2").clicked() {
                        mon.osc_use_alt = !mon.osc_use_alt;
                        chg = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Destination:");
                    ComboBox::from_id_salt("osc_dest_combo_mon")
                        .selected_text(mon.osc_dest.label())
                        .show_ui(ui, |ui| {
                            for src in OutputSource::common_sources() {
                                if ui
                                    .selectable_value(&mut mon.osc_dest, src, src.label())
                                    .changed()
                                {
                                    chg = true;
                                }
                            }
                        });
                });
                chg
            });
        }
    }
    changed
}

pub fn render_assign_page(
    ui: &mut Ui,
    console: &mut ConsoleState,
    tab: AssignSubTab,
    avail_w: f32,
) -> bool {
    let mut changed = false;
    match tab {
        AssignSubTab::Home => {
            changed |= section_box(ui, "ASSIGN SETS A / B / C ÜBERSICHT (MANUAL S. 62)", |ui| {
                let mut chg = false;
                ui.horizontal(|ui| {
                    ui.label("Aktives Set auf Konsole:");
                    for (idx, lbl) in [(0, "Set A"), (1, "Set B"), (2, "Set C")] {
                        if ui
                            .selectable_label(console.assign.active_set == idx, lbl)
                            .clicked()
                        {
                            console.assign.active_set = idx;
                            chg = true;
                        }
                    }
                });
                ui.separator();
                let col_w = ((avail_w - 30.0_f32) / 3.0_f32).max(110.0_f32);
                ui.horizontal_top(|ui| {
                    for (s_idx, lbl) in [(0, "SET A"), (1, "SET B"), (2, "SET C")] {
                        ui.vertical(|ui| {
                            ui.set_width(col_w);
                            ui.label(
                                RichText::new(lbl)
                                    .strong()
                                    .size(9.5_f32)
                                    .color(if console.assign.active_set == s_idx {
                                        Color32::from_rgb(245, 195, 55)
                                    } else {
                                        Color32::from_rgb(160, 185, 210)
                                    }),
                            );
                            for (e_i, enc) in console.assign.sets[s_idx].encoders.iter().enumerate() {
                                ui.label(
                                    RichText::new(format!("E{}: {}", e_i + 1, enc.label()))
                                        .monospace()
                                        .size(8.5_f32),
                                );
                            }
                            ui.add_space(2.0_f32);
                            for (b_i, btn) in console.assign.sets[s_idx].buttons.iter().enumerate() {
                                ui.label(
                                    RichText::new(format!("B{}: {}", b_i + 1, btn.label()))
                                        .monospace()
                                        .size(8.0_f32)
                                        .color(Color32::from_rgb(185, 205, 225)),
                                );
                            }
                        });
                    }
                });
                chg
            });
        }
        AssignSubTab::SetA | AssignSubTab::SetB | AssignSubTab::SetC => {
            let s_idx = match tab {
                AssignSubTab::SetA => 0,
                AssignSubTab::SetB => 1,
                _ => 2,
            };
            let title = format!("ASSIGN SET {} KONFIGURIEREN", ["A", "B", "C"][s_idx]);
            changed |= section_box(ui, &title, |ui| {
                let mut chg = false;
                let enc_opts = AssignEncoderTarget::common_options();
                let btn_opts = AssignButtonTarget::common_options();
                ui.label(RichText::new("4 Drehgeber (Encoders):").size(9.0_f32).strong());
                ui.horizontal_wrapped(|ui| {
                    for e_i in 0..4 {
                        let cur = console.assign.sets[s_idx].encoders[e_i];
                        ComboBox::from_id_salt(("asgn_enc", s_idx, e_i))
                            .width(108.0_f32)
                            .selected_text(format!("E{}: {}", e_i + 1, cur.short_label()))
                            .show_ui(ui, |ui| {
                                for opt in &enc_opts {
                                    if ui
                                        .selectable_value(
                                            &mut console.assign.sets[s_idx].encoders[e_i],
                                            *opt,
                                            opt.label(),
                                        )
                                        .changed()
                                    {
                                        chg = true;
                                    }
                                }
                            });
                    }
                });
                ui.add_space(4.0_f32);
                ui.label(RichText::new("8 Taster (Buttons 1–8):").size(9.0_f32).strong());
                egui::Grid::new(("asgn_btn_grid", s_idx))
                    .num_columns(2)
                    .spacing([12.0_f32, 3.0_f32])
                    .show(ui, |ui| {
                        for b_i in 0..8 {
                            let cur = console.assign.sets[s_idx].buttons[b_i];
                            ComboBox::from_id_salt(("asgn_btn", s_idx, b_i))
                                .width(175.0_f32)
                                .selected_text(format!("Btn {}: {}", b_i + 1, cur.label()))
                                .show_ui(ui, |ui| {
                                    for opt in &btn_opts {
                                        if ui
                                            .selectable_value(
                                                &mut console.assign.sets[s_idx].buttons[b_i],
                                                *opt,
                                                opt.label(),
                                            )
                                            .changed()
                                        {
                                            chg = true;
                                        }
                                    }
                                });
                            if b_i % 2 == 1 {
                                ui.end_row();
                            }
                        }
                    });
                chg
            });
        }
    }
    changed
}

pub fn render_recorder_page(
    ui: &mut Ui,
    console: &mut ConsoleState,
    rec: &UsbRecorder,
    tab: RecorderSubTab,
    toast: &mut Option<String>,
    avail_w: f32,
) -> bool {
    let mut changed = false;
    match tab {
        RecorderSubTab::Home => {
            section_box(ui, "USB 2-TRACK STEREO WAV RECORDER (48 kHz / 16-BIT, MANUAL S. 60)", |ui| {
                let is_rec = rec.is_recording();
                let is_play = rec.is_playing();
                let [lvl_l, lvl_r] = rec.level_db();
                let rec_s = rec.recorded_seconds();
                let play_pos = rec.playback_position_seconds();
                let play_dur = rec.playback_duration_seconds();

                ui.horizontal(|ui| {
                    // Retro dual-reel graphic
                    let reel_w = (avail_w * 0.44_f32).clamp(130.0_f32, 220.0_f32);
                    let (reel_rect, _) = ui.allocate_exact_size(Vec2::new(reel_w, 64.0_f32), Sense::hover());
                    let p = ui.painter_at(reel_rect);
                    p.rect_filled(reel_rect, 4.0_f32, Color32::from_rgb(8, 12, 20));
                    p.rect_stroke(
                        reel_rect,
                        4.0_f32,
                        Stroke::new(1.0_f32, Color32::from_rgb(48, 62, 86)),
                        StrokeKind::Inside,
                    );
                    let angle = if is_rec || is_play {
                        ui.input(|i| i.time as f32) * 3.0_f32
                    } else {
                        0.0_f32
                    };
                    if is_rec || is_play {
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
                    }
                    for cx_f in [0.28_f32, 0.72_f32] {
                        let c = Pos2::new(reel_rect.left() + reel_rect.width() * cx_f, reel_rect.center().y);
                        p.circle_filled(c, 22.0_f32, Color32::from_rgb(26, 30, 38));
                        p.circle_stroke(c, 22.0_f32, Stroke::new(1.5_f32, Color32::from_rgb(130, 145, 165)));
                        for spoke in 0..3 {
                            let a = angle + spoke as f32 * (std::f32::consts::TAU / 3.0_f32);
                            let tip = Pos2::new(c.x + a.cos() * 17.0_f32, c.y + a.sin() * 17.0_f32);
                            p.line_segment([c, tip], Stroke::new(2.0_f32, Color32::from_rgb(195, 205, 218)));
                        }
                        p.circle_filled(c, 5.0_f32, Color32::from_rgb(245, 175, 45));
                    }
                    let status_col = if is_rec {
                        Color32::from_rgb(245, 65, 55)
                    } else if is_play {
                        Color32::from_rgb(80, 225, 125)
                    } else {
                        Color32::from_rgb(145, 165, 190)
                    };
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(if is_rec {
                                "● RECORDING"
                            } else if is_play {
                                "▶ PLAYING -> AUX 7/8"
                            } else {
                                "■ READY"
                            })
                            .strong()
                            .color(status_col),
                        );
                        ui.label(
                            RichText::new(format!("Rec: {rec_s:05.1} s  |  Deck: {}", rec.playback_name()))
                                .monospace()
                                .size(9.0_f32),
                        );
                        ui.label(
                            RichText::new(format!("Play: {play_pos:05.1} / {play_dur:05.1} s"))
                                .monospace()
                                .size(9.0_f32)
                                .color(Color32::from_rgb(175, 195, 220)),
                        );
                    });
                    ui.add_space(6.0_f32);
                    level_meter_vertical(ui, lvl_l, 10.0_f32, 60.0_f32);
                    level_meter_vertical(ui, lvl_r, 10.0_f32, 60.0_f32);
                });

                ui.add_space(5.0_f32);
                ui.horizontal_wrapped(|ui| {
                    if led_button(ui, "REC", is_rec, LedColor::Red, Vec2::new(56.0_f32, 22.0_f32), false).clicked() {
                        if is_rec {
                            rec.stop_recording();
                            *toast = Some(format!("Aufnahme gestoppt ({:.1}s)", rec.recorded_seconds()));
                        } else {
                            rec.start_recording();
                            *toast = Some("USB-Aufnahme gestartet...".to_string());
                        }
                    }
                    if led_button(ui, "PLAY", is_play, LedColor::Green, Vec2::new(56.0_f32, 22.0_f32), false).clicked() {
                        rec.set_playing(!is_play);
                    }
                    if ui.button("STOP").clicked() {
                        if is_rec {
                            rec.stop_recording();
                        }
                        rec.stop_playback();
                    }
                    if ui.button("Rec → Deck").clicked() {
                        rec.load_recorded_for_playback();
                        *toast = Some("Aufnahme im Tape Deck geladen (Aux 7/8)".to_string());
                    }
                    if ui.button("WAV laden...").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Audio", &["wav", "aiff", "aif", "flac", "mp3"])
                            .pick_file()
                        {
                            match rec.load_wav(&path) {
                                Ok(n) => *toast = Some(format!("Geladen: {} ({:.1}s)", path.display(), n as f32 / 48000.0_f32)),
                                Err(e) => *toast = Some(format!("Fehler: {e}")),
                            }
                        }
                    }
                    if ui.button("WAV speichern...").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_file_name("x32_recording.wav")
                            .add_filter("WAV Audio", &["wav"])
                            .save_file()
                        {
                            match rec.save_wav(&path) {
                                Ok(n) => *toast = Some(format!("Gespeichert: {} ({:.1}s)", path.display(), n as f32 / 48000.0_f32)),
                                Err(e) => *toast = Some(format!("Fehler: {e}")),
                            }
                        }
                    }
                });
                if let Some(msg) = toast.as_ref() {
                    ui.label(RichText::new(msg).size(9.0_f32).color(Color32::LIGHT_BLUE));
                }
            });
        }
        RecorderSubTab::Config => {
            changed |= section_box(ui, "RECORDER QUELLE & PEGEL", |ui| {
                let mut chg = false;
                ui.horizontal_wrapped(|ui| {
                    ui.label("Record Source:");
                    let opts = UsbRecSource::all_options();
                    ComboBox::from_id_salt("usb_rec_src_combo")
                        .selected_text(console.monitor.usb_rec.source.label())
                        .show_ui(ui, |ui| {
                            for src in opts {
                                if ui
                                    .selectable_value(
                                        &mut console.monitor.usb_rec.source,
                                        src,
                                        src.label(),
                                    )
                                    .changed()
                                {
                                    chg = true;
                                }
                            }
                        });
                    chg |= x32_compact_bar(
                        ui,
                        "Rec Trim",
                        &mut console.monitor.usb_rec.trim_db,
                        -18.0_f32,
                        18.0_f32,
                        0.0_f32,
                        "dB",
                        Color32::from_rgb(80, 185, 250),
                        true,
                        120.0_f32,
                    )
                    .changed();
                });
                ui.label(
                    RichText::new("Hinweis: Wiedergabe aus dem Tape Deck speist automatisch Aux 7/8 (USB L/R).")
                        .size(9.0_f32)
                        .color(Color32::GRAY),
                );
                chg
            });
        }
    }
    changed
}

pub fn render_dca_groups_setup(ui: &mut Ui, console: &mut ConsoleState, _avail_w: f32) -> bool {
    let mut changed = false;
    changed |= section_box(ui, "DCA GRUPPEN 1–8 VERWALTUNG (MANUAL S. 53)", |ui| {
        let mut chg = false;
        for d in 0..8 {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("DCA {}:", d + 1)).monospace().strong().size(9.0_f32));
                chg |= ui
                    .add(egui::TextEdit::singleline(&mut console.dcas[d].scribble.name).desired_width(68.0_f32))
                    .changed();
                ComboBox::from_id_salt(("dca_col", d))
                    .width(60.0_f32)
                    .selected_text(console.dcas[d].scribble.color.label())
                    .show_ui(ui, |ui| {
                        for col in ScribbleColor::ALL {
                            if ui
                                .selectable_value(&mut console.dcas[d].scribble.color, col, col.label())
                                .changed()
                            {
                                chg = true;
                            }
                        }
                    });
                ComboBox::from_id_salt(("dca_icon", d))
                    .width(68.0_f32)
                    .selected_text(console.dcas[d].scribble.icon.label())
                    .show_ui(ui, |ui| {
                        for ic in ScribbleIcon::ALL {
                            if ui
                                .selectable_value(&mut console.dcas[d].scribble.icon, ic, ic.label())
                                .changed()
                            {
                                chg = true;
                            }
                        }
                    });
                if let Some(ch_idx) = match console.selected {
                    x32_core::SelectedStrip::Input(i) => Some(i),
                    _ => None,
                } {
                    let bit = 1_u8 << d;
                    let mut member = (console.channels[ch_idx].dca_mask & bit) != 0;
                    if ui
                        .checkbox(&mut member, format!("Ch {:02}", ch_idx + 1))
                        .changed()
                    {
                        if member {
                            console.channels[ch_idx].dca_mask |= bit;
                        } else {
                            console.channels[ch_idx].dca_mask &= !bit;
                        }
                        chg = true;
                    }
                }
            });
        }
        chg
    });
    changed
}

pub fn render_param_safes_tab(ui: &mut Ui, console: &mut ConsoleState) -> bool {
    let mut changed = false;
    changed |= section_box(ui, "PARAMETER SAFES (MANUAL S. 64)", |ui| {
        let mut chg = false;
        let s = &mut console.recall_safes;
        ui.label(RichText::new("Global / Legacy:").size(9.0_f32).strong());
        ui.horizontal_wrapped(|ui| {
            chg |= ui.checkbox(&mut s.routing, "Routing").changed();
            chg |= ui.checkbox(&mut s.main_lr, "Main LR/MC").changed();
            chg |= ui.checkbox(&mut s.fx_rack, "FX Rack").changed();
            chg |= ui.checkbox(&mut s.monitor, "Monitor/Osc").changed();
            chg |= ui.checkbox(&mut s.bus_masters, "Bus Masters").changed();
            chg |= ui.checkbox(&mut s.dcas, "DCAs").changed();
            chg |= ui.checkbox(&mut s.mute_groups, "Mute Groups").changed();
        });
        ui.separator();
        let p = &mut s.params;
        ui.label(RichText::new("Input Channels:").size(9.0_f32).strong());
        ui.horizontal_wrapped(|ui| {
            chg |= ui.checkbox(&mut p.in_ha_preamp, "HA/Preamp").changed();
            chg |= ui.checkbox(&mut p.in_config, "Config/Link").changed();
            chg |= ui.checkbox(&mut p.in_eq, "EQ").changed();
            chg |= ui.checkbox(&mut p.in_gate_dyn, "Gate/Dyn").changed();
            chg |= ui.checkbox(&mut p.in_insert, "Insert").changed();
            chg |= ui.checkbox(&mut p.in_groups, "Groups").changed();
            chg |= ui.checkbox(&mut p.in_fader_pan_mute, "Fader/Pan/Mute").changed();
            chg |= ui.checkbox(&mut p.in_sends, "Sends").changed();
        });
        ui.label(RichText::new("MixBus / Matrix / Main:").size(9.0_f32).strong());
        ui.horizontal_wrapped(|ui| {
            chg |= ui.checkbox(&mut p.bus_config, "Config").changed();
            chg |= ui.checkbox(&mut p.bus_eq, "EQ").changed();
            chg |= ui.checkbox(&mut p.bus_dyn, "Dyn").changed();
            chg |= ui.checkbox(&mut p.bus_insert, "Insert").changed();
            chg |= ui.checkbox(&mut p.bus_groups, "Groups").changed();
            chg |= ui.checkbox(&mut p.bus_fader_pan_mute, "Fader/Pan/Mute").changed();
        });
        ui.label(RichText::new("Console:").size(9.0_f32).strong());
        ui.horizontal_wrapped(|ui| {
            chg |= ui.checkbox(&mut p.con_config, "Config/Assign").changed();
            chg |= ui.checkbox(&mut p.con_solo_mon, "Solo/Mon").changed();
            chg |= ui.checkbox(&mut p.con_routing, "In Routing").changed();
            chg |= ui.checkbox(&mut p.con_out_patch, "Out Patch").changed();
        });
        chg
    });
    changed
}

pub fn render_chan_safes_tab(ui: &mut Ui, console: &mut ConsoleState) -> bool {
    let mut changed = false;
    changed |= section_box(ui, "CHANNEL SAFES (INDIVIDUELLE KANÄLE SCHÜTZEN, MANUAL S. 64)", |ui| {
        let mut chg = false;
        let c = &mut console.recall_safes.channels;
        ui.label(RichText::new("Input Channels 1–32:").size(8.5_f32).strong());
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(2.0_f32, 2.0_f32);
            for i in 0..32 {
                if ui
                    .selectable_label(c.ch_safe[i], RichText::new(format!("{:02}", i + 1)).monospace().size(8.0_f32))
                    .clicked()
                {
                    c.ch_safe[i] = !c.ch_safe[i];
                    chg = true;
                }
            }
        });
        ui.label(RichText::new("Aux 1–8 / FX Rtn 1–4:").size(8.5_f32).strong());
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(2.0_f32, 2.0_f32);
            for i in 0..8 {
                if ui
                    .selectable_label(c.aux_safe[i], RichText::new(format!("A{}", i + 1)).monospace().size(8.0_f32))
                    .clicked()
                {
                    c.aux_safe[i] = !c.aux_safe[i];
                    chg = true;
                }
            }
            ui.separator();
            for i in 0..4 {
                if ui
                    .selectable_label(c.fx_rtn_safe[i], RichText::new(format!("R{}", i + 1)).monospace().size(8.0_f32))
                    .clicked()
                {
                    c.fx_rtn_safe[i] = !c.fx_rtn_safe[i];
                    chg = true;
                }
            }
        });
        ui.label(RichText::new("MixBus 1–16 / Matrix 1–6 / FX 1–8 / DCA 1–8:").size(8.5_f32).strong());
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(2.0_f32, 2.0_f32);
            for i in 0..16 {
                if ui
                    .selectable_label(c.bus_safe[i], RichText::new(format!("B{:02}", i + 1)).monospace().size(8.0_f32))
                    .clicked()
                {
                    c.bus_safe[i] = !c.bus_safe[i];
                    chg = true;
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(2.0_f32, 2.0_f32);
            for i in 0..6 {
                if ui
                    .selectable_label(c.mtx_safe[i], RichText::new(format!("M{}", i + 1)).monospace().size(8.0_f32))
                    .clicked()
                {
                    c.mtx_safe[i] = !c.mtx_safe[i];
                    chg = true;
                }
            }
            ui.separator();
            for i in 0..8 {
                if ui
                    .selectable_label(c.fx_slot_safe[i], RichText::new(format!("F{}", i + 1)).monospace().size(8.0_f32))
                    .clicked()
                {
                    c.fx_slot_safe[i] = !c.fx_slot_safe[i];
                    chg = true;
                }
            }
            ui.separator();
            for i in 0..8 {
                if ui
                    .selectable_label(c.dca_safe[i], RichText::new(format!("D{}", i + 1)).monospace().size(8.0_f32))
                    .clicked()
                {
                    c.dca_safe[i] = !c.dca_safe[i];
                    chg = true;
                }
            }
        });
        chg
    });
    changed
}

pub fn render_remote_setup(
    ui: &mut Ui,
    console: &mut ConsoleState,
    scenes: &[x32_core::Scene],
    remote: &mut crate::remote::RemoteController,
) -> bool {
    let mut changed = false;
    section_box(ui, "OSC SERVER (BEHRINGER X32 PROTOKOLL — UDP) & MIDI CONTROL", |ui| {
        ui.horizontal_wrapped(|ui| {
            let osc_on = remote.is_osc_running();
            ui.label(RichText::new("OSC Port:").size(9.0_f32));
            let mut port_val = remote.osc_port as i32;
            if ui
                .add_enabled(!osc_on, egui::DragValue::new(&mut port_val).range(1024..=65535))
                .changed()
            {
                remote.osc_port = port_val as u16;
            }
            if led_button(
                ui,
                if osc_on { "OSC STOP" } else { "OSC START" },
                osc_on,
                LedColor::Green,
                Vec2::new(72.0_f32, 20.0_f32),
                false,
            )
            .clicked()
            {
                if osc_on {
                    remote.stop_osc();
                } else if let Err(e) = remote.start_osc(remote.osc_port) {
                    remote.osc_status = e;
                }
            }
            ui.label(
                RichText::new(format!("{} | /xremote: {}", remote.osc_status, remote.xremote_count()))
                    .size(8.5_f32)
                    .color(if osc_on {
                        Color32::from_rgb(80, 225, 130)
                    } else {
                        Color32::GRAY
                    }),
            );
        });
        ui.horizontal_wrapped(|ui| {
            if ui.small_button("Test: /xinfo").clicked() {
                changed |= remote.inject_test_osc(
                    console,
                    scenes,
                    x32_core::OscMessage::new("/xinfo", vec![]),
                );
            }
            if ui.small_button("Test: /ch/01/mix/fader 0.75").clicked() {
                changed |= remote.inject_test_osc(
                    console,
                    scenes,
                    x32_core::OscMessage::new(
                        "/ch/01/mix/fader",
                        vec![x32_core::OscArg::Float(0.75_f32)],
                    ),
                );
            }
        });
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            let midi_on = remote.midi_running;
            if led_button(
                ui,
                if midi_on { "MIDI STOP" } else { "MIDI START" },
                midi_on,
                LedColor::Cyan,
                Vec2::new(72.0_f32, 20.0_f32),
                false,
            )
            .clicked()
            {
                if midi_on {
                    remote.stop_midi();
                } else {
                    let _ = remote.start_midi();
                }
            }
            ui.label(
                RichText::new(&remote.midi_status)
                    .size(8.5_f32)
                    .color(if midi_on {
                        Color32::from_rgb(90, 210, 245)
                    } else {
                        Color32::GRAY
                    }),
            );
        });
        ui.horizontal_wrapped(|ui| {
            if ui.small_button("Test: MIDI Ch1 CC0 = 96").clicked() {
                changed |= remote.inject_test_midi(
                    console,
                    scenes,
                    x32_core::MidiMessage::cc(1, 0, 96),
                );
            }
            if ui.small_button("Test: MIDI Ch2 CC0 Mute").clicked() {
                let val = if console.channels[0].mute { 0 } else { 127 };
                changed |= remote.inject_test_midi(
                    console,
                    scenes,
                    x32_core::MidiMessage::cc(2, 0, val),
                );
            }
            ui.label(
                RichText::new("Spec: Ch1 CC0-31=Fader, Ch2=Mute, Ch3=Pan, PC=Scene")
                    .size(8.0_f32)
                    .color(Color32::GRAY),
            );
        });
        if !remote.log.is_empty() {
            ui.separator();
            ui.label(RichText::new("Monitor-Log:").size(8.5_f32).strong());
            for line in remote.log.iter().rev().take(6) {
                ui.label(RichText::new(line).monospace().size(8.0_f32).color(Color32::from_rgb(175, 210, 235)));
            }
        }
    });
    changed
}
