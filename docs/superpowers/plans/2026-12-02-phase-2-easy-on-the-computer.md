# Phase 2: Easy on the Computer, and the Icon Sings

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task (inline; the user asked for no subagents). Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** the light gets calmer by itself on battery or in Energy Saver, steps aside when something goes full screen, and the icon by the clock becomes the album cover with a ring that beats.

**Architecture:** a `power` module reports three facts (on battery, Energy Saver on, which displays have something full screen) behind the same interface pattern as `media` and `audio`. Pure functions in `core` turn those facts plus the settings into what each display's light and the icon should do. The app's one follow thread is woken when the facts change and brings the lights, what they are fed and the icon in line. Nothing polls.

**Tech Stack:** as phase 1 (Tauri 2, Rust core, TypeScript page), plus Windows power notifications, the shell's full-screen notification, and the `image` crate already in `core` for drawing the icon.

**Spec:** `docs/superpowers/specs/2026-12-02-desktop-music-light-design.md` (F5 on a PC, P1, P2, P3). **Roadmap:** `docs/superpowers/plans/2026-12-02-desktop-music-light-roadmap.md`, whose Global Constraints bind every task here.

## Global Constraints

From the roadmap, verbatim where they bear on this phase:

- A feature that is switched off has no window and does no work.
- When nothing has played for 10 seconds: no windows, no audio capture, no timers. The app wakes only when the system reports a song.
- Memory while playing stays under what Apple Music uses on the same machine, with 200 MB total as the working target. Measured at the end of every phase.
- All operating-system code lives in files named `windows.rs` (later `macos.rs`) behind an interface in the neighbouring `mod.rs`. No other file calls the OS directly.

From the roadmap's phase 2 description:

- Quality levels: full, calm (30 frames per second, no onset swell), hidden.
- The tray icon is redrawn from the cover and the beat at no more than 15 times a second, and only while a song plays.

## Decisions made here

1. **Calm is a three-way setting, not a yes/no:** Automatic (calm on battery or in Energy Saver), Always, Never. Always is a real wish on weak graphics, and it is the only way to see calm mode on this computer, which has no battery.
2. **Stepping aside is per display.** A full-screen game on one display hides the light there and nowhere else.
3. **The icon follows the display that carries the taskbar** (the primary one): full quality there means a beating ring, calm or full screen there means the cover with a still ring. Nothing played for 10 seconds means the app's own icon again.
4. **The beat is listened to when a light or a beating icon needs it**, and not otherwise.
5. **Three new switches**, all in the icon's menu: calm mode (three-way), step aside for full screen (on by default), cover as icon (on by default).

## Review Focus

Things the roadmap does not spell out that will bite a person:

1. **A machine with no battery, or one that cannot report it.** Counts as plugged in. Task 1.
2. **Full screen on one of two displays.** Only that display's light hides; the other keeps its light. Task 1.
3. **Our own windows are not "something full screen".** The light covers nearly the whole display and must never hide itself. Task 2.
4. **A cover that cannot be read, or no cover.** The icon shows a plain disc in the song's colours, never a blank. Task 4.
5. **Windows restarts the taskbar** (Explorer crash). The icon must come back as the cover, not stay missing. Task 4, by hand.

---

## Proof first (throwaway, in `spike/`)

- [ ] Tray icon redrawn 15 times a second for 30 seconds: processor time for the app and for Explorer, no growth in the app's drawing-object count, and (if the icon is visible, not in the overflow) no blank readings when its pixels are sampled.
- [ ] The shell's full-screen notification reaches a hidden window with no polling: open and close a borderless window that covers the display and see one notice each way.
- [ ] Record both in `docs/measurements.md`. If either fails, the task that depends on it changes (icon rate drops; full screen falls back to watching the foreground window).

## Task 1: The rules (pure)

**Files:** `core/src/power/mod.rs`, `core/src/settings.rs`, `core/tests/power.rs`, `core/tests/settings.rs`

**Produces:**
- `PowerFacts { on_battery: bool, energy_saver: bool, fullscreen: Vec<String> }` (display ids), `Default` = plugged in, nothing full screen
- `enum Quality { Full, Calm, Hidden }`; `quality(facts: &PowerFacts, settings: &Settings, display_id: &str) -> Quality`
- `showing(displays: &[Display], facts: &PowerFacts, settings: &Settings) -> Vec<Display>` (the displays whose quality is not `Hidden`; fed to `reconcile` in place of the full list)
- `is_calm(facts: &PowerFacts, settings: &Settings) -> bool`
- `enum IconMode { App, Still, Beating }`; `icon_mode(facts, settings, active: bool, playing: bool, primary: Option<&str>) -> IconMode`
- `trait PowerSource { fn facts(&self) -> PowerFacts; fn subscribe(&self, tx: Sender<PowerFacts>); }`
- `Settings` gains `calm: CalmMode { Auto, Always, Never }` (default `Auto`), `hide_for_fullscreen: bool` (default `true`), `icon_on: bool` (default `true`)

