//! Dialog components
//!
//! Contains Find and Replace dialogs for the RustyPad application.

use eframe::egui;

/// Find dialog state and UI
pub struct FindDialog {
    /// Search query
    pub search_text: String,
    /// Whether to match case
    pub match_case: bool,
    /// Whether the dialog is visible
    pub visible: bool,
    /// Last search result - whether a match was found
    last_search_found: bool,
    /// Whether to show "not found" message
    show_not_found: bool,
}

impl Default for FindDialog {
    fn default() -> Self {
        Self {
            search_text: String::new(),
            match_case: false,
            visible: false,
            last_search_found: true,
            show_not_found: false,
        }
    }
}

impl FindDialog {
    /// Create a new find dialog
    pub fn new() -> Self {
        Self::default()
    }

    /// Show the find dialog
    pub fn show(&mut self, ctx: &egui::Context, editor_text: &str, cursor_pos: &mut usize) -> FindResult {
        let mut result = FindResult::default();
        
        if !self.visible {
            return result;
        }

        let mut should_close = false;

        egui::Window::new("Find")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 50.0])
            .show(ctx, |ui| {
                // Search text input
                ui.horizontal(|ui| {
                    ui.label("Find what:");
                    let response = ui.text_edit_singleline(&mut self.search_text);
                    // Focus the text input when dialog opens
                    if response.changed() {
                        self.show_not_found = false;
                    }
                });

                // Match case checkbox
                ui.checkbox(&mut self.match_case, "Match case");

                // Not found message
                if self.show_not_found {
                    ui.colored_label(egui::Color32::RED, format!("Cannot find \"{}\"", self.search_text));
                }

                ui.separator();

                // Buttons
                ui.horizontal(|ui| {
                    if ui.button("Find Next").clicked() {
                        if !self.search_text.is_empty() {
                            if let Some(pos) = self.find_next(editor_text, *cursor_pos) {
                                *cursor_pos = pos;
                                result.found = true;
                                result.position = Some(pos);
                                self.last_search_found = true;
                                self.show_not_found = false;
                            } else {
                                self.last_search_found = false;
                                self.show_not_found = true;
                            }
                        }
                    }
                    
                    if ui.button("Cancel").clicked() {
                        should_close = true;
                    }
                });
            });

        if should_close {
            self.visible = false;
            self.show_not_found = false;
        }

        result
    }

    /// Find the next occurrence of the search text
    pub fn find_next(&self, text: &str, from_pos: usize) -> Option<usize> {
        if self.search_text.is_empty() {
            return None;
        }

        let search_text = if self.match_case {
            self.search_text.clone()
        } else {
            self.search_text.to_lowercase()
        };

        let text_to_search = if self.match_case {
            text.to_string()
        } else {
            text.to_lowercase()
        };

        // Search from current position to end
        if let Some(pos) = text_to_search[from_pos..].find(&search_text) {
            return Some(from_pos + pos);
        }

        // Wrap around to beginning
        if let Some(pos) = text_to_search.find(&search_text) {
            return Some(pos);
        }

        None
    }

    /// Find the previous occurrence of the search text
    pub fn find_previous(&self, text: &str, from_pos: usize) -> Option<usize> {
        if self.search_text.is_empty() {
            return None;
        }

        let search_text = if self.match_case {
            self.search_text.clone()
        } else {
            self.search_text.to_lowercase()
        };

        let text_to_search = if self.match_case {
            text.to_string()
        } else {
            text.to_lowercase()
        };

        // Search backwards from current position
        let search_region = &text_to_search[..from_pos];
        if let Some(pos) = search_region.rfind(&search_text) {
            return Some(pos);
        }

        // Wrap around to end
        let end_region = &text_to_search[text_to_search.len().saturating_sub(1)..];
        if !end_region.is_empty() {
            // Search from end of document
            if let Some(pos) = text_to_search.rfind(&search_text) {
                return Some(pos);
            }
        }

        None
    }

    /// Open the dialog
    pub fn open(&mut self) {
        self.visible = true;
        self.show_not_found = false;
    }

    /// Close the dialog
    pub fn close(&mut self) {
        self.visible = false;
        self.show_not_found = false;
    }
}

