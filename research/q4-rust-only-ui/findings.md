# Q4 Research: Can Lokal's engine + UI be built entirely in Rust on macOS?

**Ticket:** hsforhermes/lokal-desktop#2
**Map ticket:** hsforhermes/lokal-desktop#1
**Scope:** Facts only — yes/no with caveats, crate list, Swift-required set. No decision, no prototype code committed here.

## Bottom line up front

**Yes — the whole Lokal re-implementation can be built in Rust alone on macOS with no Swift in the UI layer, with caveats.** Every capability Lokal's UI needs is reachable from Rust through existing crates (primarily `objc2`/`objc2-app-kit`, `winit`/`tao`, `tray-icon`, `playwire`, `avfaudio`, `rfd`, `objc2-user-notifications`). None of them *genuinely require* Swift as a language; they all wrap AppKit/Objective-C APIs that are fully callable from Rust via `objc2` message sending.

The ceiling is **not** language capability — it is **ecosystem maturity and polish**. A Rust crate *can* host a full native macOS menu bar and window chrome via `objc2-app-kit` (`NSMenu`, `NSApplication`, `NSWindow`), and `tray-icon` handles the menu bar icon. What is not available as a single "drop-in native-feeling framework" today is a batteries-included, production-hardened macOS UI toolkit that gives you native window chrome, menu bar, player bar overlay, global media keys, drag-and-drop, and background audio out of the box. You assemble it from crates, and you will write some raw `objc2` / `NSWindowDelegate` / `NSApplicationDelegate` glue. That is the unavoidable ceiling: **no Swift required, but no fully integrated native macOS UI framework exists in Rust yet.**

---

## 1. macOS native capabilities Lokal's UI needs

| Capability | Why Lokal needs it |
|---|---|
| Windows (main library/player window, overlays) | Core app shell |
| Menus (app menu bar + window/context menus) | macOS conventions, File/Edit/View/Playback/Help |
| Player bar overlay (floating, click-through, always-on-top) | Lyrics/player controls over other apps |
| Global media keys (play/pause, next, prev) | Media keys / Control Center / Lock screen |
| Menu bar icon (status item) | Menu bar app presence, quick access |
| File picker (open library folder, add files) | `NSOpenPanel` / `NSSavePanel` |
| Drag-and-drop (files into library) | `NSDraggingSource` / `NSDraggingDestination` |
| Notifications (new download, playback alerts) | `UNUserNotificationCenter` |
| Background audio while minimized | `AVAudioSession` category + background entitlement |

---

## 2. Reachable from Rust without Swift, and through which crates

### Windows / event loop / window chrome
- **`winit`** / **`tao`** — cross-platform window creation + event loop on macOS via AppKit. `WindowExtMacOS` exposes the raw `NSWindow` pointer so you can drop down to `objc2-app-kit` for anything `winit`/`tao` doesn't cover.
  - https://docs.rs/winit — https://docs.rs/tao
- **`objc2-app-kit`** — safe Rust bindings to the full AppKit framework: `NSWindow`, `NSView`, `NSApplication`, `NSMenu`, `NSMenuItem`, `NSPanel`, `NSOpenPanel`, `NSSavePanel`, etc. Feature-gated; you enable what you use.
  - https://docs.rs/objc2-app-kit — https://crates.io/crates/objc2-app-kit
- **`cocoa`** — older, lower-level AppKit/CoreFoundation bindings; largely superseded by `objc2` but still present in the ecosystem.
  - https://crates.io/crates/cocoa

