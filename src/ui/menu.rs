//! Menu bar component
//!
//! Implements the classic Windows XP Notepad menu structure.

use eframe::egui;
use std::path::PathBuf;

/// Actions that can be triggered from the menu
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    // File menu
    New,
    Open,
    Save,
    SaveAs,
    PageSetup,
    Print,
    Exit,
    /// Open a recent file (index in recent files list)
    OpenRecent(usize),
    
    // Edit menu
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    Delete,
    Find,
    FindNext,
    Replace,
    GoTo,
    SelectAll,
    TimeDate,
    
    // Format menu
    WordWrap,
    Font,
    
    // View menu
    StatusBar,
    
    // Help menu
    ViewHelp,
    About,
}

/// Menu bar component
pub struct MenuBar {
    /// Current word wrap state (for checkbox display)
    pub word_wrap: bool,
    /// Current status bar visibility state
    pub show_status_bar: bool,
    /// Whether undo is available
    pub can_undo: bool,
    /// Whether redo is available
    pub can_redo: bool,
    /// Recent files list (for display in File menu)
    pub recent_files: Vec<PathBuf>,
}

impl Default for MenuBar {
    fn default() -> Self {
        Self {
            word_wrap: true,
            show_status_bar: true,
            can_undo: false,
            can_redo: false,
            recent_files: Vec::new(),
        }
    }
}

impl MenuBar {
    /// Create a new menu bar
    pub fn new() -> Self {
        Self::default()
    }

    /// Show the menu bar and return any triggered action
    pub fn show(&mut self, ui: &mut egui::Ui) -> Option<MenuAction> {
        let mut action = None;

        // Use horizontal layout for menu bar
        ui.horizontal(|ui| {
            // File menu
            action = action.or(self.file_menu(ui));
            
            // Edit menu
            action = action.or(self.edit_menu(ui));
            
            // Format menu
            action = action.or(self.format_menu(ui));
            
            // View menu
            action = action.or(self.view_menu(ui));
            
            // Help menu
            action = action.or(self.help_menu(ui));
        });

        action
    }

    fn file_menu(&self, ui: &mut egui::Ui) -> Option<MenuAction> {
        let mut action = None;
        
        ui.menu_button("File", |ui| {
            if ui.button("New\tCtrl+N").clicked() {
                action = Some(MenuAction::New);
                ui.close_menu();
            }
            if ui.button("Open...\tCtrl+O").clicked() {
                action = Some(MenuAction::Open);
                ui.close_menu();
            }
            if ui.button("Save\tCtrl+S").clicked() {
                action = Some(MenuAction::Save);
                ui.close_menu();
            }
            if ui.button("Save As...\tCtrl+Shift+S").clicked() {
                action = Some(MenuAction::SaveAs);
                ui.close_menu();
            }
            ui.separator();
            if ui.button("Page Setup...").clicked() {
                action = Some(MenuAction::PageSetup);
                ui.close_menu();
            }
            if ui.button("Print...\tCtrl+P").clicked() {
                action = Some(MenuAction::Print);
                ui.close_menu();
            }
            
            // Recent files submenu
            if !self.recent_files.is_empty() {
                ui.separator();
                ui.menu_button("Recent Files", |ui| {
                    for (idx, path) in self.recent_files.iter().enumerate() {
                        let file_name = path.file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("Unknown");
                        let display = if path.parent().is_some() {
                            format!("{} ({})", file_name, path.parent().unwrap().display())
                        } else {
                            file_name.to_string()
                        };
                        if ui.button(display).clicked() {
                            action = Some(MenuAction::OpenRecent(idx));
                            ui.close_menu();
                        }
                    }
                });
            }
            
            ui.separator();
            if ui.button("Exit").clicked() {
                action = Some(MenuAction::Exit);
                ui.close_menu();
            }
        });

        action
    }

    fn edit_menu(&self, ui: &mut egui::Ui) -> Option<MenuAction> {
        let mut action = None;
        
        ui.menu_button("Edit", |ui| {
            let undo_text = if self.can_undo { "Undo\tCtrl+Z" } else { "Undo" };
            if ui.add_enabled(self.can_undo, egui::Button::new(undo_text)).clicked() {
                action = Some(MenuAction::Undo);
                ui.close_menu();
            }
            
            ui.separator();
            
            if ui.button("Cut\tCtrl+X").clicked() {
                action = Some(MenuAction::Cut);
                ui.close_menu();
            }
            if ui.button("Copy\tCtrl+C").clicked() {
                action = Some(MenuAction::Copy);
                ui.close_menu();
            }
            if ui.button("Paste\tCtrl+V").clicked() {
                action = Some(MenuAction::Paste);
                ui.close_menu();
            }
            if ui.button("Delete\tDel").clicked() {
                action = Some(MenuAction::Delete);
                ui.close_menu();
            }
            
            ui.separator();
            
            if ui.button("Find...\tCtrl+F").clicked() {
                action = Some(MenuAction::Find);
                ui.close_menu();
            }
            if ui.button("Find Next\tF3").clicked() {
                action = Some(MenuAction::FindNext);
                ui.close_menu();
            }
            if ui.button("Replace...\tCtrl+H").clicked() {
                action = Some(MenuAction::Replace);
                ui.close_menu();
            }
            if ui.button("Go To...\tCtrl+G").clicked() {
                action = Some(MenuAction::GoTo);
                ui.close_menu();
            }
            
            ui.separator();
            
            if ui.button("Select All\tCtrl+A").clicked() {
                action = Some(MenuAction::SelectAll);
                ui.close_menu();
            }
            if ui.button("Time/Date\tF5").clicked() {
                action = Some(MenuAction::TimeDate);
                ui.close_menu();
            }
        });

        action
    }

    fn format_menu(&mut self, ui: &mut egui::Ui) -> Option<MenuAction> {
        let mut action = None;
        
        ui.menu_button("Format", |ui| {
            if ui.checkbox(&mut self.word_wrap, "Word Wrap").clicked() {
                action = Some(MenuAction::WordWrap);
            }
            if ui.button("Font...").clicked() {
                action = Some(MenuAction::Font);
                ui.close_menu();
            }
        });

        action
    }

    fn view_menu(&mut self, ui: &mut egui::Ui) -> Option<MenuAction> {
        let mut action = None;
        
        ui.menu_button("View", |ui| {
            if ui.checkbox(&mut self.show_status_bar, "Status Bar").clicked() {
                action = Some(MenuAction::StatusBar);
            }
        });

        action
    }

    fn help_menu(&self, ui: &mut egui::Ui) -> Option<MenuAction> {
        let mut action = None;
        
        ui.menu_button("Help", |ui| {
            if ui.button("View Help").clicked() {
                action = Some(MenuAction::ViewHelp);
                ui.close_menu();
            }
            ui.separator();
            if ui.button("About RustyPad").clicked() {
                action = Some(MenuAction::About);
                ui.close_menu();
            }
        });

        action
    }
}
