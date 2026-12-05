# How iMusela is built

iMusela is a [Tauri 2](https://tauri.app) app: a Rust program with an icon by
the clock that opens a few web pages as windows. It has three parts.

```
core/          the Rust library: everything that can be decided and tested
               without a window (pure logic, plus the Windows calls behind it)
src-tauri/     the app: the icon, the windows, and the commands and events
               that join the core to the pages
src/           the pages, in TypeScript: the big screen, the player, the
               lyrics, the wallpaper and the welcome window
extension/     the browser companion (a Chrome/Edge extension)
search-server/ the search server, a Cloudflare Worker that holds Spotify's key
```

## What happens when a song plays

1. **Windows says what is playing.** `core::media` reads Windows' media
   sessions (the ones behind the volume flyout); `src-tauri/companion.rs`
   folds in what the browser companion says about music sites.
   `core::state` decides which session to follow.
2. **The app wakes.** `src-tauri/main.rs` keeps one thread that brings
   everything in line with the state: the light, the lyrics, the player,
   Continue Playing, the settings.
3. **It asks only what it needs, once per song.** `core::once` makes sure
   each question (lyrics, the artist's albums, the music video) is asked
   once, and that a late answer for an old song is dropped. Answers are kept
   on disk by `src-tauri/cache.rs`.
4. **The pages are told.** Events (`src/lib/events.ts` lists them all) carry
   the song, its colours, the lyrics and the clock to every open page; a page
   that opens later asks for the current state once.

## The parts, one by one

| Part | Where |
| --- | --- |
| The light's colours, from the cover | `core::palette`, `src-tauri/feed.rs` |
| The beat, from the music itself (never leaves the computer) | `core::audio` |
| Being easy on the computer: battery, Energy Saver, full screen | `core::power` |
| Lyrics: LRCLIB, matching, and when each line is sung | `core::lyrics`, `src-tauri/lyrics.rs`, `src/lyrics` |
| Nudging lyrics that run early or late, remembered per song | `core::lyrics::shifted`, `src-tauri/lyrics.rs`, `src/stage/nudge.ts` |
| The big screen | `src-tauri/stage.rs`, `src/stage` |
| The big screen's keys, and the list "?" shows | `src/stage/keys.ts` |
| The music video and its colours | `core::video`, `core::storyboard` |
| The player and its cover flow | `core::player`, `src-tauri/player.rs`, `src/player` |
| Search and Continue Playing (and how long ago each song was heard) | `core::catalog`, `core::history`, `src-tauri/search.rs`, `src/lib/ago.ts` |
| Playing a picked song in Spotify or Apple Music | `core::open` (links and pressing play through Windows' accessibility interface) |
| Spotify's DJ | `src-tauri/dj.rs` |
| Safe mode | `core::safe`, and the parts above that check it (lyrics, song names, search, emojis, videos) |
| The sleep timer | `core::sleep`, `src-tauri/sleep.rs` |
| The TV link | `core::link`, `src-tauri/link.rs` |
| Casting | `core::cast`, `src-tauri/cast.rs` |
| The wallpaper | `core::wallpaper`, `src-tauri/wallpaper.rs`, `src/wallpaper` |
| The icon by the clock, and the settings it opens on the big screen | `src-tauri/tray.rs`, `src/stage/settings.ts` |
| Windows | `core::displays`, `src-tauri/overlays` |
| Updating from the updates folder | `core::update`, `src-tauri/update.rs` |
| Settings, and putting them back as at install | `core::settings` (kept as JSON in the app's folder) |

## Rules the code keeps

- **Pure where it can be.** Decisions live in `core` as plain functions with
  tests (`core/tests`, `src/**/*.test.ts`); the code that talks to Windows or
  the internet stays thin.
- **Ask little, once.** Each outside question sends only what it needs; the
  [Privacy Policy](../legal/PRIVACY_POLICY.md) lists them all.
- **Open only what it builds.** The app opens only links it made itself,
  checked again right before (`core::open::may_open`).
- **Never take the focus.** Playing a song in another app presses its play
  button through the accessibility interface and puts the windows and the
  focus back as they were.
