# Phase 4: The Desktop Player

> **For agentic workers:** executed inline in one session (the user asked for no subagents). Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** a glass player on the desktop: play, pause, next, previous and a seek line for whatever is playing, the artist's albums as a cover flow, a chooser for where to listen, and a switch for every feature.

**Architecture:** one more window, and the first that takes clicks. The buttons go through Windows' own media controls, so they work for any source without signing in. The artist's albums come from Apple's free public catalogue, asked once per artist. The window rests as a small handle above the taskbar, grows to a bar when the mouse comes to it and to a card with the cover flow on request, and shrinks back when the mouse has been away for a few seconds.

**Tech Stack:** as before. No new dependencies.

**Spec:** `docs/superpowers/specs/2026-12-02-desktop-music-light-design.md` (F2, F7, S2), roadmap phase 4.

## Global Constraints

- The app never plays audio itself; the buttons ask the user's own player.
- A feature that is switched off has no window and does no work.
- When nothing has played for 10 seconds: no windows, no audio capture, no timers. This includes the player.
- Network requests happen when the song (here: the artist) changes, never on a loop.
- Nothing from a streaming service is saved beyond a cache for the current song. Album covers are kept in memory only.
- Memory while playing stays under 200 MB. Measured at the end of the phase.
- The player never covers the taskbar and never takes focus from the app in front.

## Decisions made here

1. **One window, three sizes.** A *handle* (a slim glass tab above the taskbar), a *bar* (transport, cover, title, seek line) and a *card* (the bar with the cover flow or the settings above it). The mouse coming to the handle opens the bar; the mouse being away for four seconds brings back the handle. One window rather than a bar plus floating covers, because a see-through window swallows clicks even where it shows nothing, and because each extra window costs about 28 MB.
2. **Real glass where Windows gives it** (see the proof in `docs/measurements.md`): the blur-behind call with Windows 11's rounded corners, falling back to see-through paint when the call fails, and in calm mode.
3. **The cover flow shows; it does not play.** Clicking a cover brings it to the middle. Playing an album from it needs the service's own search, which is phase 5.
4. **No song list yet.** The list of songs beside the cover flow in the recording needs the service's queue, which Windows does not expose. It comes with phases 5 and 6.
5. **Only the artist's name is sent to Apple's catalogue**, with a plain app name as the sender.
6. **Buttons are always shown.** A player that does not support a button (a browser tab without "previous", say) ignores the press.
7. **The player follows the lyrics' screen** (the chosen one, else the main one) and steps aside for full screen like the rest.

## Review Focus

1. A press on a button while the followed player has just closed: nothing happens, nothing crashes.
2. An artist with no albums in the catalogue, or no internet: the card shows the current cover alone.
3. Two artists with similar names: only albums whose artist matches are shown.
4. The same album in several editions: shown once.
5. Seeking on a song whose length is unknown: the seek line is not shown.

## Proof first

Done: the glass look. Recorded in `docs/measurements.md`.

## Task 1: Buttons through Windows' media controls

**Files:** `core/src/media/mod.rs`, `core/src/media/windows.rs`, `core/examples/test_player.rs`, `core/examples/control.rs`

**Produces:** `media::Command { Play, Pause, Toggle, Next, Previous, Seek(u64) }`; `trait MediaControl { fn send(&self, session_id: &str, command: Command) -> Result<(), String>; }`; `WindowsMediaControl`

