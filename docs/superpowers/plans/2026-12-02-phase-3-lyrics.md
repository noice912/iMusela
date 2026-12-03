# Phase 3: Lyrics on the Desktop

> **For agentic workers:** executed inline in one session (the user asked for no subagents). Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** lines of lyrics rise onto the desktop in time with the song.

**Architecture:** on each song change the app looks the song up in LRCLIB and keeps the time-stamped lines for that song only. A small clock in the core turns the player's occasional position reports into "where is the song now". A see-through, click-through window on one display shows the current line and the two before it; it wakes only when a line changes.

**Tech Stack:** as before, plus `ureq` (with the system's own TLS) for the one request per song.

**Spec:** `docs/superpowers/specs/2026-12-02-desktop-music-light-design.md` (F4), roadmap phase 3.

## Global Constraints

- Network requests happen when the song changes, never on a loop.
- Nothing from a streaming service is saved beyond a cache for the current song.
- A feature that is switched off has no window and does no work.
- When nothing has played for 10 seconds: no windows, no audio capture, no timers.
- Memory while playing stays under 200 MB. Measured at the end of the phase.
- A match is accepted only when the length is within 2 seconds; otherwise nothing is shown.
- A seek, pause or replay lands on the right line within half a second.

## Decisions made here

1. **One lyrics window, on one display** (the main one unless another is chosen in the menu). It covers only the lower right part of that display, where the lyrics are, so it costs less than a full-display window. Phase 4 places it next to the player.
2. **No lyrics, no window.** A song without a match opens nothing at all.
3. **A song with no known length gets no lyrics**, because the match cannot be checked.
4. **The app waits 0.4 seconds after a song change before asking**, so a player that reports title, artist and length in separate steps causes one request, not three.
5. **Only the song's title, artist, album and length are sent**, with a plain app name as the sender. Nothing about the user or the computer.
6. **The lyrics step aside for full screen** like the light, and dim while the song is paused.

## Review Focus

1. **The wrong song with the same title** (a cover, a live version, a remix). Length within 2 seconds and the artist must agree. Task 2.
2. **Titles with extras** ("Remastered 2011", "feat. X", "(Live)"). Compared without the extras on both sides. Task 2.
3. **A player that reports position rarely, or only on play and pause.** The clock runs by itself between reports and never jumps back on a repeated old report. Task 1.
4. **Seeking backwards.** Lines already shown are taken away again. Task 4.
5. **No network, or LRCLIB down.** Nothing is shown, nothing retries on a loop, the light is unaffected. Task 3 and 5.

## Proof first

- [x] How Spotify reports position on this machine (read while paused, without touching playback): a report about every five seconds, each with a time stamp. So the clock is "last report plus time since".
- [ ] One real LRCLIB lookup with the example program.

## Task 1: Where the song is now (pure)

**Files:** `core/src/media/mod.rs`, `core/src/media/windows.rs`, `core/src/lyrics/clock.rs`, `core/tests/play_clock.rs`

**Produces:**
- `Session::position_stamp_ms: Option<u64>` (when the player reported the position, milliseconds since 1970)
- `PlayClock::new()`, `PlayClock::observe(&mut self, session: Option<&Session>, now_ms: u64, wall_ms: u64) -> bool` (true when the page must be told), `PlayClock::position(&self, now_ms: u64) -> u64`, `PlayClock::playing(&self) -> bool`

- [ ] Tests: runs forward while playing; stands still while paused; a report made 3 seconds ago counts as 3 seconds further on; the same report seen twice does not move the clock; pause and resume with no new report carries on from where it stopped; a seek moves it at once; a new song starts from that song's report; never past the end of the song
- [ ] Implement, commit

## Task 2: Reading lyrics and choosing the right ones (pure)

**Files:** `core/src/lyrics/mod.rs`, `core/src/lyrics/lrc.rs`, `core/tests/lrc.rs`, `core/tests/lyrics_match.rs`

**Produces:**
- `Line { at_ms: u64, text: String }`
- `lrc::parse(text: &str) -> Vec<Line>`
- `Song { title, artist, album: String, duration_ms: u64 }`, `Song::from_track(&Track) -> Option<Song>`
- `Candidate { title, artist, album: String, duration_ms: u64, synced: Option<String> }`
- `choose<'a>(song: &Song, candidates: &'a [Candidate]) -> Option<&'a Candidate>`
- `trait LyricsSource { fn find(&self, song: &Song) -> Result<Vec<Line>, String>; }` (an empty list means "none")

- [ ] Tests for `parse`: minutes, seconds and hundredths or thousandths; several times on one line; an offset tag; information tags ignored; out-of-order lines sorted; word-by-word tags removed; empty lines kept as pauses; rubbish gives nothing
- [ ] Tests for `choose`: Review Focus 1 and 2; no time-stamped lyrics means no match; the closest length wins; a song with no title or no length gives no `Song`
- [ ] Implement, commit

## Task 3: Asking LRCLIB

**Files:** `core/src/lyrics/lrclib.rs`, `core/tests/lrclib.rs`, `core/examples/lyrics.rs`

**Produces:** `Lrclib::new() -> Lrclib` implementing `LyricsSource`; `lrclib::candidates_from_json(body: &str) -> Vec<Candidate>` (one record or a list)

- [ ] Tests: one record and a list are both read; a record without time-stamped lyrics has `synced: None`; rubbish gives an empty list
- [ ] The exact lookup first; when that finds nothing, a search by title and artist filtered with `choose`
- [ ] Example program: one real lookup of a well-known song; a made-up song gives nothing
- [ ] Commit

## Task 4: The lyrics page

**Files:** `src/lyrics/index.html`, `main.ts`, `lyrics.css`, `lines.ts`, `lines.test.ts`, `src/lib/events.ts`, `vite.config.ts`

- [ ] Tests (`lines.ts`): which line is current at a position (none before the first); how long until the next change; the clock runs between reports and stands still when paused; after a seek backwards the current line is an earlier one
- [ ] Page: the current line in bold capitals, the two before it fading above; a new line rises in; nothing runs between line changes; dimmed while paused
- [ ] Commit

## Task 5: In the app

**Files:** `src-tauri/src/lyrics.rs`, `main.rs`, `overlays/mod.rs`, `tray.rs`, `core/src/settings.rs`, `core/src/displays.rs`, `core/tests/displays.rs`, `core/tests/settings.rs`, `src-tauri/capabilities/lyrics.json`, `core/examples/test_player.rs`

**Produces:** `Settings::lyrics_on: bool` (default on), `Settings::lyrics_display: Option<String>`; `displays::lyrics_display(displays, settings, main: Option<&str>, has_lyrics: bool, active: bool) -> Option<Display>`; `displays::reconcile_wanted(wanted, open) -> Vec<WindowAction>`; events `lyrics:lines`, `lyrics:clock`; command `lyrics_state`

- [ ] Tests: the lyrics display is the chosen one, else the main one, else the first; none without lyrics, when switched off or when idle; old settings files load with lyrics on
- [ ] The app asks once per song (after the short wait), drops an answer that arrives for a song that has already changed, and tells the page
- [ ] The lyrics window opens only when there are lines, steps aside for full screen, closes when idle
- [ ] Tray: Lyrics (on/off, and which screen when there are several)
- [ ] The stand-in player reports a length and a position and can seek
- [ ] Check on screen with the stand-in player and a lyrics file: lines change at their times, a seek lands within half a second, pause holds, no lyrics means no window
- [ ] Commit

## Task 6: Measure

- [ ] Playing with lyrics and light, and idle: memory, processor, graphics card. Record in `docs/measurements.md`
- [ ] Build the installer and leave it in `installer/`
- [ ] Commit

**Phase 3 is done when:** all tests pass; on screen, lines change within a quarter of a second of their time and a seek re-syncs within half a second; a song with no lyrics shows nothing; memory is under budget. By hand (user): ten real songs across Spotify, Apple Music and a browser tab land within a quarter of a second of the vocal.
