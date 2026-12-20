use egui::{Color32, RichText, Stroke, Ui};
use x32_core::{ConsoleState, MeterSnapshot, PatchbayState};
use x32_learn::LearningSession;

/// Renders the dockable interactive Learning Mode side panel.
pub fn render_tutor_panel(
    ui: &mut Ui,
    session: &mut LearningSession,
    console: &ConsoleState,
    patchbay: &PatchbayState,
    meters: &MeterSnapshot,
) {
    ui.label(
        RichText::new("X32 LERNMODUS")
            .strong()
            .size(14.0)
            .color(Color32::from_rgb(245, 185, 55)),
    );
    ui.label(
        RichText::new("Live-Überprüfung von Kabeln, Routing & DSP")
            .size(10.5)
            .color(Color32::GRAY),
    );
    ui.separator();

    // Mission selector
    for idx in 0..session.missions.len() {
        let (done, total) = session.mission_progress(idx, console, patchbay, meters);
        let active = session.active_mission_idx == idx;
        let all_done = done == total;
        let label = format!(
            "{}  [{done}/{total}]{}",
            session.missions[idx].title,
            if all_done { " ✓" } else { "" }
        );
        if ui.selectable_label(active, label).clicked() {
            session.active_mission_idx = idx;
            session.show_hint = false;
        }
    }

    ui.separator();

    let results = session.evaluate_steps(console, patchbay, meters);
    let mut toggle_hint = false;
    let show_hint_now = session.show_hint;
    let mission = session.active_mission();
    ui.label(RichText::new(mission.title).strong().size(13.0));
    ui.label(
        RichText::new(mission.subtitle)
            .size(11.0)
            .color(Color32::from_rgb(160, 175, 195)),
    );
    ui.add_space(6.0);

    let all_complete = results.iter().all(|&ok| ok);
    if all_complete {
        egui::Frame::new()
            .fill(Color32::from_rgb(25, 65, 38))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(65, 205, 110)))
            .corner_radius(4.0)
            .inner_margin(8.0)
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Mission abgeschlossen! Alle Schritte erfolgreich gelöst.")
                        .strong()
                        .color(Color32::from_rgb(130, 245, 165)),
                );
            });
        ui.add_space(6.0);
    }

    egui::ScrollArea::vertical()
        .id_salt("tutor_steps_scroll")
        .show(ui, |ui| {
            let mut found_first_pending = false;
            for (idx, step) in mission.steps.iter().enumerate() {
                let ok = results[idx];
                let is_current = !ok && !found_first_pending;
                if is_current {
                    found_first_pending = true;
                }

                let (bg, border) = if ok {
                    (
                        Color32::from_rgb(22, 46, 30),
                        Color32::from_rgb(55, 175, 95),
                    )
                } else if is_current {
                    (
                        Color32::from_rgb(32, 38, 52),
                        Color32::from_rgb(245, 175, 45),
                    )
                } else {
                    (
                        Color32::from_rgb(24, 28, 34),
                        Color32::from_rgb(50, 56, 66),
                    )
                };

                egui::Frame::new()
                    .fill(bg)
                    .stroke(Stroke::new(1.2_f32, border))
                    .corner_radius(4.0)
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let icon = if ok { "[✓]" } else { "[ ]" };
                            let col = if ok {
                                Color32::from_rgb(80, 230, 125)
                            } else {
                                Color32::from_rgb(245, 195, 65)
                            };
                            ui.label(RichText::new(icon).strong().color(col));
                            ui.label(RichText::new(step.title).strong().size(12.0));
                        });
                        ui.label(RichText::new(step.instruction).size(11.0));
                        ui.label(
                            RichText::new(format!("Bereich: {}", step.highlight.label()))
                                .size(10.0)
                                .color(Color32::from_rgb(120, 185, 240)),
                        );
                        if is_current {
                            if ui
                                .button(if show_hint_now {
                                    "Tipp ausblenden"
                                } else {
                                    "Tipp anzeigen"
                                })
                                .clicked()
                            {
                                toggle_hint = true;
                            }
                            if show_hint_now {
                                ui.label(
                                    RichText::new(step.hint)
                                        .italics()
                                        .size(10.5)
                                        .color(Color32::from_rgb(245, 220, 130)),
                                );
                            }
                        }
                    });
                ui.add_space(6.0);
            }
        });
    if toggle_hint {
        session.show_hint = !session.show_hint;
    }
}
