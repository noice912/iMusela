# iMusela on a Mac

Needs an Apple silicon Mac with macOS 14.2 or later.

## Building

Xcode's command line tools, Rust (stable) and Node.js 22 or later, then:

```bash
scripts/build-mac.sh
```

It makes `target/release/bundle/macos/iMusela.app`; move it to Applications.
`scripts/build-mac.sh --debug` makes a test copy that never makes a sound.
Tests: `npm test`, `npm run build` and `cargo test --workspace`.
`APP_SEARCH_SERVER` and `APP_POOL_SITE` work as in the README.

## What it asks for

- **Automation**, once each for Music and Spotify: to read the song and press
  the buttons. iMusela never opens a player that is closed.
- **System audio recording**: to hear the beat of the player it follows. It
  uses no microphone and keeps nothing. Without it the light runs calmly.

Both can be changed in System Settings, Privacy & Security.

## What works differently from Windows

- **Following:** macOS does not tell apps what others play. Music and Spotify
  are asked themselves; YouTube Music, SoundCloud, Amazon Music and Bandcamp
  need the [browser extension](browser-companion.md), in Chrome or Edge. Other
  players and other sites are not seen.
- **Buttons for browser songs** go through the extension: all of them on
  YouTube Music; no seeking on SoundCloud; next and previous on Bandcamp only
  on an artist's page; Amazon Music has play, pause and seek only.
- **Their covers** are looked up in Apple's catalogue by title and artist.
- **Videos:** YouTube plays only in a page with a web address, so iMusela
  serves one small page to this computer alone (`http://localhost`, a free
  port; `src-tauri/src/frame.rs`).
- **Casting** opens System Settings, Displays, where you pick the TV
  (AirPlay). The big screen then goes to it.
- **Keys** are Command where Windows has Ctrl. The album cover is in the Dock.

## Not there

- The Sound sheet: the equaliser and effects need Equalizer APO, which is for
  Windows, and **Also play on** is not made for a Mac.
- Whether Spotify's DJ is on.
- Updating itself: build again, or replace the app.

## Handing it out

The script signs the app "ad hoc", which is good for the Mac it was built on.
For others it needs a Developer ID certificate (Apple Developer membership),
that identity in `src-tauri/tauri.macos.conf.json` (`signingIdentity`), and
Apple's notarisation. The hardened runtime and the entitlements are set.
