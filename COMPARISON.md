# Ticket #4 prototype: Rust-only macOS shell vs Swift shell

Parent map: hsforhermes/lokal-desktop#1 ("re-code Lokal as a Mac-native app").
Branch asset: `feature/ticket-04-rust-vs-swift-shell` on this repo (the Lokal Rust monorepo).

## Deliverable

Both shells do the same thing: open a native AppKit window with a menu bar (app menu with a "Quit" item) and a menu-bar status item, then run `NSApplication.run()`.

| | Rust shell | Swift shell |
|---|---|---|
| Path | `native/rust-shell/` | `native/swift-shell/` |
| Language | Rust (objc2 message sending) | Swift (AppKit, no SwiftUI) |
| LOC (source) | 64 (`src/main.rs`) + 17 (`Cargo.toml`) | 36 (`main.swift`) |
| Crates / frameworks | `objc2` 0.6.5, `objc2-app-kit` 0.3.2, `objc2-foundation` 0.3.2 | AppKit + Foundation (OS frameworks) |
| Build | `cargo build --release` | `swiftc main.swift -framework AppKit` |
| Runs on macOS | Verified (process alive under `app.run()`) | Verified |
| Swift in UI layer | None | N/A (it *is* Swift) |

## Look and feel nativeness

Identical. Both call the same AppKit APIs (`NSApplication`, `NSMenu`, `NSMenuItem`, `NSWindow`, `NSStatusBar`). The Rust shell reaches them through `objc2` message sending; the Swift shell calls them directly. Output is a native titled/closable/resizable window with a native menu bar and a native menu-bar status item. No visual or behavioral difference.

## Code complexity

**Swift is simpler** for this scope:
- Swift: top-level procedural code, 36 lines, one framework import, zero unsafe blocks, selectors and actions are type-checked by the compiler.
- Rust: 64 lines, `unsafe` blocks around every `alloc`/`init` call, explicit `MainThreadMarker` threading, manual `Retained` management, selectors as `Sel` values via `sel!`, and crate version alignment (objc2-app-kit 0.3.2 pulls objc2 0.6.5, so `objc2` itself must be 0.6 — not 0.5).

**Rust complexity is in the binding layer, not AppKit.** Once you know `objc2` conventions (`MainThreadMarker`, `alloc` + `init`, `msg_send` vs direct unsafe calls), it's mechanical. But there's no compiler help if you mismatch an init selector or forget `unsafe`.

## Capabilities that couldn't be done without Swift

**None.** Everything in this shell (window, menu bar, status item) is plain AppKit/Objective-C runtime, fully reachable from Rust via `objc2`. This matches the Q4 research (#2): nothing on Lokal's UI capability list genuinely requires Swift.

However — and this is the ceiling — **everything beyond this minimal shell requires hand-written `objc2` glue in Rust:**
- Menus with actions wired to Rust closures (selector trampolines).
- Window delegates (`NSWindowDelegate`), resize handling, sheets.
- Drag-and-drop (`NSDraggingDestination`), file pickers (`NSOpenPanel`).
- Global media keys (`MPRemoteCommandCenter` via `playwire` or raw Media Player).
- Notifications (`UNUserNotificationCenter` via `objc2-user-notifications`).
- Player bar overlay (`NSPanel` floating level, click-through).
- Background audio entitlement is a plist setting, not code.

Swift gets all of these with first-class SDK types, `@objc` target/action, delegates, and SwiftUI if desired. Rust gets them via raw message sending and delegate implementations you author yourself.

## Hard ceiling in Rust

**No language ceiling; an integration/polish ceiling.** Rust can host fully native macOS chrome because it *is* AppKit under the hood. The ceiling is that there is no single Rust crate that is a "native macOS UI framework" — you assemble native feel from `objc2-app-kit` + `winit`/`tao` + `tray-icon` + your own drawing layer, writing `NSWindowDelegate`/`NSApplicationDelegate`/`NSDraggingDestination` glue by hand. That's boilerplate, not a blocker, but it is real effort Swift doesn't ask for.

## Recommendation

**Rust-only UI is feasible: yes, with caveats.** For Lokal's re-implementation:

- **Rust engine** (playback, library, download, add-ons): yes — pure Rust is the right call; the engine has no UI dependency.
- **UI language**: **Swift (AppKit)** is the lower-effort, lower-risk choice for the macOS shell. It gives native menus, delegates, media keys, and overlays with first-class SDK support and zero binding-layer complexity. The `objc2` research shows Rust *can* do it, but the prototype shows Swift does it in ~half the lines with no `unsafe` and no crate juggling.

Suggested split: Rust engine + Swift UI shell, communicating over a thin IPC/FFI boundary (to be specified). Revisit Rust-only UI if the team wants a single-language codebase and is willing to pay the `objc2` glue cost per capability.

## How to run

Rust:
```
cd native/rust-shell
cargo build --release
./target/release/rust-shell   # quit via menu bar → rust-shell → Quit
```

Swift:
```
swiftc -o swift-shell native/swift-shell/main.swift -framework AppKit
./swift-shell
```

## Artifact

Code lives in this repo under `native/rust-shell/` and `native/swift-shell/`; linked from this ticket as the branch asset rather than pasted into the issue body.
