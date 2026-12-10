# Changelog

One minor version per change: a feature, a fix or a page of help. 1.0.0
marks the first hundred, 2.0.0 the second, and 3.0.0 the hundred and three
after that: 2.1.0 to 2.82.0, its fixes 2.82.1 to 2.82.4, and 2.83.0 to
2.99.0. The installer is still not signed (Windows may warn before it
runs), and the app updates itself only from its own computer's updates
folder; both are still to come.

## 3.27.0 (2026-12-10)

### Added
- **The big screen in a window, for laptops.** With one monitor, the big screen now opens in a window of its own, on to begin with: move it, resize it, maximise or minimise it, and find it in the taskbar and Alt-Tab. It opens where you left it (the first time, in the middle of the screen), never smaller than 900 by 560, and without taking the keyboard from what you are doing. Its close button switches it off; **Big screen in a window** in the settings brings it back. **Big screen filling this monitor** (once "Big screen on this monitor") still fills the screen under your windows instead. With two monitors nothing changes.

## 3.26.1 (2026-12-08)

### Fixed
- **Next works on playlists and albums played in iMusela.** With sound on, Windows also lists iMusela's hidden player window as a browser ("Edge"), and iMusela followed that in place of its own player, so Next reached a page that could not skip. While a song plays in iMusela, that entry is now left out. Songs ending on their own already moved on.

## 3.26.0 (2026-12-07)

### Added
- **Playlists.** While signed in to the music pool, the big screen's Continue Playing heading switches to Playlists: your Spotify playlists, with Liked Songs first. Each opens in the album sheet and plays in iMusela, one song after another; Next, Previous and the end of a song move through the list, and a song with no video is skipped. Safe mode leaves explicit songs out. Big screen only for now.
- **A queue for the in-app player.** Playing an album in iMusela now queues the whole album, not just its first song.

### Privacy
- The privacy policy lists Spotify: only while signed in to the music pool, iMusela asks Spotify for your playlists and liked songs with the short-lived key the pool gives.

## 3.25.0 (2026-12-07)

### Added
- **Music pool.** With an invite to the owner's music pool, the settings show Music pool: sign in on the pool's own page, in a window of iMusela's, and songs played in iMusela use the pool's videos, its better match for the song, with backups when YouTube will not play one outside its site. iMusela keeps no password, and Sign out ends it. The menu shows only in builds given the pool's address.

## 3.24.0 (2026-12-07)

### Added
- **Play in iMusela.** A new choice over the search results, beside Spotify, Apple Music and the music sites: the song you pick plays inside iMusela itself, with no other app and no account. Its video from YouTube plays with its sound in a window of iMusela's own that never shows, and the big screen, the player, the lyrics and Continue Playing follow it like any player. A video YouTube will not play outside its site is skipped for the next.

## 3.23.1 (2026-12-06)

### Fixed
- Also play on notices an output, or the speakers it copies from, that stops answering while nothing plays, and tries it again, rather than going on saying it is playing.

## 3.23.0 (2026-12-06)

### Added
- Also play on: everything your speakers or headphones play also plays on the other outputs you tick, such as a TV or a second pair of speakers, each with its own delay (0 to 500 ms, to line them up) and volume. It is the last part of the Sound sheet and works with or without Equalizer APO. Each output says whether it is playing, not connected or trying again; one that fails or is unplugged is tried again by itself, and the copies never drift apart over a long evening. It never plays on the output it copies from or on a virtual cable.

## 3.22.0 (2026-12-06)

### Added
- Sound: an equaliser and five effects for your speakers or headphones, on a new sheet on the big screen (the sliders button beside the volume, E, or Sound... in the settings). Choose 10 bands you can move or 31 fixed ones and drag them on a curve drawn in the song's colours; add Bass Boost, Fidelity, Ambience, Surround and Dynamic Boost; start from ten presets or save your own. It works through Equalizer APO, which is free and installed separately; the sheet says when it is missing or not set up for the output chosen. If RigControl's equaliser is on too, the sheet says so and can start from it.

## 3.21.1 (2026-12-06)

### Fixed
- The big screen stays under your other windows, just over the desktop. Clicking it, or typing in its search, no longer brings it over the apps you have open, so you can use them while it plays. With only one monitor it also leaves the taskbar free.

## 3.21.0 (2026-12-06)

### Added
- An album's songs on the big screen. Click the middle album on the shelf for its songs, in the album's order: click one to play it, or **Play album** to play from the first, in the app chosen to play on. A card at the side still turns the shelf to it. ↑ ↓ move between the songs and Esc closes them.
- Spotify plays a song found in Apple's catalogue itself, found again in Spotify's own, rather than opening a search for it.

## 3.20.1 (2026-12-06)

### Fixed
- The big screen's buttons stopped working after a while, until the page was reloaded. An invisible holder for the emojis' outlines, added once a line with a traced emoji came up, was stretched over the whole screen and took every click. It now takes no room and no clicks, and neither do the glass's own holders.

## 3.20.0 (2026-12-06)

### Added
- Sparks: another way to draw the light around the big screen. Tick **Light**, then **Sparks**, in the settings and the glow becomes a ragged edge that licks in and out along the sides, with sparks rising off it and drifting in until they go out. It keeps the song's colours and moves with the music: it reaches further on each beat, a beat throws off a burst of sparks, and louder music makes more. Calm mode makes a third as many; with Windows' animation effects off the light stays the smooth glow.

## 3.19.0 (2026-12-06)

### Added
- A volume slider on the big screen's bar, beside the time. It sets how loud the app playing is, as that app's own slider in the Windows volume mixer does: the computer's volume and other apps stay as they are. Drag it or turn the mouse wheel over it; click the speaker, or press M, to mute and unmute the app. A change made in the mixer shows on the slider within a couple of seconds.

## 3.18.0 (2026-12-06)

- In the big screen's Continue Playing, the song playing is now a pill of glass in its own colours, standing a little out of the list, with its bars moving and a light passing over it now and then.
- The songs played before fade a little the further down the list they are, and come up full when pointed at.

## 3.17.1 (2026-12-06)

- Fixed: since 3.15.0 the moving bars by the playing song in the big screen's Continue Playing stood at a third of their height. The new card shown while a song starts had redefined their animation; its bars have their own now.
- A test now fails if any of the big screen's animations is defined twice.

## 3.17.0 (2026-12-06)

- Search can now play the songs it finds on an app you choose: Auto (the app you listen on, as before), Spotify, Apple Music, YouTube Music, SoundCloud, Amazon Music or Bandcamp (the sites through the browser companion).
- On the big screen the choice is a row of chips over the results; in the player, a menu beside the field. The field says what it searches ("Search Spotify"), and the choice is kept, shared by both.
- Songs to play on Spotify are looked for in Spotify's catalogue, so each one found is one Spotify can play; for the others, Apple's.
- Changing the app looks again for what was typed.

## 3.16.0 (2026-12-06)

- The big screen's search now opens just above the media bar, what it finds growing up above the field.
- The songs found are tiles with their covers, six to a row, each saying "Song · artist"; ↑ ↓ move a row at a time among them.
- While it looks, blank tiles with a light passing over them stand in for the songs to come.

## 3.15.0 (2026-12-06)

- A song picked on the big screen, from search or Continue Playing, now comes up in the middle on a card of glass while it starts: its cover, title and artist, and a pill saying which app it is starting on, with moving bars.
- The pill then says it is playing, and the card goes; if the app needs play pressed, or the song could not start, the pill says so and stays longer.

## 3.14.1 (2026-12-06)

- A test of the big screen's shelf still expected flat cards while dragging; it now expects them to turn part way, as they do.

## 3.14.0 (2026-12-06)

- Every album on the big screen's shelf is now a card of glass: the cover, its name under it, and its year and what it is (album, single or EP).
- The cards beside the middle one turn a little to face it, in depth, and the middle card floats as a whole.

## 3.13.0 (2026-12-06)

- Two new ways in for the big screen's lyrics: words that streak in from the side, smeared with speed, and words that punch in and stop dead with a jolt.
- Two new ways out: the line is drawn back a touch, then smeared off to the right or the left, the blur running only along the way it goes.

## 3.12.0 (2026-12-06)

- The big screen's lyrics now build up as the song goes: the lines already sung stay stacked above the one being sung, smaller and fainter the further back, and the stack glides up as each line ends.
- Each word lights up for a moment as it is sung, then settles.
- With the clock showing, the stack keeps two lines, clear of the clock; with the clock hidden, four.

## 3.11.1 (2026-12-05)

### Fixed

- Arranging the big screen: the albums' frame covered the whole screen, over
  every other part's frame, so whatever you grabbed moved the albums. It now
  goes round the covers only, and a smaller part's frame is always over a
  bigger one's. The Done bar stays on top of every frame.
- Continue Playing stays over the albums, however they are arranged.

## 3.11.0 (2026-12-05)

### Added

- Ways in that never run out: every other line of the lyrics, on the big
  screen and on the desktop, comes in a way made for that line alone, from
  where its words start and the curve they take to how they turn, flip,
  grow, lean, blur and glow, how long they take and how they ease. No two
  lines come in alike, and a song comes in the same way each time it plays.
  With animations off in Windows, or while paused, the words simply appear.

## 3.10.0 (2026-12-05)

### Changed

- Glass that bends the light on the big screen: each pane (the clock, the
  bar, the list, the buttons, the sheets) has a lens cut to its own size and
  corners, so its rounded edge bends what is behind it in towards the middle
  and splits it into colours a little, as thick glass does. Their rims catch
  the light from the top left, and the glass has a fine grain. A TV's
  browser keeps the simpler panes.
- The player's glass has the same lit rim and grain.

## 3.9.0 (2026-12-05)

### Added

- Arranging the lyrics on the desktop: **Arrange the lyrics**, in the
  settings under **Lyrics size, side and lines**, puts a frame around them.
  Drag it anywhere on their screen, pull its corner to resize them, and
  Done keeps the place for next time. They take the mouse only while they
  are arranged; afterwards clicks go through them again.

### Changed

- The lyrics window now covers the part of the screen the taskbar leaves
  free (it was the lower right only), so the lines can go anywhere. Where
  they start and how big they are is unchanged.

## 3.8.0 (2026-12-05)

### Added

- Arranging the player: **Arrange**, under the player's settings switches,
  puts a frame around every part (the panel, Listen to, the cover, the song,
  the controls, the seek line, Search and Settings). Drag, resize, Done,
  Cancel and Reset all work as on the big screen, and the player stays open
  while you arrange it.
- In a small window the arrange bar sits out of the way, and a small part
  shows its name only when pointed at or chosen.

## 3.7.0 (2026-12-05)

### Added

- Arranging the big screen: the new arrange button at the top right (or A)
  puts a frame around every part (the clock, the buttons, Continue Playing,
  the albums and their dots, the lyrics and the media bar). Drag a frame to
  move its part and its corner to resize it; a double click puts it back,
  and with a frame chosen the arrows move it and + and - resize it. Done
  (or Enter) keeps the layout for next time, Cancel (or Esc) goes back, and
  Reset all puts everything where it started.

## 3.6.0 (2026-12-05)

### Changed

- The emojis beside the lyrics are drawn as outlines in the song's colour:
  the album's on the desktop, the lyrics' second colour on the big screen.
  Most are Windows' own line art (Segoe UI Symbol), stroked in that colour;
  the newer ones it has none for are traced from the colour emoji, inside
  lines and all, in the same colour.

## 3.5.0 (2026-12-05)

### Added

