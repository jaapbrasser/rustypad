//! Application configuration and persistence
//!
//! Handles settings, recent files, and session persistence.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::fs;
use std::io::{self, Write};

/// Application settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    /// Recent files list (max 10)
    pub recent_files: Vec<PathBuf>,
    /// Word wrap enabled
    pub word_wrap: bool,
    /// Status bar visible
    pub show_status_bar: bool,
    /// Font family
    pub font_family: String,
    /// Font size
    pub font_size: u16,
    /// Window position (x, y)
    pub window_position: Option<(f32, f32)>,
    /// Window size (width, height)
    pub window_size: Option<(f32, f32)>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            recent_files: Vec::new(),
            word_wrap: true,
            show_status_bar: true,
            font_family: "Monospace".to_string(),
            font_size: 14,
            window_position: None,
            window_size: None,
        }
    }
}

impl AppSettings {
    /// Create new settings
    pub fn new() -> Self {
        Self::default()
    }

    /// Load settings from file
    pub fn load() -> io::Result<Self> {
        let config_path = Self::config_path()?;
        
        if !config_path.exists() {
            return Ok(Self::default());
        }
        
        let content = fs::read_to_string(&config_path)?;
        let settings: AppSettings = toml::from_str(&content)
            .unwrap_or_else(|_| Self::default());
        
        Ok(settings)
    }

    /// Save settings to file
    pub fn save(&self) -> io::Result<()> {
        let config_path = Self::config_path()?;
        
        // Create config directory if it doesn't exist
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)?;
        }
        
        let content = toml::to_string_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        
        let mut file = fs::File::create(&config_path)?;
        file.write_all(content.as_bytes())?;
        
        Ok(())
    }

    /// Add a file to recent files list
    pub fn add_recent_file(&mut self, path: PathBuf) {
        // Remove if already exists
        self.recent_files.retain(|p| p != &path);
        
        // Add to front
        self.recent_files.insert(0, path);
        
        // Keep only last 10
        if self.recent_files.len() > 10 {
            self.recent_files.truncate(10);
        }
    }

    /// Clear recent files list
    pub fn clear_recent_files(&mut self) {
        self.recent_files.clear();
    }

    /// Remove invalid recent files (files that no longer exist)
    pub fn cleanup_recent_files(&mut self) {
        self.recent_files.retain(|p| p.exists());
    }

    /// Get the config file path
    fn config_path() -> io::Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Config directory not found"))?;
        
        Ok(config_dir.join("rustypad").join("settings.toml"))
    }
}

/// Session state for persistence
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionState {
    /// Currently open file (if any)
    pub current_file: Option<PathBuf>,
    /// Cursor position
    pub cursor_position: usize,
    /// Scroll position (line offset)
    pub scroll_offset: usize,
    /// Window maximized state
    pub maximized: bool,
}

impl Default for SessionState {
    fn default() -> Self {
        Self {
            current_file: None,
            cursor_position: 0,
            scroll_offset: 0,
            maximized: false,
        }
    }
}

impl SessionState {
    /// Create new session state
    pub fn new() -> Self {
        Self::default()
    }

    /// Load session from file
    pub fn load() -> io::Result<Self> {
        let session_path = Self::session_path()?;
        
        if !session_path.exists() {
            return Ok(Self::default());
        }
        
        let content = fs::read_to_string(&session_path)?;
        let session: SessionState = toml::from_str(&content)
            .unwrap_or_else(|_| Self::default());
        
        Ok(session)
    }

    /// Save session to file
    pub fn save(&self) -> io::Result<()> {
        let session_path = Self::session_path()?;
        
        // Create config directory if it doesn't exist
        if let Some(parent) = session_path.parent() {
            fs::create_dir_all(parent)?;
        }
        
        let content = toml::to_string_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        
        let mut file = fs::File::create(&session_path)?;
        file.write_all(content.as_bytes())?;
        
        Ok(())
    }

    /// Get the session file path
    fn session_path() -> io::Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Config directory not found"))?;
        
        Ok(config_dir.join("rustypad").join("session.toml"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_settings() {
        let settings = AppSettings::default();
        assert!(settings.recent_files.is_empty());
        assert!(settings.word_wrap);
        assert!(settings.show_status_bar);
    }

    #[test]
    fn test_add_recent_file() {
        let mut settings = AppSettings::default();
        let path1 = PathBuf::from("/path/to/file1.txt");
        let path2 = PathBuf::from("/path/to/file2.txt");
        
        settings.add_recent_file(path1.clone());
        assert_eq!(settings.recent_files.len(), 1);
        
        settings.add_recent_file(path2.clone());
        assert_eq!(settings.recent_files.len(), 2);
        assert_eq!(settings.recent_files[0], path2);
        
        // Adding same file again should move it to front
        settings.add_recent_file(path1.clone());
        assert_eq!(settings.recent_files.len(), 2);
        assert_eq!(settings.recent_files[0], path1);
    }

    #[test]
    fn test_max_recent_files() {
        let mut settings = AppSettings::default();
        
        for i in 0..15 {
            settings.add_recent_file(PathBuf::from(format!("/path/to/file{}.txt", i)));
        }
        
        assert_eq!(settings.recent_files.len(), 10);
    }
}
