//! Rope-based text buffer for efficient text manipulation
//!
//! Uses the `ropey` crate to provide efficient insertion, deletion,
//! and navigation operations even for very large files.

use ropey::Rope;
use std::fs;
use std::path::PathBuf;

/// Supported text encodings
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Encoding {
    #[default]
    Utf8,
    Utf8WithBom,
    Utf16Le,
    Utf16Be,
    Ansi,
}

/// Line ending style
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineEnding {
    #[default]
    Crlf, // Windows: \r\n
    Lf,   // Unix: \n
    Cr,   // Old Mac: \r
}

/// A rope-based text buffer that efficiently handles large files
pub struct RopeBuffer {
    /// The underlying rope data structure
    rope: Rope,
    /// Current file path (if any)
    file_path: Option<PathBuf>,
    /// Current encoding
    encoding: Encoding,
    /// Detected line ending style
    line_ending: LineEnding,
}

impl Default for RopeBuffer {
    fn default() -> Self {
        Self {
            rope: Rope::new(),
            file_path: None,
            encoding: Encoding::default(),
            line_ending: LineEnding::default(),
        }
    }
}

impl RopeBuffer {
    /// Create a new empty buffer
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a buffer from a string
    pub fn from_text(text: &str) -> Self {
        let mut buffer = Self::new();
        buffer.rope = Rope::from(text);
        buffer.detect_line_ending();
        buffer
    }

    /// Load file contents into the buffer
    pub fn load_file(&mut self, path: &PathBuf) -> Result<(), String> {
        let bytes = fs::read(path).map_err(|e| format!("Failed to read file: {}", e))?;
        
        // Detect encoding
        let (text, encoding) = Self::decode_bytes(&bytes);
        
        self.rope = Rope::from(text.as_str());
        self.file_path = Some(path.clone());
        self.encoding = encoding;
        self.detect_line_ending();
        
        Ok(())
    }

    /// Save buffer contents to a file
    pub fn save_file(&mut self, path: &PathBuf) -> Result<(), String> {
        let text = self.rope.to_string();
        let bytes = Self::encode_bytes(&text, self.encoding);
        
        fs::write(path, bytes).map_err(|e| format!("Failed to save file: {}", e))?;
        
        self.file_path = Some(path.clone());
        Ok(())
    }

    /// Get the current file path
    pub fn file_path(&self) -> Option<&PathBuf> {
        self.file_path.as_ref()
    }

