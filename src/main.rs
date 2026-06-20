// main.rs — NanoForge entry point.

mod arduino_cli;
mod ai;
mod editor;
mod logger;
mod plotter;
mod project;
mod sensor;
mod serial;
mod ui;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1400.0, 850.0])
            .with_min_inner_size([1000.0, 650.0])
            .with_title("NanoForge — Edge AI Development Environment"),
        ..Default::default()
    };

    eframe::run_native(
        "NanoForge",
        options,
        Box::new(|cc| Ok(Box::new(ui::NanoForgeApp::new(cc)))),
    )
}
