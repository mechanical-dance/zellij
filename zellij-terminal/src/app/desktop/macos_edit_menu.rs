//! Adds an Edit menu with "Emoji & Symbols" (Ctrl+Cmd+Space) to the main menu. AppKit only
//! delivers that shortcut through a menu item; winit's default menu has none.

use std::sync::atomic::{AtomicBool, Ordering};

use objc2::rc::Retained;
use objc2::runtime::Sel;
use objc2::{sel, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSApplication, NSEventModifierFlags, NSMenu, NSMenuItem};
use objc2_foundation::NSString;

static INSTALLED: AtomicBool = AtomicBool::new(false);

/// Safe to call repeatedly; only the first call after the main menu exists does anything.
pub(crate) fn install_edit_menu() {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let app = NSApplication::sharedApplication(mtm);
    let Some(main_menu) = app.mainMenu() else {
        return;
    };
    if INSTALLED.swap(true, Ordering::Relaxed) {
        return;
    }
    let edit = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str("Edit"));
    let emoji: Retained<NSMenuItem> = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &NSString::from_str("Emoji & Symbols"),
            Some(sel!(orderFrontCharacterPalette:)),
            &NSString::from_str(" "),
        )
    };
    emoji.setKeyEquivalentModifierMask(
        NSEventModifierFlags::Control | NSEventModifierFlags::Command,
    );
    edit.addItem(&emoji);
    let top = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &NSString::from_str("Edit"),
            None::<Sel>,
            &NSString::from_str(""),
        )
    };
    top.setSubmenu(Some(&edit));
    main_menu.addItem(&top);
}
