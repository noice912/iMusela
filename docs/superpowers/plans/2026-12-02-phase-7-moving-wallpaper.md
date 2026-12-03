# Phase 7: Moving Wallpaper

> **For agentic workers:** executed inline, task by task, with tests first. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** while a song plays, a slow, soft, drifting version of its cover fills the desktop behind the icons, dimmed. It fades out when the song pauses and is gone ten seconds after the music stops. The user's own wallpaper is never changed on disk.

**Architecture:** one window per display, made like the app's other windows, then moved into the desktop's own layers, between the icons and the wallpaper. The core decides which displays get one and makes the soft cover (the cover shrunk to 24×24 and blurred once per song). The page stretches that picture over the display and drifts it.

**Spec:** `docs/superpowers/specs/2026-12-02-desktop-music-light-design.md` (F3, call 6). Roadmap: phase 7.

## Decisions made here

1. **Only the third source is built: the drifting cover.** Apple's moving artwork needs a paid developer key, which the user does not have. Mirroring the YouTube Music video is the roadmap's open decision, still the user's to make. The drifting cover gives every song a wallpaper, as call 6 in the spec asks.
2. **The drift moves four times a second, not sixty.** It covers a few pixels a second; measured, smooth motion cost a third of one core and stepped motion costs nothing measurable.
3. **Off by default** until it has been seen on screen (see the proof below).

## Proof first

- [x] (a) A window behind the desktop icons on this build (Windows 11, build 26200): see `docs/measurements.md`, phase 7. **Not shown on this computer**: another wallpaper program owns the desktop's layers here.
- [x] (b) Apple's moving artwork: not tried. There is no developer key.

## Task 1: Where and what (pure)

- [x] `wallpaper::wallpaper_displays(showing, settings, has_cover, active)` and `wallpaper::soft_cover(bytes)`, with tests; `Settings::wallpaper_on`

## Task 2: The window and the page

- [x] `src-tauri/src/wallpaper.rs` (soft cover once per song, `wallpaper:state`), `src/wallpaper/*`, the `WALLPAPER` window kind placed behind the icons, the tray switch "Moving wallpaper"
- [x] Measure; record; installer into `installer/`
