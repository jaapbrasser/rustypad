//! Platform-specific native menu support
//!
//! On macOS, this provides native menu bar integration using objc/cocoa.
//! On Windows/Linux, this is a no-op and the in-app menu is used.

#[cfg(target_os = "macos")]
use std::sync::{Mutex, atomic::{AtomicBool, Ordering}};

#[cfg(target_os = "macos")]
use cocoa::base::{id, nil, YES, NO};
#[cfg(target_os = "macos")]
use cocoa::appkit::{NSApplication, NSMenu, NSMenuItem};
#[cfg(target_os = "macos")]
use cocoa::foundation::NSString;
#[cfg(target_os = "macos")]
use objc::declare::ClassDecl;
#[cfg(target_os = "macos")]
use objc::runtime::{Class, Object, Sel};
#[cfg(target_os = "macos")]
use objc::{sel, sel_impl, msg_send, class};

// NSMenuItem state constants
#[cfg(target_os = "macos")]
const NS_ON_STATE: i64 = 1;
#[cfg(target_os = "macos")]
const NS_OFF_STATE: i64 = 0;

/// Menu action type for callbacks
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    // File menu
    New,
    Open,
    Save,
    SaveAs,
    Close,
    // Edit menu
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    Find,
    FindNext,
    Replace,
    GoTo,
    // Format menu
    WordWrap,
    Font,
    // View menu
    StatusBar,
    // Help menu
    About,
}

#[cfg(target_os = "macos")]
static MENU_ACTION_PENDING: Mutex<Option<MenuAction>> = Mutex::new(None);

// State for menu item checkmarks
#[cfg(target_os = "macos")]
static WORD_WRAP_STATE: AtomicBool = AtomicBool::new(true);

#[cfg(target_os = "macos")]
static STATUS_BAR_STATE: AtomicBool = AtomicBool::new(true);

/// Check if there's a pending menu action and retrieve it
#[cfg(target_os = "macos")]
pub fn take_pending_menu_action() -> Option<MenuAction> {
    let mut pending = MENU_ACTION_PENDING.lock().unwrap();
    pending.take()
}

#[cfg(not(target_os = "macos"))]
pub fn take_pending_menu_action() -> Option<MenuAction> {
    None
}

/// Get the current word wrap state
#[cfg(target_os = "macos")]
pub fn get_word_wrap_state() -> bool {
    WORD_WRAP_STATE.load(Ordering::SeqCst)
}

#[cfg(not(target_os = "macos"))]
pub fn get_word_wrap_state() -> bool {
    true
}

/// Get the current status bar state
#[cfg(target_os = "macos")]
pub fn get_status_bar_state() -> bool {
    STATUS_BAR_STATE.load(Ordering::SeqCst)
}

#[cfg(not(target_os = "macos"))]
pub fn get_status_bar_state() -> bool {
    true
}

/// Platform-specific menu manager
pub struct NativeMenu {}

impl NativeMenu {
    /// Create a new native menu manager
    pub fn new() -> Self {
        Self {}
    }

