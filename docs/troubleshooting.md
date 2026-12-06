# When something is not right

## "No lyrics for this song"

iMusela looks the song up on LRCLIB, a free, open library of lyrics, by its
title, artist, album and length.

- **The song may not be there.** New, rare or instrumental songs often are
  not. Anyone can add lyrics to LRCLIB at <https://lrclib.net>; iMusela
  finds them after a few days (a "none found" answer is kept for a few days
  so the same song is not asked about again and again).
- **Deeper lyrics search** (settings) tries harder: it tidies YouTube-style
  names ("Official Video", "ft."), allows a few seconds' difference in
  length, and settles for lyrics without times when there are none with
  them. It is on unless you switched it off.
- **Clear saved lyrics and covers** (settings) forgets every answer kept,
  so the next song is asked about afresh.

## The lyrics run early or late

If they fall further behind as the song goes on, check that **Keep lyrics in
step** is on in the settings (it is unless switched off): the lyrics are
then put right every second.

Lyrics are timed for one recording of the song; another (a radio edit, a
video's version) can be a little ahead or behind. On the big screen, with the
lyrics shown, press **]** to move them later or **[** to move them earlier, a
quarter of a second each press (with Shift, a whole second). A note at the top right says how far they are
moved. The nudge is remembered for that song, on the big screen and the
desktop alike, until "Clear saved lyrics and covers" in the settings; `\`
puts that song's lyrics back on their own timing.

## The lyrics on the desktop do not show

- **Lyrics** in the settings is off: switch it on.
- **They are on another screen:** with more than one screen, the same menu
  picks the screen they are on.
- **Something is in full screen** (a game, a film) while **Step aside for
  full screen** is on: they come back when it closes.
- **The music is paused** with **Hide while paused** on (settings,
  **Lyrics size, side and lines**).
- **The song has no lyrics** that could be found: see
  ["No lyrics for this song"](#no-lyrics-for-this-song). Spotify's DJ
  talking between songs has none either.

## iMusela does not see what is playing

iMusela follows what music players tell Windows (the same thing that shows
the song on Windows' volume flyout).

- **Spotify and Apple Music** (the apps) tell Windows by themselves.
- **YouTube Music, SoundCloud, Amazon Music and Bandcamp** in a browser need the
  browser companion: switch on **Music sites in the browser** in the settings
  and add the extension (see [browser-companion.md](browser-companion.md)).
- With several players open, **Listen to** (settings) picks which one to
  follow; **Automatic** follows the one playing.

## Picking a song in search does not play it

- In Spotify, iMusela opens the song and presses its play button. If
  Spotify was closed, it may take a moment to start; pick the song again.
- In Apple Music, iMusela opens the song's album and plays the song's row.
  If it says "Opened in Apple Music. Press play there.", press play in Apple
  Music.

## Search says "Could not search"

Search needs the internet. With Spotify playing, it asks iMusela's search
server; if that is down, it falls back to Apple's catalogue.

## The big screen shows the cover, not the music video

- Calm is on (the moon button), or the computer is on battery or Energy
  Saver: videos wait until calm is off.
- Safe mode is on: it shows no videos.
- No music video was found on YouTube for the song, or its owner does not
  allow it to play outside YouTube.
- On a TV, the address was opened by its number: open the nip.io name
  instead (see [tv-link.md](tv-link.md)).

## Too many things changed to undo one by one

**Reset all settings** in the settings (then the one line under it) puts every
setting back as it was at install: the light, the windows, the player
followed, the lyrics' size, side and lines, the TV link (TVs let in must be let in
again). Two things stay as they are: Safe mode, and the welcome, which is not
shown again. Continue Playing and the saved lyrics have their own Clear items.

## Something else

Report it from the settings: **About iMusela → Report a problem**. Please leave
out anything personal.
