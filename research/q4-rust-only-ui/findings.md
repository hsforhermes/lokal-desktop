# Research: Can Lokal's re-implementation be entirely Rust on macOS?

Ticket: hsforhermes/lokal-desktop#2 ("Q4 research: can the whole Lokal app (engine + UI) be built in Rust alone on macOS?")
Map: hsforhermes/lokal-desktop#1

## Short answer

**Yes, technically possible — but with significant caveats.** A Rust-only macOS UI that feels native is reachable today, but no single crate yet gives Lokal everything it needs out of the box, and the result will look less native than SwiftUI/AppKit unless you invest in AppKit bindings yourself.

### The bottom line for the decision

| Approach | Native feel | Capability coverage | Effort | Risk |
|---|---|---|---|---|
| Rust-only UI (objc2 / ferrokit / tao + custom AppKit) | Good, but not perfect | Partial — needs custom bindings for player bar overlay, media keys, menu bar icon | High | Medium (crates are immature / experimental) |
| Rust engine + Swift UI | Excellent | Complete | Lower | Low |

**Recommendation:** build the engine in Rust and the UI in Swift (AppKit/SwiftUI), using Rust-only UI only if you confirm during the prototype (ticket #4) that the specific capabilities Lokal needs are all reachable from Rust at acceptable effort.

---

## macOS native capabilities Lokal's UI needs

Lokal's UI (from the README and existing Electron code) requires:

1. **Windows** — main window, mini player, fullscreen player, settings/prefs windows.
2. **Menus** — native macOS menu bar (app menu, File/Edit/View/Window/Help), app menu with About/Preferences/Quit.
3. **Player bar overlay** — a persistent bar floating over page content (like the existing "glass player bar").
4. **Global media keys** — play/pause, next, previous (handled even when app is backgrounded).
5. **Menu bar / status icon** — "Close to Tray" equivalent on macOS (status bar icon in the menu bar).
6. **File picker** — open music folder, choose files.
7. **Drag and drop** — files into the library.
8. **Notifications** — download complete, etc.
9. **Background audio while minimized** — audio keeps playing when window is hidden/minimized.
10. **Accessibility** — VoiceOver support (important for a music player).

---

## Which are reachable from Rust without Swift, and through which crates

### Windows, menus, basic window chrome — REACHABLE

- **tao** (tauri-apps/tao): cross-platform windowing, used by Tauri. macOS backend creates `NSWindow` and `NSMenu`. Supports menus, window levels, fullscreen. Production-proven (Tauri ships apps with it).
- **winit**: the lower-level crate tao is built on; also reaches macOS windows via Cocoa/Objective-C.
- **objc2**: safe Rust bindings to the Objective-C runtime. Lets you call any AppKit API directly from Rust without writing Swift. The foundation for several Rust macOS GUI crates.
- **cacao** (ryanmcgrath/cacao): Rust bindings for AppKit (macOS) and UIKit (iOS/tvOS). Experimental, but working. Windows, menus, views — but unmaintained/immature.
- **appkit-rs** (v0.2.5): safe Rust bindings for AppKit (windows, views, etc.).
- **ferrokit** (v0.15.2): "Native macOS GUI framework for Rust: every view a real AppKit control (NSTableView, NSOutlineView, NSTextView), updated in place by fine-grained signals." Real AppKit controls from Rust. Signals-based. Appears actively maintained.

### Global media keys — PARTIALLY REACHABLE

- media key handling on macOS is done via `NSEvent` global monitors / `MPRemoteCommandCenter`. Reachable from Rust via `objc2`/`appkit-rs` by registering an `NSEvent` global monitor, or via `MPRemoteCommandCenter` through AVFoundation bindings. No dedicated popular Rust crate; you'd write the objc2 interop yourself. Tauri's media-key support on macOS is limited.

### Menu bar / status icon — PARTIALLY REACHABLE

- `NSStatusItem` / `NSStatusBar` reachable via `objc2`/`appkit-rs` directly. tao does not expose status-bar items (it's window-focused). You'd write the objc2 interop yourself. Several medium posts describe "native macOS menu bar app in Rust" using egui + objc2, but they're one-off examples, not libraries.

### Player bar overlay — REACHABLE with effort

- A floating window above content (`NSWindow` with `NSWindowLevelFloating` / `NSSubmenuWindowLevel`) reachable via objc2/appkit-rs. Positioning it over the content layer and making it float correctly requires manual layout work in Rust. Not handled by any single crate.

### File picker — REACHABLE

- `NSOpenPanel` via objc2/appkit-rs. Straightforward.

### Drag and drop — REACHABLE with effort

- `NSDraggingSource` / `NSDraggingDestination` via objc2/appkit-rs. Requires manual implementation of the dragging protocols. No dedicated Rust wrapper widely used.

### Notifications — REACHABLE

- `UNUserNotificationCenter` reachable via objc2 (UserNotifications framework) or via a small Swift shim. Doable from Rust.

### Background audio while minimized — REACHABLE (engine side)

- This is mostly an engine/audio-session concern (AVFoundation `AVAudioSession`, `AVAudioEngine`), reachable from Rust via `cpal`/`rodio` + objc2 AVFoundation, or a Rust audio crate. UI just needs to not stop audio when the window hides — a behavior, not a UI capability.

### Accessibility / VoiceOver — PARTIAL / HARD

- macOS accessibility (`NSAccessibility` protocol) is reachable via objc2, but making a custom Rust UI fully VoiceOver-compatible requires exposing the right accessibility roles, traits, and labels manually. SwiftUI/AppKit give this for free; Rust-only you build it yourself. This is one of the bigger gaps.

---

## Which genuinely require Swift / SwiftUI / AppKit (or an Objective-C++ shim)

Strictly, **none** require Swift source files — every AppKit API is callable from Rust via objc2. However, these are painful or incomplete in pure Rust today:

- **VoiceOver / accessibility** — SwiftUI/AppKit handle roles, traits, live regions automatically. In Rust you implement `NSAccessibility` by hand per control.
- **Menu bar status item + global media keys + player bar overlay** — no mature Rust crate owns these; you write objc2 glue for each.
- **SwiftUI-specific features** (if you want them): animations, state-driven UI, previews. SwiftUI is Swift-only at the source level; `swiftui-native` / `swift-runtime-sys` let you construct SwiftUI views from Rust via dlsym into the Swift runtime, but these are **experimental, early-version (v0.0.1), and not production-proven** — not a safe bet for Lokal's UI.

So nothing is *impossible* in Rust, but several Lokal capabilities need hand-written objc2/AppKit glue that Swift gives you for free.

---

## Can a Rust crate host a full native macOS menu bar and window chrome that feels native?

**Yes, but "native-feeling" ≠ "free."**

- `ferrokit` gives real AppKit controls (NSTableView, NSOutlineView, NSTextView) from Rust with a signals model — closest to "native macOS UI from Rust."
- `tao` + `objc2` gives windows + menus + menu bar.
- You assemble menu bar (status item), media keys, drag-and-drop, and accessibility yourself in objc2.

The ceiling isn't technical (objc2 can call anything AppKit can); it's **ecosystem maturity**. You're signing up to maintain AppKit glue that the Swift ecosystem gives you out of the box. For a music player where the UI is the product (player bar, library views, playlist drag-and-drop, accessibility), that's a real cost.

---

## Crates that solve "Rust app with native macOS UI" in production

| Crate | What it is | Maturity | Production use |
|---|---|---|---|
| **tao** | Cross-platform windowing (macOS backend via Cocoa) | Mature | Tauri (widely shipped) |
| **winit** | Lower-level windowing input/events | Mature | Many games/apps |
| **objc2** | Safe Rust bindings to Objective-C runtime/AppKit | Maturing | Used by several macOS Rust GUI projects |
| **appkit-rs** | Safe Rust AppKit bindings | Early | Limited |
| **ferrokit** | Native macOS GUI from Rust, real AppKit controls, signals | Early/Maturing | Appears actively maintained, limited public production track record |
| **cacao** | Rust AppKit/UIKit bindings | Experimental | Unmaintained-leaning |
| **swiftui-native** / **swift-runtime-sys** | Construct SwiftUI views from Rust via dlsym | Experimental (v0.0.1) | Not production |

None of these is a "SwiftUI for Rust" that's production-ready today. Tauri/tao is the closest to production, but it's windowing-only — you still build the UI toolkit on top.

---

## Decision framing for ticket #4 (prototype)

Ticket #4 asks you to build a Rust-only macOS shell (window + menu bar) and compare it to the same in Swift. The research above suggests what to look for in that comparison:

- Can you get a **status bar icon** (close-to-tray equivalent) from Rust without Swift? (objc2 + NSStatusItem — needs custom glue.)
- Can you register **global media keys** from Rust? (NSEvent global monitor / MPRemoteCommandCenter — custom glue.)
- Can you make a **floating player bar** over content? (floating NSWindow level — doable, manual layout.)
- What's the **lines-of-code and effort delta** vs SwiftUI/AppKit for the same shell?
- Does the result **feel native** (menu bar, window chrome, window controls, accessibility)?

If any of these prove painful in Rust, that's the evidence that Swift should own the UI while Rust owns the engine.

---

## References

- ferrokit: https://docs.rs/crate/ferrokit/latest — "Native macOS GUI framework for Rust: every view a real AppKit control"
- appkit-rs: https://crates.io/crates/appkit-rs — Safe Rust bindings for AppKit
- swiftui-native: https://docs.rs/crate/swiftui-native/latest — SwiftUI from pure Rust (v0.0.1, experimental)
- swift-runtime-sys: https://github.com/eugenehp/swift-runtime-sys — SwiftUI from Rust via Swift runtime (experimental)
- cacao: https://github.com/ryanmcgrath/cacao — Rust bindings for AppKit/UIKit (experimental)
- tao: https://github.com/tauri-apps/tao — cross-platform windowing (Tauri)
- muda: https://github.com/tauri-apps/muda — menus/accelerators for tao (macOS menu bar support is limited)
- "Building a Native macOS Menu Bar App in Rust" (Medium, egui + objc2): https://medium.com/@ekfqlwcjswl/building-a-native-macos-menu-bar-app-in-rust-0d55786db083 (member-only)
- Integrating Rust and SwiftUI (Mitchell Hashimoto-inspired): https://dfrojas.com/software/integrating-Rust-and-SwiftUI.html