    /// Setup native menu bar (macOS only)
    /// This should be called AFTER eframe has initialized
    #[cfg(target_os = "macos")]
    pub fn setup_menu_bar(&mut self) {
        unsafe {
            // Create our custom target class for menu actions
            let target_class = create_menu_target_class();
            
            // Create an instance of our target class
            let target: id = msg_send![target_class, alloc];
            let target: id = msg_send![target, init];
            
            let app = NSApplication::sharedApplication(nil);
            
            // Create menu bar
            let menubar = NSMenu::new(nil);
            
            // Create app menu item
            let app_menu_item = NSMenuItem::new(nil);
            menubar.addItem_(app_menu_item);
            
            // Create app menu
            let app_menu = NSMenu::new(nil);
            
            // Add menu items to app menu
            add_menu_item_with_target(app_menu, "About RustyPad", target, sel!(about:), "");
            add_separator(app_menu);
            add_menu_item(app_menu, "Preferences...", sel!(nil), ",");
            add_separator(app_menu);
            add_menu_item(app_menu, "Hide RustyPad", sel!(hide:), "h");
            add_menu_item(app_menu, "Hide Others", sel!(hideOtherApplications:), "h");
            add_menu_item(app_menu, "Show All", sel!(unhideAllApplications:), "");
            add_separator(app_menu);
            add_menu_item(app_menu, "Quit RustyPad", sel!(terminate:), "q");
            
            app_menu_item.setSubmenu_(app_menu);
            
            // Create File menu
            let file_menu = create_menu("File");
            add_menu_item_with_target(file_menu, "New", target, sel!(newFile:), "n");
            add_menu_item_with_target(file_menu, "Open...", target, sel!(openFile:), "o");
            add_menu_item_with_target(file_menu, "Save", target, sel!(saveFile:), "s");
            add_menu_item_with_target(file_menu, "Save As...", target, sel!(saveFileAs:), "S");
            add_separator(file_menu);
            add_menu_item_with_target(file_menu, "Close", target, sel!(closeFile:), "w");
            add_submenu_to_menubar(&menubar, file_menu, "File");
            
            // Create Edit menu - use standard selectors that egui might respond to
            let edit_menu = create_menu("Edit");
            add_menu_item(edit_menu, "Undo", sel!(undo:), "z");
            add_menu_item(edit_menu, "Redo", sel!(redo:), "Z");
            add_separator(edit_menu);
            add_menu_item(edit_menu, "Cut", sel!(cut:), "x");
            add_menu_item(edit_menu, "Copy", sel!(copy:), "c");
            add_menu_item(edit_menu, "Paste", sel!(paste:), "v");
            add_separator(edit_menu);
            add_menu_item_with_target(edit_menu, "Find...", target, sel!(find:), "f");
            add_menu_item_with_target(edit_menu, "Find Next", target, sel!(findNext:), "g");
            add_menu_item_with_target(edit_menu, "Replace...", target, sel!(replace:), "h");
            add_menu_item_with_target(edit_menu, "Go To...", target, sel!(goTo:), "G");
            add_separator(edit_menu);
            add_menu_item(edit_menu, "Select All", sel!(selectAll:), "a");
            add_submenu_to_menubar(&menubar, edit_menu, "Edit");
            
            // Create Format menu
            let format_menu = create_menu("Format");
            add_menu_item_with_target_and_state(format_menu, "Word Wrap", target, sel!(wordWrap:), "", true);
            add_menu_item_with_target(format_menu, "Font...", target, sel!(font:), "");
            add_submenu_to_menubar(&menubar, format_menu, "Format");
            
            // Create View menu
            let view_menu = create_menu("View");
            add_menu_item_with_target_and_state(view_menu, "Status Bar", target, sel!(statusBar:), "", true);
            add_submenu_to_menubar(&menubar, view_menu, "View");
            
            // Create Help menu
            let help_menu = create_menu("Help");
            add_menu_item_with_target(help_menu, "RustyPad Help", target, sel!(help:), "?");
            add_submenu_to_menubar(&menubar, help_menu, "Help");
            
            // Set the menu bar
            app.setMainMenu_(menubar);
            
            // Activate the app to ensure menu bar is visible
            cocoa::appkit::NSApplication::activateIgnoringOtherApps_(app, cocoa::base::YES);
        }
    }

    /// Setup native menu bar (no-op on non-macOS)
    #[cfg(not(target_os = "macos"))]
    pub fn setup_menu_bar(&mut self) {
        // No native menu on non-macOS platforms
    }
}

#[cfg(target_os = "macos")]
unsafe fn create_menu(_title: &str) -> id {
    NSMenu::new(nil)
}

#[cfg(target_os = "macos")]
unsafe fn add_menu_item(menu: id, title: &str, action: Sel, key: &str) {
    let title_str = NSString::alloc(nil).init_str(title);
    let key_str = NSString::alloc(nil).init_str(key);
    let item = NSMenuItem::alloc(nil)
        .initWithTitle_action_keyEquivalent_(title_str, action, key_str);
    menu.addItem_(item);
}

#[cfg(target_os = "macos")]
unsafe fn add_menu_item_with_target(menu: id, title: &str, target: id, action: Sel, key: &str) {
    let title_str = NSString::alloc(nil).init_str(title);
    let key_str = NSString::alloc(nil).init_str(key);
    let item = NSMenuItem::alloc(nil)
        .initWithTitle_action_keyEquivalent_(title_str, action, key_str);
    item.setTarget_(target);
    menu.addItem_(item);
}

#[cfg(target_os = "macos")]
unsafe fn add_menu_item_with_target_and_state(menu: id, title: &str, target: id, action: Sel, key: &str, checked: bool) {
    let title_str = NSString::alloc(nil).init_str(title);
    let key_str = NSString::alloc(nil).init_str(key);
    let item = NSMenuItem::alloc(nil)
        .initWithTitle_action_keyEquivalent_(title_str, action, key_str);
    item.setTarget_(target);
    if checked {
        let _: () = msg_send![item, setState: NS_ON_STATE];
    }
    menu.addItem_(item);
}

#[cfg(target_os = "macos")]
unsafe fn add_separator(menu: id) {
    menu.addItem_(NSMenuItem::separatorItem(nil));
}

#[cfg(target_os = "macos")]
unsafe fn add_submenu_to_menubar(menubar: &id, submenu: id, title: &str) {
    let title_str = NSString::alloc(nil).init_str(title);
    let item = NSMenuItem::alloc(nil)
        .initWithTitle_action_keyEquivalent_(title_str, sel!(nil), NSString::alloc(nil).init_str(""));
    item.setSubmenu_(submenu);
    menubar.addItem_(item);
}