`winit` deliberately does **not** expose macOS menu-bar manipulation (winit#1855, open since 2021: "Setting and accessing the menu bar is currently impossible with Winit's current API"). So menus must come from `objc2-app-kit` (`NSApplication::setMainMenu`) or a higher-level crate — not from `winit` itself.

### Menus (app menu bar + window/context menus)
- **`objc2-app-kit`** — `NSMenu`, `NSMenuItem`, `NSApplication::setMainMenu`. Full native menu bar is reachable from pure Rust.
  - https://docs.rs/objc2-app-kit/latest/objc2_app_kit/struct.NSMenu.html
- **`muda`** (menu abstraction used by `tray-icon` / Tauri) — cross-platform menu building; macOS backend maps to native menus.
  - https://docs.rs/muda — https://github.com/tauri-apps/muda (used by `tray-icon` examples)

### Player bar overlay (floating, click-through, always-on-top)
- **`objc2-app-kit`** — `NSPanel` (`NSFloatingWindowLevel`, `NSWindow` `setLevel:`/`setIgnoresMouseEvents:`/`setAcceptsMouseMovedEvents:`) gives you a borderless, click-through, always-on-top overlay. Reachable from pure Rust.
  - https://docs.rs/objc2-app-kit/latest/objc2_app_kit/struct.NSPanel.html
- **Caveat:** no Rust crate packages this as a ready-made "player bar overlay" widget. You build it from `NSPanel` + your own drawing. If you want a retained-mode vector UI inside that panel, pair it with `iced`/`egui`/`slint` rendering into an `NSView`.

### Global media keys
- **`playwire`** — cross-platform OS media controls + now-playing metadata. macOS backend uses `MPNowPlayingInfoCenter` / `MPRemoteCommandCenter` (Media Player framework). Receives play/pause/next/prev/seek from media keys, Control Center, Lock screen, Bluetooth headsets. Requires a running `NSApplication` on macOS (which `winit`/`tao`/`objc2-app-kit` provide).
  - https://docs.rs/playwire — https://crates.io/crates/playwire (2.1.0, MIT/Apache-2.0)
- Alternatives / prior art: `souvlaki` (unmaintained), `rightkit-automation::media_keys`, `global-hotkey`, `keytap`, `enigo`/`openloaf-rdev` (low-level event taps).
  - https://github.com/Sinono3/souvlaki — https://crates.io/crates/global-hotkey

### Menu bar icon (status item)
- **`tray-icon`** — cross-platform system tray / menu bar icon. macOS backend = `NSStatusItem`. Works with `winit`/`tao` event loop (create on main thread after `StartCause::Init`); context menu via `muda`.
  - https://docs.rs/tray-icon — https://crates.io/crates/tray-icon (0.28.0)
- **`mranv/tray`** — macOS-focused tray menu example/crate.
  - https://github.com/mranv/tray

### File picker
- **`objc2-app-kit`** — `NSOpenPanel` / `NSSavePanel`, fully bound, feature-gated (`NSOpenPanel`, `NSSavePanel`, `NSPanel`, `NSResponder` features). Reachable from pure Rust.
  - https://docs.rs/objc2-app-kit/latest/objc2_app_kit/struct.NSOpenPanel.html
- **`rfd`** (remote file dialogs) — cross-platform file dialogs; macOS backend uses `NSOpenPanel`/`NSSavePanel` via `objc2`. Higher-level than raw `objc2-app-kit`.
  - https://crates.io/crates/rfd — https://github.com/PolyMeilex/rfd
- **`native-dialog`** — another cross-platform dialog crate with macOS `NSOpenPanel` backend.
  - https://crates.io/crates/native-dialog

### Drag-and-drop (files into library)
- **`objc2-app-kit`** — `NSDraggingSource` / `NSDraggingDestination` protocols + `NSWindow` `registerForDraggedTypes:`. Reachable from pure Rust via `objc2` protocol objects, but you must implement the delegate/data-source machinery yourself (no high-level "drop files here" widget in a Rust GUI crate today).
  - https://developer.apple.com/documentation/appkit/nsdraftingdestination — `objc2-app-kit` generated bindings cover `NSDraggingInfo` etc.
- No dedicated Rust DND crate for macOS found; this is one of the spots where you write raw `objc2` glue.

### Notifications
- **`objc2-user-notifications`** — bindings to `UNUserNotificationCenter` (UserNotifications framework), 100% documented.
  - https://crates.io/crates/objc2-user-notifications — https://docs.rs/objc2-user-notifications (0.3.2)
- **`mac-usernotifications`** / **`usernotifications-rs`** / **`user-notify`** — alternative wrappers around `UNUserNotificationCenter`; `user-notify` is cross-platform (macOS/Linux/Windows).
  - https://crates.io/crates/mac-usernotifications — https://crates.io/crates/usernotifications-rs — https://github.com/Simon-Laux/user-notify

### Background audio while minimized
- **`avfaudio`** — complete Rust bindings to AVFAudio (`AVAudioSession` category `.Playback`, `AVAudioEngine`, `AVAudioPlayerNode`). Set the session category to `Playback` with appropriate options and enable the `audio` background mode entitlement in the `.app` `Info.plist` (`UIBackgroundModes` / `audio`). All reachable from pure Rust; the entitlement is a plist/build setting, not Swift code.
  - https://docs.rs/avfaudio (0.0.6, GPL-3.0)
- **`avaudio`** — alternative safe Rust bindings to AVFoundation audio (macOS 12+).
  - https://crates.io/crates/avaudio

### Audio engine / playback (engine side, not UI)
Not strictly part of the UI question, but Lokal's engine needs audio: `rodio`/`cpal` for cross-platform output, or `avfaudio`/`avaudio` for macOS-native `AVAudioEngine`. Out of scope for this ticket's UI question but worth noting the engine can be pure Rust too.

---

## 3. What genuinely requires Swift / SwiftUI / AppKit (or an ObjC++ shim), and why

**Nothing on Lokal's capability list genuinely requires Swift as a language.** Every macOS framework Lokal's UI touches (AppKit, UserNotifications, Media Player, AVFoundation/AVFAudio) is an Objective-C runtime API, fully callable from Rust via `objc2` message sending with no Swift bridging needed.

The closest things to "Swift required" are:

1. **SwiftUI-specific features** — If Lokal wanted SwiftUI-only UI capabilities (e.g. SwiftUI-exclusive view modifiers, `@Environment`, SwiftUI-specific accessibility), those require Swift because SwiftUI has no stable Objective-C/C ABI. But Lokal does not need SwiftUI; AppKit covers everything.
2. **`winit` menu bar** — `winit`/`tao` will not set the macOS app menu bar (winit#1855, open). Not "requires Swift" — requires `objc2-app-kit` (`NSApplication::setMainMenu`) instead of `winit`.
3. **Background audio entitlement** — not code at all; it's an `Info.plist` key (`UIBackgroundModes`/`audio` for audio backgrounding; `NSBackgroundModes` on macOS it's `NSAppTransportSecurity`-adjacent but really just `LSUIBackgroundMode`/plist). Configured at build time, language-agnostic.

**Bottom line:** there is no capability in Lokal's list that *must* be written in Swift. The "Swift or shim" path is optional, chosen for convenience (e.g. `swift-rs` interop if you want to embed SwiftUI views), not forced by the platform.

---

## 4. Can a Rust crate host a full native macOS menu bar and window chrome that feels native? Ceiling?

**Yes, technically; no, not as a single integrated framework.**

- **Menu bar:** `objc2-app-kit` gives you `NSMenu`/`NSMenuItem`/`NSApplication::setMainMenu` — this *is* the native macOS menu bar, so it looks and behaves natively because it *is* AppKit. `tray-icon` + `muda` gives you the status-item menu bar icon with a native context menu. The ceiling here is low: it works, it's native, you just wire actions to Rust closures via `objc2` selectors yourself.
- **Window chrome:** `NSWindow`/`NSPanel` via `objc2-app-kit` gives you full native window chrome (titlebar, traffic-light buttons, resizing, fullscreen, tabs, vibrancy/blur via `NSVisualEffectView`). `winit`/`tao` give you a native `NSWindow` window but with cross-platform-least-common-denominator chrome; for fully native chrome you drop to `objc2-app-kit`.
- **The ceiling:** There is no Rust crate that is a "macOS native UI framework" in the sense of AppKit/SwiftUI but authored in Rust. You assemble the native feel from `objc2-app-kit` + `winit`/`tao` + `tray-icon` + `muda` + your own drawing layer (`iced`/`egui`/`slint`/CoreGraphics). Polished details (proper window delegation, resize handling, sheet presentation, HIG-conformant menus, accessibility, touch-bar, keyboard focus rings, dark-mode automatic switching) require writing `NSWindowDelegate`/`NSApplicationDelegate` implementations in `objc2`. This is boilerplate, not a blocker.

**Production precedent:** Eavesdrop (crockalet/eavesdrop) — "Rust core, native Swift UI, no Electron" — chose Swift for its macOS overlay because they wanted a click-through always-on-top panel, *not* because Rust couldn't do it. Their macOS shell is Swift AppKit + SwiftUI over a Rust core via UniFFI. This is the strongest signal that today teams reach for Swift for the macOS UI shell out of convenience/tooling maturity, not because Rust is incapable.

So: **no unavoidable language ceiling; the ceiling is integration/polish effort.**

---

## 5. Crates that already solve "Rust app with native macOS UI" in production, with links

| Crate | What it solves | macOS native? | Production-grade? | Link |
|---|---|---|---|---|
| `objc2` + `objc2-app-kit` | Full AppKit / Foundation / UserNotifications / AVKit bindings from Rust | Yes (direct AppKit) | Yes — used by wry, tauri, rfd, native-dialog | https://crates.io/crates/objc2 — https://crates.io/crates/objc2-app-kit |
| `winit` / `tao` | Window + event loop; raw `NSWindow` handle exposed | Yes (AppKit backend) | Yes — Tauri 2 uses `tao` | https://crates.io/crates/winit — https://crates.io/crates/tao |
| `tray-icon` + `muda` | Menu bar status icon + context menu | Yes (`NSStatusItem`) | Yes — used by Tauri | https://crates.io/crates/tray-icon |
| `rfd` | Cross-platform file dialogs (`NSOpenPanel`/`NSSavePanel` on macOS) | Yes | Yes — widely used | https://crates.io/crates/rfd |
| `native-dialog` | Cross-platform native dialogs (macOS `NSOpenPanel` backend) | Yes | Moderate | https://crates.io/crates/native-dialog |
| `playwire` | Global media keys + now-playing (macOS `MPNowPlayingInfoCenter`/`MPRemoteCommandCenter`) | Yes (Media Player) | Yes (2.1.0, MIT/Apache) | https://docs.rs/playwire |
| `avfaudio` | macOS audio session/engine (`AVAudioSession`, `AVAudioEngine`) | Yes (AVFoundation) | Yes (0.0.6, GPL-3.0) | https://docs.rs/avfaudio |
| `avaudio` | AVFoundation audio bindings (macOS 12+) | Yes | Moderate | https://crates.io/crates/avaudio |
| `objc2-user-notifications` | `UNUserNotificationCenter` bindings | Yes | Yes (100% documented) | https://crates.io/crates/objc2-user-notifications |
| `user-notify` | Cross-platform notifications (macOS `UNUserNotificationCenter`) | Yes | Moderate | https://github.com/Simon-Laux/user-notify |
| `global-hotkey` | Cross-platform global hotkeys | Yes (macOS via event tap) | Moderate | https://crates.io/crates/global-hotkey |
| `keytap` / `enigo` / `openloaf-rdev` | Low-level global input observation | Yes | Moderate | https://docs.rs/keytap |

**GUI-layer candidates** (drawing inside a native `NSView` window; do *not* themselves provide native macOS chrome/menus):
- **`iced`** — cross-platform retained-mode GUI; macOS backend via `winit`. Not native macOS chrome; looks cross-platform.
  - https://github.com/iced-rs/iced
- **`egui`** — immediate-mode GUI; macOS backend via `winit`/`tao` + `egui_winit`. Not native chrome.
  - https://github.com/emilk/egui
- **`slint`** — declarative UI; used by `slix-player` (music player) on macOS. Not native macOS chrome.
  - https://github.com/cetra3/slix-player
- **`cacao`** — Rust bindings for AppKit/UIKit (experimental, unmaintained since ~2021). Historical reference only.
  - https://github.com/ryanmcgrath/cacao
- **`swift-rs`** — embed Swift code in Rust / call Rust from Swift (interop shim). Optional if you want a mixed SwiftUI+Rust shell.
  - https://crates.io/crates/swift-rs

---

## Answer: yes / no with caveats

**Yes.** Lokal's engine + UI can be built entirely in Rust on macOS with no Swift needed for the UI. Every capability Lokal's UI needs (windows, menus, player bar overlay, global media keys, menu bar icon, file picker, drag-and-drop, notifications, background audio) is reachable from Rust without Swift, through the crates above — primarily `objc2`/`objc2-app-kit` (AppKit), `winit`/`tao` (window/event loop), `tray-icon`/`muda` (menu bar icon), `playwire` (media keys), `avfaudio` (background audio), `rfd`/`native-dialog` (file picker), `objc2-user-notifications` (notifications), and `objc2-app-kit` `NSWindowDelegate`/`NSDraggingDestination` (drag-and-drop, overlay).

**Caveats:**
1. **No single integrated native macOS UI framework exists in Rust.** You assemble native chrome/menus/overlay from `objc2-app-kit` + `winit`/`tao` + `tray-icon` + your own drawing layer; expect to write `objc2` delegate glue (`NSWindowDelegate`, `NSApplicationDelegate`, `NSDraggingDestination`).
2. **`winit`/`tao` do not expose the macOS menu bar** (winit#1855, open since 2021); menus require `objc2-app-kit` `NSApplication::setMainMenu`.
3. **No ready-made "player bar overlay" widget** — build from `NSPanel` + `setLevel:`/`setIgnoresMouseEvents:`.
4. **Drag-and-drop** has no high-level Rust widget; raw `objc2` delegate implementation needed.
5. **Polished native feel** (dark-mode auto-switch, proper resize/sheets/accessibility/touch bar) is hand-written `objc2` glue, not framework-provided.
6. **Background audio** requires an `Info.plist` entitlement (build setting), not Swift code.

**Swift-required set:** empty. Nothing in Lokal's capability list genuinely requires Swift/SwiftUI/AppKit-as-Swift. A Swift/ObjC++ shim is optional (e.g. `swift-rs` if you prefer SwiftUI for the overlay shell), not forced by the platform.

---

## Sources

- Ticket #2: https://github.com/hsforhermes/lokal-desktop/issues/2
- Map ticket #1: https://github.com/hsforhermes/lokal-desktop/issues/1
- `objc2` / `objc2-app-kit`: https://crates.io/crates/objc2 — https://crates.io/crates/objc2-app-kit — https://docs.rs/objc2-app-kit/latest/objc2_app_kit/struct.NSMenu.html — https://docs.rs/objc2-app-kit/latest/objc2_app_kit/struct.NSOpenPanel.html
- `winit` / `tao`: https://crates.io/crates/winit — https://crates.io/crates/tao — https://docs.rs/tao/latest/x86_64-apple-darwin/tao/platform/macos/trait.WindowExtMacOS.html
- winit menu bar limitation: https://github.com/rust-windowing/winit/issues/1855
- `tray-icon` / `muda`: https://crates.io/crates/tray-icon — https://docs.rs/tray-icon/latest/tray_icon/ — https://github.com/mranv/tray
- `playwire`: https://docs.rs/playwire — https://crates.io/crates/playwire
- `avfaudio`: https://docs.rs/avfaudio — https://crates.io/crates/avaudio
- `rfd` / `native-dialog`: https://crates.io/crates/rfd — https://github.com/PolyMeilex/rfd — https://crates.io/crates/native-dialog
- `objc2-user-notifications` / `user-notify`: https://crates.io/crates/objc2-user-notifications — https://github.com/Simon-Laux/user-notify
- `global-hotkey`: https://crates.io/crates/global-hotkey
- `iced` / `egui` / `slint`: https://github.com/iced-rs/iced — https://github.com/emilk/egui — https://github.com/cetra3/slix-player
- `cacao`: https://github.com/ryanmcgrath/cacao
- `swift-rs`: https://crates.io/crates/swift-rs
- Eavesdrop (Rust core + Swift UI overlay precedent): https://github.com/crockalet/eavesdrop
