# RustyPad XP

A Windows XP Notepad clone built with Rust and egui, designed to replicate the classic Notepad experience while being cross-platform compatible.

## Features

### Phase 1 (Current)
- ✅ Basic text editing with multiline support
- ✅ File operations (New, Open, Save, Save As)
- ✅ Menu bar with File, Edit, Format, View, and Help menus
- ✅ Keyboard shortcuts (Ctrl+N, Ctrl+O, Ctrl+S, etc.)
- ✅ Dirty state tracking with title bar indicator
- ✅ Status bar with line/column display
- ✅ Word wrap toggle
- ✅ Multiple encoding support (UTF-8, UTF-16, ANSI)

### Planned Features
- [ ] Undo/Redo stack
- [ ] Find and Replace dialogs
- [ ] Go To Line dialog
- [ ] Font selection dialog
- [ ] Page Setup and Print
- [ ] Recent files list
- [ ] Session persistence

## Screenshots

*Coming soon*

## Installation

### Prerequisites
- Rust 1.70 or later
- Cargo

### Build from Source

```bash
# Clone the repository
git clone https://github.com/yourusername/rustypad.git
cd rustypad

# Build the project
cargo build --release

# Run the application
cargo run --release
```

## Usage

### Keyboard Shortcuts

| Action | Windows/Linux | macOS |
|--------|---------------|-------|
| New | Ctrl+N | Cmd+N |
| Open | Ctrl+O | Cmd+O |
| Save | Ctrl+S | Cmd+S |
| Save As | Ctrl+Shift+S | Cmd+Shift+S |
| Undo | Ctrl+Z | Cmd+Z |
| Redo | Ctrl+Y | Cmd+Y |
| Cut | Ctrl+X | Cmd+X |
| Copy | Ctrl+C | Cmd+C |
| Paste | Ctrl+V | Cmd+V |
| Select All | Ctrl+A | Cmd+A |
| Time/Date | F5 | F5 |

## Technology Stack

- **GUI Framework**: [egui](https://github.com/emilk/egui) - Immediate mode GUI
- **Backend**: [eframe](https://github.com/emilk/egui/tree/master/crates/eframe) - egui framework
- **Text Buffer**: [ropey](https://github.com/cessen/ropey) - Rope data structure for efficient text manipulation
- **File Dialogs**: [rfd](https://github.com/PolyMeilex/rfd) - Native file dialogs
- **Encoding**: [encoding_rs](https://github.com/hsivonen/encoding_rs) - Character encoding support

## Project Structure

```
rustpad/
├── Cargo.toml              # Project manifest and dependencies
├── src/
│   ├── main.rs             # Entry point
│   ├── app.rs              # Main application state and logic
│   ├── buffer/
│   │   ├── mod.rs          # Buffer module exports
│   │   └── rope_buffer.rs  # Rope-based text buffer
│   └── ui/
│       ├── mod.rs          # UI module exports
│       ├── menu.rs         # Menu bar component
│       ├── editor.rs       # Text editor widget
│       └── status_bar.rs   # Status bar component
└── plans/                  # Planning documents
```

## Architecture

See [plans/rustypad-xp-architecture.md](plans/rustypad-xp-architecture.md) for detailed architecture documentation.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Acknowledgments

- Inspired by the classic Windows XP Notepad
- Built with the amazing [egui](https://github.com/emilk/egui) library
- Text handling powered by [ropey](https://github.com/cessen/ropey)