- [ ] Test: plugged in, nothing full screen gives `Full`; on battery gives `Calm`; Energy Saver gives `Calm`
- [ ] Test: `CalmMode::Always` gives `Calm` when plugged in; `CalmMode::Never` gives `Full` on battery
- [ ] Test: full screen on display A gives `Hidden` for A and not for B (Review Focus 2); with `hide_for_fullscreen` off it is not hidden
- [ ] Test: `Hidden` wins over `Calm`
- [ ] Test: `showing` drops only hidden displays, keeps order
- [ ] Test: icon is `App` when `icon_on` is off or not active; `Still` when active but paused, calm, or the primary display is hidden; `Beating` when playing at full quality
- [ ] Test: a settings file written by phase 1 (no new fields) loads with the new defaults
- [ ] Commit

## Task 2: The facts from Windows

**Files:** `core/src/power/windows.rs`, `core/examples/power.rs`

**Consumes:** `PowerSource`, `PowerFacts`

- [ ] `WindowsPowerSource`: reads the power status once, then is told of changes (power source, battery saver, Energy Saver, full screen) by the system. One thread with a hidden window; no polling. A failed registration is logged and that fact stays at its default (Review Focus 1)
- [ ] Full screen means: the window in front covers its whole display, and is not the desktop, not the taskbar, and not one of this app's own windows (Review Focus 3)
- [ ] `examples/power.rs` prints the facts whenever they change
- [ ] Check with the example: a borderless full-display window shows up within a second and goes away again; the light's own window does not count
- [ ] Commit

## Task 3: Calm and stepping aside in the app

**Files:** `src-tauri/src/main.rs`, `feed.rs`, `overlays/mod.rs`, `tray.rs`, `src/light/glow.ts`, `src/light/main.ts`, `src/lib/events.ts`, `src/light/glow.test.ts`

**Consumes:** everything from Tasks 1 and 2

- [ ] Page test: in calm, a beat changes neither depth nor brightness; loudness still does
- [ ] Page: calm draws at most 30 times a second and ignores beats; told by a `light:calm` event and by `light_state`
- [ ] App: power changes wake the follow thread (`Wake::Power`); lights open only on `showing` displays; in calm the beat is sent at most 30 times a second
- [ ] Tray: Light > Calm mode (Automatic / Always / Never) and Light > Step aside for full screen
- [ ] Check on screen with the test player: Always calm halves the drawing rate and removes the swell; a full-display window closes the light within 2 seconds and closing it brings the light back
- [ ] Commit

## Task 4: The icon sings

**Files:** `core/src/icon.rs`, `core/tests/icon.rs`, `src-tauri/src/icon.rs`, `tray.rs`, `feed.rs`

**Produces:**
- `ICON_SIZE: u32 = 32`, `RING_STEPS: u8 = 8`
- `IconArt::new(cover: Option<&[u8]>, palette: Palette) -> IconArt`; `IconArt::frame(&self, step: u8) -> Vec<u8>` (RGBA, `ICON_SIZE` squared)
- `IconBeat::new()`; `IconBeat::push(&mut self, frame: BeatFrame) -> Option<u8>`: a new ring step, at most 15 times a second, and only when the step changed

- [ ] Test: a frame is `32 * 32 * 4` bytes; the corners are see-through; the centre is the cover's colour; the ring is the palette's primary colour
- [ ] Test: the ring covers more pixels at the top step than at step 0; every step differs from the one before
- [ ] Test: no cover, or bytes that are not an image, gives a disc in the palette's colours (Review Focus 4)
- [ ] Test: `IconBeat` gives at most one step per four frames; a beat jumps to the top step; with no further beats it is back at the resting step within 250 ms; an unchanged step gives `None`
- [ ] App: the icon is set from `IconMode`: `App` restores the app's icon, `Still` shows the cover with a resting ring, `Beating` follows the beat; the tooltip is the title and artist while a song is followed
- [ ] Tray: a "Cover as icon" switch
- [ ] Check with the test player: icon mode changes are logged and the icon's pixels change with the beat when it is visible
- [ ] By hand (user): restart Explorer and see the icon come back (Review Focus 5)
- [ ] Commit

## Task 5: Measure

- [ ] Playing at full, playing in calm, and idle, with `tools/measure.ps1`: memory, processor, graphics card. Record in `docs/measurements.md`
- [ ] Build the installer. Do not install over a copy the user may be running; leave the installer in `installer/`
- [ ] Commit

**Phase 2 is done when:** all tests pass; calm is visibly calmer and measurably cheaper; a full-display window shows no light; memory is still under budget; and by hand: Energy Saver calms the light within 2 seconds, and a full-screen game shows no light and loses no frames to the app.
