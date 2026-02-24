//! Main application module
//!
//! Contains the main application state and logic for RustyPad.

use eframe::egui;
use std::path::PathBuf;
use crate::buffer::RopeBuffer;
use crate::ui::{MenuBar, StatusBar, TextEditor, FindDialog, ReplaceDialog, GoToDialog, FontDialog, FontSelection};
use crate::ui::menu::MenuAction as UiMenuAction;
use crate::native_menu::{NativeMenu, MenuAction, take_pending_menu_action};
use crate::config::{AppSettings, SessionState};

/// Main application state
pub struct RustyPadApp {
    /// The text buffer
    buffer: RopeBuffer,
    /// The text editor widget
    editor: TextEditor,
    /// The menu bar
    menu_bar: MenuBar,
    /// The status bar
    status_bar: StatusBar,
    /// Whether the document has unsaved changes
    is_dirty: bool,
    /// Current cursor line (1-indexed)
    cursor_line: usize,
    /// Current cursor column (1-indexed)
    cursor_col: usize,
    /// Show exit confirmation dialog
    show_exit_dialog: bool,
    /// Show about dialog
    show_about_dialog: bool,
    /// Show unsaved changes dialog
    show_unsaved_dialog: bool,
    /// Pending action after unsaved dialog
    pending_action: Option<PendingAction>,
    /// Whether native menu has been set up
    native_menu_setup: bool,
    /// Find dialog
    find_dialog: FindDialog,
    /// Replace dialog
    replace_dialog: ReplaceDialog,
    /// Go To Line dialog
    goto_dialog: GoToDialog,
    /// Font dialog
    font_dialog: FontDialog,
    /// Current font settings
    current_font: FontSelection,
    /// Application settings (recent files, preferences)
    settings: AppSettings,
    /// Session state for persistence
    session: SessionState,
}

/// Actions that may need confirmation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PendingAction {
    New,
    Open,
    Exit,
}

impl Default for RustyPadApp {
    fn default() -> Self {
        // Load settings from file
        let settings = AppSettings::load().unwrap_or_else(|_| AppSettings::new());
        
        // Load session state
        let session = SessionState::load().unwrap_or_else(|_| SessionState::new());
        
        // Try to restore last file if it exists
        let (buffer, editor, is_dirty) = if let Some(ref path) = session.current_file {
            if path.exists() {
                let mut buffer = RopeBuffer::new();
                let mut editor = TextEditor::new();
                if buffer.load_file(path).is_ok() {
                    editor.set_text(&buffer.get_text());
                    editor.cursor_pos = session.cursor_position;
                    (buffer, editor, false)
                } else {
                    (RopeBuffer::new(), TextEditor::new(), false)
                }
            } else {
                (RopeBuffer::new(), TextEditor::new(), false)
            }
        } else {
            (RopeBuffer::new(), TextEditor::new(), false)
        };
        
        Self {
            buffer,
            editor,
            menu_bar: MenuBar::new(),
            status_bar: StatusBar::new(),
            is_dirty,
            cursor_line: 1,
            cursor_col: 1,
            show_exit_dialog: false,
            show_about_dialog: false,
            show_unsaved_dialog: false,
            pending_action: None,
            native_menu_setup: false,
            find_dialog: FindDialog::new(),
            replace_dialog: ReplaceDialog::new(),
            goto_dialog: GoToDialog::new(),
            font_dialog: FontDialog::new(),
            current_font: FontSelection {
                family: settings.font_family.clone(),
                size: settings.font_size,
            },
            settings,
            session,
        }
    }
}

