# Music sites in the browser (the browser companion)

Spotify and Apple Music tell Windows what they play, so iMusela follows them
by itself. Music sites in a browser name their songs less exactly, so
iMusela has a small browser extension, the companion, that reads the song
from the page and passes it on.

It works with **YouTube Music**, **SoundCloud**, **Amazon Music** and
**Bandcamp**, in Chrome or Edge.

## Adding it

1. In the tray menu, switch on **Music sites in the browser**.
2. In Chrome or Edge, open the Extensions page, turn on **Developer mode**,
   choose **Load unpacked** and pick the extension's folder. The welcome
   window has a button that shows that folder.
3. Play something on one of the sites: iMusela shows it.

## What it reads, and where it goes

- Only the music sites above: it has no access to any other page.
- Only the song: its title, artist, album, cover and where it is.
- It passes that only to iMusela on your computer, through the browser's own
  channel to installed apps (native messaging). It talks to nothing on the
  internet.

## Search and Continue Playing

When you listen on one of these sites, a song picked in iMusela's search or
Continue Playing opens on that site: YouTube Music opens the song's own
video, SoundCloud searches for it and plays the first track, and Amazon
Music and Bandcamp open their search for you to pick (see
[players.md](players.md)).

## Bandcamp

- It follows the player on an album's or a song's page, on the artist's
  Bandcamp address (`artist.bandcamp.com`), and the player at the bottom of
  bandcamp.com's own pages, such as Discover. An artist's page on a domain
  of their own is not followed.
- Bandcamp does not tell the browser which song plays, so Windows' media
  controls show the album's page title. The companion names the song, its
  artist and its cover to the browser, so Windows shows them too.
- On a compilation whose songs are titled "Artist - Song", the artist and
  the song are told apart.
