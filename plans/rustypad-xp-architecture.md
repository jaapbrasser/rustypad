# RustyPad XP - Architecture Plan

## Project Overview

RustyPad XP is a Windows XP Notepad clone built with Rust and egui, designed to replicate the classic Notepad experience while being cross-platform compatible.

## Technology Stack

| Component | Technology | Rationale |
|-----------|------------|-----------|
| GUI Framework | egui + eframe | Cross-platform, immediate mode, simple API |
| Backend | wgpu | Native performance, cross-platform rendering |
| Text Buffer | ropey | Efficient handling of large files |
| Configuration | serde + toml | Settings persistence |
| File Dialogs | rfd (rfd - Rust File Dialog) | Native file dialogs |

## Project Structure

```
rustpad/
├── Cargo.toml
├── src/
│   ├── main.rs              # Entry point, app initialization
│   ├── app.rs               # Main application state and logic
│   ├── ui/
│   │   ├── mod.rs           # UI module exports
│   │   ├── menu.rs          # Menu bar implementation
│   │   ├── editor.rs        # Text editor widget
│   │   ├── status_bar.rs    # Status bar component
│   │   └── dialogs.rs       # Modal dialogs (Find, Replace, Go To)
│   ├── buffer/
│   │   ├── mod.rs           # Buffer module exports
│   │   ├── rope_buffer.rs   # Rope-based text buffer wrapper
│   │   └── encoding.rs      # Encoding handling (ANSI, UTF-8, UTF-16)
│   ├── commands/
│   │   ├── mod.rs           # Command pattern for undo/redo
│   │   └── edit_commands.rs # Edit operations
│   ├── config.rs            # Application settings
│   └── resources/
│       └── fonts/           # Custom fonts if needed
├── plans/                   # Planning documents
└── tests/                   # Integration tests
```

## Core Data Structures

### Application State

```mermaid
classDiagram
    class RustyPadApp {
        -RopeBuffer buffer
        -String file_path
        -bool is_dirty
        -bool word_wrap
        -Option~StatusBar~ status
        -Settings settings
        -UndoStack undo_stack
        -Encoding current_encoding
        +new() Self
        +update(ctx, frame)
    }
    
    class RopeBuffer {
        -Rope inner
        -String file_path
        +load_file(path) Result
        +save_file(path) Result
        +insert_text(pos, text)
        +delete_range(start, end)
        +get_text() String
        +line_count() usize
        +get_line_col(pos) (usize, usize)
    }
    
    class Settings {
        -FontSettings font
        -bool word_wrap
        -bool show_status_bar
        -WindowSize window_size
        +load() Result
        +save() Result
    }
    
    class UndoStack {
        -Vec~EditCommand~ commands
        -usize current_index
        +push(command)
        +undo() Option~EditCommand~
        +redo() Option~EditCommand~
        +can_undo() bool
        +can_redo() bool
    }
    
    RustyPadApp --> RopeBuffer
    RustyPadApp --> Settings
    RustyPadApp --> UndoStack
```

### Text Buffer Architecture

```mermaid
flowchart TB
    subgraph Input
        A[User Input] --> B[Edit Command]
        B --> C[Undo Stack]
    end
    
    subgraph Buffer
        C --> D[RopeBuffer]
        D --> E[ropey::Rope]
        E --> F[Efficient Text Storage]
    end
    
    subgraph Output
        F --> G[Editor Widget]
        F --> H[File Save]
        F --> I[Status Bar]
    end
```

## UI Layout Design

### Main Window Structure

```
+--------------------------------------------------+
| File  Edit  Format  View  Help          [_][□][X]|
+--------------------------------------------------+
|                                                  |
|                                                  |
|           Multiline Text Editor                  |
|                                                  |
|                                                  |
|                                                  |
|                                                  |
+--------------------------------------------------+
| Ln 1, Col 1                          UTF-8       |
+--------------------------------------------------+
```

### Menu Structure

```
File
├── New                    Ctrl+N
├── Open...                Ctrl+O
├── Save                   Ctrl+S
├── Save As...             Ctrl+Shift+S
├── ─────────────
├── Page Setup...          
├── Print...               Ctrl+P
├── ─────────────
└── Exit                   

Edit
├── Undo                   Ctrl+Z
├── ─────────────
├── Cut                    Ctrl+X
├── Copy                   Ctrl+C
├── Paste                  Ctrl+V
├── Delete                 Del
├── ─────────────
├── Find...                Ctrl+F
├── Find Next              F3
├── Find Previous          Shift+F3
├── Replace...             Ctrl+H
├── Go To...               Ctrl+G
├── ─────────────
├── Select All             Ctrl+A
└── Time/Date              F5

Format
├── Word Wrap              (toggle)
└── Font...                

View
└── Status Bar             (toggle)

Help
├── View Help              
└── About RustyPad        
```