/// Replace dialog state and UI
pub struct ReplaceDialog {
    /// Search query
    pub search_text: String,
    /// Replacement text
    pub replace_text: String,
    /// Whether to match case
    pub match_case: bool,
    /// Whether the dialog is visible
    pub visible: bool,
    /// Whether to show "not found" message
    show_not_found: bool,
}

impl Default for ReplaceDialog {
    fn default() -> Self {
        Self {
            search_text: String::new(),
            replace_text: String::new(),
            match_case: false,
            visible: false,
            show_not_found: false,
        }
    }
}

impl ReplaceDialog {
    /// Create a new replace dialog
    pub fn new() -> Self {
        Self::default()
    }

    /// Show the replace dialog
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        editor_text: &mut String,
        cursor_pos: &mut usize,
        selection_start: &mut Option<usize>,
    ) -> ReplaceResult {
        let mut result = ReplaceResult::default();
        
        if !self.visible {
            return result;
        }

        let mut should_close = false;

        egui::Window::new("Replace")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 50.0])
            .show(ctx, |ui| {
                // Search text input
                ui.horizontal(|ui| {
                    ui.label("Find what:");
                    let response = ui.text_edit_singleline(&mut self.search_text);
                    if response.changed() {
                        self.show_not_found = false;
                    }
                });

                // Replace text input
                ui.horizontal(|ui| {
                    ui.label("Replace with:");
                    ui.text_edit_singleline(&mut self.replace_text);
                });

                // Match case checkbox
                ui.checkbox(&mut self.match_case, "Match case");

                // Not found message
                if self.show_not_found {
                    ui.colored_label(egui::Color32::RED, format!("Cannot find \"{}\"", self.search_text));
                }

                ui.separator();

                // Buttons
                ui.horizontal(|ui| {
                    if ui.button("Find Next").clicked() {
                        if !self.search_text.is_empty() {
                            if let Some(pos) = self.find_next(editor_text, *cursor_pos) {
                                *cursor_pos = pos;
                                // Select the found text
                                *selection_start = Some(pos + self.search_text.len());
                                result.found = true;
                                result.position = Some(pos);
                                self.show_not_found = false;
                            } else {
                                self.show_not_found = true;
                            }
                        }
                    }
                    
                    if ui.button("Replace").clicked() {
                        if !self.search_text.is_empty() {
                            // Check if current selection matches search text
                            if let Some(start) = *selection_start {
                                let end = *cursor_pos;
                                let (sel_start, sel_end) = if start < end { (start, end) } else { (end, start) };
                                
                                let selected_text = &editor_text[sel_start..sel_end];
                                let matches = if self.match_case {
                                    selected_text == self.search_text
                                } else {
                                    selected_text.to_lowercase() == self.search_text.to_lowercase()
                                };
                                
                                if matches {
                                    // Replace the selection
                                    editor_text.replace_range(sel_start..sel_end, &self.replace_text);
                                    *cursor_pos = sel_start + self.replace_text.len();
                                    *selection_start = None;
                                    result.replaced = true;
                                    result.text_changed = true;
                                    
                                    // Find next occurrence
                                    if let Some(pos) = self.find_next(editor_text, *cursor_pos) {
                                        *cursor_pos = pos;
                                        *selection_start = Some(pos + self.search_text.len());
                                        result.found = true;
                                        result.position = Some(pos);
                                    }
                                } else {
                                    // Just find next
                                    if let Some(pos) = self.find_next(editor_text, *cursor_pos) {
                                        *cursor_pos = pos;
                                        *selection_start = Some(pos + self.search_text.len());
                                        result.found = true;
                                        result.position = Some(pos);
                                        self.show_not_found = false;
                                    } else {
                                        self.show_not_found = true;
                                    }
                                }
                            } else {
                                // No selection, find next
                                if let Some(pos) = self.find_next(editor_text, *cursor_pos) {
                                    *cursor_pos = pos;
                                    *selection_start = Some(pos + self.search_text.len());
                                    result.found = true;
                                    result.position = Some(pos);
                                    self.show_not_found = false;
                                } else {
                                    self.show_not_found = true;
                                }
                            }
                        }
                    }
                    
                    if ui.button("Replace All").clicked() {
                        if !self.search_text.is_empty() {
                            let count = self.replace_all(editor_text);
                            if count > 0 {
                                result.replaced_all = true;
                                result.replace_count = count;
                                result.text_changed = true;
                                *cursor_pos = 0;
                                *selection_start = None;
                            } else {
                                self.show_not_found = true;
                            }
                        }
                    }
                    
                    if ui.button("Cancel").clicked() {
                        should_close = true;
                    }
                });
            });

        if should_close {
            self.visible = false;
            self.show_not_found = false;
        }

        result
    }

    /// Find the next occurrence of the search text
    fn find_next(&self, text: &str, from_pos: usize) -> Option<usize> {
        if self.search_text.is_empty() {
            return None;
        }

        let search_text = if self.match_case {
            self.search_text.clone()
        } else {
            self.search_text.to_lowercase()
        };

        let text_to_search = if self.match_case {
            text.to_string()
        } else {
            text.to_lowercase()
        };

        // Search from current position to end
        if let Some(pos) = text_to_search[from_pos..].find(&search_text) {
            return Some(from_pos + pos);
        }

        // Wrap around to beginning
        if let Some(pos) = text_to_search.find(&search_text) {
            return Some(pos);
        }

        None
    }

    /// Replace all occurrences of the search text
    fn replace_all(&self, text: &mut String) -> usize {
        if self.search_text.is_empty() {
            return 0;
        }

        let original_len = text.len();
        
        if self.match_case {
            *text = text.replace(&self.search_text, &self.replace_text);
        } else {
            // Case-insensitive replace
            let lower_search = self.search_text.to_lowercase();
            let mut result = String::with_capacity(text.len());
            let mut last_end = 0;
            let mut count = 0;
            
            for (idx, _) in text.to_lowercase().match_indices(&lower_search) {
                result.push_str(&text[last_end..idx]);
                result.push_str(&self.replace_text);
                last_end = idx + self.search_text.len();
                count += 1;
            }
            result.push_str(&text[last_end..]);
            *text = result;
            
            return count;
        }

        // Calculate how many replacements were made
        let count = (original_len.saturating_sub(text.len())) / self.search_text.len().max(1);
        
        if count == 0 && text.contains(&self.search_text) {
            // If we replaced with longer text, count differently
            text.matches(&self.search_text).count()
        } else {
            count
        }
    }

    /// Open the dialog
    pub fn open(&mut self) {
        self.visible = true;
        self.show_not_found = false;
    }

    /// Close the dialog
    pub fn close(&mut self) {
        self.visible = false;
        self.show_not_found = false;
    }
}

