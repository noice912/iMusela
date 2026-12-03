# Phase 5: Search and Continue Playing

> **For agentic workers:** executed inline, task by task, with tests first. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** type in the player, see songs, click one and it opens in the app you are listening on; a Continue Playing row lists what you listened to last and opens it again.

**Architecture:** search answers come from Apple's free public catalogue (no sign-in). A picked song is opened by a link the listening app has registered with Windows (`spotify:` or `music:`). Continue Playing is the app's own list of song names it saw playing, kept in `history.json` beside the settings.

**Spec:** `docs/superpowers/specs/2026-12-02-desktop-music-light-design.md` (S3, S4, F2, call 5). Roadmap: phase 5.

## Global Constraints

As in the earlier phases. In addition:

- Only what the user typed goes to Apple's catalogue, and only when they press Enter; never while typing, never on a loop.
- The app opens only links it built itself, of two shapes: `spotify:search:<words>` and `music://music.apple.com/<path>`. Nothing from an answer is opened as it is.
- The history holds names only (title, artist, album, which app). No covers, no audio, nothing from a service's account.

## Proof first (on paper; see `docs/measurements.md`)

- **Spotify's own search is out for a public app.** Since February 2026 a developer app works only while its owner pays for Premium, serves five people at most, and each developer gets one. So every user would have to register their own developer app. Decision: no Spotify sign-in. A picked song opens Spotify's own search on that song (`spotify:search:`); the user presses play there.
- **Apple Music:** the app for Windows is installed here and has `music:` registered. Whether opening a song's link plays it or only shows it could not be tried: it would take over what the user is playing. Left for the user to try; the wording in the player says "open", not "play".

## Decisions made here

1. **One search for every service**, from Apple's catalogue, because it needs no sign-in. The pick opens where the user listens: Apple Music gets the song's own page; Spotify gets its search on "artist title".
2. **"Opens", not "plays".** Neither service is known to start playing from a link. The roadmap allows this if it is written down; it is, here and in the player's wording.
3. **Typing needs the keyboard**, and the player never takes it. While the search is open the window may take the keyboard; it gives that up again when the search closes.
4. **A song counts as listened to after fifteen seconds of playing.** Skipped songs stay out of Continue Playing.
5. **Covers in search results come straight from Apple's picture servers** into the page (the page may load pictures from `*.mzstatic.com` and nowhere else).
6. **Browser players are left out** until the companion extension (phase 6): the app cannot open a song in a tab.

## Review Focus

1. A search with no internet, or with no results: the panel says so; nothing hangs.
2. Odd characters in what is typed or in a song's name (`&`, `#`, `%`, quotes, other alphabets): the link is still one link and opens the right search.
3. An answer that carries a link or picture address from somewhere else: dropped.
4. The history file missing, broken or huge: the app starts with what it can read, capped.
5. The same song played twice in a row, or paused and resumed: one entry, at the front.

## Task 1: What was listened to (pure)

**Files:** `core/src/history.rs`, `core/tests/history.rs`

**Produces:** `history::Played { title, artist, album, app: String }`; `History` with `see(&mut self, now_ms: u64, song: Option<(&Played, bool)>) -> bool` (true when the list changed), `list() -> &[Played]`, `history::load(path) -> History`, `history::save(path, &History)`; newest first, at most 30, a song once.

- [ ] Tests: a song joins after 15 s of playing (pauses do not count), not before; skipping leaves nothing; a repeat moves to the front; cap; names without a title are ignored; load of a missing or broken file gives an empty list; a huge file is cut to the cap; round trip
- [ ] Commit

## Task 2: Songs from the catalogue, and links (pure, then the network)

**Files:** `core/src/catalog/mod.rs`, `core/src/catalog/itunes.rs`, `core/src/open/mod.rs`, `core/src/open/windows.rs`, `core/tests/catalog.rs`, `core/tests/open.rs`

**Produces:** `catalog::FoundSong { title, artist, album, page: String, cover_url: String }`; `catalog::songs_from_json(body) -> Vec<FoundSong>`; `Itunes::songs(term)`; `open::link_for(app: &SourceApp, song: &SongNames, page: Option<&str>) -> Option<String>`; `open::may_open(link) -> bool`; `open::windows::open(link) -> Result<(), String>`

- [ ] Tests: songs parsed, capped at 10, pages kept only on `https://music.apple.com/`, covers only on `*.mzstatic.com`; links for Spotify and Apple Music with odd characters; no link for a browser; `may_open` refuses everything but the two shapes
- [ ] `open` hands the link to Windows only after `may_open`; a debug build writes it to the file named in `APP_OPEN_LOG` instead
- [ ] Commit

## Task 3: In the player

**Files:** `src/player/*`, `src/lib/events.ts`, `src-tauri/src/player.rs`, `src-tauri/src/search.rs`, `overlays`, `main.rs`, `tauri.conf.json`

**Produces:** commands `player_search(text)`, `player_open(index)`, `player_history()`, `player_resume(index)`, `player_typing(on)`

- [ ] The page: a search button, a panel with a field, results, and Continue Playing when the field is empty; Enter searches; Escape closes
- [ ] The window takes the keyboard only while the search is open
- [ ] History is fed from the follow thread and saved when it changes
- [ ] Check with the stand-in player and `APP_OPEN_LOG`: search, pick, history after 15 s, resume; no link is really opened
- [ ] Commit

## Task 4: Measure, record, installer

- [ ] Memory with the search panel open; record proof, results and what is left for the user in `docs/measurements.md`; installer into `installer/`
- [ ] Commit

**Phase 5 is done when:** tests pass; with the stand-in player a search shows songs and a pick produces the right link; Continue Playing fills and resumes. By hand (user): a pick opens the song in Spotify and in Apple Music; whether Apple Music then plays by itself.