impl RustyPadApp {
    /// Create a new application instance
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }

    /// Get the window title
    fn get_title(&self) -> String {
        let dirty_marker = if self.is_dirty { "*" } else { "" };
        let file_name = self.buffer.file_name();
        format!("{}{} - rustypad", dirty_marker, file_name)
    }

    /// Handle menu actions from the UI menu bar
    fn handle_ui_menu_action(&mut self, action: UiMenuAction, ctx: &egui::Context) {
        match action {
            // File menu
            UiMenuAction::New => self.action_new(),
            UiMenuAction::Open => self.action_open(),
            UiMenuAction::Save => self.action_save(),
            UiMenuAction::SaveAs => self.action_save_as(),
            UiMenuAction::Exit => self.action_exit(),
            UiMenuAction::OpenRecent(idx) => self.action_open_recent(idx),
            
            // Edit menu
            UiMenuAction::Undo => self.action_undo(),
            UiMenuAction::Redo => self.action_redo(),
            UiMenuAction::Cut => self.action_cut(ctx),
            UiMenuAction::Copy => self.action_copy(ctx),
            UiMenuAction::Paste => self.action_paste(ctx),
            UiMenuAction::Delete => self.action_delete(),
            UiMenuAction::SelectAll => self.action_select_all(),
            UiMenuAction::TimeDate => self.action_time_date(),
            
            // Find and Replace
            UiMenuAction::Find => self.action_find(),
            UiMenuAction::FindNext => self.action_find_next(),
            UiMenuAction::Replace => self.action_replace(),
            UiMenuAction::GoTo => self.action_goto(),
            
            // Format menu
            UiMenuAction::WordWrap => self.action_word_wrap(),
            UiMenuAction::Font => self.action_font(),
            
            // View menu
            UiMenuAction::StatusBar => self.action_status_bar(),
            
            // Help menu
            UiMenuAction::About => self.show_about_dialog = true,
            UiMenuAction::ViewHelp => self.action_view_help(),
            
            // Not implemented yet
            _ => {}
        }
    }
    
    /// Handle menu actions from the native macOS menu bar
    fn handle_native_menu_action(&mut self, action: MenuAction, ctx: &egui::Context) {
        match action {
            // File menu
            MenuAction::New => self.action_new(),
            MenuAction::Open => self.action_open(),
            MenuAction::Save => self.action_save(),
            MenuAction::SaveAs => self.action_save_as(),
            MenuAction::Close => self.action_exit(),
            
            // Edit menu - these use standard selectors, handled by egui
            MenuAction::Undo => self.action_undo(),
            MenuAction::Redo => self.action_redo(),
            MenuAction::Cut => self.action_cut(ctx),
            MenuAction::Copy => self.action_copy(ctx),
            MenuAction::Paste => self.action_paste(ctx),
            MenuAction::SelectAll => self.action_select_all(),
            
            // Find and Replace
            MenuAction::Find => self.action_find(),
            MenuAction::FindNext => self.action_find_next(),
            MenuAction::Replace => self.action_replace(),
            MenuAction::GoTo => self.action_goto(),
            
            // Format menu
            MenuAction::WordWrap => self.action_word_wrap(),
            MenuAction::Font => self.action_font(),
            
            // View menu
            MenuAction::StatusBar => self.action_status_bar(),
            
            // Help menu
            MenuAction::About => self.show_about_dialog = true,
        }
    }

    // File actions
    fn action_new(&mut self) {
        if self.is_dirty {
            self.pending_action = Some(PendingAction::New);
            self.show_unsaved_dialog = true;
        } else {
            self.do_new();
        }
    }

    fn do_new(&mut self) {
        self.buffer.clear();
        self.editor.clear();
        self.is_dirty = false;
        self.cursor_line = 1;
        self.cursor_col = 1;
    }

    fn action_open(&mut self) {
        if self.is_dirty {
            self.pending_action = Some(PendingAction::Open);
            self.show_unsaved_dialog = true;
        } else {
            self.do_open();
        }
    }

    fn do_open(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Text Files", &["txt"])
            .add_filter("All Files", &["*"])
            .pick_file()
        {
            self.open_file(path);
        }
    }

    /// Open a specific file
    fn open_file(&mut self, path: PathBuf) {
        match self.buffer.load_file(&path) {
            Ok(()) => {
                self.editor.set_text(&self.buffer.get_text());
                self.is_dirty = false;
                // Add to recent files
                self.settings.add_recent_file(path);
                let _ = self.settings.save();
            }
            Err(e) => {
                eprintln!("Error opening file: {}", e);
            }
        }
    }

    /// Open a recent file by index
    fn action_open_recent(&mut self, idx: usize) {
        if idx < self.settings.recent_files.len() {
            let path = self.settings.recent_files[idx].clone();
            if self.is_dirty {
                // For now, just open - could show unsaved dialog
                self.open_file(path);
            } else {
                self.open_file(path);
            }
        }
    }

    fn action_save(&mut self) {
        if self.buffer.file_path().is_some() {
            self.do_save();
        } else {
            self.action_save_as();
        }
    }

    fn do_save(&mut self) {
        // Update buffer from editor
        self.buffer.set_text(self.editor.get_text());
        
        if let Some(path) = self.buffer.file_path().cloned() {
            match self.buffer.save_file(&path) {
                Ok(()) => {
                    self.is_dirty = false;
                    // Add to recent files
                    self.settings.add_recent_file(path);
                    let _ = self.settings.save();
                }
                Err(e) => {
                    eprintln!("Error saving file: {}", e);
                }
            }
        }
    }

    fn action_save_as(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Text Files", &["txt"])
            .add_filter("All Files", &["*"])
            .save_file()
        {
            // Update buffer from editor
            self.buffer.set_text(self.editor.get_text());
            
            match self.buffer.save_file(&path) {
                Ok(()) => {
                    self.is_dirty = false;
                }
                Err(e) => {
                    eprintln!("Error saving file: {}", e);
                }
            }
        }
    }

    fn action_exit(&mut self) {
        if self.is_dirty {
            self.pending_action = Some(PendingAction::Exit);
            self.show_unsaved_dialog = true;
        } else {
            std::process::exit(0);
        }
    }

    // Edit actions
    fn action_undo(&mut self) {
        // TODO: Implement undo stack
    }

    fn action_redo(&mut self) {
        // TODO: Implement redo stack
    }

    fn action_cut(&mut self, ctx: &egui::Context) {
        if let Some(selection) = self.editor.get_selection() {
            ctx.copy_text(selection.to_string());
            self.editor.delete();
            self.is_dirty = true;
        }
    }

    fn action_copy(&mut self, ctx: &egui::Context) {
        if let Some(selection) = self.editor.get_selection() {
            ctx.copy_text(selection.to_string());
        }
    }

    fn action_paste(&mut self, ctx: &egui::Context) {
        let clipboard_text = ctx.input(|i| i.raw.events.iter().find_map(|event| {
            if let egui::Event::Paste(text) = event {
                Some(text.clone())
            } else {
                None
            }
        }));
        
        if let Some(text) = clipboard_text {
            self.editor.insert_at_cursor(&text);
            self.is_dirty = true;
        }
    }

    fn action_delete(&mut self) {
        self.editor.delete();
        self.is_dirty = true;
    }

    fn action_select_all(&mut self) {
        self.editor.select_all();
    }

    fn action_time_date(&mut self) {
        let now = chrono::Local::now();
        let time_date = now.format("%H:%M %Y-%m-%d").to_string();
        self.editor.insert_at_cursor(&time_date);
        self.is_dirty = true;
    }

    // Find and Replace actions
    fn action_find(&mut self) {
        self.find_dialog.open();
    }

    fn action_find_next(&mut self) {
        if !self.find_dialog.search_text.is_empty() {
            let text = self.editor.get_text();
            if let Some(pos) = self.find_dialog.find_next(text, self.editor.cursor_pos) {
                self.editor.cursor_pos = pos;
                // Select the found text
                let search_len = self.find_dialog.search_text.len();
                self.editor.selection_start = Some(pos + search_len);
            }
        }
    }

    fn action_replace(&mut self) {
        self.replace_dialog.open();
    }

    fn action_goto(&mut self) {
        self.goto_dialog.open(self.cursor_line);
    }

    /// Go to a specific line number (1-indexed)
    fn goto_line(&mut self, line: usize) {
        let text = self.editor.get_text();
        let mut current_line = 1;
        let mut pos = 0;
        
        for (idx, ch) in text.char_indices() {
            if current_line == line {
                pos = idx;
                break;
            }
            if ch == '\n' {
                current_line += 1;
            }
        }
        
        // If we didn't find the line (reached end of text), go to end
        if current_line < line {
            pos = text.len();
        }
        
        self.editor.cursor_pos = pos;
        self.editor.selection_start = None;
    }

    // Format actions
    fn action_word_wrap(&mut self) {
        // Sync editor word wrap with menu bar state
        // For native menu, the state is already toggled in the handler
        #[cfg(target_os = "macos")]
        {
            self.menu_bar.word_wrap = crate::native_menu::get_word_wrap_state();
        }
        self.editor.word_wrap = self.menu_bar.word_wrap;
    }

    fn action_font(&mut self) {
        self.font_dialog.set_font(&self.current_font.family, self.current_font.size);
        self.font_dialog.open();
    }

    // View actions
    fn action_status_bar(&mut self) {
        // Sync status bar visibility with menu bar state
        // For native menu, the state is already toggled in the handler
        #[cfg(target_os = "macos")]
        {
            self.menu_bar.show_status_bar = crate::native_menu::get_status_bar_state();
        }
        self.status_bar.visible = self.menu_bar.show_status_bar;
    }

    // Help actions
    fn action_view_help(&mut self) {
        // TODO: Open help documentation
    }

    /// Show unsaved changes dialog
    fn show_unsaved_dialog(&mut self, ctx: &egui::Context) {
        let mut should_close = false;
        
        egui::Window::new("Notepad")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label("Do you want to save changes?");
                ui.separator();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    if ui.button("Save").clicked() {
                        self.do_save();
                        should_close = true;
                        self.proceed_with_pending_action();
                    }
                    if ui.button("Don't Save").clicked() {
                        should_close = true;
                        self.proceed_with_pending_action();
                    }
                    if ui.button("Cancel").clicked() {
                        should_close = true;
                        self.pending_action = None;
                    }
                });
            });
        
        if should_close {
            self.show_unsaved_dialog = false;
        }
    }

    /// Proceed with the pending action after unsaved dialog
    fn proceed_with_pending_action(&mut self) {
        if let Some(action) = self.pending_action.take() {
            match action {
                PendingAction::New => self.do_new(),
                PendingAction::Open => self.do_open(),
                PendingAction::Exit => std::process::exit(0),
            }
        }
    }

    /// Show about dialog
    fn show_about_dialog(&mut self, ctx: &egui::Context) {
        egui::Window::new("About RustyPad")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.heading("RustyPad XP");
                ui.label("Version 0.1.0");
                ui.separator();
                ui.label("A Windows XP Notepad clone built with Rust and egui.");
                ui.separator();
                ui.label("© 2024 RustyPad Contributors");
                ui.separator();
                if ui.button("OK").clicked() {
                    self.show_about_dialog = false;
                }
            });
    }

    /// Handle keyboard shortcuts
    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        // File shortcuts
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::N)) {
            self.action_new();
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::O)) {
            self.action_open();
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::S)) {
            self.action_save();
        }
        if ctx.input(|i| i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::S)) {
            self.action_save_as();
        }
        
        // Edit shortcuts
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Z)) {
            self.action_undo();
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Y)) {
            self.action_redo();
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::X)) {
            self.action_cut(ctx);
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::C)) {
            self.action_copy(ctx);
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::V)) {
            self.action_paste(ctx);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Delete)) {
            self.action_delete();
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::A)) {
            self.action_select_all();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F5)) {
            self.action_time_date();
        }
        
        // Find and Replace shortcuts
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::F)) {
            self.action_find();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F3)) {
            if ctx.input(|i| i.modifiers.shift) {
                // Find previous - Shift+F3
                if !self.find_dialog.search_text.is_empty() {
                    let text = self.editor.get_text();
                    if let Some(pos) = self.find_dialog.find_previous(text, self.editor.cursor_pos) {
                        self.editor.cursor_pos = pos;
                        let search_len = self.find_dialog.search_text.len();
                        self.editor.selection_start = Some(pos + search_len);
                    }
                }
            } else {
                // Find next - F3
                self.action_find_next();
            }
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::H)) {
            self.action_replace();
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::G)) {
            self.action_goto();
        }
    }
}