- [x] The stand-in player answers the system's buttons: play, pause, next (another title), previous (back to the start), and a jump
- [x] `WindowsMediaControl::send` finds the session by id and asks it; an unknown id is an error, not a crash
- [x] Example `control <session> <command>`; check each command against the stand-in player (never the user's own player)
- [x] Commit

## Task 2: The artist's albums (pure, then the network)

**Files:** `core/src/catalog/mod.rs`, `core/src/catalog/itunes.rs`, `core/tests/catalog.rs`, `core/examples/albums.rs`

**Produces:** `catalog::Album { title: String, year: Option<u16>, cover_url: String }`; `catalog::albums_from_json(body: &str, artist: &str) -> Vec<Album>`; `catalog::arrange(albums: Vec<Album>, current_album: &str, most: usize) -> Vec<Album>`; `catalog::plain(text: &str) -> String`; `catalog::bigger_cover(url: &str, pixels: u32) -> String`; `trait Catalog { fn albums(&self, artist: &str) -> Result<Vec<Album>, String>; fn cover(&self, url: &str) -> Result<Vec<u8>, String>; }`; `itunes::Itunes`

- [x] Tests: only albums whose artist matches are kept; editions of one album collapse to one (brackets and "deluxe" and the like ignored); singles and EPs marked as such are dropped; the current album is in the middle and the rest by year; at most `most`; broken or empty JSON gives none; the cover address is rewritten to the wanted size and only `https://*.mzstatic.com` addresses are accepted
- [x] `Itunes` asks `https://itunes.apple.com/search` (term = artist, entity = album, attribute = artistTerm, limit = 50), body capped at 2 MiB; covers capped at 1 MiB each
- [x] Example `albums "Artist"` prints titles and years; try it once
- [x] Commit

## Task 3: Where the player sits and what it holds (pure)

**Files:** `core/src/player.rs`, `core/src/once.rs`, `core/src/settings.rs`, `core/tests/player.rs`, `core/tests/once.rs`, `core/tests/settings.rs`

**Produces:** `player::Shape { Handle, Bar, Card }`; `player::place(shape: Shape, free: &Display) -> Display` (bottom middle of the taskbar-free part, sizes in the display's scale); `once::AskOnce<K, V>` with `want(Option<K>) -> Want`, `still_wanted(u64)`, `answer(u64, V) -> bool`, `value() -> &V`; `Settings::player_on: bool` (default on)

- [x] Tests: each shape sits bottom middle, inside the free part, never over the taskbar, and scales with the display; a display too narrow for the card gets a narrower one; `AskOnce` asks once per key and drops late answers; old settings files load with the player on
- [x] Commit

## Task 4: The player page

**Files:** `src/player/index.html`, `src/player/player.css`, `src/player/main.ts`, `src/player/flow.ts`, `src/player/flow.test.ts`, `src/player/time.ts`, `src/player/time.test.ts`, `src/lib/events.ts`, `vite.config.ts`

**Produces:** `flow.layout(count, middle) -> {offset, x, turn, scale, depth, hidden}[]`; `time.clock(ms) -> "m:ss"`; `time.fraction(position, length) -> 0..1`; `time.fromFraction(fraction, length) -> ms`

- [x] Tests for the cover flow layout (middle one flat and largest, sides turned away and smaller the further out, more than two away hidden), the clock text and the seek maths (clamped; unknown length gives none)
- [x] The page: handle, bar and card; transport buttons; seek line that moves by itself between reports (once a second with the time, while in sight; the single animation first planned cost too much, see `docs/measurements.md`); source chooser at the left; settings switches; all text set as plain text
- [x] Commit

## Task 5: In the app

**Files:** `src-tauri/src/player.rs`, `main.rs`, `overlays/mod.rs`, `overlays/windows.rs`, `tray.rs`, `src-tauri/capabilities/player.json`

**Produces:** commands `player_state`, `player_command`, `player_shape`, `player_source`, `player_setting`; events `player:song`, `player:clock`, `player:albums`, `player:settings`, `player:sources`

- [x] The player window: takes clicks, never takes focus, glass (with the fallback), three sizes, follows the lyrics' screen, steps aside, closes when idle
- [x] Albums asked once per artist after the short wait; late answers dropped; covers held in memory only
- [x] Tray: Player on/off
- [x] Check on screen with the stand-in player: every button, the seek line, the source chooser, each switch, the three sizes, focus stays where it was, nothing over the taskbar
- [x] Commit

## Task 6: Measure

- [x] Playing with everything on, and idle: memory, processor, graphics card. Record in `docs/measurements.md`
- [x] Build the installer and leave it in `installer/`
- [x] Commit

**Phase 4 is done when:** all tests pass; with the stand-in player every button works and the player keeps out of the way; switching a feature off removes its window; memory is under budget. By hand (user): every button controls Spotify, Apple Music and a browser tab; the glass looks right over the user's own wallpaper.
