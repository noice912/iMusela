# Credits

iMusela stands on other people's work. Thank you to all of them.

## Services

- **[LRCLIB](https://lrclib.net):** the time-stamped lyrics, a free and open
  lyrics library kept by its community.
- **Apple's catalogue (the iTunes Search API):** search, and the artist's
  albums on the big screen.
- **Spotify's catalogue,** through iMusela's own search server: search while
  you listen on Spotify.
- **YouTube:** the music videos on the big screen, and the songs played in iMusela itself.
- **[nip.io](https://nip.io):** the names that let a TV's browser open the TV
  link.

## Programs it works with

- **[Equalizer APO](https://equalizerapo.com):** does the sound for the
  [Sound](sound.md) sheet's equaliser and effects. It is not part of
  iMusela and is installed separately; iMusela only writes its own file
  into Equalizer APO's settings folder.

What each service is sent is in the [Privacy Policy](../legal/PRIVACY_POLICY.md).

## Open-source software

The app is built with [Tauri](https://tauri.app) and these libraries, each
under its own license:

| Library | What it does here | License |
| --- | --- | --- |
| [tauri](https://github.com/tauri-apps/tauri), [@tauri-apps/api](https://github.com/tauri-apps/tauri) | The windows, the tray, and the pages talking to the app | Apache-2.0 or MIT |
| [tauri-plugin-single-instance](https://github.com/tauri-apps/plugins-workspace) | Only one iMusela runs at a time | Apache-2.0 or MIT |
| [windows](https://github.com/microsoft/windows-rs) | What is playing, the media keys, and the rest of Windows | MIT or Apache-2.0 |
| [wasapi](https://github.com/HEnquist/wasapi-rs) | Hearing the beat of what plays | MIT |
| [ureq](https://github.com/algesten/ureq), [native-tls](https://github.com/rust-native-tls/rust-native-tls) | Asking the services above, encrypted | MIT or Apache-2.0 |
| [serde](https://github.com/serde-rs/serde), [serde_json](https://github.com/serde-rs/json) | Settings, Continue Playing and the cache on disk | MIT or Apache-2.0 |
| [image](https://github.com/image-rs/image) | Pictures: the colours of a cover, the tray icon, the moving wallpaper | MIT or Apache-2.0 |
| [base64](https://github.com/marshallpierce/rust-base64) | Covers handed to the pages | MIT or Apache-2.0 |
| [getrandom](https://github.com/rust-random/getrandom) | The TV link's codes | MIT or Apache-2.0 |

These in turn use a few hundred smaller libraries, almost all under the MIT
or Apache-2.0 licenses (a few under BSD, ISC, Zlib, MPL-2.0 or the Unicode
license). `Cargo.lock` and `package-lock.json` list every one;
`cargo metadata` shows each one's license.

The pages are built with [Vite](https://vite.dev) and
[TypeScript](https://www.typescriptlang.org), and tested with
[Vitest](https://vitest.dev).

## Fonts

The pages use Windows' own fonts (Bahnschrift, Segoe UI, Segoe UI Emoji and
Segoe UI Symbol), which come with Windows; iMusela ships no fonts of its own.
