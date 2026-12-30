# Phase 9: Mac Version

> **For agentic workers:** to be executed on a Mac, task by task, with tests first. Steps use checkbox (`- [ ]`) syntax for tracking. The tasks below have since been carried out on a Mac (2026-12-30); what was built, and what is not there, is in `docs/mac.md`. The boxes are left as they were.

**Goal:** the same app on macOS, with the Dock icon as the album cover circled by a ring that beats along, the light, lyrics, player and wallpaper, and Low Power Mode respected.

**Architecture:** every operating-system piece sits in a `windows.rs` behind a neutral name in the neighbouring `mod.rs`. The Mac version adds a `macos.rs` beside each one, exporting the same names. The pages, the core rules and their 300-odd tests are shared unchanged.

**Spec:** `docs/superpowers/specs/2026-12-02-desktop-music-light-design.md` (F5, P2, P5). Roadmap: phase 9.

**Needs:** a Mac with the newest macOS to build and test on, and an Apple Developer membership to sign and notarize. None of this can be done or checked from the Windows computer this was built on.

## Done here (on Windows)

- [x] The app crate names only neutral pieces: `audio::SystemAudioTap`, `media::{SystemMediaSource, SystemMediaControl}`, `power::SystemPowerSource`, `open::{open, show_folder}`, `startup::{enabled, set}`, `companion::{Listener, Door, Pipe, register, unregister, MAIN}`. A Mac build fails to compile exactly where a `macos.rs` is still missing, and nowhere else.
- [x] The window code (`src-tauri/src/overlays/mod.rs`) already falls back to plain Tauri calls off Windows: shown normally, no glass, focus for typing.
- [ ] Not checked: compiling for a Mac target. The Mac standard library is not installed on this computer, and the Mac pieces of Tauri cannot be built without a Mac.

## Proof first (on the Mac, before any task)

- [ ] **(a) Reading what plays.** On the newest macOS, read the title, artist, album, length, position and cover from Spotify and from Apple Music, and be told when they change. Apple is reported to have closed the private "Now Playing" interface (MediaRemote) to other apps in macOS 15.4. Try it first. If it is closed, use each app's own scripting interface (AppleScript: `Music` and `Spotify` both answer "current track"). That needs the user's one-time Automation permission, and it means polling every second or two while music plays (never while nothing plays). Record what worked in `docs/measurements.md`.
- [ ] **(b) Hearing the beat.** Capture the system's sound output without playing anything, using Core Audio process taps (macOS 14.2 and later). They need the user's permission for system audio recording. If taps are refused, the light runs from the song's position alone (calm mode), as it already does when the sound cannot be heard.
- [ ] **(c) A window behind the desktop icons:** a window at the desktop's level (`kCGDesktopWindowLevel`) showing a flat test colour.

## Task 1: Media (`core/src/media/macos.rs`)

- [ ] `MacMediaSource` (exported as `SystemMediaSource`): `MediaSource` with `subscribe` and `sessions`, as proven in (a); `SourceApp` from the bundle id (`com.apple.Music`, `com.spotify.client`)
- [ ] `MacMediaControl` (exported as `SystemMediaControl`): play, pause, next, previous, seek, through the same route
- [ ] The shared tests in `core/tests/media*.rs` pass unchanged

## Task 2: Sound and power (`core/src/audio/macos.rs`, `core/src/power/macos.rs`)

- [ ] `MacAudioTap` (exported as `SystemAudioTap`) as proven in (b); it starts only while the light is showing, as on Windows
- [ ] `MacPowerSource` (exported as `SystemPowerSource`): on battery (IOKit power sources), Low Power Mode (`NSProcessInfo.isLowPowerModeEnabled` and its change notice), and full screen (the front app's window covers a display)

## Task 3: Windows on screen (`src-tauri/src/overlays/macos.rs`)

- [ ] Light and lyrics: above everything, click-through, on every Space, beside full-screen apps (`canJoinAllSpaces`, `fullScreenAuxiliary`), never activating the app
- [ ] Player glass: the system's blur (`NSVisualEffectView`)
- [ ] Wallpaper: at the desktop's level, as proven in (c)

## Task 4: The Dock icon (`src-tauri/src/icon.rs` becomes `icon/mod.rs` with a new `icon/macos.rs`)

- [ ] The cover as the Dock icon (`NSApplication.applicationIconImage`), circled by a ring drawn at the beat. The ring is redrawn at most a few times a second (it is an icon, not an animation). The plain icon returns ten seconds after the music stops. The menu bar item takes the place of the Windows tray.

## Task 5: The rest

- [ ] `open/macos.rs`: links through `NSWorkspace` (or `/usr/bin/open`), and `show_folder` reveals the folder in Finder
- [ ] `startup/macos.rs`: `SMAppService.mainApp` (macOS 13 and later), shown under Login Items
- [ ] `companion/macos.rs`: the host program talks to the app over a Unix socket in the user's own folder, owner-only, checking the other end's user and program (`getpeereid` and the peer's process id), as the Windows pipe does. The host manifest goes in `~/Library/Application Support/Google/Chrome/NativeMessagingHosts/` and the Edge equivalent
- [ ] Settings already live in the system's per-user configuration folder through Tauri

## Task 6: Hand it out

- [ ] Sign with a Developer ID certificate, notarize, and ship as a `.dmg`
- [ ] Measure as on Windows: memory while playing (target under 200 MB, and under Apple Music on the same Mac), nothing at all ten seconds after the music stops
- [ ] Welcome text: "the icon in the Dock" in place of "the corner of the taskbar"

## Review Focus

1. **Permission refused.** Automation, or system audio recording, said no: the app keeps working with what it has (song without beat, or nothing) and says so once in the menu, never in a pop-up loop.
2. **Spaces and full screen.** A full-screen app on another Space: the light must not follow the user there, and must come back when they return.
3. **Two displays with different scaling** (Retina beside a plain monitor): each light fits its own display.
4. **Apple Music not running.** Asking it by script must never launch it. Check that it is running before asking.
5. **Sleep and wake.** Taps and notices come back after the Mac wakes.