/// Go To Line dialog state and UI
pub struct GoToDialog {
    /// Line number input (as string for text edit)
    pub line_number: String,
    /// Whether the dialog is visible
    pub visible: bool,
    /// Maximum line number allowed
    max_line: usize,
    /// Error message to display
    error_message: Option<String>,
}

impl Default for GoToDialog {
    fn default() -> Self {
        Self {
            line_number: String::new(),
            visible: false,
            max_line: 1,
            error_message: None,
        }
    }
}

impl GoToDialog {
    /// Create a new go to line dialog
    pub fn new() -> Self {
        Self::default()
    }

    /// Show the go to line dialog
    pub fn show(&mut self, ctx: &egui::Context, total_lines: usize) -> Option<usize> {
        if !self.visible {
            return None;
        }

        self.max_line = total_lines.max(1);
        
        let mut result = None;
        let mut should_close = false;

        egui::Window::new("Go To Line")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Line number:");
                    ui.add(egui::TextEdit::singleline(&mut self.line_number).desired_width(100.0));
                });
                
                ui.label(format!("(1 - {})", self.max_line));
                
                // Show error message if any
                if let Some(ref error) = self.error_message {
                    ui.colored_label(egui::Color32::RED, error);
                }
                
                ui.separator();
                
                ui.horizontal(|ui| {
                    if ui.button("Go To").clicked() {
                        if let Ok(line) = self.line_number.parse::<usize>() {
                            if line >= 1 && line <= self.max_line {
                                result = Some(line);
                                should_close = true;
                                self.error_message = None;
                            } else {
                                self.error_message = Some(format!("Line number must be between 1 and {}", self.max_line));
                            }
                        } else {
                            self.error_message = Some("Please enter a valid number".to_string());
                        }
                    }
                    
                    if ui.button("Cancel").clicked() {
                        should_close = true;
                    }
                });
            });

        if should_close {
            self.visible = false;
            self.error_message = None;
        }

        result
    }

    /// Open the dialog
    pub fn open(&mut self, current_line: usize) {
        self.line_number = current_line.to_string();
        self.visible = true;
        self.error_message = None;
    }
}

