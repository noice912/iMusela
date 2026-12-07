# iMusela Privacy Policy

Last updated: 7 December 2026

iMusela is a desktop app for Windows that shows what is playing on your
computer: its cover, its lyrics, its music video, and a light around the
screen. This policy says exactly what iMusela sends off your computer, to
whom, and what it keeps.

**In short:** iMusela has no accounts, no sign-in, no analytics, no
advertising and no tracking. It never sends anything about you. When it needs
something from the internet (lyrics, a cover, a music video, a search), it
sends only the song or the words needed for that one question, over an
encrypted connection, and nothing that identifies you.

## What iMusela reads on your computer

- **What is playing.** The title, artist, album, length, position and cover
  that your music player (Spotify, Apple Music, a browser tab, and others)
  tells Windows. This stays on your computer unless it is used for one of
  the questions below.
- **Your music players' windows,** through Windows' accessibility interface
  (the one screen readers use), only to press a play button or a song's row
  when you pick a song in iMusela, and to see whether Spotify's DJ is on.
  Nothing is clicked or typed, and nothing in those windows is stored or sent.
- **The browser companion** (an optional browser extension) tells iMusela
  which song a music site such as YouTube Music, SoundCloud or Amazon Music
  is playing. It talks only to iMusela on your computer.

## What iMusela sends, and to whom

Each of these happens only when it is needed, and only with what is listed.

| Sent to | When | What is sent |
| --- | --- | --- |
| [LRCLIB](https://lrclib.net) (lyrics) | A song starts, with lyrics switched on or the big screen open | The song's title, artist, album and length |
| Apple's catalogue (itunes.apple.com) | You search for a song (when you are not listening on Spotify) | The words you typed |
| Apple's catalogue | A song starts | The song's artist, to show the artist's albums |
| Apple's catalogue | You pick a song from Continue Playing that played in Apple Music | The song's artist and title, to find it again |
| iMusela's search server (see below) | You search for a song while listening on Spotify, pick a Spotify song from Continue Playing, or play a song in iMusela while signed in to the music pool | The words you typed, or the song's artist and title |
| YouTube | The big screen shows a song's music video, or a song is played in iMusela itself | The song's title and artist, to find its video; then the video's id, to play it |
| The music pool (only if you sign in to it) | You sign in from the settings' Music pool menu, a song is played in iMusela while signed in, you open your playlists on the big screen, or you sign out | The pool's own sign-in cookie, which the pool site set when you signed in there; the song's Spotify id, title and artist, to find its video; a video's id when it would not play, so the pool tries another; a playlist's id, to read its songs from Spotify through the pool. The pool gives iMusela a short-lived Spotify key for your account, used only for the row below. iMusela never sees your Spotify password: you sign in on the pool's own page. |
| Spotify (api.spotify.com, only if you sign in to the music pool) | You switch the big screen to Playlists, or open Liked Songs | The Spotify key the pool gave, to list your playlists and the songs you liked. Nothing is changed in your Spotify account, and the key is not kept on your computer. |
| Picture servers (Apple, Spotify, YouTube) | Covers and album art are shown | The address of the picture |
| GitHub (in your browser) | You pick a page from the tray's About menu | Your browser opens that page of iMusela's repository, as any visit to GitHub does. iMusela itself sends nothing. |
| nip.io | Only when a TV opens the TV link | The TV's browser asks nip.io to turn a name such as `10-0-0-20.nip.io` into the address written in it. Your computer sends nothing to nip.io. |

Every request iMusela makes to these services is encrypted (HTTPS). Each
names the app as `iMusela/<version>` and carries no cookie, account, device
identifier or anything else about you, except the music pool's sign-in and
the Spotify key it gives, sent only as the rows above say. The services above have their own
privacy policies, and see the internet address your request comes from, as
any website you visit does.

### iMusela's search server

Spotify's song search needs an app key, which cannot be put inside an
installed app. iMusela's search server, on Cloudflare Workers, holds the key
and passes your search to Spotify. It receives only the words of the search.
It keeps two things, briefly:

- **Spotify's answer to a search,** filed under the search's words alone
  (nothing about who asked), in Cloudflare's cache for up to an hour, so the
  same search is not sent to Spotify again.
- **How many searches came from each internet address in the current
  minute,** in memory, only to stop anyone flooding it. It is forgotten when
  the minute ends.

It writes no logs of searches. Cloudflare, which runs it, handles the
connection under [Cloudflare's privacy policy](https://www.cloudflare.com/privacypolicy/).

## What iMusela keeps on your computer

All of it stays on your computer and is never uploaded.

- **Settings** (which lights and windows are on, which player to follow).
- **Continue Playing:** the last 30 songs you listened to for a while
  (title, artist, album, which player, when it was last heard) and small
  copies of their covers.
- **A cache** of lyrics and video ids already found, so the same song is not
  asked about again, and of how far you nudged a song's lyrics with [ and ].
- **The TV link's code and sessions,** so a TV you let in stays let in.

You can remove each of these from the tray menu without uninstalling:
**Clear Continue Playing** (or one song: select it in the player's Continue
Playing and press Delete), **Clear saved lyrics and covers** for the cache,
and **Reset all settings** for the settings and the TV link's sessions.

Uninstalling iMusela removes the app. Its settings, Continue Playing and
cache are kept in `%APPDATA%\dev.appname.desktop` and
`%LOCALAPPDATA%\dev.appname.desktop` and can be deleted there, or by choosing
to delete the app's data when uninstalling.

## The TV link

The TV link lets a TV or another device on your home network open the big
screen in its browser. It is off until you use it, answers only devices on
your home network, and lets a device in only with the six-digit code shown
on the computer; each device that enters gets its own random session.

Today the TV link uses plain HTTP inside your home network, so the page and
the song information it carries between your computer and your TV are **not
encrypted** on your Wi-Fi. Anyone already on your home network who can watch
its traffic could see what is playing. Encrypting the TV link is being worked
on; this section will say so once it is.

## Encryption, in one place

- **Between iMusela and every internet service:** encrypted (HTTPS/TLS).
- **Between your music player and iMusela:** never leaves your computer.
- **Between the browser companion and iMusela:** never leaves your computer.
- **Between iMusela and a TV, on your home network:** not yet encrypted (see
  above).
- **Stored on your computer:** kept in your Windows user profile, protected
  by your Windows account, and not encrypted by iMusela itself.

iMusela has no servers that hold your data, so there is nothing of yours
stored anywhere else to encrypt.

## Children

iMusela does not collect personal information from anyone, of any age.

## Changes

If iMusela starts sending anything new, this policy will say so before the
version that does is released. Every change to this policy is visible in
this repository's history.

## Contact

Questions about privacy: open an issue at
<https://github.com/noice912/iMusela/issues>.
