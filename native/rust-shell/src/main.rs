//! Minimal Rust-only macOS shell: a native AppKit window with a menu bar
//! and a menu-bar status item. No Swift anywhere in the UI layer.
//!
//! Built entirely from `objc2` message sending against AppKit/Foundation.
//! This is the Rust half of Ticket #4's prototype (Rust shell vs Swift shell).

use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSMenu, NSMenuItem, NSStatusBar,
    NSStatusItem, NSWindow, NSWindowStyleMask, NSBackingStoreType,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

fn build_menu_bar(mtm: MainThreadMarker) -> Retained<NSMenu> {
    let main_menu = NSMenu::new(mtm);
    let app_menu_item = NSMenuItem::new(mtm);
    main_menu.addItem(&app_menu_item);

    let app_menu = NSMenu::new(mtm);
    let quit_title = NSString::from_str("Quit rust-shell");
    let quit_item = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            mtm.alloc::<NSMenuItem>(),
            &quit_title,
            Some(objc2::sel!(terminate:)),
            &NSString::from_str(""),
        )
    };
    app_menu.addItem(&quit_item);
    app_menu_item.setTitle(&NSString::from_str("rust-shell"));
    app_menu_item.setSubmenu(Some(&app_menu));
    main_menu
}

fn main() {
    let mtm = MainThreadMarker::new().expect("must run on main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);

    let main_menu = build_menu_bar(mtm);
    app.setMainMenu(Some(&main_menu));

    // ---- Window ----
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            mtm.alloc::<NSWindow>(),
            NSRect::new(NSPoint::new(100.0, 100.0), NSSize::new(700.0, 500.0)),
            NSWindowStyleMask::Titled
                | NSWindowStyleMask::Closable
                | NSWindowStyleMask::Resizable,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    window.setTitle(&NSString::from_str("rust-shell — Lokal prototype"));
    window.makeKeyAndOrderFront(None);

    // ---- Menu bar status item ----
    let status_bar = NSStatusBar::systemStatusBar();
    let _item: Retained<NSStatusItem> = status_bar.statusItemWithLength(-1.0); // NSSquareStatusItemLength

    app.run();
}