    /// Get the file name for display
    pub fn file_name(&self) -> String {
        self.file_path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "Untitled".to_string())
    }

    /// Get the current encoding
    pub fn encoding(&self) -> Encoding {
        self.encoding
    }

    /// Get the entire text content
    pub fn get_text(&self) -> String {
        self.rope.to_string()
    }

    /// Set the entire text content
    pub fn set_text(&mut self, text: &str) {
        self.rope = Rope::from(text);
        self.detect_line_ending();
    }

    /// Insert text at a given byte position
    pub fn insert_text(&mut self, char_idx: usize, text: &str) {
        self.rope.insert(char_idx, text);
    }

    /// Delete a range of text
    pub fn delete_range(&mut self, start: usize, end: usize) {
        self.rope.remove(start..end);
    }

    /// Get the total number of characters
    pub fn len(&self) -> usize {
        self.rope.len_chars()
    }

    /// Check if the buffer is empty
    pub fn is_empty(&self) -> bool {
        self.rope.len_chars() == 0
    }

    /// Get the total number of lines
    pub fn line_count(&self) -> usize {
        self.rope.len_lines()
    }

    /// Convert a character index to (line, column) position
    pub fn char_to_line_col(&self, char_idx: usize) -> (usize, usize) {
        let line = self.rope.char_to_line(char_idx);
        let line_start = self.rope.line_to_char(line);
        let col = char_idx - line_start;
        (line + 1, col + 1) // 1-indexed for display
    }

    /// Convert (line, column) to character index
    pub fn line_col_to_char(&self, line: usize, col: usize) -> usize {
        let line = line.saturating_sub(1); // Convert from 1-indexed
        let col = col.saturating_sub(1);
        
        let line_start = self.rope.line_to_char(line.min(self.rope.len_lines().saturating_sub(1)));
        line_start + col.min(self.rope.len_chars().saturating_sub(line_start))
    }

    /// Get a specific line (0-indexed)
    pub fn get_line(&self, line_idx: usize) -> Option<String> {
        if line_idx < self.rope.len_lines() {
            Some(self.rope.line(line_idx).to_string())
        } else {
            None
        }
    }

    /// Detect line ending style from content
    fn detect_line_ending(&mut self) {
        let text = self.rope.to_string();
        
        if text.contains("\r\n") {
            self.line_ending = LineEnding::Crlf;
        } else if text.contains('\r') {
            self.line_ending = LineEnding::Cr;
        } else {
            self.line_ending = LineEnding::Lf;
        }
    }

    /// Decode bytes to string, detecting encoding
    fn decode_bytes(bytes: &[u8]) -> (String, Encoding) {
        // Check for BOM
        if bytes.len() >= 3 && &bytes[0..3] == b"\xEF\xBB\xBF" {
            // UTF-8 with BOM
            let text = String::from_utf8_lossy(&bytes[3..]).to_string();
            return (text, Encoding::Utf8WithBom);
        }
        
        if bytes.len() >= 2 {
            if &bytes[0..2] == b"\xFF\xFE" {
                // UTF-16 LE with BOM
                let (text, _, _) = encoding_rs::UTF_16LE.decode(&bytes[2..]);
                return (text.to_string(), Encoding::Utf16Le);
            }
            if &bytes[0..2] == b"\xFE\xFF" {
                // UTF-16 BE with BOM
                let (text, _, _) = encoding_rs::UTF_16BE.decode(&bytes[2..]);
                return (text.to_string(), Encoding::Utf16Be);
            }
        }
        
        // Try UTF-8 first
        match String::from_utf8(bytes.to_vec()) {
            Ok(text) => (text, Encoding::Utf8),
            Err(_) => {
                // Fall back to ANSI (Windows-1252)
                let (text, _, _) = encoding_rs::WINDOWS_1252.decode(bytes);
                (text.to_string(), Encoding::Ansi)
            }
        }
    }

    /// Encode string to bytes with specified encoding
    fn encode_bytes(text: &str, encoding: Encoding) -> Vec<u8> {
        match encoding {
            Encoding::Utf8 => text.as_bytes().to_vec(),
            Encoding::Utf8WithBom => {
                let mut bytes = b"\xEF\xBB\xBF".to_vec();
                bytes.extend(text.as_bytes());
                bytes
            }
            Encoding::Utf16Le => {
                let (bytes, _, _) = encoding_rs::UTF_16LE.encode(text);
                let mut result = b"\xFF\xFE".to_vec();
                result.extend(bytes.as_ref());
                result
            }
            Encoding::Utf16Be => {
                let (bytes, _, _) = encoding_rs::UTF_16BE.encode(text);
                let mut result = b"\xFE\xFF".to_vec();
                result.extend(bytes.as_ref());
                result
            }
            Encoding::Ansi => {
                let (bytes, _, _) = encoding_rs::WINDOWS_1252.encode(text);
                bytes.as_ref().to_vec()
            }
        }
    }

    /// Clear the buffer
    pub fn clear(&mut self) {
        self.rope = Rope::new();
        self.file_path = None;
        self.encoding = Encoding::default();
        self.line_ending = LineEnding::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_buffer_is_empty() {
        let buffer = RopeBuffer::new();
        assert!(buffer.is_empty());
        assert_eq!(buffer.len(), 0);
    }

    #[test]
    fn test_from_text() {
        let buffer = RopeBuffer::from_text("Hello, World!");
        assert_eq!(buffer.get_text(), "Hello, World!");
        assert_eq!(buffer.len(), 13);
    }

    #[test]
    fn test_insert_text() {
        let mut buffer = RopeBuffer::from_text("Hello World");
        buffer.insert_text(5, ",");
        assert_eq!(buffer.get_text(), "Hello, World");
    }

    #[test]
    fn test_delete_range() {
        let mut buffer = RopeBuffer::from_text("Hello, World!");
        buffer.delete_range(5, 7);
        assert_eq!(buffer.get_text(), "HelloWorld!");
    }

    #[test]
    fn test_char_to_line_col() {
        let buffer = RopeBuffer::from_text("Hello\nWorld\nTest");
        assert_eq!(buffer.char_to_line_col(0), (1, 1)); // 'H'
        assert_eq!(buffer.char_to_line_col(6), (2, 1)); // 'W'
        assert_eq!(buffer.char_to_line_col(12), (3, 1)); // 'T'
    }

    #[test]
    fn test_line_count() {
        let buffer = RopeBuffer::from_text("Hello\nWorld\nTest");
        assert_eq!(buffer.line_count(), 4); // 3 lines + trailing empty line
    }
}