/// Font selection dialog state and UI
pub struct FontDialog {
    /// Whether the dialog is visible
    pub visible: bool,
    /// Selected font family
    pub font_family: String,
    /// Selected font size
    pub font_size: u16,
    /// Available font families
    font_families: Vec<String>,
    /// Available font sizes
    font_sizes: Vec<u16>,
}

impl Default for FontDialog {
    fn default() -> Self {
        Self {
            visible: false,
            font_family: "Monospace".to_string(),
            font_size: 14,
            font_families: vec![
                "Monospace".to_string(),
                "Consolas".to_string(),
                "Courier New".to_string(),
                "Courier".to_string(),
                "Lucida Console".to_string(),
                "SF Mono".to_string(),
                "Menlo".to_string(),
                "DejaVu Sans Mono".to_string(),
            ],
            font_sizes: vec![8, 9, 10, 11, 12, 14, 16, 18, 20, 22, 24, 28, 32, 36, 48, 72],
        }
    }
}

impl FontDialog {
    /// Create a new font dialog
    pub fn new() -> Self {
        Self::default()
    }

    /// Show the font dialog
    pub fn show(&mut self, ctx: &egui::Context) -> Option<FontSelection> {
        if !self.visible {
            return None;
        }

        let mut result = None;
        let mut should_close = false;

        egui::Window::new("Font")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                // Font family selection
                ui.horizontal(|ui| {
                    ui.label("Font:");
                    egui::ComboBox::from_label("")
                        .selected_text(&self.font_family)
                        .show_ui(ui, |ui| {
                            for family in &self.font_families.clone() {
                                if ui.selectable_label(&self.font_family == family, family).clicked() {
                                    self.font_family = family.clone();
                                }
                            }
                        });
                });
                
                // Font size selection
                ui.horizontal(|ui| {
                    ui.label("Size:");
                    egui::ComboBox::from_label("")
                        .selected_text(self.font_size.to_string())
                        .show_ui(ui, |ui| {
                            for size in &self.font_sizes.clone() {
                                if ui.selectable_label(self.font_size == *size, size.to_string()).clicked() {
                                    self.font_size = *size;
                                }
                            }
                        });
                });
                
                ui.separator();
                
                // Preview
                ui.label("Preview:");
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    // Use the selected font for preview
                    let preview_text = "AaBbYyZz 0123456789";
                    ui.label(egui::RichText::new(preview_text)
                        .family(egui::FontFamily::Monospace)
                        .size(self.font_size as f32));
                });
                
                ui.separator();
                
                ui.horizontal(|ui| {
                    if ui.button("OK").clicked() {
                        result = Some(FontSelection {
                            family: self.font_family.clone(),
                            size: self.font_size,
                        });
                        should_close = true;
                    }
                    
                    if ui.button("Cancel").clicked() {
                        should_close = true;
                    }
                });
            });

        if should_close {
            self.visible = false;
        }

        result
    }

    /// Open the dialog
    pub fn open(&mut self) {
        self.visible = true;
    }
    
    /// Set the current font
    pub fn set_font(&mut self, family: &str, size: u16) {
        self.font_family = family.to_string();
        self.font_size = size;
    }
}

