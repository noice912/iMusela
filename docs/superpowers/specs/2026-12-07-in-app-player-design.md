# Playing in iMusela (the in-app player)

## Why
iMusela hands every song to another player (Spotify, Apple Music, a music
site in the browser). The owner wants a choice that plays the song inside
iMusela itself, the way their Spotify pool site does for friends without
Premium: the song's video from YouTube, with sound.

## Goals
- A new play-on choice, **iMusela**, beside Spotify, Apple Music and the sites.
- Picking a song with it plays the song's YouTube video, with sound, in a
  window of iMusela's own that is never shown. No account needed.
- What it plays shows everywhere a player shows (big screen, player, tray,
  history), and its buttons work: play, pause, seek; previous starts the song
  again; the sleep timer pauses it.
- A video YouTube will not play outside its site is skipped for the next one.

## Non-goals (this version)
- Spotify Premium through Spotify's own player in iMusela (needs Widevine and
  a Premium sign-in; the test copy showed Widevine works, so it is the next step).
- Signing in to the pool site (its better video matching and backups).
- A queue: when the song ends, nothing follows.

## Anti-goals
- Sound from a test copy (debug builds always play muted).
- Anything shown on screen or taking focus when a song starts.
- A second, ghost session for the same song (the window's own media session).

## Approaches
1. **A hidden window with YouTube's embedded player (chosen).** The big screen
   already drives the same player (youtube-nocookie, postMessage). Works with
   no account; nothing new is installed.
2. Play inside the player window. It may be closed; the song would stop.
3. Spotify's Web Playback SDK. Premium only; that is the later step.

## Design
- core: `inapp` (the session it makes, its id and name), `video::song_videos`
  (up to five ids for a song), `open::PLAY_ON` gains `imusela`.
- page `engine/`: the embedded player, told by events what to play and what
  to do, telling the app by commands where it is.
- src-tauri `engine.rs`: builds the window when first needed, folds its
  report into the sessions, and takes the commands meant for it.