## Key Features Implementation

### 1. Dirty State Tracking

The application tracks unsaved changes through:
- A `is_dirty` boolean flag
- Title bar shows `*` prefix when dirty: `*filename - Notepad`
- Dirty flag set on any buffer modification
- Cleared on save or new file

### 2. Word Wrap Behavior

```rust
// Word wrap toggle affects editor display
struct WordWrapState {
    enabled: bool,
    // When enabled: text wraps at window edge
    // When disabled: horizontal scrollbar appears
}
```

### 3. Line Ending Handling

```rust
enum LineEnding {
    CRLF,  // Windows: \r\n
    LF,    // Unix: \n
    CR,    // Old Mac: \r
}

// Detect on file load, preserve on save
// Option to convert line endings
```

### 4. Encoding Support

```rust
enum Encoding {
    Ansi,   // System code page
    Utf8,
    Utf8WithBom,
    Utf16Le,
    Utf16Be,
}

// Detection strategy:
// 1. Check BOM
// 2. Try UTF-8 validation
// 3. Fall back to ANSI
```

### 5. Find and Replace

```mermaid
flowchart LR
    A[Find Dialog] --> B[Search Query]
    B --> C{Match Found?}
    C -->|Yes| D[Highlight & Scroll]
    C -->|No| E[Show Not Found]
    D --> F[Find Next/Previous]
    
    G[Replace Dialog] --> H[Find + Replace]
    H --> I[Replace One]
    H --> J[Replace All]
```

## Event Flow

```mermaid
sequenceDiagram
    participant User
    participant UI
    participant App
    participant Buffer
    participant FileSystem
    
    User->>UI: Type character
    UI->>App: on_text_input event
    App->>Buffer: insert_text
    Buffer->>Buffer: Update rope
    Buffer-->>App: Success
    App->>App: Set dirty flag
    App->>UI: Request repaint
    UI-->>User: Show updated text
    
    User->>UI: Ctrl+S
    UI->>App: on_save event
    App->>Buffer: save_file
    Buffer->>FileSystem: Write file
    FileSystem-->>Buffer: Success
    Buffer-->>App: Saved
    App->>App: Clear dirty flag
    App->>UI: Update title bar
```

## Phase 1 Implementation Roadmap

### Step 1: Project Scaffold
- [ ] Create Cargo.toml with dependencies
- [ ] Set up basic project structure
- [ ] Create main.rs with eframe initialization

### Step 2: Basic Window and Editor
- [ ] Implement main application struct
- [ ] Create multiline text input area
- [ ] Handle window resize

### Step 3: Menu Bar
- [ ] Implement menu bar UI
- [ ] Add File menu with New, Open, Save, Exit
- [ ] Add Edit menu with basic operations
- [ ] Implement keyboard shortcuts

### Step 4: File Operations
- [ ] Implement New (clear buffer)
- [ ] Implement Open with file dialog
- [ ] Implement Save with file dialog
- [ ] Implement Save As

### Step 5: Basic Edit Operations
- [ ] Implement Undo/Redo stack
- [ ] Implement Cut/Copy/Paste
- [ ] Implement Select All
- [ ] Implement Delete

### Step 6: Dirty State
- [ ] Track buffer modifications
- [ ] Update title bar with dirty indicator
- [ ] Prompt for unsaved changes on exit

## Dependencies

```toml
[dependencies]
eframe = "0.27"           # egui framework
egui = "0.27"             # Immediate mode GUI
ropey = "1.6"             # Rope data structure
rfd = "0.14"              # Native file dialogs
serde = { version = "1.0", features = ["derive"] }
toml = "0.8"              # Config file parsing
encoding_rs = "0.8"       # Character encoding support
chrono = "0.4"            # Time/Date insertion
```

## Styling Approach

To achieve Windows XP Notepad aesthetic:

1. **Font**: Use monospace font (Courier New or Consolas)
2. **Colors**: 
   - Background: Classic white (#FFFFFF)
   - Text: Black (#000000)
   - Selection: Classic blue (#000080) with white text
3. **Window**: Standard window chrome (handled by OS)
4. **Menus**: Native-looking menus via egui

## Cross-Platform Considerations

| Feature | Windows | macOS | Linux |
|---------|---------|-------|-------|
| File dialogs | Native via rfd | Native via rfd | GTK via rfd |
| Keyboard shortcuts | Ctrl+key | Cmd+key | Ctrl+key |
| Line endings | CRLF default | LF default | LF default |
| Window chrome | Native | Native | Native |

## Future Enhancements (Post Phase 1)

- [x] Find and Replace dialogs
- [x] Go To Line dialog
- [x] Font selection dialog
- [ ] Page Setup and Print
- [x] Status bar with line/column
- [x] Full encoding support
- [x] Recent files list
- [x] Session persistence
