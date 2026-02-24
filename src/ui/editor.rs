//! Text editor widget
//!
//! A multiline text editor component that mimics the Windows XP Notepad behavior.

use eframe::egui;

/// Text editor component
pub struct TextEditor {
    /// The text content
    pub text: String,
    /// Whether word wrap is enabled
    pub word_wrap: bool,
    /// Current cursor position (character index)
    pub cursor_pos: usize,
    /// Selection start (if any)
    pub selection_start: Option<usize>,
    /// Whether the editor has focus
    pub has_focus: bool,
}

impl Default for TextEditor {
    fn default() -> Self {
        Self {
            text: String::new(),
            word_wrap: true,
            cursor_pos: 0,
            selection_start: None,
            has_focus: false,
        }
    }
}

impl TextEditor {
    /// Create a new text editor
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the text content
    pub fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
        self.cursor_pos = self.text.len();
        self.selection_start = None;
    }

    /// Get the text content
    pub fn get_text(&self) -> &str {
        &self.text
    }

    /// Clear the editor
    pub fn clear(&mut self) {
        self.text.clear();
        self.cursor_pos = 0;
        self.selection_start = None;
    }

    /// Get the current line and column (1-indexed)
    pub fn get_line_col(&self) -> (usize, usize) {
        let text_before_cursor: String = self.text.chars().take(self.cursor_pos).collect();
        let lines: Vec<&str> = text_before_cursor.split('\n').collect();
        let line = lines.len();
        let col = lines.last().map(|l| l.len() + 1).unwrap_or(1);
        (line, col)
    }

    /// Get the current line number (1-indexed)
    pub fn current_line(&self) -> usize {
        self.get_line_col().0
    }

    /// Get the current column number (1-indexed)
    pub fn current_column(&self) -> usize {
        self.get_line_col().1
    }

    /// Get the total line count
    pub fn line_count(&self) -> usize {
        if self.text.is_empty() {
            1
        } else {
            self.text.chars().filter(|&c| c == '\n').count() + 1
        }
    }

    /// Insert text at cursor position
    pub fn insert_at_cursor(&mut self, text: &str) {
        self.text.insert_str(self.cursor_pos, text);
        self.cursor_pos += text.len();
        self.selection_start = None;
    }

    /// Delete selected text or character before cursor
    pub fn backspace(&mut self) {
        if let Some(start) = self.selection_start {
            let end = self.cursor_pos;
            let (start, end) = if start < end { (start, end) } else { (end, start) };
            self.text.replace_range(start..end, "");
            self.cursor_pos = start;
            self.selection_start = None;
        } else if self.cursor_pos > 0 {
            // Find the actual character boundary
            let char_pos = self.text[..self.cursor_pos]
                .char_indices()
                .rev()
                .next()
                .map(|(i, _)| i)
                .unwrap_or(0);
            self.text.remove(char_pos);
            self.cursor_pos = char_pos;
        }
    }

    /// Delete selected text or character after cursor
    pub fn delete(&mut self) {
        if let Some(start) = self.selection_start {
            let end = self.cursor_pos;
            let (start, end) = if start < end { (start, end) } else { (end, start) };
            self.text.replace_range(start..end, "");
            self.cursor_pos = start;
            self.selection_start = None;
        } else if self.cursor_pos < self.text.len() {
            self.text.remove(self.cursor_pos);
        }
    }

    /// Select all text
    pub fn select_all(&mut self) {
        self.selection_start = Some(0);
        self.cursor_pos = self.text.len();
    }

    /// Get selected text
    pub fn get_selection(&self) -> Option<&str> {
        self.selection_start.map(|start| {
            let end = self.cursor_pos;
            let (start, end) = if start < end { (start, end) } else { (end, start) };
            &self.text[start..end]
        })
    }

    /// Show the text editor
    pub fn show(&mut self, ui: &mut egui::Ui) -> TextEditorOutput {
        let mut output = TextEditorOutput::default();
        
        // Get the current style to determine colors
        let style = ui.style();
        let is_dark = style.visuals.dark_mode;
        
        // Use appropriate colors for the text editor
        let bg_color = if is_dark {
            egui::Color32::from_rgb(0x1e, 0x1e, 0x1e) // Dark background
        } else {
            egui::Color32::WHITE // White background for light mode
        };
        
        let text_color = if is_dark {
            egui::Color32::LIGHT_GRAY // Light text for dark mode
        } else {
            egui::Color32::BLACK // Black text for light mode
        };
        
        // Use a multi-line text edit that fills all available space
        let available_height = ui.available_height();
        
        // Create a frame with the appropriate background color
        let response = egui::Frame::none()
            .fill(bg_color)
            .show(ui, |ui| {
                // When word wrap is disabled, use a ScrollArea for horizontal scrolling
                if self.word_wrap {
                    // Word wrap enabled - text wraps naturally
                    let text_edit = egui::TextEdit::multiline(&mut self.text)
                        .desired_width(f32::INFINITY)
                        .desired_rows((available_height / 14.0).ceil() as usize)
                        .font(egui::TextStyle::Monospace)
                        .frame(false)
                        .lock_focus(true)
                        .text_color(text_color);
                    
                    ui.add(text_edit)
                } else {
                    // Word wrap disabled - use ScrollArea for horizontal scrolling
                    egui::ScrollArea::vertical()
                        .id_source("editor_scroll")
                        .show(ui, |ui| {
                            // Set a very large desired width to prevent wrapping
                            let text_edit = egui::TextEdit::multiline(&mut self.text)
                                .desired_width(f32::INFINITY)
                                .desired_rows((available_height / 14.0).ceil() as usize)
                                .font(egui::TextStyle::Monospace)
                                .frame(false)
                                .lock_focus(true)
                                .text_color(text_color);
                            
                            // Disable wrapping in the style
                            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                            
                            ui.add(text_edit)
                        })
                        .inner
                }
            })
            .inner;
        
        // Track focus
        self.has_focus = response.has_focus();
        
        // Handle keyboard shortcuts
        if response.has_focus() {
            // Check for Ctrl+A (Select All)
            if ui.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::A)) {
                self.select_all();
                output.select_all = true;
            }
        }
        
        output.changed = response.changed();
        output.response = Some(response);
        
        output
    }
}

/// Output from the text editor
#[derive(Default)]
pub struct TextEditorOutput {
    /// Whether the text was changed
    pub changed: bool,
    /// Whether select all was triggered
    pub select_all: bool,
    /// The response from the widget
    pub response: Option<egui::Response>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_editor_is_empty() {
        let editor = TextEditor::new();
        assert!(editor.text.is_empty());
    }

    #[test]
    fn test_set_and_get_text() {
        let mut editor = TextEditor::new();
        editor.set_text("Hello, World!");
        assert_eq!(editor.get_text(), "Hello, World!");
    }

    #[test]
    fn test_line_col_tracking() {
        let mut editor = TextEditor::new();
        editor.set_text("Hello\nWorld\nTest");
        editor.cursor_pos = 0;
        assert_eq!(editor.get_line_col(), (1, 1));
        
        editor.cursor_pos = 6; // After "Hello\n"
        assert_eq!(editor.get_line_col(), (2, 1));
    }

    #[test]
    fn test_insert_at_cursor() {
        let mut editor = TextEditor::new();
        editor.set_text("Hello World");
        editor.cursor_pos = 5;
        editor.insert_at_cursor(",");
        assert_eq!(editor.get_text(), "Hello, World");
    }

    #[test]
    fn test_line_count() {
        let mut editor = TextEditor::new();
        editor.set_text("Hello\nWorld\nTest");
        assert_eq!(editor.line_count(), 3);
    }
}