- **Keep lyrics in step**, in the settings and on unless switched off: while
  a song with lyrics plays, the lyrics on the desktop and the big screen
  are told where it is every second and put themselves right. Before, they
  were told only when the player reported, and could fall further behind
  as the song went on.

### Fixed

- Windows slows the timers of a page it thinks is out of sight, and after
  five minutes wakes them only once a minute, which could leave the lyrics
  behind the song. Every window now runs without that slowdown.
- The big screen no longer sets the line again each time it is told where
  the song is; only a new line (or a jump to one) does.

## 3.4.0 (2026-12-05)

### Fixed

- On the big screen, a word with an emoji never came in as its line was
  sung, so those words (and their emojis) were missing from the lyrics. The
  words now come in by their place in the line. The fault had been there
  since emojis were added in 0.27.0.

## 3.3.0 (2026-12-05)

### Changed

- The big screen shows the lyrics by itself whenever the song has them, with
  no button to press, and goes back to the cover flow a few seconds into a
  song that has none. The lyrics button (or L) still swaps them, for that
  song only: the next one shows its own lyrics again. The big screen no
  longer remembers the lyrics view between openings; it still remembers
  whether the clock beside them is hidden.

## 3.2.0 (2026-12-05)

### Added

- The lyrics on the desktop have emojis too: a word that has one gets it
  beside it, as on the big screen, with nothing to switch on. In safe mode
  the grown-up words get none, and switching safe mode redraws the lines
  on screen at once.

### Changed

- The emoji list moved from the big screen's code to the code both lyrics
  share (src/lib/emoji.ts).

## 3.1.0 (2026-12-05)

### Changed

- The settings moved from the tray icon's menu to the big screen. Clicking
  iMusela's icon by the clock (either button) opens the big screen, over
  this monitor when there is only one, with the settings showing. On the
  big screen, a Settings button at the top right, or S, opens and closes
  them. They hold every line the menu had, in the same order: switches show
  a filled ring when on, ↑ and ↓ move between the lines, and Esc or a click
  elsewhere closes them. They are not on a TV.
- The guide to every setting is now docs/settings.md, and the help pages
  point to the settings instead of the tray menu.

## 3.0.0 (2026-12-05)

### Changed

- The README says what is new in 3.0: emojis in ten more languages, safe
  mode in nine more, and the fixes since 2.82. The changelog's opening says
  what 3.0.0 marks.

## 2.99.0 (2026-12-05)

### Changed

- The languages help page says why Korean, Vietnamese, and Hindi and Urdu
  have safe mode but no emojis, and which have none yet (Bulgarian, and
  Serbian in its own letters). Its table says where a language counts in
  its own letters, in Latin ones, or both.

## 2.98.0 (2026-12-05)

### Added

- Safe mode masks Bulgarian swearing ("майната", "копеле", "шибан",
  "лайно"); what it shares with Russian and Serbian was masked already. A
  mother ("майка") is left alone.

## 2.97.0 (2026-12-05)

### Changed

- The safe mode help page said what it masks in a sentence that read as
  if the spellings that get past filters ("fuk", "sh!t") were left alone.
  It now says plainly that they are masked, what is left alone, and links
  the languages page.

## 2.96.0 (2026-12-05)

### Fixed

- Safe mode missed a swear word whose accent was written apart from its
  letter (an "o" followed by an accent mark, as some lyrics keep "ó"): the
  mark split the word in two. It now stays in its word, the word is masked,
  and no mark is left over a star.

## 2.95.0 (2026-12-05)

### Added

- Croatian, Serbian and Bosnian words have emojis beside the lyrics, in
  Latin letters ("ljubav" ❤️, "zvijezde" ⭐, "kiša" 🌧️). "Đ" is read as
  "dj", the way it is written without it, so "anđeo" and "andjeo" are both
  an angel 😇. Safe mode leaves kisses and the devil without one.

## 2.94.0 (2026-12-05)

### Added

- Safe mode masks Croatian, Serbian and Bosnian swearing ("jebote",
  "sranje", "kurac"), in Latin letters and in Serbian's own ("јебем",
  "срање"). Speech ("govor") and love are left alone.

## 2.93.0 (2026-12-05)

### Added

- Safe mode masks Vietnamese swearing ("đéo", "địt", "lồn", and "vcl" or
  "đm" in letters), written with its tone marks. Without them the same
  letters are everyday words ("đi" is to go, "lon" a can), so those are
  left alone.

## 2.92.0 (2026-12-05)

### Added

- Ukrainian words have emojis beside the lyrics ("кохання" ❤️, "зірки" ⭐,
  "сніг" ❄️), alongside the words it shares with Russian ("небо" 🌌).
  Safe mode leaves kisses and the devil without one.

## 2.91.0 (2026-12-05)

### Added

- Russian words have emojis beside the lyrics: love, feelings, nature and
  everyday things ("любовь" ❤️, "звёзды" ⭐, "море" 🌊), written with "ё"
  or with "е" as lyrics often have it. Safe mode leaves kisses, death, the
  devil, beer, wine and vodka without one.

## 2.90.0 (2026-12-05)

### Added

- Safe mode masks Ukrainian swearing where it is spelled its own way
  ("йобаний", "піздець", "їбати", "гівно"), in its endings; what it
  shares with Russian was masked already. Chicks ("курчата") are left
  alone.

## 2.89.0 (2026-12-05)

### Added

- Greek words have emojis beside the lyrics: love, feelings, nature and
  everyday things ("αγάπη" ❤️, "θάλασσα" 🌊, "αστέρια" ⭐), with or without
  their accents and in capitals too. Safe mode leaves kisses, death, the
  devil, beer and wine without one.

## 2.88.0 (2026-12-05)

### Added

- Safe mode masks Greek swearing ("μαλάκα", "γαμώτο", "σκατά"), with or
  without its accents (lyrics in capitals leave them off), and as lyrics
  write it in Latin letters ("malakas", "gamoto"). A wedding ("γάμος") and
  a groom ("γαμπρός") are left alone.

## 2.87.0 (2026-12-05)

### Added

- Finnish words have emojis beside the lyrics: love, feelings, nature and
  everyday things ("sydän" ❤️, "tähdet" ⭐, "lumi" ❄️), read with or
  without their accents. Safe mode leaves kisses, death, the devil, beer
  and wine without one. "Meri" (sea) and "raha" (money) have none: Hindi
  lyrics use both words for other things.

## 2.86.0 (2026-12-05)

### Added

- Safe mode masks Finnish swearing ("vittu", "perkele", "saatana",
  "paska"), in its endings. The Italian "perse" (lost) is left alone.

## 2.85.0 (2026-12-05)

### Added

- Hungarian words have emojis beside the lyrics: love, feelings, nature and
  everyday things ("szív" ❤️, "tűz" 🔥, "csillagok" ⭐), read with or
  without their accents. Safe mode leaves kisses, the devil and wine
  without one. "Halál" (death) has none: read without its accents it is
  "halal".

## 2.84.0 (2026-12-05)

### Added

- Safe mode masks Hungarian swearing ("bazmeg", "kibaszott", "seggfej"),
  in its endings and with or without its accents. A bass ("basszus"), a
  deer ("szarvas") and love ("szerelem") are left alone.

## 2.83.0 (2026-12-05)

### Added

- Czech and Slovak words have emojis beside the lyrics: love, feelings,
  nature and everyday things ("láska" ❤️, "hvězdy" ⭐, "slnko" ☀️), read
  with or without their accents. Safe mode leaves kisses, death, the devil
  and beer without one. A word Polish already has, or one that means
  something else there ("plac" is a square), is left as it was.

## 2.82.4 (2026-12-05)

### Fixed

- Safe mode missed a sign standing in for a word's first letter ("$hit",
  "@ss"), though it caught the same signs later in a word ("sh!t", "a$$").
  A sign before a letter now starts the word; before anything else, as in
  "$5" or "@ the club", it stays as it was.

## 2.82.3 (2026-12-05)

### Fixed

- German words written with "ß" got no emoji: older lyrics spell "Kuss" as
  "Kuß", as German did before 1996. "ß" is now read as "ss", capital or not.

## 2.82.2 (2026-12-05)

### Fixed

- The tray icon's tooltip could run past what Windows keeps (127 of its
  units, where an emoji takes two): a long song name, paused, with the
  sleep timer set, lost the end of the sleep timer's line, and a name of
  emojis lost "Paused" too. The name now gives way, so the lines under it
  are always whole.

## 2.82.1 (2026-12-05)

### Fixed

- Lyrics whose text starts with a byte-order mark, as Notepad and some
  lyrics tools save it, lost their first line, or their offset tag when
  that came first. Both are read now.

## 2.82.0 (2026-12-05)

### Documentation

- The read-me says what is new since 2.0, in short: Bandcamp, lyrics in
  more languages, more keys, screen readers, smaller things and fixes.
- The changelog's opening says what 2.82.0 marks, and that 2.82.1 to
  2.82.4 are fixes to it.

## 2.81.0 (2026-12-05)

### Added

- Safe mode masks Romanian swearing ("căcat", "muie", "târfă"). Words that
  are harmless elsewhere when written without their accents are left
  alone: the Tagalog "pula" (red), the Italian "curva" (a bend) and the
  English "curve".

## 2.80.0 (2026-12-05)

### Added

- Romanian words get their emojis beside the lyrics ("dragoste" ❤️,
  "stea" ⭐, "zăpadă" ❄️), read with or without their accents, and with
  "ș" and "ț" written either with a comma below or the older cedilla.
  In safe mode the grown-up ones (kisses, death, the devil, drink) have none.

## 2.79.0 (2026-12-05)

### Added

- Safe mode masks swearing in Czech and Slovak ("kurva", "do prdele",
  "zmrd"), with and without the accents. A Danish or Norwegian "kurv" (a
  basket) is left alone, and so is "vole" ("mate").

## 2.78.0 (2026-12-05)

A new guide, docs/languages.md, says what iMusela does in each language: lyrics in any (shown as written, never translated), and a table of which languages get emojis beside the lyrics and which safe mode understands, with why some look-alike words are left out. It is listed in the guides' index.

## 2.77.0 (2026-12-05)

Safe mode masks Indonesian and Malay swearing too ("bangsat", "bajingan", "ngentot", "jancuk" and more), in the lyrics and in song names. "Anjing" and "asu", which are first of all a dog, are left alone. The safe-mode guide and the questions page list the language.

## 2.76.0 (2026-12-05)

Indonesian and Malay words get their emojis beside the lyrics too: love ("cinta") and the heart, tears and smiles, dreams, kings and queens, fire, the moon, the sun and the stars, the sea, flowers, dancing, songs, animals and more ("hati" ❤️, "bintang" ⭐, "pelangi" 🌈). In safe mode the grown-up words ("cium", "ciuman", "kematian", "setan", "bir") get none.

## 2.75.0 (2026-12-05)

Tagalog words get their emojis beside the lyrics too: love ("mahal") and the heart, tears and smiles, dreams, kings and queens, fire, the moon, the sun and the stars, the sea, flowers, dancing, music, animals and more ("puso" ❤️, "bituin" ⭐, "bulaklak" 🌸). "Pera" (money) is left without one, as it is the Spanish for a pear. In safe mode the grown-up words ("halik", "kamatayan", "demonyo", "serbesa", "alak") get none.

## 2.74.0 (2026-12-05)

On a TV (the TV link), Shift+Delete in the big screen's search does nothing, and its rows no longer offer it, as with Delete in Recently played (2.73.0): the TV link cannot change the computer's list.

## 2.73.0 (2026-12-05)