impl eframe::App for RustyPadApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Setup native menu bar on macOS (only once, after eframe has initialized)
        #[cfg(target_os = "macos")]
        {
            if !self.native_menu_setup {
                let mut native_menu = NativeMenu::new();
                native_menu.setup_menu_bar();
                self.native_menu_setup = true;
            }
            
            // Check for pending native menu actions
            if let Some(action) = take_pending_menu_action() {
                self.handle_native_menu_action(action, ctx);
            }
        }
        
        // Handle keyboard shortcuts
        self.handle_shortcuts(ctx);
        
        // Update window title
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(self.get_title()));
        
        // Menu bar - only show in-app menu on non-macOS platforms
        // On macOS, the native menu bar is used instead
        #[cfg(not(target_os = "macos"))]
        {
            egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
                // Update menu bar state
                self.menu_bar.can_undo = false; // TODO: Track undo state
                self.menu_bar.can_redo = false; // TODO: Track redo state
                self.menu_bar.recent_files = self.settings.recent_files.clone();
                
                if let Some(action) = self.menu_bar.show(ui) {
                    self.handle_ui_menu_action(action, ctx);
                }
            });
        }
        
        // Status bar
        self.status_bar.show(ctx, &self.buffer, self.cursor_line, self.cursor_col);
        
        // Main editor area - with no margins for classic Notepad look
        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
            let output = self.editor.show(ui);
            
            if output.changed {
                self.is_dirty = true;
            }
            
            // Update cursor position
            let (line, col) = self.editor.get_line_col();
            self.cursor_line = line;
            self.cursor_col = col;
        });
        
        // Dialogs
        if self.show_unsaved_dialog {
            self.show_unsaved_dialog(ctx);
        }
        
        if self.show_about_dialog {
            self.show_about_dialog(ctx);
        }
        
        // Find dialog
        if self.find_dialog.visible {
            let text = self.editor.get_text().to_string();
            let result = self.find_dialog.show(ctx, &text, &mut self.editor.cursor_pos);
            if result.found {
                // Select the found text
                if let Some(pos) = result.position {
                    let search_len = self.find_dialog.search_text.len();
                    self.editor.selection_start = Some(pos + search_len);
                }
            }
        }
        
        // Replace dialog
        if self.replace_dialog.visible {
            let result = self.replace_dialog.show(
                ctx,
                &mut self.editor.text,
                &mut self.editor.cursor_pos,
                &mut self.editor.selection_start,
            );
            if result.text_changed {
                self.is_dirty = true;
            }
            if result.found {
                // Selection is already set by the dialog
            }
        }
        
        // Go To Line dialog
        if self.goto_dialog.visible {
            let total_lines = self.editor.line_count();
            if let Some(line) = self.goto_dialog.show(ctx, total_lines) {
                self.goto_line(line);
            }
        }
        
        // Font dialog
        if self.font_dialog.visible {
            if let Some(selection) = self.font_dialog.show(ctx) {
                self.current_font = selection;
            }
        }
    }
}
