//! UI module
//!
//! Contains all UI components for the RustyPad application.

pub mod menu;
mod editor;
mod status_bar;
pub mod dialogs;

pub use menu::MenuBar;
pub use editor::TextEditor;
pub use status_bar::StatusBar;
pub use dialogs::{FindDialog, ReplaceDialog, GoToDialog, FontDialog, FontSelection};
