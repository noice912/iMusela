# iMusela

[![Tests](https://github.com/noice912/iMusela/actions/workflows/test.yml/badge.svg)](https://github.com/noice912/iMusela/actions/workflows/test.yml)

A music companion for Windows. Whatever is playing on your computer
(Spotify, Apple Music, YouTube Music, SoundCloud, Amazon Music, Bandcamp
and others),
iMusela gives it a stage:

- **The big screen:** the song's music video or cover, its lyrics set big
  and moving with the song as soon as it has them (with an emoji beside the
  words that have one; lyrics that run early or late can be nudged with [
  and ]), the clock, and the cover flow of the artist's albums. It fills a
  second monitor, or, on a laptop, opens in a window of its own.
- **The light:** a glow around the app's windows in the song's colours.
- **Lyrics on the desktop,** in step with the song, with their emojis too.
- **The player:** a small glass window with the song, its controls, search
  and Continue Playing (the songs you heard, and how long ago). A song you pick plays right away in the app you
  listen on, which stays minimised, and a game keeps the focus.
- **Spotify's DJ X:** start it from the player, and press the DJ's own
  button from the player or the big screen.
- **The TV link:** the big screen in a TV's own browser, on your home network.
  It is not encrypted yet, so others on your Wi-Fi could see what plays.
- **A moving wallpaper** made from the cover, behind the desktop icons.
- **A sleep timer** in the settings: the music pauses after a while, or at the
  end of the song.
- **Safe mode for kids:** swearing in the lyrics masked, no music videos, no
  emojis for grown-up words, and no songs marked explicit in search. A help,
  not a parental control: see the [Terms of Use](legal/TERMS_OF_USE.md).

## New in 3.0

The versions since 2.82, in short (every one is in the
[changelog](CHANGELOG.md)):

- **Emojis in ten more languages:** Czech, Slovak, Hungarian, Finnish,
  Greek, Russian, Ukrainian, Croatian, Serbian and Bosnian have their own
  for love, feelings, nature and everyday things, read with or without
  their accents (Greek in capitals too).
- **Safe mode in more languages:** Hungarian, Finnish, Greek (in its own
  letters and in Latin ones), Ukrainian, Croatian, Serbian, Bosnian,
  Bulgarian and Vietnamese. [The languages](docs/languages.md) has them
  all, and why some have no emojis.
- **Fixes:** lyrics starting with a byte-order mark keep their first line,
  the tray icon's tooltip keeps its lines whole, German words written with
  "ß" get their emojis, and safe mode catches "$hit" and "@ss", and a
  swear word whose accent is written apart from its letter.

## New in 2.82

The versions since 2.0, in short (every one is in the
[changelog](CHANGELOG.md)):

- **Bandcamp** joins the browser companion: an album's or a song's page, and
  bandcamp.com's own player, with its colour on the big screen's badge.
- **Lyrics in more languages** get emojis beside them: Spanish, French,
  Portuguese, German, Italian, Dutch, Turkish, Polish, Romanian, Swedish,
  Norwegian, Danish, Tagalog, Indonesian and Malay. Safe mode masks swearing
  in those, and in Korean, Russian, Czech, Slovak, Hindi and Urdu too. See
  [the languages](docs/languages.md).
- **More keys:** the mouse wheel seeks, Ctrl+C copies the song's name, A
  opens the player's albums, Home, End, Page Up and Page Down move through
  covers and search, and Shift nudges the lyrics a whole second.
- **For screen readers,** the song is said when it changes, and the
  buttons, badge, search and Recently played say what they are.
- **Smaller things:** a 90-minute sleep timer, extra-large lyrics on the
  desktop, "Paused" in the tray icon's tooltip, Help in the tray, and
  forgetting a song from Recently played or the search.
- **Fixes,** among them lyrics timed as `[mm:ss:xx]` and offset tags in
  capitals.

## New in 2.0

The hundred versions since 1.0, in short (every one is in the
[changelog](CHANGELOG.md)):

- **The sleep timer** grew: 2 hours, "15 more minutes", a countdown on the
  big screen and in the player that stops the timer when clicked, a line in
  the tray icon's tooltip, and "At the end of this song" that works with
  Repeat One.
- **Lyrics on the desktop:** one, two or three lines, hidden while paused if
  you like, and still when Windows asks for less motion.
- **More keys,** the same on the big screen and the player: 0 to 9 to go to
  a tenth of the song, T for the time left, L and G for the lyrics and the
  light, "," for the player's settings, and the seek line on the keyboard.
- **Hundreds more emojis** beside the lyrics.
- **Help for every part,** gathered in [docs](docs/README.md).
- **Fixes,** among them the moon keeping your calm choice, safe mode seeing
  through spellings like "sh1t", and the moving wallpaper keeping still when
  asked.

## Install

Download the installer from [Releases](https://github.com/noice912/iMusela/releases)
and run it. iMusela lives by the clock (click its icon for the settings); it needs Windows 10 or 11.

## Help

- [Questions people ask](docs/faq.md)
- [Which players it works with](docs/players.md)
- [The big screen](docs/big-screen.md)
- [Lyrics on the desktop](docs/desktop-lyrics.md)
- [The player](docs/player.md)
- [The light and calm mode](docs/light-and-calm.md)
- [The moving wallpaper](docs/wallpaper.md)
- [Keyboard shortcuts](docs/keyboard.md)
- [Accessibility](docs/accessibility.md)
- [Every setting](docs/settings.md)
- [Safe mode for kids](docs/safe-mode.md)
- [The sleep timer](docs/sleep-timer.md)
- [The big screen on a TV](docs/tv-link.md)
- [Music sites in the browser](docs/browser-companion.md)
- [When something is not right](docs/troubleshooting.md)
- [Where iMusela keeps your things](docs/your-files.md)
- [Credits](docs/credits.md): the services and open-source libraries it uses

All the guides, grouped, are in [docs](docs/README.md).

## Privacy

No accounts, no analytics, no tracking. iMusela sends only what each
question needs (a song's name to find its lyrics, the words of a search),
always encrypted. See the [Privacy Policy](legal/PRIVACY_POLICY.md) for
exactly what goes where.

## Versions

Every release is tagged `vX.Y.Z`; what each one changed is in the
[changelog](CHANGELOG.md). See [SECURITY.md](SECURITY.md) for which versions
are safe to use and how to report a security problem.

## Legal

- [License](LICENSE): all rights reserved. The code is here to be read; it
  may not be copied or reused without permission.
- [Terms of Use](legal/TERMS_OF_USE.md): using the app, including adult
  content and use by minors.
- [Terms of Service](legal/TERMS_OF_SERVICE.md): iMusela's search server.
- [Privacy Policy](legal/PRIVACY_POLICY.md)

iMusela is not made, endorsed or supported by Spotify, Apple, Google,
SoundCloud or Amazon. Their names belong to their owners.

## Building

Rust (stable), Node.js 22 or later, and the Tauri 2 prerequisites for Windows.

```powershell
npm install
npm test
cargo test --workspace
npm run release
```

`npm run release` builds the installer into `installer/`. Spotify search
needs a search server of your own (see [search-server](search-server/README.md))
and its address in `APP_SEARCH_SERVER` when building; without one, search
uses Apple's catalogue. The Music pool menu shows only in a build given the
pool site's address in `APP_POOL_SITE`.

On a Mac: `scripts/build-mac.sh`; see [docs/mac.md](docs/mac.md).
