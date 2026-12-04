import AppKit

// ---- Menu bar ----
let mainMenu = NSMenu(title: "Main Menu")
let appMenuItem = NSMenuItem()
mainMenu.addItem(appMenuItem)

let appMenu = NSMenu(title: "SwiftShell")
let quitItem = NSMenuItem(
    title: "Quit swift-shell",
    action: #selector(NSApplication.terminate(_:)),
    keyEquivalent: ""
)
appMenu.addItem(quitItem)
appMenuItem.title = "swift-shell"
appMenuItem.submenu = appMenu
NSApp.mainMenu = mainMenu

// ---- Window ----
let window = NSWindow(
    contentRect: NSRect(x: 100, y: 100, width: 700, height: 500),
    styleMask: [.titled, .closable, .resizable],
    backing: .buffered,
    defer: false
)
window.title = "swift-shell — Lokal prototype"
window.makeKeyAndOrderFront(nil)

// ---- Menu bar status item ----
let statusBar = NSStatusBar.system
let _item = statusBar.statusItem(withLength: NSStatusItem.squareLength)

// ---- Run ----
let app = NSApplication.shared
app.setActivationPolicy(.regular)
app.run()
