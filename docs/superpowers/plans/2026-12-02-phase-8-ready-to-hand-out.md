# Phase 8: Ready to Hand Out

> **For agentic workers:** executed inline, task by task, with tests first. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** someone who has never seen the app installs it, is told in one screen what it does, can have it start with Windows, can find the browser extension, and can uninstall it without leaving anything behind.

**Architecture:** starting with Windows is one value in the user's own `Run` key (no admin rights), read and written by `core/src/startup/windows.rs`. The welcome is one small window opened by `src-tauri/src/welcome.rs` the first time the app starts; a setting remembers it was shown. The browser extension ships inside the installer as a folder beside the app. An NSIS hook removes the app's registry entries when it is uninstalled.

**Spec:** `docs/superpowers/specs/2026-12-02-desktop-music-light-design.md`. Roadmap: phase 8.

## Decisions made here

1. **No signing.** A signed installer needs a code-signing certificate in the user's name, which only they can buy. The installer is unsigned, so Windows SmartScreen will warn on a clean machine. The roadmap's "done when" (no security warning) cannot be met until the certificate exists.
2. **No automatic updates.** The updater needs somewhere public to put each release and a signing key for updates. Publishing is the user's call. The spec also says the app only goes online when a song changes; an update check would be a second reason, so it needs the user's yes.
3. **The welcome counts as seen the moment it opens**, so a crash or a forced close never brings it back to nag.
4. **The extension is offered as "load unpacked"** from the folder the installer puts beside the app. Listing it in the Chrome Web Store and Edge Add-ons is publishing, so it waits for the user.
5. **Uninstalling removes the start-up entry and the extension's host entries**, but not during an update (the updater uninstalls the old version first, and that would switch starting with Windows off).

## Task 1: Start with Windows

- [x] `startup::run_command(exe)`, `startup::is_ours(value, exe)` with tests; `startup::windows::{enabled, set}` with a real registry test (ignored by default, run with `--include-ignored`)
- [x] Tray item "Start with Windows", read from the registry each time the menu is built

## Task 2: First-run welcome

- [x] `Settings::welcomed` (default false; settings from older versions read as false), with a test
- [x] `src-tauri/src/welcome.rs`, `src/welcome/*`, capability, page entry; commands `welcome_state`, `welcome_startup`, `welcome_extension`, `welcome_close`
- [x] Checked through the debugging port: shows on first start without taking focus (test hook), fits in one screen, finds the extension folder, "Got it" closes it and its web view, second start shows nothing

## Task 3: The installer

- [x] The `extension/` folder bundled as a resource; `companion.exe` already ships
- [x] `src-tauri/windows/hooks.nsh`: after uninstall (not on update), delete the `Run` value and the Chrome and Edge host keys. Checked by compiling the hook into a small NSIS program and running it against planted test entries
- [x] Measure the release build; record; installer into `installer/`