On a TV (the TV link), Delete on a song of Recently played does nothing, and the rows no longer offer it: the TV link cannot change the computer's list, so since 2.72.0 the key only gave a quiet error there.

## 2.72.0 (2026-12-05)

On the big screen, Delete forgets the song of Recently played reached with Tab, as it does in the player, and the next song takes the keyboard. The rows say so when pointed at; docs/keyboard.md and docs/continue-playing.md list it.

## 2.71.0 (2026-12-05)

A lyrics file's offset tag, which says how early or late all its lines are, is read however it is written ([offset:], [Offset:] or [OFFSET:]); before, only the lower-case one was, and such lyrics ran early or late. Also: the test for 2.70.0's colon times is written on one line again.

## 2.70.0 (2026-12-05)

Lyrics timed with a colon before the hundredths ([01:02:50] rather than [01:02.50]), as some lyrics files write them, are read; before, every such line was left out and the song showed no lyrics. Word-by-word times written that way are taken out as the others are.

## 2.69.0 (2026-12-05)

Pointed at, the tray icon's tooltip says "Paused" under the song's name while it waits, so it no longer looks as if the song were still playing. A long name is still cut to fit, but "Paused" and the sleep timer's line always show whole. The tooltip's text is now made in the core, with tests.

## 2.68.0 (2026-12-05)

The songs of Recently played on the big screen can be reached with Tab and played with Enter or Space, as a button can; the one reached shows a ring. Before, they could only be clicked. docs/keyboard.md and docs/accessibility.md say so.

## 2.67.0 (2026-12-05)

In the player's and the big screen's search and Continue Playing, a screen reader says "Explicit" for the small E before an explicit song's title, rather than the letter, and no longer reads the initial shown in place of a missing cover before the song's name. Noted in docs/accessibility.md.

## 2.66.0 (2026-12-05)

The questions page (docs/faq.md) answers which music sites in the browser are followed, which languages safe mode understands, and why a word may have no emoji; its sleep timer answer names every choice (an hour and a half too) and "15 more minutes". The 2.65.0 entry below now says more exactly why the search fields needed a name.

## 2.65.0 (2026-12-05)

The search fields of the player and the big screen are named "Search for a song" for screen readers; before, the only name was the hint shown while the field is empty, which not every screen reader takes as its name. Noted in docs/accessibility.md.

## 2.64.0 (2026-12-05)

The big screen's coloured badge, beside the play buttons, is read by a screen reader as where the song plays ("Playing on Spotify", or "Nothing playing"); before, it was only a colour with a tooltip. Noted in docs/accessibility.md.

## 2.63.0 (2026-12-05)

The player's button that shows the app followed now says what it opens: a screen reader reads it as "Listen to (now Spotify)", not just "Spotify", and its tooltip says the same. Noted in docs/accessibility.md.

## 2.62.0 (2026-12-05)

Norwegian and Danish words get their emojis beside the lyrics too: love and the heart, tears and smiles, dreams, kings and queens, fire, the stars, flowers, the mountains, animals and more ("kjærlighet" ❤️, "stjerner" ⭐, "sommerfugl" 🦋). Their "æ" is read as "ae", so "kjærlighet" and "kærlighed" are found as written. In safe mode the grown-up words ("kys", "død", "djevel", "djævel") get none.

## 2.61.0 (2026-12-05)

Swedish words get their emojis beside the lyrics too: love and the heart, tears and smiles, dreams, the queen, fire, the stars, the sea, flowers, dancing, animals and more ("kärlek" ❤️, "stjärnor" ⭐, "fjäril" 🦋). Words that read as English ones ("hast", "öl", "kung", "måne", "sång") are left without one. In safe mode the grown-up words ("kyss", "döden", "djävul") get none.

## 2.60.0 (2026-12-05)

Polish words get their emojis beside the lyrics too: love and the heart, tears and smiles, dreams, kings and queens, fire, the moon, the sun and the stars, the sea, flowers, dancing, music, animals and more ("miłość" ❤️, "gwiazdy" ⭐, "słońce" ☀️), read with their "ł" and marks. In safe mode the grown-up words ("pocałunek", "śmierć", "diabeł", "piwo", "wino") get none.

## 2.59.0 (2026-12-05)

Turkish words get their emojis beside the lyrics too: the heart, tears and smiles, dreams, kings and queens, fire, the sun and the stars, the sea, flowers, music, animals and more ("kalp" ❤️, "yıldız" ⭐, "çiçek" 🌸). Turkish letters are read as they are written: the dotless "ı" counts as "i" (as do Polish "ł" as "l" and Danish and Norwegian "ø" as "o"). In safe mode the grown-up words ("öpücük", "ölüm", "şeytan", "bira", "şarap") get none. "Aşk" is left without one, as it would read as the English "ask".

## 2.58.0 (2026-12-05)

Safe mode masks Tagalog swearing too ("putangina", "tangina", "gago", "pakyu" and more), in the lyrics and in song names. "Bobo" (silly) and Lady Gaga are left alone.

## 2.57.0 (2026-12-05)

The big screen's list of keys ("?") names the search's own keys too: Page Up and Page Down for the first and the last song found, and Shift+Delete to forget a song played before.

## 2.56.0 (2026-12-05)

The browser companion follows the player at the bottom of bandcamp.com's own pages, such as Discover, as well as the artists' album and song pages (extension 0.3.1). Those pages name the song to the browser themselves, but their player is not part of the page, so where the song is, its length and whether it plays are read from the bar; the bar's clock ticking along wakes nothing, and play, pause, a new song or a jump do.

## 2.55.0 (2026-12-05)

