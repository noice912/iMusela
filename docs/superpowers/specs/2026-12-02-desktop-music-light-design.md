# Desktop Music Light: what the app is

Date: 2026-12-02
Status: draft, waiting for your review
Source: the page copy and the 26-second screen recording you gave me.

The app has no name in the copy ("the app", "This app"), so this document
calls it "the app". "Afterglow" appears once in the copy as a label above the
Dock feature; I have not treated it as the app's name.

## In one paragraph

A small desktop app that follows whatever song is playing on the computer and
turns the desktop into part of the music. It starts with a light around the
edge of the screen that moves with the beat. On top of that it adds a glass
player, moving wallpaper, and synced lyrics. Every piece can be switched on or
off, and the app stays light on memory and battery.

## What you described

Each line is a requirement taken from your copy. The IDs are used by the build
plan to show which phase covers what.

### Where it listens

| ID | Requirement |
|----|-------------|
| S1 | Follows the song wherever it plays: the Apple Music app, the Spotify app, and YouTube Music, SoundCloud and Amazon Music in the browser. |
| S2 | One click at the left of the player chooses where it listens. |
| S3 | Apple Music: the light, the lyrics and the desktop player follow every song. Search and Continue Playing play right in Apple Music. |
| S4 | Spotify: follows every song. Search the whole catalog; what you pick plays straight in Spotify. |
| S5 | YouTube Music: follows the tab that plays. Search, open an artist, keep the music going from the desktop. |
| S6 | SoundCloud: tracks, artists and Continue Playing, with the light moving to every beat. |
| S7 | Amazon Music: Amazon's own lyrics, on time with the song, plus playlists, likes and the queue. Search plays right on Amazon Music. |

### What it puts on the desktop

| ID | Requirement |
|----|-------------|
| F1 | Edge light: a glow around the screen edge that moves to every beat. This is the core of the app. |
| F2 | Desktop player: a glass cover flow of the artist's albums, a player bar that stays out of the way, and a search that plays right where you listen. |
| F3 | Moving wallpaper: when a song has moving artwork or a music video, it becomes the wallpaper while the song plays, then melts back into the user's own wallpaper. |
| F4 | Synced lyrics: lyrics rise onto the desktop line by line as the song plays. |
| F5 | Icon that sings: on a Mac the Dock icon turns into the album cover, circled by a ring that beats along. On a PC the icon by the clock does the same. |
| F6 | Every screen, or just one: each display's light can be on or off separately. |
| F7 | Each feature is the user's to switch on or off. |

### How it behaves

| ID | Requirement |
|----|-------------|
| P1 | Uses less memory than Apple Music itself. |
| P2 | On battery, in Low Power Mode (Mac) or Energy Saver (Windows), it gets lighter by itself. |
| P3 | It can step aside when an app goes full screen. |
| P4 | When nothing plays it does nothing at all. |
| P5 | Runs on Mac and on PC. |

## What the recording shows

These details come from the video, not the copy. I've treated them as the look
to aim for.

- The edge light is a warm amber glow hugging all four screen edges, brighter
  at the bottom, changing strength with the music.
- A music video fills the desktop as wallpaper, slightly dimmed so the player
  stays readable.
- A large, thin clock sits at the top centre of the desktop.
- The cover flow shows about five album covers, the centre one largest and
  facing forward, the others angled away, each with a title and artist under
  it.
- The player bar is a narrow glass pill under the cover flow: transport
  buttons at the left, the current song's cover, title and artist in the
  middle, small controls at the right.
- A list of songs sits to the left of the cover flow with the current song
  highlighted in amber.
- Lyrics appear to the right of the player in bold capitals, a few words at a
  time, with earlier lines fading behind them.

## Goals

- The edge light feels tied to the music: it reacts within a frame or two of
  the beat and takes its colour from the album cover.
- It works without setup for the common case: start the app, play a song
  anywhere, the light comes on.
- It is cheap enough to leave running all day.

## Not goals

- It is not a music player. It never plays audio itself; the service the user
  already uses does.
- It does not download, store or re-serve songs, videos or lyrics beyond a
  short cache for the song that is playing.
- No accounts of its own, no sync between computers.

## What would make it a failure even if it works

- The light lags the beat or keeps pulsing to a game or a video call.
- It shows the wrong song's lyrics, or lyrics that drift out of time.
- It costs noticeable battery or frame rate while the user works or plays.
- It needs the user to sign in to several things before anything happens.

## My calls (not in your description)

You gave me the what; these are how-it-gets-made choices I made. Change any of
them.

1. **Windows first, Mac second.** This computer runs Windows 11, so Windows is
   the only version I can build and test here. Everything platform-specific
   sits behind a small seam so the Mac version replaces those parts and keeps
   the rest.
2. **Built with Tauri 2: a Rust core with web-based screens.** One codebase
   reaches both Windows and Mac, the glass player and lyrics are far easier to
   make good-looking with web tech, and it is much lighter than Electron.
   Native-per-platform would be lighter still but means writing the app twice.
3. **Browser services need a small companion browser extension.** Windows can
   tell the app that "Chrome is playing a song called X", but not which site
   it is, and it offers no search, queue or lyrics. Following the right tab
   and doing S5 to S7 needs an extension that talks to the app.
4. **Lyrics come from LRCLIB**, a free public database of time-stamped
   lyrics, for every service. Amazon's own lyrics (S7) are read from the
   Amazon Music tab by the extension.
5. **Continue Playing is the app's own history** of what it saw playing,
   replayed by opening the song in the service it came from. This works the
   same for every service and needs no sign-in.
6. **Every song gets a moving wallpaper.** When a song has no moving artwork
   or video, the app makes a slow, blurred, drifting version of the album
   cover so the feature never looks broken.
7. **Memory budget:** total memory under what Apple Music uses on the same
   machine while playing, measured side by side, with 200 MB as the working
   target. Near-zero CPU and no windows when nothing plays.

## Open questions for you

1. **The app's name.** Needed for the project folder, the installer and the
   tray icon.
2. **Apple developer account.** Apple Music catalog search and Apple's moving
   album artwork both need a key that only comes with a paid Apple Developer
   membership. Without one, Apple Music still gets the light, lyrics and
   player, but search falls back to Apple's free public search and there is no
   Apple moving artwork.
3. **Where music videos come from (F3).** Streaming services protect their
   videos, so the app can't simply lift them. The realistic sources are
   Apple's moving artwork (needs question 2) and the video already playing in
   a YouTube Music tab. This is the least certain part of the whole app and
   sits late in the plan for that reason.
