# Desktop Music Light Implementation Plan (Roadmap)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a desktop app that follows the song playing on the computer and adds a beat-reactive edge light, synced lyrics, a glass player and moving wallpaper to the desktop.

**Architecture:** One background core keeps a single picture of "what is playing right now" (song, position, where it plays, colours, beat) and broadcasts changes. Each desktop feature is a separate window that listens to that broadcast and can be switched off, in which case it does not exist at all. Everything that talks to the operating system sits behind a small interface so the Mac version swaps those parts and keeps the rest.

**Tech Stack:** Tauri 2, Rust (core), TypeScript + Svelte (screens), Windows media session and audio loopback APIs, LRCLIB for lyrics, a Manifest V3 browser extension for the browser services.

**Spec:** `docs/superpowers/specs/2026-12-02-desktop-music-light-design.md`

**How to read this:** The app is nine phases. Each phase ends in something that runs and is worth using by itself. Phase 1 is broken into tasks here. Phases 2 to 9 are described by what they deliver, how they are built and how we know they are done; each gets its own task-by-task plan when its turn comes, because each depends on what the phase before it measured.

**Not yet tested:** The technical routes below come from what I know of these systems. None has been run on this machine yet. That is why every phase starts with a short proof of its riskiest part before the real work.

## Global Constraints

- The app never plays audio itself. The user's own service does.
- Windows 11 first (this machine, build 26200). Mac is phase 9.
- A feature that is switched off has no window and does no work.
- When nothing has played for 10 seconds: no windows, no audio capture, no timers. The app wakes only when the system reports a song.
- Network requests happen when the song changes, never on a loop.
- Memory while playing stays under what Apple Music uses on the same machine, with 200 MB total as the working target. Measured at the end of every phase.
- Nothing from a streaming service is saved beyond a cache for the current song.
- All operating-system code lives in files named `windows.rs` (later `macos.rs`) behind an interface in the neighbouring `mod.rs`. No other file calls the OS directly.

## Review Focus

Things your description doesn't mention that will bite a real user. Each has an owning phase that must test it.

