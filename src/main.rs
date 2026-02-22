//! RustyPad XP - A Windows XP Notepad clone built with Rust and egui
//!
//! This application replicates the classic Windows XP Notepad experience
//! with cross-platform support using the egui immediate mode GUI framework.

mod app;
mod buffer;
mod config;
mod native_menu;
mod ui;

use eframe::egui;

fn main() -> eframe::Result<()> {
    // Set up the native options for the window
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_min_inner_size([400.0, 300.0])
            .with_title("Untitled - Notepad"),
        ..Default::default()
    };

    // Run the application
    eframe::run_native(
        "RustyPad XP",
        options,
        Box::new(|cc| {
            // Detect system theme and apply appropriate visuals
            // Default to light mode for classic Notepad look if detection fails
            let visuals = match dark_light::detect() {
                Ok(dark_light::Mode::Dark) => egui::Visuals::dark(),
                Ok(dark_light::Mode::Light) => egui::Visuals::light(),
                Ok(dark_light::Mode::Unspecified) => egui::Visuals::light(),
                Err(_) => egui::Visuals::light(), // Default to light on error
            };
            cc.egui_ctx.set_visuals(visuals);
            Ok(Box::new(app::RustyPadApp::new(cc)))
        }),
    )
}