/// Result from font selection
#[derive(Clone)]
pub struct FontSelection {
    /// Font family
    pub family: String,
    /// Font size
    pub size: u16,
}

impl Default for FontSelection {
    fn default() -> Self {
        Self {
            family: "Monospace".to_string(),
            size: 14,
        }
    }
}

/// Result from a find operation
#[derive(Default)]
pub struct FindResult {
    /// Whether a match was found
    pub found: bool,
    /// Position of the match (if found)
    pub position: Option<usize>,
}

/// Result from a replace operation
#[derive(Default)]
pub struct ReplaceResult {
    /// Whether a match was found
    pub found: bool,
    /// Position of the match (if found)
    pub position: Option<usize>,
    /// Whether a replacement was made
    pub replaced: bool,
    /// Whether replace all was performed
    pub replaced_all: bool,
    /// Number of replacements (for replace all)
    pub replace_count: usize,
    /// Whether the text was changed
    pub text_changed: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_next() {
        let mut dialog = FindDialog::new();
        dialog.search_text = "test".to_string();
        
        let text = "This is a test string for testing.";
        
        // Find first occurrence
        let pos = dialog.find_next(text, 0);
        assert_eq!(pos, Some(10));
        
        // Find next occurrence - "testing" contains "test" at position 26
        let pos = dialog.find_next(text, 14);
        assert_eq!(pos, Some(26));
        
        // Wrap around
        let pos = dialog.find_next(text, 31);
        assert_eq!(pos, Some(10));
    }

    #[test]
    fn test_find_previous() {
        let mut dialog = FindDialog::new();
        dialog.search_text = "test".to_string();
        
        let text = "This is a test string for testing.";
        
        // Find from end - "testing" contains "test" at position 26
        let pos = dialog.find_previous(text, text.len());
        assert_eq!(pos, Some(26));
        
        // Find previous
        let pos = dialog.find_previous(text, 26);
        assert_eq!(pos, Some(10));
    }

    #[test]
    fn test_find_case_sensitive() {
        let mut dialog = FindDialog::new();
        dialog.search_text = "Test".to_string();
        dialog.match_case = true;
        
        let text = "This is a test string for Test.";
        
        // Should find "Test" but not "test"
        let pos = dialog.find_next(text, 0);
        assert_eq!(pos, Some(26));
    }

    #[test]
    fn test_find_case_insensitive() {
        let mut dialog = FindDialog::new();
        dialog.search_text = "test".to_string();
        dialog.match_case = false;
        
        let text = "This is a Test string for testing.";
        
        // Should find "Test" (case insensitive)
        let pos = dialog.find_next(text, 0);
        assert_eq!(pos, Some(10));
    }

    #[test]
    fn test_replace_all() {
        let mut dialog = ReplaceDialog::new();
        dialog.search_text = "test".to_string();
        dialog.replace_text = "exam".to_string();
        
        let mut text = "This is a test. Another test here.".to_string();
        let count = dialog.replace_all(&mut text);
        
        assert_eq!(count, 2);
        assert_eq!(text, "This is a exam. Another exam here.");
    }
}