#[cfg(target_os = "macos")]
fn create_menu_target_class() -> &'static Class {
    // Check if class already exists
    if let Some(cls) = Class::get("RustyPadMenuTarget") {
        return cls;
    }
    
    // Create a new class
    let superclass = class!(NSObject);
    let mut decl = ClassDecl::new("RustyPadMenuTarget", superclass).unwrap();
    
    // Add methods - unsafe block required for add_method
    unsafe {
        // Add method for About
        decl.add_method(sel!(about:), handle_about as extern "C" fn(&Object, Sel, id));
        
        // Add methods for File menu
        decl.add_method(sel!(newFile:), handle_new as extern "C" fn(&Object, Sel, id));
        decl.add_method(sel!(openFile:), handle_open as extern "C" fn(&Object, Sel, id));
        decl.add_method(sel!(saveFile:), handle_save as extern "C" fn(&Object, Sel, id));
        decl.add_method(sel!(saveFileAs:), handle_save_as as extern "C" fn(&Object, Sel, id));
        decl.add_method(sel!(closeFile:), handle_close as extern "C" fn(&Object, Sel, id));
        
        // Add methods for Edit menu - Find and Replace
        decl.add_method(sel!(find:), handle_find as extern "C" fn(&Object, Sel, id));
        decl.add_method(sel!(findNext:), handle_find_next as extern "C" fn(&Object, Sel, id));
        decl.add_method(sel!(replace:), handle_replace as extern "C" fn(&Object, Sel, id));
        decl.add_method(sel!(goTo:), handle_go_to as extern "C" fn(&Object, Sel, id));
        
        // Add methods for Format menu
        decl.add_method(sel!(wordWrap:), handle_word_wrap as extern "C" fn(&Object, Sel, id));
        decl.add_method(sel!(font:), handle_font as extern "C" fn(&Object, Sel, id));
        
        // Add methods for View menu
        decl.add_method(sel!(statusBar:), handle_status_bar as extern "C" fn(&Object, Sel, id));
        
        // Add methods for Help menu
        decl.add_method(sel!(help:), handle_help as extern "C" fn(&Object, Sel, id));
    }
    
    decl.register()
}

// Menu action handlers
#[cfg(target_os = "macos")]
extern "C" fn handle_about(_this: &Object, _sel: Sel, _sender: id) {
    set_pending_action(MenuAction::About);
}

#[cfg(target_os = "macos")]
extern "C" fn handle_new(_this: &Object, _sel: Sel, _sender: id) {
    set_pending_action(MenuAction::New);
}

#[cfg(target_os = "macos")]
extern "C" fn handle_open(_this: &Object, _sel: Sel, _sender: id) {
    set_pending_action(MenuAction::Open);
}

#[cfg(target_os = "macos")]
extern "C" fn handle_save(_this: &Object, _sel: Sel, _sender: id) {
    set_pending_action(MenuAction::Save);
}

#[cfg(target_os = "macos")]
extern "C" fn handle_save_as(_this: &Object, _sel: Sel, _sender: id) {
    set_pending_action(MenuAction::SaveAs);
}

#[cfg(target_os = "macos")]
extern "C" fn handle_close(_this: &Object, _sel: Sel, _sender: id) {
    set_pending_action(MenuAction::Close);
}

#[cfg(target_os = "macos")]
extern "C" fn handle_find(_this: &Object, _sel: Sel, _sender: id) {
    set_pending_action(MenuAction::Find);
}

#[cfg(target_os = "macos")]
extern "C" fn handle_find_next(_this: &Object, _sel: Sel, _sender: id) {
    set_pending_action(MenuAction::FindNext);
}

#[cfg(target_os = "macos")]
extern "C" fn handle_replace(_this: &Object, _sel: Sel, _sender: id) {
    set_pending_action(MenuAction::Replace);
}

#[cfg(target_os = "macos")]
extern "C" fn handle_go_to(_this: &Object, _sel: Sel, _sender: id) {
    set_pending_action(MenuAction::GoTo);
}

#[cfg(target_os = "macos")]
extern "C" fn handle_word_wrap(_this: &Object, _sel: Sel, _sender: id) {
    // Toggle state
    let new_state = !WORD_WRAP_STATE.load(Ordering::SeqCst);
    WORD_WRAP_STATE.store(new_state, Ordering::SeqCst);
    set_pending_action(MenuAction::WordWrap);
}

#[cfg(target_os = "macos")]
extern "C" fn handle_font(_this: &Object, _sel: Sel, _sender: id) {
    set_pending_action(MenuAction::Font);
}

#[cfg(target_os = "macos")]
extern "C" fn handle_status_bar(_this: &Object, _sel: Sel, _sender: id) {
    // Toggle state
    let new_state = !STATUS_BAR_STATE.load(Ordering::SeqCst);
    STATUS_BAR_STATE.store(new_state, Ordering::SeqCst);
    set_pending_action(MenuAction::StatusBar);
}

#[cfg(target_os = "macos")]
extern "C" fn handle_help(_this: &Object, _sel: Sel, _sender: id) {
    set_pending_action(MenuAction::About);
}

#[cfg(target_os = "macos")]
fn set_pending_action(action: MenuAction) {
    let mut pending = MENU_ACTION_PENDING.lock().unwrap();
    *pending = Some(action);
}

impl Default for NativeMenu {
    fn default() -> Self {
        Self::new()
    }
}

/// Check if we should use native menu (macOS)
pub fn use_native_menu() -> bool {
    cfg!(target_os = "macos")
}
