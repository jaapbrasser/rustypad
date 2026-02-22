//! Status bar component
//!
//! Displays line, column, and encoding information at the bottom of the window.

use eframe::egui;
use crate::buffer::{Encoding, RopeBuffer};

/// Status bar component
pub struct StatusBar {
    /// Whether the status bar is visible
    pub visible: bool,
}

impl Default for StatusBar {
    fn default() -> Self {
        Self { visible: true }
    }
}

impl StatusBar {
    /// Create a new status bar
    pub fn new() -> Self {
        Self::default()
    }

    /// Show the status bar
    pub fn show(&mut self, ctx: &egui::Context, buffer: &RopeBuffer, cursor_line: usize, cursor_col: usize) {
        if !self.visible {
            // When not visible, show an empty panel with 0 height to remove the space
            egui::TopBottomPanel::bottom("status_bar")
                .exact_height(0.0)
                .resizable(false)
                .show(ctx, |_ui| {});
            return;
        }

        egui::TopBottomPanel::bottom("status_bar")
            .exact_height(24.0)
            .resizable(false)
            .show(ctx, |ui| {
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    // Line and column
                    ui.label(format!("Ln {}, Col {}", cursor_line, cursor_col));
                    
                    ui.separator();
                    
                    // Line count
                    ui.label(format!("Lines: {}", buffer.line_count()));
                    
                    ui.separator();
                    
                    // Encoding
                    let encoding_str = match buffer.encoding() {
                        Encoding::Utf8 => "UTF-8",
                        Encoding::Utf8WithBom => "UTF-8 BOM",
                        Encoding::Utf16Le => "UTF-16 LE",
                        Encoding::Utf16Be => "UTF-16 BE",
                        Encoding::Ansi => "ANSI",
                    };
                    ui.label(encoding_str);
                    
                    // Spacer to push remaining content to the right
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Character count
                        ui.label(format!("Chars: {}", buffer.len()));
                    });
                });
            });
    }
}