Safe mode no longer masks "kamina", "kamine" and "kaminey" (a rascal: teasing more than swearing, and a film's name), which 2.54.0 listed by mistake. The safe-mode guide's list of languages is wrapped to fit again.

## 2.54.0 (2026-12-05)

Safe mode masks Hindi and Urdu swearing as lyrics write it in Latin letters ("chutiya", "bhenchod", "bhosdike", "gaand" and more), in the lyrics and in song names. Names that only look alike, such as Randi, Lund and Lauda, are left alone. Also: a word listed twice in the Norwegian and Danish words is listed once.

## 2.53.0 (2026-12-05)

Safe mode masks Norwegian and Danish swearing too ("faen", "jævla", "fitte", "pikk" and more), in the lyrics and in song names.

## 2.52.0 (2026-12-05)

Safe mode masks Swedish swearing too ("jävla", "knulla", "fitta", "kuk" and more), in the lyrics and in song names. Words that are also English ones, such as "fan" and "skit", are left alone.

## 2.51.0 (2026-12-05)

Dutch words get their emojis beside the lyrics too: love and the heart, tears and smiles, dreams, kings and queens, fire, the moon, the sun and the stars, the sea, flowers, dancing, music, animals and more ("liefde" ❤️, "sterren" ⭐, "bloemen" 🌸). In safe mode the grown-up ones ("kus", "dood", "duivel", "wijn") get none. docs/emojis.md lists Dutch.

## 2.50.0 (2026-12-05)

In the big screen's search, Shift+Delete forgets the song of Continue Playing chosen (as Delete does in the player's; on the big screen Delete stays the search field's own). The list comes again without it, with the next song chosen. Its rows say so when pointed at, and docs/keyboard.md and docs/continue-playing.md list it.

## 2.49.0 (2026-12-05)

In the big screen's search, Page Up and Page Down choose the first and the last song of the list, as Home and End do in the player's (on the big screen Home and End stay the search field's own). Listed in docs/keyboard.md.

## 2.48.0 (2026-12-05)

In the player, A opens the artist's albums and closes them again, as "," does the settings; the albums button names its key. Listed in docs/keyboard.md.

## 2.47.0 (2026-12-05)

Safe mode masks Russian swearing too, in all its endings ("нахуй", "пиздец", "ёбаный", "блядь", "сука"), in the lyrics and in song names. Words that only look alike, such as "хлеба" (bread), are left alone.

## 2.46.0 (2026-12-05)

Safe mode masks Turkish swearing too ("siktir", "orospu" and the words built on them, "piç", "amk" and slurs), in the lyrics and in song names.

## 2.45.0 (2026-12-05)

Safe mode masks Polish swearing too, in all its endings ("kurwa", "skurwysyn", "spierdalaj", "zajebisty"), in the lyrics and in song names. Words that only look alike, such as "chleba" (bread), are left alone.

## 2.44.0 (2026-12-05)

Safe mode masks Dutch swearing too ("klootzak", "kut", "neuken" and slurs), in the lyrics and in song names. Words that only contain one, such as the band Kutless or "lullig" (silly), are left alone.

## 2.43.0 (2026-12-05)

Bandcamp is named wherever the music sites are listed: the players table (with what a song picked in search does there), troubleshooting, the README and the welcome window. The measurements page says how far Bandcamp was tried: in public album pages with the sound muted, not yet from the installed extension.

## 2.42.0 (2026-12-05)

The big screen's badge, which says where the song plays, is Bandcamp's own blue while you listen on Bandcamp, as it is Spotify's green or SoundCloud's orange for those. The colours now live in their own small module, with a test for each.

## 2.41.0 (2026-12-05)

The browser companion follows **Bandcamp** (extension 0.3.0): the player on an album's or a song's page on an artist's `bandcamp.com` address.

- Bandcamp does not tell the browser which song plays, so the companion names the song, its artist, album and cover to the browser; Windows' media controls show them too.
- On a compilation whose songs are titled "Artist - Song", the artist and the song are told apart.
- A song picked in the search or Continue Playing while you listen on Bandcamp opens Bandcamp's search for it, where you pick.

If you loaded the extension before, press its reload button on the Extensions page to get Bandcamp.

## 2.40.0 (2026-12-05)

A music tab whose site does not name the song to the browser shows in Windows by its page's title ("▶︎ Shy Occult | Burial"). The browser companion's report now still finds that tab, by the song's title inside the page's, and gives it the song's own title and artist. A tab of exactly the song's title still comes first, and titles under three letters are not looked for inside another.

## 2.39.0 (2026-12-05)

- On the big screen, with the album covers shown, Home and End go to the first and the last album; the list "?" shows has them.

## 2.38.0 (2026-12-05)

- With the player's albums open, Home and End go to the first and the last album.

## 2.37.0 (2026-12-05)

- A new guide, docs/continue-playing.md, says what goes into Continue Playing (songs heard for 15 seconds, the newest 30), how to use it, and what is kept.

## 2.36.0 (2026-12-05)

- A new guide, docs/spotify-dj.md, says how to start Spotify's DJ from the player, what its button does, and what the player and the big screen show while it talks.

## 2.35.0 (2026-12-05)

- A new guide, docs/updates.md, says how to update iMusela: from Releases, or by putting a newer installer in its updates folder, which it takes by itself once nothing plays.

## 2.34.0 (2026-12-05)

- Safe mode masks swearing in Korean too, for K-pop: the words, and the roots that make any word they are in swearing ("씨발", "병신"), keeping the first letter ("씨*"). "시발점", a starting point, is left alone.

## 2.33.0 (2026-12-05)

- Italian lyrics get emojis: amore, cuore, lacrime, sogno, fuoco, stelle, notte, fiori, spiaggia, ballare, canzone and more. In safe mode, bacio, diavolo and birra get none. Words that are English too ("mare", "sole", "cane") are left out.

## 2.32.0 (2026-12-05)

- German lyrics get emojis: Liebe, Herz, Tränen, Traum, Feuer, Mond, Sonne, Sterne, Himmel, Nacht, Geld, tanzen and more, capitals and umlauts included. In safe mode, Kuss, Tod, Teufel, Bier and Wein get none. Words that are English too ("stern", "lied", "strand") are left out.

## 2.31.0 (2026-12-05)

- The list "?" shows on the big screen includes Tab (to move between the buttons and the seek line) and the seek line's ← →, as docs/keyboard.md does.

## 2.30.0 (2026-12-05)

- The tray's About iMusela has Keyboard shortcuts, which opens the list of the big screen's and the player's keys.

## 2.29.0 (2026-12-05)

- The tray's About iMusela, Help, opens the index of every guide (docs/README.md), the questions people ask first among them, rather than only those questions.

## 2.28.0 (2026-12-05)

- The lyrics on the desktop can be Extra large (tray menu, Lyrics size, side and lines), 1.6 times the medium size, for reading across a room.

## 2.27.0 (2026-12-05)

- With the player's albums open, ← and → turn them, as the mouse wheel does, and a screen reader says the album that comes to the middle.

## 2.26.0 (2026-12-05)

- On the big screen, Shift with [ or ] moves lyrics that run early or late a whole second a press, for songs that are far off; [ and ] alone still move a quarter second.

## 2.25.0 (2026-12-05)

- A new guide, docs/emojis.md, says which words get an emoji beside the lyrics, in which languages, how a word is read, and what safe mode leaves out.

## 2.24.0 (2026-12-05)

- Portuguese lyrics get emojis: coração, saudade, sonho, fogo, lua, estrelas, praia, noite, dinheiro, dançar, canção and more, accents and plurals included. In safe mode, beijo, morte, diabo, cerveja and vinho get none.

## 2.23.0 (2026-12-05)

- French words for money, dancing, music, cars, home and animals get emojis: argent, danser, chanson, voiture, maison, chien, cheval and oiseau. In safe mode, vin and bière get none.

## 2.22.0 (2026-12-05)

- French lyrics get emojis for love, feelings and nature: amour, cœur, larmes, rêve, reine, feu, lune, soleil, étoiles, mer, nuit, fleurs and more, accents and plurals included. In safe mode, bisou, mort and diable get none.

## 2.21.0 (2026-12-05)

- Spanish words for money, dancing, music, cars, home and animals get emojis: dinero, bailando, canción, guitarra, carro, casa, perro, caballo and more. In safe mode, tequila, cerveza and vino get none.

## 2.20.0 (2026-12-05)

- Spanish words for the sky, the sea and the earth get emojis: fuego, luna, sol, estrellas, cielo, mar, playa, lluvia, noche, flores, rosas, arcoíris, nubes, viento, tierra and montaña.

## 2.19.0 (2026-12-05)

- Spanish lyrics get emojis too, beginning with love and feelings: amor, corazón, lágrimas, feliz, triste, sueño, reina and more, accents and plurals included. In safe mode, beso, muerte and diablo get none, as their English twins get none.

## 2.18.0 (2026-12-05)

- The big screen tells a screen reader the song when it changes ("Now playing: Title - Artist"), as the player does.

## 2.17.0 (2026-12-05)

- The player tells a screen reader the song when it changes ("Now playing: Title - Artist"), and reads out what its search says, such as "Nothing found".

## 2.16.0 (2026-12-05)

- The sleep timer offers 1 hour 30 minutes, between 1 hour and 2 hours.

## 2.15.0 (2026-12-05)

- On the big screen, Ctrl+C copies the song's name as "Title - Artist" when nothing is selected, and the note at the top right says "Copied". The list "?" shows has it.

## 2.14.0 (2026-12-05)

- In the player, Ctrl+C copies the song's name as "Title - Artist" when nothing is selected; the artist's line says "Copied" for a moment. In safe mode it copies the masked name, as shown.

## 2.13.0 (2026-12-05)

- The mouse wheel over the big screen's seek line moves five seconds a notch, as in the player; quick notches go on from the last one, and the covers and the lyrics stay where they are.

## 2.12.0 (2026-12-05)

- The mouse wheel over the player's seek line moves five seconds a notch: up goes on, down goes back. A touchpad's small turns add up to a notch first.

## 2.11.0 (2026-12-05)

- The German safe-mode test expected one star too many for "Arschloch"; the masking was right, and the test now says so. Every test passes again.

## 2.10.0 (2026-12-05)

- Safe mode masks swearing in Italian too ("cazzo", "vaffanculo"), while words that only look alike are left alone.

## 2.9.0 (2026-12-05)

- Safe mode masks swearing in German too ("Scheiße" or "Scheisse"), while words that only look alike are left alone.

## 2.8.0 (2026-12-05)

- Safe mode masks swearing in French too ("putain", "enculé" with or without its accent), while words that only look alike ("connu") are left alone.

## 2.7.0 (2026-12-05)

- Safe mode masks swearing in Portuguese too ("porra", "caralho"), while words that only look alike ("porta") are left alone.

## 2.6.0 (2026-12-05)

- Safe mode masks swearing in Spanish too, with or without its accents ("cabrón" and "cabron"), while words that only look alike ("perrera") are left alone.

## 2.5.0 (2026-12-05)

- Lyrics about sandals, swimsuits, handbags, kimonos and saris get emojis on the big screen.

## 2.4.0 (2026-12-05)

- Lyrics about mosques, factories, huts, skyscrapers and motels get emojis on the big screen.

## 2.3.0 (2026-12-05)

- Lyrics about detectives, artists, singers, plumbers, builders, ninjas, bakers, fishermen, lifeguards and mailmen get emojis on the big screen.

## 2.2.0 (2026-12-05)

- The big screen's buttons name their keys when hovered ("Lyrics (L)", "Calm (C)"), and tell screen readers the same through aria-keyshortcuts.

## 2.1.0 (2026-12-05)

- The player's buttons name their keys when hovered ("Next (N)", "Search (/ or Ctrl+F)"), and tell screen readers the same through aria-keyshortcuts.

## 2.0.0 (2026-12-05)

- 2.0.0 marks the second hundred versions. The README says what is new since 1.0: a fuller sleep timer, more ways to show the desktop lyrics, the same keys on the big screen and the player, 354 more emoji words, a guide for every part, and fixes.

## 1.99.0 (2026-12-05)

- On the big screen, Ctrl+F opens the search with Caps Lock on too, and the list that "?" shows has Ctrl+F beside /.

## 1.98.0 (2026-12-05)

- Troubleshooting has a new section, "The lyrics on the desktop do not show", with the five reasons they may be missing.

## 1.97.0 (2026-12-05)

- A submarine in the lyrics no longer gets a diving mask: there is no submarine emoji, so it gets none.

## 1.96.0 (2026-12-05)

- Lyrics about dolls, boomerangs, frisbees and Lego get emojis on the big screen.

## 1.95.0 (2026-12-05)

- Lyrics about drizzle, cyclones, monsoons, sleet, frost, snowfall, raindrops, puddles, heatwaves, mist and stormy skies get emojis on the big screen.

## 1.94.0 (2026-12-05)

- Lyrics about submarines, sailboats, kayaks, ferries, bicycles and vans get emojis on the big screen.

## 1.93.0 (2026-12-05)

- Lyrics about stew, curry, peanuts, chestnuts, kiwis, olives and chilies get emojis on the big screen.

## 1.92.0 (2026-12-05)

- Lyrics about judo, rugby, badminton, archery, rowing, snowboards and sledding get emojis on the big screen.

## 1.91.0 (2026-12-05)

- On the welcome page, the button or switch reached with Tab shows a ring in the welcome's orange, as the player and the big screen do.

## 1.90.0 (2026-12-05)

- With Windows' Animation effects off, the moving wallpaper stands still and appears and goes without fading, like the rest of iMusela.

## 1.89.0 (2026-12-05)

- In the player, T switches between the song's length and the time left, as on the big screen.

## 1.88.0 (2026-12-05)

- Lyrics about beetles, mosquitoes and scorpions get emojis on the big screen.

## 1.87.0 (2026-12-05)

- Lyrics about kangaroos, sloths, otters, hedgehogs, beavers, llamas, hippos, gorillas, raccoons, camels, moose, donkeys and more animals get emojis on the big screen.

## 1.86.0 (2026-12-05)

- Lyrics about wrestling, cartwheels, somersaults, gymnastics, trampolines, handball and juggling get emojis on the big screen.

## 1.85.0 (2026-12-05)

- While the sleep timer is set, the tray icon's tooltip says so on a second line: "Sleep timer on" or "Pausing after this song".

## 1.84.0 (2026-12-05)

- docs/README.md lists every guide in groups, and the README links to it.

## 1.83.0 (2026-12-05)

- In the player, "," opens the settings with the first switch ringed for the keyboard; pressed again, it closes them.

## 1.82.0 (2026-12-05)

- The player's settings show the sleep timer's countdown under the switches, and **Turn off** stops it.

## 1.81.0 (2026-12-05)

- G in the player switches the light on or off, as on the big screen.

## 1.80.0 (2026-12-05)

- L in the player switches the lyrics on the desktop on or off, as its settings switch does.

## 1.79.0 (2026-12-05)

- The lyrics on the desktop can go while the music is paused, in place of dimming: tray menu, Lyrics size, side and lines, Hide while paused.

## 1.78.0 (2026-12-05)

- While the sleep timer counts minutes down, its tray menu offers "15 more minutes", to push the pause back without starting again.

## 1.77.0 (2026-12-05)

- Screens and gadgets in the lyrics get emojis on the big screen: charger 🔌, screen 🖥️, emoji 😀, video 📹, app 📱.

## 1.76.0 (2026-12-05)

- More sea creatures in the lyrics get emojis on the big screen: seal 🦭, starfish ⭐, squid 🦑, shrimp 🦐.

## 1.75.0 (2026-12-05)

- More creatures of fantasy in the lyrics get emojis on the big screen: elf 🧝, troll 🧌, ogre 👹, phoenix 🐦‍🔥.

## 1.74.0 (2026-12-05)

- Getting ready in the lyrics gets emojis on the big screen: haircut 💇, shampoo and lotion 🧴, glitter ✨.

## 1.73.0 (2026-12-05)

- Tender words in the lyrics get emojis on the big screen: cuddle 🤗, romance, sweetheart and darling 💕, sleepy 😴, dizzy 😵‍💫.

## 1.72.0 (2026-12-05)

- Hobbies in the lyrics get emojis on the big screen: painting 🎨, drawing ✏️, knitting 🧶, gardening 🌱, fishing 🎣, cooking 🍳, baking 🧁, reading 📖, photography 📷, sewing 🧵.

## 1.71.0 (2026-12-05)

- As you type in the player's search, Continue Playing narrows to the songs heard that match (title or artist, accents or not); Enter searches the catalogue as before.

## 1.70.0 (2026-12-05)

- The welcome says what iMusela shows now: the lyrics on the desktop, the player, and the big screen on a second monitor, with the glow around it (it no longer goes around every screen).

## 1.69.0 (2026-12-05)

- The big screen's moon (Calm), switched off, puts calm mode back to what it was before (Never stays Never), not always to "On battery or in Energy Saver".

## 1.68.0 (2026-12-05)

- A page on where iMusela keeps your things (docs/your-files.md): its two folders, moving to another computer, a damaged settings file, and clearing things.

## 1.67.0 (2026-12-05)

- A page on the moving wallpaper (docs/wallpaper.md): what it shows, when, and why another wallpaper program can hide it.

## 1.66.0 (2026-12-05)

- A page on the light and calm mode (docs/light-and-calm.md): what the light does, the three calm choices, the moon button, and stepping aside for full screen.

## 1.65.0 (2026-12-05)

- The accessibility page names Windows 11's switch for less motion as it is: Animation effects.

## 1.64.0 (2026-12-05)

- A page on accessibility (docs/accessibility.md): the keyboard, screen readers, less motion, and what is not done yet.

## 1.63.0 (2026-12-05)

- With animations off in Windows, the lyrics on the desktop change without rising into place, as the rest of iMusela already kept still.

## 1.62.0 (2026-12-05)

- Escape in the big screen's search first clears what was typed; a second Escape closes the search, as in the player.

## 1.61.0 (2026-12-05)

- Escape in the player's search first clears what was typed, back to Continue Playing; a second Escape closes the search.

## 1.60.0 (2026-12-05)

- Home and End in the player's search and Continue Playing go to the first or the last song of the list.

## 1.59.0 (2026-12-05)

- Safe mode masks swearing spelled with signs or digits for letters ("sh!t", "a$$", "b1tch"), and leaves prices, addresses and numbers alone.

## 1.58.0 (2026-12-05)

- H on the big screen hides or shows the clock beside the lyrics, as the eye button does.

## 1.57.0 (2026-12-05)

- G on the big screen switches the light around the screen on or off, as its button does.

## 1.56.0 (2026-12-05)

- Number keys on the big screen go to that tenth of the song, as in the player: 0 the start, 5 halfway. "?" lists them.

## 1.55.0 (2026-12-05)

- Number keys in the player go to that tenth of the song: 0 the start, 5 halfway, 9 near the end.

## 1.54.0 (2026-12-05)

- More drinks in the lyrics get emojis on the big screen: cocoa ☕, milkshake and cola 🥤, boba 🧋.

## 1.53.0 (2026-12-05)

- Dances in the lyrics get emojis on the big screen: ballet 🩰, tango, salsa and waltz 💃, breakdance 🕺, dancefloor 🪩.

## 1.52.0 (2026-12-05)

- Kinds of music in the lyrics get emojis on the big screen: blues 🎷, hip-hop and karaoke 🎤, opera 🎭, band 🎸, reggae, choir and ballad 🎶.

## 1.51.0 (2026-12-05)

- Shapes in the lyrics get emojis on the big screen: circle ⭕, square 🟥, triangle 🔺, cube 🧊, spiral 🌀, zigzag 〰️, dots ⚫.

## 1.50.0 (2026-12-05)

- Rescuers in the lyrics get emojis on the big screen: fire truck 🚒, sirens 🚨, bandage 🩹, fireman 🧑‍🚒, helmet ⛑️.

## 1.49.0 (2026-12-05)

- Things on a desk in the lyrics get emojis on the big screen: crayons 🖍️, ruler 📏, paperclip 📎, diary 📔, journal 📓, poem 📜.

## 1.48.0 (2026-12-05)

- Bedtime in the lyrics gets emojis on the big screen: blanket and bedtime 🛌, mattress 🛏️, lullaby 🎶, nap and snore 😴, nightmare 😱.

## 1.47.0 (2026-12-05)

- Bath time in the lyrics gets emojis on the big screen: soap 🧼, toothbrush 🪥, bubbles 🫧, comb 🪮.

## 1.46.0 (2026-12-05)

- A page listing every item in the tray menu and what it does (docs/tray-menu.md).

## 1.45.0 (2026-12-05)

- Continue Playing says "a year ago" or "2 years ago" for songs heard that long ago, in place of "13 months ago".

## 1.44.0 (2026-12-05)

- The sleep timer's "At the end of this song" works with Repeat One: a song that plays to its end and starts again counts as ended, so the music is paused.

## 1.43.0 (2026-12-05)

- Hovering over the big screen's seek line shows the time a click there goes to, as the player's does: "Go to 1:40".

## 1.42.0 (2026-12-05)

- The big screen's seek line works from the keyboard, as the player's does: Tab to it, then ← → go back or on five seconds, Page Up and Page Down thirty, Home to the start. A screen reader hears it as a slider.

## 1.41.0 (2026-12-05)

- The big screen opens again the way it was left: with the lyrics or the cover flow, and the clock beside the lyrics shown or hidden. (On a TV it is always the lyrics, as before.)

## 1.40.0 (2026-12-05)

- More food in the lyrics gets emojis on the big screen: croissant 🥐, bagel 🥯, pretzel 🥨, dumplings 🥟, cereal 🥣, steak 🥩, bacon 🥓, butter 🧈, café ☕, jalapeño 🌶️.

## 1.39.0 (2026-12-05)

- Emojis beside the lyrics look past accents: "piñata" and "fiancé" get theirs as "pinata" and "fiance" do.

## 1.38.0 (2026-12-05)

- Times of day in the lyrics get emojis on the big screen: dawn 🌅, dusk and twilight 🌆, noon and daylight ☀️.

## 1.37.0 (2026-12-05)

- The Wild West in the lyrics gets emojis on the big screen: cowboy and cowgirl 🤠, rodeo and saddle 🐎, ranch 🐄, sheriff 🤠.

## 1.36.0 (2026-12-05)

- Spooky words in the lyrics get emojis on the big screen: spooky and haunted 👻, costume and mask 🎭.

## 1.35.0 (2026-12-05)

- Celebrations in the lyrics get emojis on the big screen: confetti 🎊, celebrate and fiesta 🎉, piñata 🪅.

## 1.34.0 (2026-12-05)

- More of the beach and the snow in the lyrics gets emojis on the big screen: sand 🏖️, sunscreen 🧴, tide 🌊, sled 🛷, mittens 🧤, icicle 🧊, blizzard 🌨️.

## 1.33.0 (2026-12-05)

- Camping in the lyrics gets emojis on the big screen: camp and tent ⛺, campfire 🔥, hike and trail 🥾, cabin 🛖.

## 1.32.0 (2026-12-05)

- The circus in the lyrics gets emojis on the big screen: circus 🎪, clown 🤡, juggler 🤹, acrobat 🤸, magician 🪄, carnival 🎡.

## 1.31.0 (2026-12-05)

- Star signs in the lyrics get their symbols on the big screen: Aries ♈, Taurus ♉, Gemini ♊, Virgo ♍ and the rest, and horoscope 🔮. (Cancer and Leo are left out: they mean other things too often.)

## 1.30.0 (2026-12-05)

- A page on the player (docs/player.md): its bar, search and Continue Playing, and its settings.

## 1.29.0 (2026-12-05)

- A page on the big screen (docs/big-screen.md): turning it on, what is on it, the lyrics, and its buttons.

## 1.28.0 (2026-12-05)

- A page on the lyrics on the desktop (docs/desktop-lyrics.md): switching them on, their size, side and lines, and what to do when they are not right.

## 1.27.0 (2026-12-05)

- A page on the sleep timer (docs/sleep-timer.md): its choices, the countdown on the big screen, and what to know about how it pauses.

## 1.26.0 (2026-12-05)

- When the sleep timer has paused the music, the big screen says "Paused by the sleep timer" under the clock until the music plays again (or the note is clicked).

## 1.25.0 (2026-12-05)

- T on the big screen switches the time under the song between its length and the time left, as clicking the time does; "?" lists it.

## 1.24.0 (2026-12-05)

- Escape closes the player's settings, as it already closed its search, and rings the settings button again for the keyboard.

## 1.23.0 (2026-12-05)

- Ctrl+F opens the player's search, as it does on the big screen.

## 1.22.0 (2026-12-05)

- The lyrics on the desktop can show only the line being sung, two lines, or three (as before): tray menu, Lyrics size, side and lines.

## 1.21.0 (2026-12-05)

- The player's seek line works from the keyboard: Tab to it, then ← → go back or on five seconds, Page Up and Page Down thirty, Home to the start. A screen reader hears it as a slider ("1:40 of 3:20").

## 1.20.0 (2026-12-05)

- Hovering over the player's seek line shows the time a click there goes to: "Go to 1:40".

## 1.19.0 (2026-12-05)

- More instruments and players in the lyrics get emojis on the big screen: flute 🪈, microphone 🎤, banjo 🪕, accordion 🪗, cassette 📼, stereo 📻, records 💿.

## 1.18.0 (2026-12-05)

- More of the body in the lyrics gets emojis on the big screen: foot 🦶, nose 👃, ears 👂, teeth 🦷, bones 🦴, fist ✊, fingers 👆.

## 1.17.0 (2026-12-05)

- Lights in the lyrics get emojis on the big screen: lantern 🏮, torch and spotlight 🔦, firework 🎆, sparkler 🎇, glow ✨.

## 1.16.0 (2026-12-05)

- Coins in the lyrics get emojis on the big screen: coin, penny and cents 🪙, piggy 🐷, jackpot 💰.

## 1.15.0 (2026-12-05)

- More animals in the lyrics get emojis on the big screen: sheep and lamb 🐑, rooster 🐓, worm 🪱, bug and caterpillar 🐛, robin 🐦, hamster 🐹.

## 1.14.0 (2026-12-05)

- Words about the post in the lyrics get emojis on the big screen: envelope ✉️, mailbox 📫, package and parcel 📦, postman 📮.

## 1.13.0 (2026-12-05)

- Words about science in the lyrics get emojis on the big screen: science and microscope 🔬, chemistry and experiment 🧪, atom ⚛️, DNA 🧬, electric ⚡.

## 1.12.0 (2026-12-05)

- Vegetables in the lyrics get emojis on the big screen: carrot 🥕, potato 🥔, tomato 🍅, corn 🌽, pumpkin 🎃, onion 🧅, garlic 🧄, pepper 🌶️, broccoli 🥦 and more.

## 1.11.0 (2026-12-05)

- Emojis beside the lyrics know plurals in -ies and -es: "cherries", "skies", "peaches" and "buses" get the emoji of the word they come from.

## 1.10.0 (2026-12-05)

- The countdown under the clock says hours past the hour: "Pausing in 1 h 45 min" in place of "105 min".

## 1.9.0 (2026-12-05)

- The sleep timer can wait two hours, for a long album or a film score.

## 1.8.0 (2026-12-05)

- Words about messages in the lyrics get emojis on the big screen: text 💬, DM 📩, inbox 📥, offline 📴.

## 1.7.0 (2026-12-05)

- Famous places in the lyrics get emojis on the big screen: Broadway 🎭, Egypt 🐫, the pyramids 🔺, a temple 🛕.

## 1.6.0 (2026-12-05)

- Places outdoors in the lyrics get emojis on the big screen: rivers and lakes 🏞️, woods 🌲, canyon 🏜️, waterfall 💦, cave 🕳️, hills ⛰️, meadow 🌼.

## 1.5.0 (2026-12-05)

- Words for gems and treasure in the lyrics get emojis on the big screen: ruby, emerald and sapphire 💎, pearls 🦪, crystals 🔮, jewels 💎, treasure 💰.

## 1.4.0 (2026-12-05)

- Words about weddings in the lyrics get emojis on the big screen: bride 👰, groom 🤵, marry 💍, vows 💍, honeymoon 🏝️, engaged 💍 and more.

## 1.3.0 (2026-12-05)

- Words for family in the lyrics get emojis on the big screen: mom 👩, dad 👨, brother 👦, sister 👧, family 👨‍👩‍👧, grandma 👵, grandpa 👴, twins 👯, kids 🧒 and more.

## 1.2.0 (2026-12-05)

- On the big screen, `\` puts a song's nudged lyrics back on their own
  timing (and forgets the nudge for that song).
- docs: keyboard, troubleshooting, and the ? list.

## 1.1.0 (2026-12-05)

- Click the song's length, in the player or on the big screen's bar, to see
  the time left instead ("-1:23"); click again for the length. The player
  and the big screen share the choice, and it is remembered.

## 1.0.0 (2026-12-05)

The first hundred versions. Since 0.28.0, the last release:

- **Safe mode for kids** reaches further: song names, slurs and swearing in
  letters masked; a search it empties says so; Reset all settings leaves it
  on.
- **The big screen:** nudge lyrics that run early or late with [ and ]
  (remembered per song); ? lists every key; the pointer hides when it rests;
  the sleep timer counts down under the clock.
- **The tray:** a sleep timer (15–60 minutes, or the end of the song), Reset
  all settings, Clear Continue Playing, the lyrics' size and side, and an
  About menu with help, the changelog, the policies and a way to report a
  problem.
- **The player:** Space, N, P and / like the big screen; the explicit "E" in
  search; arrow keys in search; Continue Playing says how long ago each song
  was heard, and Delete forgets one.
- **The clock** follows Windows' 12- or 24-hour choice.
- **Emojis** for many more words: home, school, fantasy, jobs, games, tools,
  the sea and more.
- **Accessibility:** names for every button, focus rings, and less motion when
  Windows asks for it.
- **Help pages:** questions people ask, keyboard, Safe mode, the TV link, the
  browser companion, troubleshooting, supported players, architecture and
  credits.
- **Tests on every push,** with Clippy refusing any warning, and Dependabot
  keeping the actions current.
- The changelog's opening says what 1.0.0 is, and what is still to come
  (a signed installer, updates for other computers).

## 0.99.0 (2026-12-05)

- Clicking the big screen's sleep timer countdown stops the timer. (On a TV
  the countdown is only shown.)
- docs/faq.md says so.

## 0.98.0 (2026-12-05)

- Privacy policy: how to remove what iMusela keeps from the tray, without
  uninstalling: Continue Playing (all, or one song), the cache, and the
  settings with the TV link's sessions.

## 0.97.0 (2026-12-05)

- In the player's Continue Playing, **Delete** forgets the song ringed (its
  cover too); the next one takes the focus. Its tooltip says so.
- The song is checked by its name first, so a list that changed meanwhile
  never loses another song.
- docs/keyboard.md says so.

## 0.96.0 (2026-12-05)

- In the player, **/** opens the search with the cursor in its field, as on
  the big screen.
- docs/keyboard.md lists it.

## 0.95.0 (2026-12-05)

- Tray: **About iMusela → Help and questions** opens the questions people
  ask (docs/faq.md, which links to the rest of the help). Like the other
  About pages, it is a fixed address checked before it opens.

## 0.94.0 (2026-12-05)

- The big screen says when the sleep timer pauses, under the clock beside
  Safe mode: "Pausing in 12 min", counting down each minute, or "Pausing
  after this song".

## 0.93.0 (2026-12-05)

- docs/architecture.md maps the parts added since 0.70: the lyrics nudge, the
  big screen's keys, how long ago, the sleep timer, resetting settings, and
  what Safe mode reaches.

## 0.92.0 (2026-12-05)

- Tray: **Sleep timer** pauses the music after 15, 30 or 45 minutes, an hour,
  or at the end of the song playing. The menu's name says what it is set to;
  choosing again starts it again, and Off stops it.
- docs: FAQ and README.

## 0.91.0 (2026-12-05)

- More creatures of the sea and the air in the lyrics get emojis on the big screen: sharks 🦈, seashells 🐚, coral 🪸, sailors ⚓, lighthouse 🗼, swans 🦢, bees 🐝, ladybug 🐞, fireflies ✨ and more.

## 0.90.0 (2026-12-05)

- Words for tools and things around the house in the lyrics get emojis on the big screen: hammer 🔨, wrench 🔧, ladder 🪜, axe 🪓, magnet 🧲, rope 🪢, scissors ✂️, flashlight 🔦, compass 🧭 and more.

## 0.89.0 (2026-12-05)

- Safe mode masks swearing in song names too (title, artist, album): in the
  player, on the big screen and a TV, in Continue Playing, in search and in
  the tray icon's tooltip. Switching Safe mode updates them at once.
- docs/safe-mode.md says so.

## 0.88.0 (2026-12-05)

- Safe mode also masks slurs, and swearing said in letters ("wtf", "stfu",
  "mf"), as whole words only, so "raccoon" or "spicy" are left alone.
- docs/safe-mode.md says so.

## 0.87.0 (2026-12-05)

- The player answers Space (play or pause), N (next) and P (previous) while
  it has the focus, as the big screen does; not while typing in its search.
- docs/keyboard.md lists them.

## 0.86.0 (2026-12-05)

- The tests run on actions/checkout and actions/setup-node v7 (from
  Dependabot's pull requests #1 and #2, which passed).

## 0.85.0 (2026-12-05)

- docs/credits.md: the services iMusela uses (LRCLIB, Apple, Spotify,
  YouTube, nip.io) and the open-source libraries it is built with, each with
  its license. Linked from the README.

## 0.84.0 (2026-12-05)

- On the big screen, **?** shows every key it answers in a small glass list;
  ?, Escape or a click hides it again.
- docs/keyboard.md lists it.

## 0.83.0 (2026-12-05)

- Tray: **Reset all settings** puts every setting back as it was at install,
  and follows the player Automatic again. It sits in a submenu of its own so
  one stray click cannot undo every choice.
- Safe mode stays as it is through a reset, so a reset does not switch it off
  for a child; the welcome is not shown again.
- docs: troubleshooting and safe mode say so.

## 0.82.0 (2026-12-05)

- README: the lyrics nudge and Continue Playing's "how long ago".
- Privacy policy: its date says when it last changed (5 December 2026).

## 0.81.0 (2026-12-05)

- Privacy policy: the cache on this computer also keeps how far a song's
  lyrics were nudged with [ and ] (since 0.70.0).

## 0.80.0 (2026-12-05)

- Continue Playing says how long ago each song was heard ("5 min ago",
  "yesterday", "3 weeks ago"), in the player and on the big screen, where it
  stays current with the clock.
- Songs kept by an older version show no time until they are heard again.
- Privacy policy: Continue Playing keeps when each song was last heard, on
  this computer only.

## 0.79.0 (2026-12-05)

- Words for games and toys in the lyrics get emojis on the big screen: dice 🎲, cards 🃏, chess ♟️, puzzle 🧩, kite 🪁, teddy 🧸, balloons 🎈, darts 🎯 and more.

## 0.78.0 (2026-12-05)

- Words for jobs in the lyrics get emojis on the big screen: doctor 🧑‍⚕️, cop 👮, firefighter 🧑‍🚒, chef 🧑‍🍳, farmer 🧑‍🌾, pilot 🧑‍✈️, soldier 🪖, judge 🧑‍⚖️, scientist 🧑‍🔬 and more.

## 0.77.0 (2026-12-05)

- More words from fairy tales and fantasy in the lyrics get emojis on the big screen: wizard 🧙, fairy 🧚, sword 🗡️, mermaid 🧜, vampire 🧛, zombie 🧟, monster 👹 and more.

## 0.76.0 (2026-12-05)

- More words about school in the lyrics get emojis on the big screen: teacher 🧑‍🏫, homework 📝, pencil ✏️, college 🎓, books 📚, notebook 📓 and more.

## 0.75.0 (2026-12-05)

- Words about home in the lyrics get emojis on the big screen: bed 🛏️, couch 🛋️, window 🪟, kitchen 🍳, mirror 🪞, shower 🚿, chair 🪑, lamp 💡 and more.

## 0.74.0 (2026-12-05)

- The welcome window says where Safe mode for kids is and what it does, and
  that help is under "About iMusela" in the tray menu.

## 0.73.0 (2026-12-05)

- Dependabot checks the GitHub Actions the tests run on once a month and
  opens a pull request when one has a newer version.

## 0.72.0 (2026-12-05)

- Fixed: in Safe mode, a search whose songs were all explicit said
  "Nothing found". It now says Safe mode hid them, and how many, in the player
  and on the big screen.

## 0.71.0 (2026-12-05)

- The big screen hides the mouse pointer after it rests for three seconds,
  so it does not sit on the video. Moving it brings it back. (Before, only a
  TV's browser did this.)

## 0.70.0 (2026-12-05)

- Lyrics that run a little early or late against the song can be moved: on
  the big screen, with the lyrics shown, **]** moves them later and **[**
  earlier, a quarter of a second a press, up to ten seconds either way. A note
  says how far they are moved.
- The nudge is remembered for the song, and moves the desktop lyrics too.
- docs: keyboard and troubleshooting say how.

## 0.69.0 (2026-12-05)

- GitHub also runs Clippy on each push, and any warning fails the run, so
  the Rust code stays free of them.

## 0.68.0 (2026-12-05)

- The Rust code passes Clippy, Rust's own code checker, with no warnings: a
  simpler check in the player, tests that no longer copy what they only
  read, and a test that waits for the stand-in window it starts.

## 0.67.0 (2026-12-05)

- The player's search works from the keyboard: ↓ from the field goes into
  the list, ↑ ↓ choose a song, Enter plays it, and Escape goes back to the
  field. docs/keyboard.md lists the keys.

## 0.66.0 (2026-12-05)

- The lyrics on the desktop can sit on the left, in the middle or on the
  right of the screen: tray menu, Lyrics size and side. The bar beside the
  line being sung moves with them (under it, in the middle).

## 0.65.0 (2026-12-05)

- More music words have an emoji: violin 🎻, saxophone 🎷, concert 🎤,
  vinyl 💿, disco 🪩, jazz 🎷, rock 🤘 and more.

## 0.64.1 (2026-12-05)

- Fixed: "America" in the lyrics showed the letters "US" instead of a flag,
  as Windows has no flag emojis; it shows the Statue of Liberty 🗽 now.

## 0.64.0 (2026-12-05)

- Places have an emoji: Paris 🗼, Hollywood 🎬, Vegas 🎰, Texas 🤠, Hawaii 🌺,
  island 🏝️, castle 🏰 and more. (No flags: Windows shows them as letters.)

## 0.63.0 (2026-12-05)

- Phones and computers have an emoji: laptop 💻, texting 💬, selfie 🤳,
  wifi 📶, robot 🤖 and more.

## 0.62.0 (2026-12-05)

- Clothes and things worn have an emoji: jeans 👖, hoodie 🧥, sunglasses 🕶️,
  heels 👠, lipstick 💄 and more.

## 0.61.0 (2026-12-05)

- Plants and flowers have an emoji: sunflower 🌻, tulip 🌷, cactus 🌵,
  forest 🌲, bouquet 💐 and more.

## 0.60.0 (2026-12-05)

- Words of space have an emoji: galaxy 🌌, astronaut 🧑‍🚀, comet ☄️,
  satellite 🛰️, Saturn 🪐 and more.

## 0.59.0 (2026-12-05)

- docs/players.md lists the players iMusela works with (Spotify, Apple Music,
  YouTube Music, SoundCloud, Amazon Music, and any that shows its song on
  Windows' volume flyout) and what happens with each when a song is picked.
  The browser companion guide now says exactly what each site does.

## 0.58.0 (2026-12-05)

- docs/architecture.md explains how iMusela is built: its parts, what happens
  when a song plays, where each feature lives in the code, and the rules the
  code keeps.

## 0.57.0 (2026-12-05)

- docs/faq.md answers the questions people ask: whether iMusela plays music,
  accounts, what it sends, where lyrics and videos come from, children, Macs,
  TVs, games, updating and uninstalling.

## 0.56.0 (2026-12-05)

- The big screen's clock counts to 24 when Windows' own clock does (Settings >
  Time & language > Language & region > Regional format), and stays on a
  12-hour dial otherwise.

## 0.55.0 (2026-12-05)

- Lyrics size, in the tray menu: the lyrics on the desktop in Small, Medium
  or Large. It changes at once, and is kept.

## 0.54.0 (2026-12-05)

- Clear Continue Playing, in the tray menu, forgets the songs listened to
  and their kept covers, at once in the player and on the big screen. The
  song playing now is not put straight back; the next one joins as usual.

## 0.53.0 (2026-12-05)

- Days and holidays have an emoji: the days of the week, weekend 🎉,
  Christmas 🎄, Halloween 🎃, wedding 💒, fireworks 🎆 and more.

## 0.52.0 (2026-12-05)

- Colours in the lyrics have an emoji: red 🔴, blue 🔵, green 🟢, pink 🩷,
  golden 🌟 and 15 more. (Black, white and brown are left without, as
  lyrics often use them of people.)

## 0.51.0 (2026-12-05)

- 39 more feelings have an emoji, from excited 🤩 and nervous 😬 to hugs 🤗,
  cheers 🥂 and heartbeat 💓.

## 0.50.0 (2026-12-05)

- 38 more foods and drinks have an emoji, from burger 🍔 and tacos 🌮 to
  sushi 🍣, pancakes 🥞 and watermelon 🍉.

## 0.49.0 (2026-12-05)

- 40 more animals have an emoji, from puppy 🐶 and kitten 🐱 to dolphin 🐬,
  unicorn 🦄, dragon 🐉 and flamingo 🦩.

## 0.48.0 (2026-12-05)

- 26 more words have an emoji: getting around, from bus 🚌 and taxi 🚕 to
  helicopter 🚁, sailing ⛵ and spaceship 🚀.

## 0.47.0 (2026-12-05)

- 26 more words have an emoji: the weather and the seasons, from summer 🌞
  and autumn 🍂 to tornado 🌪️, snowman ⛄ and sunrise 🌅.

## 0.46.0 (2026-12-05)

- 30 more words of the lyrics have an emoji beside them: sports, from
  football ⚽ and basketball 🏀 to surfing 🏄, skating ⛸️ and yoga 🧘.

## 0.45.0 (2026-12-05)

- The README has a Help section linking the guides: keyboard shortcuts, safe
  mode, the TV link, the browser companion and troubleshooting.

## 0.44.0 (2026-12-05)

- docs/troubleshooting.md covers what to do when there are no lyrics, when
  iMusela does not see what is playing, when a picked song does not play,
  when search fails, and when the big screen shows the cover instead of the
  music video.

## 0.43.0 (2026-12-05)

- docs/browser-companion.md explains the browser companion: which sites it
  works with, how to add it to Chrome or Edge, and that it reads only the
  song and passes it only to iMusela on the computer.

## 0.42.0 (2026-12-05)

- docs/tv-link.md explains the TV link: switching it on, which address to
  open, who can get in, that it is not encrypted yet, and what to check when
  a TV cannot open it.

## 0.41.0 (2026-12-05)

- docs/safe-mode.md explains safe mode: what it hides, what it does not,
  and where to block explicit songs in the music services themselves.

## 0.40.0 (2026-12-05)

- Safe mode also masks the spellings lyrics sites use to get swearing past
  filters, such as "fuk", "fck", "phuck", "biatch" and "shyt".

## 0.39.0 (2026-12-04)

- The big screen says "Safe mode" under the date while safe mode is on, on
  the computer and on a TV, so it is plain that it is.

## 0.38.0 (2026-12-04)

- Reporting a problem or an idea on GitHub starts from a short form (the
  version, the player, the part of iMusela, what happened), with a
  reminder to leave out anything personal. Security problems go to private
  reporting instead.

## 0.37.0 (2026-12-04)

- The tray has an About iMusela menu: the version you have, and iMusela on
  GitHub, What's new, the Privacy Policy, the Terms of Use and Report a
  problem, each opened in your browser. The app opens only these exact
  pages, and the Privacy Policy lists them.

## 0.36.0 (2026-12-04)

- Keyboard shortcuts on the big screen: Space plays or pauses, N and P go to
  the next or previous song, L shows or hides the lyrics, and C switches
  calm. All the keys are listed in docs/keyboard.md.

## 0.35.0 (2026-12-04)

- A button reached with the keyboard (Tab) shows a ring around it, on the
  big screen and in the player, so it is clear which one Enter or Space
  presses. Clicking shows none.

## 0.34.0 (2026-12-04)

- The player follows Windows' "Animation effects" switch too: with it off, it
  changes shape, opens its panels and turns the cover flow without moving.

## 0.33.0 (2026-12-04)

- The big screen follows Windows' "Animation effects" switch (Settings >
  Accessibility > Visual effects): with it off, lyrics, rows and covers
  arrive without moving, and the embers stop.

## 0.32.0 (2026-12-04)

- The player tells screen readers what its buttons do: play/pause is named
  "Play" or "Pause" as it is, and the albums, search and settings buttons
  say whether their panel is open.

## 0.31.0 (2026-12-04)

- The big screen tells screen readers what its buttons do: play/pause is
  named "Play" or "Pause" as it is, and the light, calm and lyrics switches
  say whether they are on.

## 0.30.0 (2026-12-04)

- Search results mark explicit songs with a small "E" before the title, in
  the player and on the big screen, as music apps do. The mark comes from
  Apple's catalogue or Spotify.

## 0.29.0 (2026-12-04)

- Every test (the app's pages, the Rust core and app, and the search server)
  runs on GitHub on each push, on Windows, and the README shows whether they
  pass.

## 0.28.0 (2026-12-04)

- Safe mode for kids, a switch in the tray menu. While it is on:
  swearing in the lyrics is masked ("f***"), on the desktop, the big screen
  and the TV link; the big screen shows the cover rather than a music video;
  words for grown-ups (drugs, guns, drink, sex and the like) get no emoji;
  and songs marked explicit are left out of search (Apple's catalogue now,
  Spotify's once the search server is updated, which this version's server
  code does). It is not a parental control: anyone at the computer can switch
  it off, and it does not change what the music player itself plays.

## 0.27.1 (2026-12-04)

- The TV link says it is not encrypted: the tray calls it "Big screen in a
  TV's browser (not encrypted)", and while it is on, a line under it says
  others on your Wi-Fi could see what plays. Encrypting it is planned.

## 0.27.0 (2026-12-04)

- The app is called **iMusela**, and its code is public at
  github.com/noice912/iMusela, with a license (all rights reserved), Terms of
  Use, Terms of Service, a Privacy Policy and a security page. The name shows
  in the windows, the tray, the installer and the Start menu, and the app
  names itself iMusela/<version> to the services it asks. Its own id is
  unchanged, so settings and Continue Playing carry over. As a new name,
  iMusela installs beside "App Name" rather than over it: uninstall App Name
  first (keeping its data), then install iMusela.
- Continue Playing plays the song itself in Apple Music too: the song is
  found again in Apple's catalogue by its artist and title, and played from
  its page as a picked song is.
- Words of the lyrics that have an emoji show it beside them (fire, diamonds,
  roses, dancin' and a few hundred more), in the emoji's own colours whatever
  the line's look.

## 0.26.0 (2026-12-04)

- Lyrics are found for songs played in Apple Music. Apple Music for Windows
  gives no album and writes "artist — album" as the artist ("Avicii — True
  (Bonus Edition)"), so the lyrics, the video and the artist's albums were
  looked up under an artist that does not exist. The two are now told
  apart; LRCLIB had found nothing for the joined name and finds the lyrics
  for the parted one.
- A song picked in search plays in Apple Music, as it does in Spotify.
  Opening a song's page there only shows its album, so the song's row on
  that page ("Track 4 CAUTION Explicit 2 minutes, 5 seconds") is then
  pressed, the way a screen reader presses it. Apple Music's window goes
  back to how it was and the focus returns to a game once it plays.

## 0.25.2 (2026-12-04)

- The DJ's own button is on the big screen's bar too, beside Next, while the
  DJ plays (not on a TV). Spotify is looked at once more a few seconds after
  the song changes, in case its bar was slow to show the DJ's button.

## 0.25.1 (2026-12-04)

- While the DJ plays, the player shows the DJ's own round button beside Next,
  and pressing it presses Spotify's (the one beside Spotify's lyrics button),
  the way a screen reader does, without bringing Spotify up. Spotify gives
  that button no name, so it is known by where it is: the unnamed button
  right before Lyrics in Spotify's now playing bar. Spotify is looked at for
  it only when the song changes.
- Checked against the real DJ: while X talks, Spotify tells Windows the song
  X is talking over, not anything of the DJ's own. So "DJ X is talking"
  (0.25.0) does not show; the song's lyrics and video do.

## 0.25.0 (2026-12-04)

- Spotify's DJ X can be started from the player: open the search, and DJ X is
  the first row. Spotify gives other apps no way to start the DJ, so the app
  presses Spotify's own button for it, the way a screen reader does: the DJ's
  row in Spotify's library, or, when that is not there, the DJ's page is
  opened (spotify:playlist:37i9dQZF1EYkqdzj48dyYq, the one playlist the app
  opens) and its button pressed there. As with a picked song, Spotify's
  window goes back to how it was and the focus returns to a game.
- While X talks between songs, the big screen and the player say "DJ X"
  instead of looking up lyrics, a video or albums for it, and it is not added
  to Continue Playing. What Spotify calls the talking is not documented, so
  this is told by the names it most likely uses ("DJ", "DJ X", or Spotify as
  the artist); it is checked against the real thing next.

## 0.24.7 (2026-12-04)

- The TV link answers to the nip.io name of the address it was reached at
  only, not of any address on the home network, so it trusts nip.io no
  further than it has to.

## 0.24.6 (2026-12-04)

- The music video plays on a TV that cannot find the computer's name.local.
  The tray now gives the address by a public name that holds the computer's
  number, such as http://10-0-0-20.nip.io:47920/<code>: the free nip.io
  service answers that name with 10.0.0.20, so the TV opens the page by a
  name and YouTube plays the video there (opened by the number alone it
  refuses, error 150). All the TV asks nip.io is that name; the page itself
  still comes straight from the computer. If the computer's number on the
  home network changes, so does this address.
- The app answers to such a name only for an address on the home network,
  and only in that exact form.

## 0.24.5 (2026-12-04)

- The big screen in a TV's browser is now only the music video (or the
  cover, when there is no video) and the lyrics, large: no clock or date, no
  media bar, no Continue Playing, no covers, no search and no buttons. Nothing
  moves with the beat there any more: the light around the screen and the
  embers are gone from the TV, and the app no longer sends it the beat at all.
  The one thing left is the full-screen button at the top right, which fades
  away with the pointer after three seconds.
- The TV link also answers to the computer's plain name (as a home router
  knows it), besides name.local and its number.

## 0.24.4 (2026-12-04)

- The big screen in a TV's browser runs much more smoothly. A TV has far less
  to draw with than the computer, so there the panes are plain tinted glass
  instead of blurring what is behind them, the background holds still, there
  are a third as many embers, the light around the screen draws half as often,
  and the app sends the TV the music's loudness at most 30 times a second
  (every beat still gets through).
- A full-screen button at the top right of the big screen in a TV's browser,
  so the browser's own bars go away. It shows only where the TV's browser
  allows full screen.

## 0.24.3 (2026-12-04)

- Picking a song no longer takes you out of a game. While the song is opened
  in Spotify, other programs are kept from taking the focus; and if Spotify
  takes it anyway, the window you were in (a full-screen game, say) gets it
  back once the song plays, restored if it had been minimised. If you click
  somewhere else yourself meanwhile, that is left alone.

## 0.24.2 (2026-12-04)

- Spotify stays as you left it: if its window was minimised (or closed to the
  tray) when you pick a song, it goes back once the song is playing. Opening
  the song brings it up for a moment, as the song is found there.

## 0.24.1 (2026-12-04)

- The light is only ever around the app: with the big screen closed there is
  no light at all, and the light windows are gone. The tray's Light menu
  keeps On and Calm mode; its screen switches are gone, since there is only
  the big screen to light. The music is only listened to for the light while
  a big screen (on a monitor or a TV) can show it.

## 0.24.0 (2026-12-04)

- The light around the screen is only around the app now, and is the colour
  of the clock, the date and the text: while the big screen shows, it draws
  the light itself, in the music video's colours, gliding with them, and the
  light windows around the other monitors are closed. It still swells on the
  beat, keeps still in calm, and the light switch turns it off. Without the
  big screen, the light is as before.

## 0.23.2 (2026-12-04)

- A song picked in search now starts playing in Spotify. Spotify only shows
  a song opened by its link, selected on its album's page, so the app then
  presses that song's own play button the way a screen reader does: nothing
  is clicked, typed or brought to the front. If the button does not show up,
  the app still asks you to press play there.

## 0.23.1 (2026-12-04)

- Spotify search is switched on: the app's search server is running, so
  when Spotify is playing, search shows Spotify's own songs and picking one
  plays that exact song in Spotify. The search server can now be deployed
  without a dev server (see `search-server/README.md`).

## 0.23.0 (2026-12-04)

- Picking a song in search plays that song, in the service you are
  listening on, instead of opening a search there.
  - **Spotify:** the results come from Spotify itself, through the app's
    own small search server, so nobody signs in to anything. Picking one
    opens that exact song; if Spotify only shows it, the app opens it again
    from its start, which plays it, and otherwise asks you to press play.
    Until the search server is set up (see `search-server/README.md`),
    search works as before.
  - **YouTube Music:** the tab goes straight to the song's own video, which
    plays. YouTube is told only the song's title and artist.
  - **SoundCloud:** the tab opens its search for tracks and plays the first.
  - **Amazon Music:** its search opens in its tab, as before.
- Continue Playing plays the song itself in the same ways.
- The browser extension is version 0.2.0: reload it (or restart the
  browser) to get the new playing.

## 0.22.0 (2026-12-03)

- The big screen in a TV's own browser. Wireless casting tops out at 720p on
  some TVs; instead, switch on "Big screen in a TV's browser" in the tray
  menu and open the address it shows in the TV's web browser, once. The TV
  draws the big screen at its own resolution and plays the music video
  itself, while the clock, the song, the lyrics, the albums and Continue
  Playing follow the computer live. The buttons work from the TV too.
- The address ends in a six-digit code, kept from then on, so the TV can
  bookmark it. Opening it lets that browser in for a year with a long
  random key of its own; the code itself is never kept by the browser.
  Only devices on the home network are answered, only under this
  computer's own names, so a website cannot reach the app through the
  browser; wrong codes and wrong keys shut the door for a minute after a
  few tries. Windows asks once whether the app may be reached on the
  network: allow it on private networks.
- Open the address with the computer's name (name.local): YouTube plays
  its videos only in a page opened by a name. The address by number works
  too, with the cover instead of the music video.

## 0.21.0 (2026-12-03)

- The media bar is back along the bottom of the big screen, in the new
  style: where the music is playing (a square of Spotify's, Apple's or
  YouTube's colour), back, play and pause (a solid block of the video's
  colour), next, the song's cover and its name in condensed capitals, the
  artist and album, the time line, the time, and the lyrics and calm
  buttons, all on one long pane of liquid glass lit along its top.
- The clock and the date stay at the top left, on a pane of glass of their
  own; the eye in the lyrics view slides them away and the words move up
  and grow.
- The albums' shelf is centred above the bar, two albums at each side.

## 0.20.0 (2026-12-03)

- A whole new look, "Cinema". On the big screen the music video now fills
  the screen, clear rather than dimmed. A slab of liquid glass down the left
  holds the clock, then the song: its album's cover large, the name in tall
  condensed capitals, the artist and album, the time line and the buttons.
  The artist's albums stand flat on a shelf along the bottom, Continue
  Playing is a glass column on the right, and the tools are glass squares
  in the top corner. Everything is tinted by the video's colours, as before.
- The lyrics view slides the glass slab away and sets the words larger, in
  the room it leaves.
- The small player matches: a line of the album's colour along its top, the
  song's name condensed and bold, play and pause a solid block of the
  colour, the albums flat on a shelf, square-cornered switches and buttons.
- The desktop lyrics are condensed capitals with a bar of the album's
  colour by the line being sung, and the lines before it in the colour.
- The welcome window is restyled to match.
- The light around the screen and the wallpaper are unchanged.

## 0.19.0 (2026-12-03)

- The lyrics follow the music video's colours live, as the clock and the
  date do: every word, in every typeface and colour style, is made from the
  video's colours every couple of seconds, flowing from one to the next.
  Each style keeps its character: fire runs warm from the video's colour,
  ice cools it, neon glows in it and its opposite, block casts its shadow
  in it, gold is polished metal of it, and aurora spreads across the hues
  around it. Even the next line's ghost is tinted. However dark the video,
  the words are kept light enough to read.

## 0.18.0 (2026-12-03)

- Over a trillion new ways for a big lyric line to look (1,060,362,576,000
  more than 0.17.0), from three new choices made afresh for every line, each
  song in its own order, never the same twice in a row:
  - the squiggle's ink: thick, hairline, neon, gold, ink, marker, glow,
    echo, rainbow, or plain;
  - the light behind the line, in the video's colour: a spotlight, dawn
    rising from below, a ring of shade, turning rays, pulsing rings, a
    drifting grid, twinkling stars, drifting smoke, a prism, or none;
  - what marks the line: a big quote mark, a bar beside it, floating notes,
    twinkling stars, a nudging arrow, a light sweeping under it, corner
    ticks, slashes, a turning spark, or nothing.
- Paused or calm, all of it keeps still.

## 0.17.0 (2026-12-03)

- The clock, the date and the accents follow the music video live: its
  colours every couple of seconds, read from the frames YouTube shows over
  its own progress bar (the largest it has; asked once per video, by the
  video's id alone, and kept for a month), flowing from one to the next.
  The three frames, then the cover, are still there when a video has none.
- Everything turned up: the video asks YouTube for the best it has (4K and
  up where there is one); the embers run at the screen's full refresh rate,
  three times as many, burning in the video's colour; covers are fetched at
  1200 pixels and Continue Playing keeps its covers at 320; the cache on
  disk may grow to 2 GB.

## 0.16.0 (2026-12-03)

- The clock, the date and every orange touch on the big screen take the
  music video's colours as it plays, from the frames YouTube keeps of it at a
  quarter, half and three quarters through (the ones already fetched to see
  the picture's shape, so nothing more is asked of YouTube), fading from one
  to the next; without a video, the cover's colours.
- Liquid glass: the song playing now, the cover cards, the bar, search and
  the round buttons are thick clear glass that bends and blurs what is
  behind it, catches the light on its edges, is tinted with the video's
  colour, and has a sheen slide across now and then.
- Over a billion new ways for a big lyric line to look (1,060,857,000 more,
  1,061,424,000 in all): twelve kinds of liquid glass behind the line (pill,
  slab, tilted, bubble, bar, halo, frame, drop, corner, ribbon, lens or none),
  twelve kinds of light over it (sweep, return, flash, sparkle, beam, rain,
  scan, spin, a glow in the video's colour, bloom, grain or none) and thirteen
  ways to set its letters (tight, wide, airy, capitals, wide capitals, small
  letters, small capitals, italic, wide italic, heavy, light, spaced or the
  typeface's own). Each song still goes through all of them in its own order,
  never repeating the line before.

## 0.15.0 (2026-12-03)

- Over 200,000 new ways for a big lyric line to look (396,900 more than
  before, 567,000 in all): two new colours, gold (shining metal) and aurora
  (slow drifting greens, blues and pinks); three new ways for a line to move
  while it is sung (swaying, pulsing, hopping); and ten new ways for it to go
  (rise, fall, zoom, flip, twist, fade, slam, swirl, dim, skid). As before,
  each song goes through all of them in its own order, and no line repeats
  the line before.

## 0.14.0 (2026-12-03)

- The big lyrics move far more: 27 ways for the words to come in (drop,
  spin, flip, glitch, jelly, smash, wipe, fly and more), 15 ways for a line to
  go, and 7 ways for it to move while it is sung (floating, drifting,
  breathing, circling, wobbling, rippling, or still). The fire and ice colours
  shimmer, neon buzzes and block shadows shift. Each song goes through every
  one in its own order before any comes back, and no line repeats the way in,
  the moving or the way out of the line before. Paused or calm, the words keep
  still once in.
- Continue Playing shows each song's cover: a small copy of the cover the
  player showed is kept with the list (on this computer only), on the big
  screen and in the player.

## 0.13.0 (2026-12-03)

- The app updates itself: `npm run release` builds the installer and puts it
  in the app's updates folder on this computer, and the app installs it
  quietly the next time nothing plays (it looks every minute), then starts
  again as the new version. Nothing is downloaded from anywhere. Why the last
  look did or did not update is written in `update-log.txt` in that folder.

## 0.12.0 (2026-12-03)

- The big lyrics have 300 looks: a typeface, a colour (plain, fire, neon, block
  or ice), a way for the words to arrive and an angle. Each song goes through
  all 300 in its own order before any comes back, and no line shares its
  typeface, colour or arrival with the line before. The squiggles are mixed
  per song too.

## 0.11.0 (2026-12-03)

- Cast the big screen to a TV: the Cast button (or "Cast big screen to a
  TV..." in the tray) opens Windows' Cast list, and the big screen moves to
  the TV picked; it comes back when the TV disconnects. TVs that a graphics
  driver reports as HDMI are recognised too.
- The installer really ends the running app before replacing it, so an update
  no longer quietly keeps the old version.

## 0.10.0 (2026-12-02)

- The big screen scrolls (lists, cover flow, lyrics ahead and back), searches
  as you type, and moves more.

## 0.9.0 (2026-12-02)

- The big screen: the full player on the second monitor, over the song's music
  video, with no lyrics or small player on the other monitors while it shows.
- A deeper lyrics search (a tray switch), a sharper big screen, and a cache on
  disk for lyrics, covers and videos.
- Long lyric lines stay on screen.

## 0.8.0 (2026-12-02)

- A first-run welcome, Start with Windows in the tray, the browser extension
  bundled, and an uninstaller that cleans the registry.

## 0.7.0

- A moving wallpaper made from the cover, behind the desktop icons.

## 0.6.0

- The browser companion: the song on YouTube Music, SoundCloud and Amazon Music.

## 0.5.0

- Search and Continue Playing in the player, from the app's own history and
  Apple's catalogue.

## 0.4.0

- The desktop player: a glass window in three sizes, with cover flow.

## 0.3.0

- Lyrics on the desktop, in step with the song.

## 0.2.0

- Calm mode, stepping aside for full screen, and the cover as the tray icon.

## 0.1.0

- The edge light, drawn from the song's colours and beat.
