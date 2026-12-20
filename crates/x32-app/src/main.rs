mod app;
mod remote;
mod views;
mod widgets;

use app::X32EmulatorApp;

fn main() -> eframe::Result<()> {
    env_logger::init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Behringer X32 Compact Emulator (v0.1.0)")
            .with_inner_size([1560.0, 920.0])
            .with_min_inner_size([720.0, 480.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Behringer X32 Compact Emulator",
        options,
        Box::new(|cc| Ok(Box::new(X32EmulatorApp::new(cc)))),
    )
}
