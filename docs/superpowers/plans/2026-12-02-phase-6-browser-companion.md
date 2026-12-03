# Phase 6: Browser Companion

> **For agentic workers:** executed inline, task by task, with tests first. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** YouTube Music, SoundCloud and Amazon Music as named sources: the app knows which site the playing tab belongs to, where the song is, and can open a search on that site.

**Architecture:** a browser extension (Chrome and Edge, manifest version 3) with one small script per site reads what the page already shows and reports it to its background script. That talks over the browser's native-messaging channel to a small host program (`companion.exe`), which passes the messages to the running app through a named pipe on this computer. The app folds a report into the browser's own media session, so the audio, the buttons and the cover keep coming from Windows.

**Spec:** `docs/superpowers/specs/2026-12-02-desktop-music-light-design.md` (S5, S6, S7, call 3). Roadmap: phase 6.

## Global Constraints

As in the earlier phases. In addition:

- Nothing the extension reads leaves the computer: it goes to the app only, through the browser's native-messaging channel and a pipe that only this user can open.
- The extension asks for the three music sites and nothing else; it runs no code it did not ship with.
- Everything from a page is data: names are cut to 300 characters, messages to 64 KiB, and a message that does not fit the expected shape is dropped.
- The extension reports when something changes (song, play, pause, jump), not on a timer.

## Decisions made here

1. **The report enriches the browser's session; it does not replace it.** Windows already gives the app the tab's audio, buttons and cover under the browser's name. The report adds the site's name, the album, the length and the exact position.
2. **A separate small host program**, because the app allows one copy of itself and the browser starts the host anew.
3. **First cut per site:** song, artist, album, length, position, playing; and "open this search on the site". Queue, likes, playlists and Amazon's own lyrics are read from pages that need a signed-in account, which this computer's test profile does not have; they are left for a later pass and listed as not done.
4. **The extension is loaded unpacked for now.** Publishing it in the Chrome Web Store needs the user's own developer account and a review.

## Review Focus

1. A report from a page that has nothing playing, or with empty names: ignored.
2. Two browser tabs playing: the report goes to the session whose title matches, never to the wrong one.
3. A message larger than the cap, cut off mid-way, or not JSON: dropped, and the next message still read.
4. The app not running when the browser starts the host: the host waits quietly and ends when the browser closes it.
5. The browser closing or the tab navigating away: the site's name goes away with it.

## Task 1: Messages and the merge (pure)

**Files:** `core/src/companion/mod.rs`, `core/tests/companion.rs`

**Produces:** `companion::Site { YoutubeMusic, SoundCloud, AmazonMusic }` (`name()`, `key()`, `from_key`, `search_url(words)`); `companion::Report`; `companion::Message { Now(Report), Gone }`; `companion::parse(bytes) -> Option<Message>`; `companion::read_frame`, `companion::write_frame`; `companion::merge(sessions, report) -> Vec<Session>`; `companion::search_message(site, words) -> String`

- [x] Tests for each of the above, including the Review Focus cases
- [x] Commit

## Task 2: The extension

**Files:** `extension/manifest.json`, `extension/background.js`, `extension/report.js`, `extension/sites/{youtube-music,soundcloud,amazon-music}.js`

- [ ] Each site script says where its song is; `report.js` reads the page's media session and sends a report on every change
- [ ] The background script keeps one connection to the host and passes on reports and search requests
- [ ] Commit

## Task 3: The host and the pipe

**Files:** `core/src/companion/windows.rs`, `src-tauri/src/bin/companion.rs`, `src-tauri/src/companion.rs`, `main.rs`

- [ ] The app serves a named pipe; the host copies frames both ways between the browser and the pipe
- [ ] Reports are merged into the sessions before the state sees them; a search for a browser site goes to the extension
- [ ] Commit

## Task 4: Proof, measure, record

- [ ] On a fresh test profile with the extension loaded and the sound muted: a YouTube Music tab's song, site name and position show in the app
- [ ] Record what works per site and what is left in `docs/measurements.md`; installer into `installer/`
- [ ] Commit