1. **Two things play at once** (Spotify and a YouTube video). The light follows one, chosen by a fixed rule, and never flickers between them. Phase 1.
2. **Sound that isn't the song** (a game, a call, a notification). The beat comes from the followed app's audio only, where Windows allows it. Phase 1.
3. **Displays change while it runs** (monitor unplugged, laptop lid, sleep and wake, scaling change). Lights move to the right screens without a restart. Phase 1.
4. **A song with no cover, no lyrics, or the wrong match** (a podcast, a live bootleg, a video that isn't music). The light uses its default amber, lyrics show nothing rather than a wrong song. Phases 1 and 3.
5. **The user seeks, pauses or replays.** Lyrics and light land on the new position within half a second. Phase 3.

---

## The phases at a glance

| # | Phase | What you get | Covers |
|---|-------|--------------|--------|
| 1 | The light follows the song | Play a song anywhere, the screen edge glows to the beat in the cover's colours | F1, F6, P4, S1, S2 (basic) |
| 2 | Easy on the computer, and the icon sings | Icon by the clock becomes the cover with a beating ring; lighter on battery; steps aside for full screen | F5 (PC), P1, P2, P3 |
| 3 | Lyrics on the desktop | Time-stamped lyrics rise line by line | F4 |
| 4 | The desktop player | Glass player bar, cover flow of the artist's albums, on/off switch for every feature | F2 (no search yet), F7, S2 |
| 5 | Search and Continue Playing | Search Spotify and Apple Music from the desktop; pick up where you left off | S3, S4, F2 |
| 6 | Browser companion | YouTube Music, SoundCloud and Amazon Music get full support | S5, S6, S7 |
| 7 | Moving wallpaper | Moving artwork or video becomes the wallpaper, then melts back | F3 |
| 8 | Ready to hand out | Signed installer, starts with Windows, updates itself, first-run welcome | none new |
| 9 | Mac version | Same app on macOS, with the Dock icon and Low Power Mode | P5, F5 (Mac), P2 (Mac) |

Order reasoning: the light is the product, so it comes first and alone. Phase 2 makes it cheap enough to leave running, which every later phase depends on. Lyrics come before the player because they need nothing new from the services. The two uncertain pieces (browser extension, wallpaper) come after there is a solid app to attach them to.

---

## Project layout

Decided once, here, so every phase puts things in the same place. `<app>` is the name you choose.

```
<app>/
  src-tauri/src/
    main.rs            start-up, single instance, wiring
    state.rs           the "now playing" picture and its broadcast
    settings.rs        load and save the user's switches
    tray.rs            icon by the clock and its menu
    media/mod.rs       MediaSource interface, Session, follow rule
    media/windows.rs   Windows media sessions
    audio/mod.rs       AudioTap interface, BeatFrame
    audio/beat.rs      beat detection (pure maths, no OS)
    audio/windows.rs   loopback capture
    palette.rs         colours from the album cover
    displays.rs        which displays get a light (pure logic)
    overlays.rs        opens and closes the feature windows
    power/             phase 2
    lyrics/            phase 3
    catalog/           phases 4 and 5
    bridge/            phase 6, talks to the extension
    wallpaper/         phase 7
  src/
    lib/events.ts      typed copies of what the core broadcasts
    light/             edge light screen
    lyrics/  player/  wallpaper/  settings/
  extension/           phase 6
  docs/measurements.md memory and CPU numbers, one entry per phase
```

---

## Phase 1: The light follows the song

**You get:** an app that lives by the clock. Play a song in Spotify, Apple Music or a browser and an amber-to-album-coloured glow appears around the screen edge and moves with the beat. Pause and it fades. Each display can be switched on or off from the icon's menu.

**Proof before building (one day, throwaway code):** a see-through, click-through, always-on-top window on every display running a glow animation at 60 frames per second. Record its memory and GPU use in `docs/measurements.md`. If it alone exceeds 120 MB, the light is drawn natively instead of in a web view and Task 6 changes accordingly.

### Task 1: App shell

**Files:** `src-tauri/src/main.rs`, `settings.rs`, `tray.rs`, `tests/settings.rs`

**Produces:**
- `Settings { light_on: bool, displays_off: Vec<String>, followed_source: Option<String> }`
- `settings::load(path) -> Settings` and `settings::save(path, &Settings) -> Result<()>`

- [ ] Test: loading a missing file gives defaults (`light_on: true`, no displays off, no chosen source)
- [ ] Test: save then load returns the same values
- [ ] Test: a corrupt file gives defaults and keeps the bad file as `settings.bad.json`
- [ ] Tray app with no window at start, single instance, menu with Quit
- [ ] Commit

### Task 2: Following the song

**Files:** `media/mod.rs`, `media/windows.rs`, `state.rs`, `tests/follow_rule.rs`

**Produces:**
- `Track { title, artist, album, duration_ms: Option<u64>, artwork: Option<Vec<u8>> }`
- `Session { id: String, app: SourceApp, track: Option<Track>, playing: bool, position_ms: u64 }`
- `SourceApp { AppleMusic, Spotify, Browser(String), Other(String) }`
- `trait MediaSource { fn sessions(&self) -> Vec<Session>; fn subscribe(&self, tx: Sender<MediaEvent>); }`
- `pick_followed(sessions: &[Session], user_choice: Option<&str>, last: Option<&str>) -> Option<String>`

The follow rule, in order: the user's chosen source if it exists; otherwise the session followed last time if it is still playing; otherwise the only session that is playing; otherwise the first playing session in the order Apple Music, Spotify, browser, other.

- [ ] Test: user's choice wins even when paused and another session plays
- [ ] Test: with two playing sessions and no choice, the last-followed one stays followed
- [ ] Test: with nothing playing, the result is `None`
- [ ] Test: a session with no title or artist is still followable (Review Focus 4)
- [ ] Windows implementation driven by system media-session events, no polling
- [ ] Manual check: Spotify, Apple Music and a YouTube tab each show up with title, artist and cover
- [ ] Commit

### Task 3: Colours from the cover

**Files:** `palette.rs`, `tests/palette.rs`, `tests/fixtures/*.png`

**Produces:** `Palette { primary: Rgb, secondary: Rgb }` and `palette::from_artwork(bytes: Option<&[u8]>) -> Palette`

- [ ] Test: no artwork gives the default amber `#FF8A1F` / `#FFC46B`
- [ ] Test: a near-black or near-white cover gives the default, so the light is never invisible
- [ ] Test: a saturated red fixture gives a primary within 20 degrees of red hue
- [ ] Test: unreadable image bytes give the default
- [ ] Commit

### Task 4: Hearing the beat

**Files:** `audio/mod.rs`, `audio/beat.rs`, `audio/windows.rs`, `tests/beat.rs`

**Produces:**
- `BeatFrame { level: f32, onset: bool }`, sent 60 times a second while a song plays
- `BeatDetector::new(sample_rate: u32)` and `BeatDetector::push(&mut self, samples: &[f32]) -> Vec<BeatFrame>`
- `trait AudioTap { fn start(&self, process_id: Option<u32>, tx: Sender<Vec<f32>>); fn stop(&self); }`

Capture the followed app's audio only (Review Focus 2). Fall back to the whole system's output when Windows cannot isolate that app, for example a browser playing in a shared audio process.

- [ ] Test: silence gives `level == 0.0` and no onsets
- [ ] Test: a 120 BPM click track gives one onset per click, each within 30 ms of the click
- [ ] Test: a steady tone with no rhythm gives no onsets after the first
- [ ] Test: `level` always stays in `0.0..=1.0`, including for clipped input
- [ ] Windows loopback implementation
- [ ] Manual check: start a game or video beside the music; the beat still follows the music
- [ ] Commit

### Task 5: Which displays get a light

**Files:** `displays.rs`, `overlays.rs`, `tests/displays.rs`

**Produces:** `reconcile(displays: &[Display], open: &[String], settings: &Settings, active: bool) -> Vec<WindowAction>` where `WindowAction` is `Open(Display)`, `Move(Display)` or `Close(String)`

- [ ] Test: `active == false` closes every open light
- [ ] Test: a display listed in `displays_off` gets no light
- [ ] Test: a display that disappears has its light closed (Review Focus 3)
- [ ] Test: a display whose size or scaling changes gets `Move`, not close and reopen
- [ ] Tray menu lists every display with a tick to switch its light on or off
- [ ] Commit

### Task 6: The light itself

**Files:** `src/light/`, `src/lib/events.ts`, `overlays.rs`

**Consumes:** `Palette`, `BeatFrame`, play and pause events from `state.rs`

The look, from your recording: a glow on all four edges, strongest along the bottom, about 3 percent of the screen's shorter side deep at rest and up to 6 percent on a beat. `level` drives brightness continuously; `onset` adds a quick swell that decays in 250 ms. Colour moves from old palette to new over 1.5 seconds when the song changes. Fade in over 600 ms on play, out over 900 ms on pause.

- [ ] See-through, click-through, always-on-top window that does not appear in Alt-Tab or steal focus
- [ ] Glow rendering to the numbers above
- [ ] Manual check: clicking, dragging and typing through the light works everywhere on screen, including the taskbar
- [ ] Commit

### Task 7: Doing nothing when nothing plays

**Files:** `state.rs`, `overlays.rs`, `tests/idle.rs`

- [ ] Test: 10 seconds after the last playing session stops, state becomes `Idle` and emits `Close` for every light and `stop` for the audio tap
- [ ] Test: a pause shorter than 10 seconds keeps everything alive
- [ ] Test: any session starting to play leaves `Idle` at once
- [ ] Manual check: with nothing playing, Task Manager shows 0 percent CPU and no GPU use for the app over one minute
- [ ] Commit

### Task 8: Measure and decide

- [ ] Play the same song in Apple Music with the app running. Record both apps' memory, and the app's CPU and GPU, in `docs/measurements.md`
- [ ] If the app is over the budget, move the light to native drawing before phase 2 starts
- [ ] Build the installer and install it on this machine
- [ ] Commit

**Phase 1 is done when:** all tests pass, the three manual checks pass, the numbers are in `docs/measurements.md`, and the installed app has run through an hour of normal use on this computer.

---

## Phase 2: Easy on the computer, and the icon sings

**You get:** the icon by the clock becomes the album cover with a ring that beats. On battery or in Energy Saver the light drops to a calmer, cheaper mode by itself. When a game or video goes full screen the light steps aside, and comes back afterwards.

**How:** a `power` module reports three facts (on battery, Energy Saver on, something is full screen) through the same interface pattern as media. A single pure function turns those facts plus the user's settings into a quality level: full, calm (30 frames per second, no onset swell), or hidden. The tray icon is redrawn from the cover and the beat at no more than 15 times a second, and only while a song plays.

**Proof first:** confirm Windows redraws the tray icon smoothly at 15 times a second without flicker.

**Done when:** unplugging the laptop visibly calms the light within 2 seconds; a full-screen game shows no light and loses no frames to the app; memory is still under budget.

## Phase 3: Lyrics on the desktop

**You get:** lines of lyrics rising onto the desktop in time with the song, in the bold-capitals style from your recording, with the previous lines fading behind.

**How:** on each song change, look the song up in LRCLIB by title, artist, album and length. Accept a match only when the length is within 2 seconds, otherwise show nothing (Review Focus 4). The system reports song position only now and then, so the app keeps its own clock between reports and corrects on every report, seek and pause (Review Focus 5). Lyrics get their own see-through, click-through window per chosen display.

**Proof first:** check how often and how accurately Windows reports position for Spotify, Apple Music and a browser tab. This decides how much correction the clock needs.

**Done when:** lines land within a quarter of a second of the vocal for ten test songs across the three sources, a seek re-syncs within half a second, and a song with no lyrics shows nothing.

## Phase 4: The desktop player

**You get:** the glass player from your recording. A player bar with play, pause, next, previous and a seek line; the current cover, title and artist; a cover flow of the artist's albums; the source chooser at the left end of the bar (S2); and a settings panel with a switch for every feature (F7).

**How:** transport buttons go through the system's media controls, so they work for every source without sign-in. The artist's albums and covers come from Apple's free public catalog lookup. The player is a normal window that takes clicks, unlike the light and lyrics, and it hides itself after a few seconds without the mouse nearby.

**Proof first:** the glass look. Real background blur behind a see-through window is the piece most likely to differ between Windows versions, so mock the cover flow and bar over a busy wallpaper before building the rest.

**Done when:** every button controls Spotify, Apple Music and a browser tab; switching any feature off removes its window and its memory; the player never covers the taskbar or takes focus from the app in front.

## Phase 5: Search and Continue Playing

**You get:** type in the player, see results from the service you're listening on, click one and it plays there. A Continue Playing row shows what you listened to last and resumes it.

**How:** Spotify search through Spotify's web API after a one-time sign-in; the chosen song is opened in the Spotify app by its link. Apple Music search through Apple's catalog (with a developer key) or Apple's free public search (without); the chosen song is opened in the Apple Music app by its link. Continue Playing is the app's own history of what it saw.

**Proof first, and it may change the phase:** (a) whether opening a song's link makes the Apple Music app on Windows play it or only show it; (b) what Spotify currently allows a small developer app to do, since Spotify has tightened those rules. If either blocks "plays straight in the app", that service gets "opens the song, press play" and the copy for it should say so.

**Done when:** a search result plays in the right app with one click for both services, or the limitation is written down and agreed.

## Phase 6: Browser companion

**You get:** YouTube Music, SoundCloud and Amazon Music as full sources. The app knows which site the playing tab belongs to, can search it, open artists, and show Amazon's playlists, likes and queue. Amazon's own lyrics are used when the song plays there.

**How:** a browser extension for Chrome and Edge with one small script per site that reads what the page already shows (current song, position, queue, lyrics) and presses the page's own buttons. It talks to the app over the browser's native-messaging channel, so nothing leaves the computer. The core treats the extension as one more `MediaSource`, which is why that interface exists from phase 1.

**Proof first:** one site, one direction: read the current song and position from a YouTube Music tab and show it in the app.

**Risk to accept:** these sites change their pages without notice, and each change can break that site's script until it is updated. Each site's script is kept small and separate for that reason. Publishing the extension in the Chrome Web Store needs its own review.

**Done when:** each of S5, S6 and S7 works line by line on a fresh browser profile with the extension installed.

## Phase 7: Moving wallpaper

**You get:** when a song has moving artwork or a video, it fades in as the wallpaper, dimmed so icons and the player stay readable, and fades back to your own wallpaper when the song ends or pauses.

**How:** a window placed behind the desktop icons plays the moving image. Sources, in order: Apple's moving album artwork when a developer key is set; the video from the YouTube Music tab when that is the source; otherwise a slow, blurred, drifting version of the cover made by the app, so every song has something.

**Proof first, two parts:** (a) placing a window behind the desktop icons on this Windows build, because Microsoft changed how the desktop is put together in recent Windows 11 releases; (b) whether Apple's moving artwork can be fetched and played with a developer key.

**Open decision:** where music videos come from (spec, open question 3). This phase cannot be finished until that is answered.

**Done when:** the wallpaper appears and melts back cleanly on every display, uses no CPU when a full-screen app covers it, and the user's real wallpaper is never changed on disk.

## Phase 8: Ready to hand out

**You get:** a signed installer, start-with-Windows as a switch, automatic updates, and a first-run welcome that explains the light in one screen and offers the browser extension.

**Done when:** a clean Windows 11 machine goes from download to a glowing screen in under two minutes without a security warning.

## Phase 9: Mac version

**You get:** the same app on macOS, with the Dock icon as the album cover and beating ring, and Low Power Mode respected.

**How:** new `macos.rs` files behind the existing media, audio, power and wallpaper interfaces. Screens are reused as they are.

**Needs:** a Mac to build and test on, and an Apple Developer membership to sign it. I cannot do this phase from this computer.

**Biggest risk:** recent macOS versions restrict how an app can learn what another app is playing. The proof for this phase is reading the current song from Spotify and Apple Music on the newest macOS. If that is blocked, the Mac version follows each app through its own scripting support instead.

---

## Self-review

- **Coverage:** every ID in the spec (S1 to S7, F1 to F7, P1 to P5) appears in the "Covers" column above.
- **Review Focus:** items 1 to 3 have tests in phase 1 tasks 2, 4 and 5; item 4 in tasks 2 and 3 and phase 3; item 5 in phase 3.
- **Names:** `Session`, `Track`, `Palette`, `BeatFrame`, `Settings` and `reconcile` are each defined once, in the task that produces them.
- **Left open on purpose:** the app's name, the Apple developer key, and the music-video source. Phases 1 to 4 need only the name.
