# Search plays the exact song, in the service you listen on

## Why

Picking a song in the app's search opened a *search* in Spotify (a page of
fourteen versions of the song) instead of playing the one picked. People want
the song they picked to start, in the service they are already using, without
signing in to anything.

## Goals

- Picking a search result plays that song in the service that is playing:
  Spotify, YouTube Music, SoundCloud (Amazon Music as far as it can be done).
- Nobody signs in. No account, no per-user approval by the developer.
- When Spotify is the service, the results are Spotify's own, so every result
  exists there.

## Not goals

- Reading anyone's library, playlists or likes.
- Signing in to the app.

## Anti-goals

- Pretending to be Spotify's own app, or reading a site's private internals
  through a hidden, signed-in browser window.
- Shipping a secret inside the app.

## Approaches considered

- **A (chosen): each service's own catalogue, nobody signs in.** Spotify's
  official search, run with the app's own key (client credentials) on a tiny
  Cloudflare Worker the developer owns, so the 5-user cap on signed-in users
  never applies and the secret never leaves the Worker. Browser services are
  driven through the extension, which already sits in their tabs.
- B: search inside the open tab only. No server, but no Spotify desktop app.
- C: hidden WebView2 windows signed in to each site. Google refuses sign-in
  in embedded windows, it breaks the sites' terms, passwords would be typed
  into a window with no address bar, and it is heavy. Rejected.

The user chose A.

## The design

- **Spotify.** The app sends only what was typed to the Worker
  (`GET /spotify/search?q=…`). The Worker gets a client-credentials token,
  asks Spotify's search for tracks and answers with at most ten songs: id,
  title, artists, album, a cover on Spotify's picture server. The app never
  holds a token. Picking a song opens `spotify:track:<id>`; the app then
  watches what Windows says Spotify is playing. If the song has not started
  within a few seconds it opens it again with a start time
  (`spotify:track:<id>#0:01`), which Spotify starts playing. If it still has
  not started, the app says "Opened in Spotify. Press play there."
  Without the Worker set up (or when it fails) search falls back to Apple's
  catalogue and the old behaviour.
- **YouTube Music.** The app finds the song's video on YouTube's public search
  page (title and artist only, as it already does for music videos) and the
  extension sends the YouTube Music tab to `music.youtube.com/watch?v=<id>`,
  which plays it.
- **SoundCloud.** The extension opens SoundCloud's track search in its tab and
  presses play on the first track.
- **Amazon Music.** Its web player only works signed in, so it cannot be tried
  here; the search is opened in its tab as before.

## My calls

- The Worker's address is built into the app at build time
  (`APP_SEARCH_SERVER`); a debug build may also take it from the environment,
  for tests.
- Ten results (Spotify's new limit in development mode).
- The Worker caches each search for an hour and limits each address to 30
  searches a minute, so one person cannot use up the developer's quota.

## Left to the developer

- Create the Spotify developer app (needs Premium) and deploy the Worker with
  its two secrets; `search-server/README.md` says how.
