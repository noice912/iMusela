# Measurements

One entry per phase, newest last. Memory and CPU cover the app's whole process
tree (the app plus the WebView2 processes it starts).

## 2026-12-02: Phase 1 upfront proof (overlay window)

**Question:** can a see-through, click-through, always-on-top web view window
run a glow animation smoothly on every display, and what does it cost? If it
alone exceeds 120 MB the light is drawn natively instead.

**Answer:** yes, at 83 to 88 MB. The web view route stays.

### Machine

| | |
|---|---|
| OS | Windows 11 Pro, build 26200 |
| CPU | Intel Core i9-13900KF, 32 logical cores |
| GPU | NVIDIA GeForce RTX 4070 Ti |
| Displays | 1 connected: 3840x2160, 120 Hz, 150% scaling |
| WebView2 runtime | 158.0.4370.45 |
| Tauri | 2.13.0, release build, `opt-level = "s"` |

### What ran

Throwaway app (not in the repository): one borderless transparent window per
display, one pixel shorter than the display, with a glow on all four edges.
The glow's brightness followed a slow wave and swelled every 500 ms, decaying
over 250 ms, as a stand-in for a beat. Each run lasted 40 seconds; sampling
started after 12 seconds and took 9 samples. Two ways of drawing were compared:

- **strips:** four gradient strips whose opacity and scale change each frame.
  The browser engine only re-composites; nothing is repainted.
- **shadow:** one full-screen element whose inset shadow changes each frame.
  The whole 4K surface is repainted every frame.

### Results

| | strips | shadow | before launch |
|---|---|---|---|
| Frame rate (average / lowest second) | 120.0 / 120.0 | 120.0 / 120.0 | |
| Frames longer than 25 ms, over 36 s | 0 | 0 | |
| Memory, private working set (average / peak) | 83.1 / 87.2 MB | 88.1 / 90.2 MB | |
| Memory, working set summed over processes | 347 MB | 358 MB | |
| Memory, committed (private bytes) | 227 MB | 342 MB | |
| CPU, share of whole machine | 0.45% | 0.47% | |
| GPU 3D, the app's processes | 1.6% | 3.5% | |
| GPU 3D, desktop compositor (dwm) | 0.74% | 0.76% | 0.11% |
| GPU 3D, whole machine | 2.4% | 4.4% | 0.19% |
| Processes | 1 app + 6 WebView2 | 1 app + 6 WebView2 | |

A first strips run, before the focus fix below, gave 87.4 MB average and
91.8 MB peak.

**Which memory number counts.** "Private working set" is the Memory column in
Task Manager, so it is the number a person would compare against Apple Music,
and it is the one the 120 MB rule is judged on. The summed working set is
larger because pages shared between the WebView2 processes are counted once
per process.

### Behaviour checks

Checked by reading window properties and single screen pixels while the proof
ran. No screenshot was taken.

| Check | Result |
|---|---|
| See-through: centre pixel identical before and during | pass (59,63,66 both) |
| Glow visible: bottom-edge pixel turns amber, returns after exit | pass (228,221,227 to 240,199,154 and back) |
| Click-through: the window under the pointer is never the overlay, centre or edge | pass |
| Always on top | pass |
| Does not take keyboard focus | **failed at first**, pass after fix |
| Kept out of Alt-Tab | **failed at first**, pass after fix |
| Not treated by Windows as a full-screen app | pass (notification state unchanged) |

### Findings that change the build

1. **Focus and Alt-Tab need raw window styles.** Tauri's `focused(false)` and
   `skip_taskbar(true)` were not enough: showing the window took focus from
   the app in front, and the window carried the style that lists it in
   Alt-Tab. The fix that passed: add `WS_EX_NOACTIVATE` and `WS_EX_TOOLWINDOW`,
   remove `WS_EX_APPWINDOW`, and show with `SW_SHOWNOACTIVATE` instead of
   Tauri's `show()`. Tasks 5 and 6 use this.
2. **Make the window one pixel shorter than the display.** At that size
   Windows did not treat it as a full-screen app. An exact-size window was not
   tried.
3. **Draw with strips, not shadows.** Same frame rate, half the GPU work and
   115 MB less committed memory. Task 6 uses strips.
4. **The page runs at the display's rate (120 here), not 60.** The plan asks
   for 60. Task 6 should cap the loop at 60 updates a second, which should
   roughly halve the GPU figures above; that is not measured yet.

### Not covered

- **More than one display.** Only one was connected, so "every display" was
  exercised with a count of one. Each extra display adds a window and a
  WebView2 renderer process.
- **Weaker graphics.** The GPU figures come from a high-end card. A laptop's
  built-in graphics will show higher percentages; phase 2's calm mode exists
  for that.
- **The rest of the app.** 83 to 88 MB is the light alone. Lyrics, player and
  wallpaper each add a window against the 200 MB working target.
- **Real audio.** The beat was simulated.

## 2026-12-02: Phase 1 (the edge light, end to end)

**Question:** with the real app following real audio, is it under the memory
budget (lighter than Apple Music; 200 MB working target), and does it do
nothing when nothing plays? If it is over, the light moves to native drawing
before phase 2.

**Answer:** about 85 MB while playing and nothing running but one small
process when idle. The web view route stays. The side-by-side reading against
Apple Music is **not done yet**; see "Still to do".

Same machine as above. Release build (`opt-level = "s"`, link-time
optimisation, stripped); the app's own program file is 6.8 MB and the installer
is 1.7 MB.

### What ran

The real app, following `core/examples/test_player.rs`: a stand-in music app
that plays a steady 120-beats-a-minute click track at 3% volume and reports
itself to Windows as a song with a cover. It was used instead of a real player
so the readings can be repeated and nobody's music is touched. The app listened
to that one program's audio, found the beats and drew the light on the one
connected display. Readings were taken with `tools/measure.ps1` (playing: ten
readings over about a minute, starting 12 seconds after launch) and
`spike/check-idle.ps1` (idle: one minute, starting 16 seconds after the music
stopped).

### Results

| | Playing | Idle (music stopped more than 10 s ago) |
|---|---|---|
| Processes | 1 app + 6 WebView2 | 1 app |
| Memory, private working set (average / peak) | 84.5 / 87.5 MB | not read separately |
| Memory, working set summed over processes | 362 MB | 35 MB |
| Memory, committed (private bytes) | 232 MB | 10 MB |
| CPU, share of whole machine | 0.20% (6% of one of 32 cores) | 0.002% (31 ms in 60 s) |
| GPU 3D, the app's processes | 0.46% | 0 in six readings |
| Light windows open | 1 | 0 |

Against the proof: memory is the same (the proof's 83 to 88 MB was already
almost all browser engine), and capping drawing at 60 a second brought the GPU
figure from 1.6% to under 0.5% even with real audio analysis added.

With the light switched off in the tray, or its only display switched off, and
music playing: no WebView2 processes, 15 threads, and 0 ms of processor time
over 12 seconds (debug build).

### What was checked on screen

By reading a row of pixels at the left edge of the screen while the test
player ran (no screenshots):

| Check | Result |
|---|---|
| The light swells on the beat | a swell every 499 to 500 ms against a 500 ms click track |
| Depth | strips are 65 px at rest and 130 px on a beat (3% and 6% of 2160); the part visibly different from the desktop reaches about 41 px and 95 to 110 px, because the glow fades to nothing at its inner edge |
| Fade in on play | about 600 ms |
| Fade out on pause | about 900 ms; the window stays open |
| Colours follow the cover | pink edge and blue body for a blue-and-pink cover; glides to green and yellow over about 1.5 s when the cover is swapped |
| Ten seconds after the music stops | the light window closes and the WebView2 processes exit |
| Resuming within ten seconds | the same window fades back in |
| See-through and gone after exit | centre pixel unchanged; no difference left after the app closes |

### Found along the way

- **A cover that arrives after its title was being missed.** The app
  remembered each song's cover by title, so when a player sent the new title
  first and the new cover a moment later, the old colours stayed for the whole
  song. Fixed: the cover is read again whenever the player says the song's
  details changed.
- **The app kept listening with the light switched off.** Fixed: no light
  wanted on any display means no listening.

### Still to do (needs a person)

- **Apple Music side by side.** Apple Music is installed on this machine but
  was not running. Play a song in it with the app running, then run
  `powershell -File tools\measure.ps1` and add both rows here. For scale only:
  Spotify, paused, read 960 MB on the same measure.
- **Task Manager by eye** with nothing playing: the app should sit at 0% CPU
  and 0% GPU.
- **Clicking, dragging and typing through the light**, including on the
  taskbar.
- **An hour of normal use** of the installed app.

### Not covered

- More than one display, and a display plugged in or removed while a song
  plays (picked up at the player's next update, not instantly).
- Weaker graphics than this machine's.
- Dense music by ear: the click track is the easy case for finding beats.

## 2026-12-02: Phase 2 upfront proof (icon redraws, full-screen notice)

**Questions:** can the icon by the clock be redrawn 15 times a second cheaply,
and can the app learn that something went full screen without checking on a
timer?

**Answers:** yes to both, with one part left for a person's eyes.

### Icon redrawn many times a second

Throwaway program: a tray icon (a disc with a ring that swells every 500 ms)
set again from freshly drawn pixels at a fixed rate for 30 seconds. Processor
time was read over 20 of those seconds.

| | 15 a second | 30 a second |
|---|---|---|
| The program itself | 62 ms (0.31% of one core) | 219 ms (1.09% of one core) |
| Explorer, which draws the taskbar | 125 ms (0.62% of one core) | 234 ms (1.17% of one core) |
| Time to hand over one picture (average / worst) | 0.44 / 2.2 ms | 0.41 / 2.0 ms |
| Redraws that failed | 0 of 448 | 0 of 892 |
| Drawing objects held by the program, start and end | 7 and 7 | 7 and 7 |

Explorer's figure is an upper bound: with nothing running it used more than
that by itself in a 15-second baseline (1.3 s), so the icon's share is lost
in its ordinary activity.

**Not confirmed: that it looks smooth.** Windows put the new icon in the
hidden-icons overflow, as it does for every new app, so its pixels could not
be read from the screen. Someone has to drag the icon onto the taskbar and
look. 15 a second stays the plan.

### Full-screen notice

Throwaway program: a window that is never shown registers with the taskbar
for its "an app went full screen" notice, then waits. A borderless window
covering the whole display was opened for two seconds.

| | |
|---|---|
| Notice when the window opened | 78 ms after it appeared |
| Notice when it closed | about 20 ms after it closed |
| Work done while waiting | none (the program sleeps until Windows sends a message) |

The notice only says "something changed". Which display is covered is worked
out at that moment by looking at the window in front. Not tried: a real game
in exclusive full screen, and a browser video going full screen inside a
window that was already in front.

## 2026-12-02: Phase 2 (calm, stepping aside, the icon)

**Questions:** is calm really cheaper, does the icon cost anything worth
worrying about, and is the app still under its memory budget and still doing
nothing when nothing plays?

**Answers:** memory is unchanged at about 84 MB while playing. Calm roughly
halves the graphics-card work. The icon by itself costs about 1% of one
processor core and no extra memory. Idle is still one small process doing
nothing. The processor reading while a light is showing moves around too much
between runs to say calm is cheaper there; see "What the numbers do not show".

Same machine, release build (program file 6.9 MB, installer 1.7 MB), same
stand-in player as phase 1 (120 beats a minute at 3% volume). Each reading is
`tools/measure.ps1` over about 50 seconds, starting 12 to 15 seconds after
launch.

### Results

| | Memory, average / peak | Processor, share of machine | Graphics card (3D) | Processes |
|---|---|---|---|---|
| Full: light and beating icon | 83.5 / 86.2 MB, 82.8 / 85.3 MB | 0.21%, 0.51% | 0.42%, 0.48% | 7 |
| Full, cover icon switched off | 81.5 / 84.6 MB, 82.9 / 85.1 MB | 0.46%, 0.16% | 0.58%, 0.46% | 7 |
| Calm (set to Always) | 79.9 / 81.5 MB, 83.1 / 84.6 MB | 0.25%, 0.18% | 0.16%, 0.26% | 7 |
| Icon only (light switched off) | 3.3 / 3.3 MB | 0.03% (1% of one core) | 0 | 1 |
| Idle (music stopped more than 10 s ago) | 5.3 / 5.3 MB | 0 | 0 | 1 |

Two figures in a cell are two separate runs. The machine has 32 cores, so
0.2% of the machine is about 6% of one core.

### What was checked on screen

All with the stand-in player, on the one 3840 x 2160 display:

- **Calm.** At full the glow reaches 41 px at rest and 100 px on each beat,
  every 500 ms, and the picture at the edge changed 46 times a second. Set to
  Always calm, it reaches 41 to 48 px (no swell; it still brightens with
  loudness) and the picture changed 20 times a second.
- **Stepping aside.** A borderless window covering the whole display was put
  in front for four seconds. The light's window was gone about half a second
  after that window was started, and back 0.3 seconds after it closed. With
  "Step aside for full screen" switched off the light stayed.
- **The light does not hide from itself.** Its own window covers the display
  and stayed up throughout.
- **The icon** (read from the debug build's log, not seen; see below). It goes
  from the app's icon to the beating cover when the song starts, is redrawn
  four times per beat (ring steps 7, 5, 2, 0; 45 drawings in six seconds; each
  takes 1 to 3 ms), goes still on pause, and is the app's icon again ten
  seconds later. In calm it shows the cover and never beats. With the light
  switched off it still beats. With "Cover as icon" switched off it never
  changes.
- **Power facts from Windows.** `core/examples/power.rs` printed the facts
  once at start and then only when the full-display window opened and closed,
  and used 0 ms of processor time over 12 seconds.

### What the numbers do not show

- **Processor use with a light showing varies between runs, from 0.16% to
  0.51% of the machine, in every mode.** The app's own part is small (the
  icon-only row is the app doing all its listening and icon drawing with no
  light: 0.03%), so the variation is inside the browser engine that draws the
  light. The cause was not found. Calm is clearly cheaper on the graphics
  card; on the processor it cannot be told apart from full with these
  readings.
- Phase 1's side-by-side reading against Apple Music is still not done.

### Still to do (needs a person)

1. Drag the icon out of the hidden-icons overflow onto the taskbar, play a
   song, and look: does the ring beat smoothly, and does the cover look right
   at that size?
2. Switch Energy Saver on (Settings > System > Power) while a song plays: the
   light should stop swelling within two seconds, and start again when it is
   switched off. This machine has no battery, so "on battery" could not be
   tried at all.
3. Play a real game, and a browser video, in full screen: no light on that
   display, and it comes back afterwards. With two displays, the other one
   keeps its light.
4. Restart Explorer (Task Manager > Windows Explorer > Restart) while a song
   plays: the icon should come back as the cover.
5. Click through the new menu entries: Light > Calm mode, Light > Step aside
   for full screen, and Cover as icon.

### Not covered

- A second display, on battery, a UPS, a real exclusive-full-screen game, and
  a video going full screen inside a browser window that was already in front.
- A maximised window on a machine whose taskbar hides itself: the code treats
  it as ordinary work, not full screen, but this was not tried.

## 2026-12-02: Phase 3 (lyrics on the desktop)

**Questions:** do the lines change with the song, what does the lyrics window
cost, and is the app still under its memory budget and still doing nothing
when nothing plays?

**Answers:** with the stand-in player, a line is on screen within 50 ms of its
time and a jump in the song is followed within 40 ms. Lyrics add about 28 MB
while they show and almost no processor or graphics-card work, because the
page sleeps between lines. With the light and the lyrics both showing the app
uses about 112 MB, under the 200 MB budget. Idle is still one small process
doing nothing. How close the lines are to the singing with a real player has
not been checked; see "Still to do".

Same machine, release build (installer 1.8 MB), `tools/measure.ps1` over 40 to
50 seconds starting 12 seconds after launch. So that the app finds real
lyrics, the stand-in player passed for a well-known song (its title, artist,
album and length; still only the quiet click track as sound).

### Results

| | Memory, average / peak | Processor, share of machine | Graphics card (3D) | Processes |
|---|---|---|---|---|
| Light, icon and lyrics | 111.7 / 115.5 MB | 0.45% | 0.65% | 8 |
| Lyrics only (light and cover icon switched off) | 84.6 / 87.9 MB | 0.06% (1.8% of one core) | 0.02% | 7 |
| Idle (music stopped more than 10 s ago), after a song with lyrics | 8.1 / 8.4 MB | 0 | 0 | 1 |

For comparison, phase 2 measured the light and icon without lyrics at about
83 MB, and idle at 5.3 MB. The 3 MB more at idle is the part of Windows that
makes secure connections, loaded the first time lyrics are asked for, and the
lyrics of the paused song. One lookup is one or two requests to LRCLIB, made
0.4 seconds after a song starts and never again for that song.

### What was checked on screen

All with the stand-in player on the one 3840 x 2160 display, reading what the
lyrics page shows through WebView2's debugging port (`spike/check-lyrics.mjs`)
and listing the app's windows (`spike/app-windows.ps1`). In a debug build the
lyrics came from a test file with a line every two seconds.

- **In step.** Each line appeared 0 to 50 ms after its time, over several
  runs. The two lines before it stay above it, smaller and fainter.
- **A pause in the singing** (an empty line in the lyrics) clears the screen.
- **Pause.** The lines stay where they are and dim; on play they carry on from
  the same place.
- **A jump.** After jumping from 13 to 30 seconds the right three lines were
  up 30 to 40 ms later.
- **Another song.** The old lines went at once; the new song's lines were
  ready 0.4 seconds later. The window stayed open in between.
- **Idle.** Ten seconds after the music stopped the lyrics window and the
  light were both gone. On play they both came back, the lyrics at the right
  place, without asking LRCLIB again (three runs).
- **No lyrics, no window.** A song with no lyrics never opened a lyrics
  window.
- **Where it sits.** The window is the lower right of the display, above the
  taskbar: 2380 x 960 on this display, letters 54 px high, white with a dark
  edge. They were readable over a white web page.
- **The real service.** In the release build the stand-in player passed for a
  well-known song. The lyrics window opened 0.9 seconds after the app started,
  and lines of the expected lengths came up one after another.

### A fault found on the way

Coming back from idle, the light returned but the lyrics window was left half
made: there, unseen, with an empty page, and the app's main thread stuck. The
cause was a deadlock that had been possible since phase 1 and that the second
window made easy to hit: a light that has just opened asks the app for its
state, which was answered on the main thread and waited for a lock; the
thread holding that lock was waiting for the main thread to tell it about the
displays. The displays are now asked about before the lock is taken, and
pages are answered off the main thread. After the fix the same run passed
three times in a row.

### What the numbers do not show

- **Real players.** The stand-in player says exactly where its song is.
  Spotify says where it is about every five seconds, and Apple Music and
  browsers have not been looked at. The app adds the age of each report to the
  position, which should keep the lines within a fraction of a second, but
  that has only been reasoned about, not seen.
- **The wrong lyrics.** The app only accepts lyrics whose title and artist
  agree and whose length is within two seconds. Remixes, live versions and
  songs whose names are written differently by the player and by LRCLIB may
  get none, or in rare cases a different recording's.
- **A second display.** The choice of screen for the lyrics is tested as a
  rule but has not been seen on two real displays.

### Still to do (needs a person)

- [ ] Play ten real songs across Spotify, Apple Music and a browser player:
      each line should be up within a quarter of a second of the singing.
- [ ] Jump around in a real song and pause it: the lines should follow within
      half a second.
- [ ] Put a video or a game full screen while lyrics show: they should go, and
      come back afterwards.
- [ ] Look at the lyrics over a light, a dark and a busy wallpaper.
- [ ] With two displays: choose the other screen in the tray menu.

## 2026-12-02: Phase 4 proof (the glass look)

**Question:** can a see-through player bar have real blur behind it on this
Windows (11, build 26200), given that the player must never take focus?

**Answer:** yes, in one way only. That way gives a bar with slightly rounded
corners, not a full pill.

A throwaway mock (`spike/overlay-proof`, `glass_proof`) put a 760 x 72 player
bar at the bottom middle of the screen, never focused, over whatever was open,
and a picture was taken of each way of making glass:

| Way | What it looked like on a window that is not focused |
|---|---|
| Windows' own acrylic backdrop (what Tauri's `effects` gives) | A flat light grey slab, no blur. It only blurs while the window has focus. |
| Windows' own mica backdrop | The same: flat. |
| Tauri's `Blur` effect | A solid black rectangle. |
| The older blur-behind call (`SetWindowCompositionAttribute`, acrylic state) | Real blur of what is behind, tinted dark. Works without focus. |
| No blur, only see-through dark paint | A clean pill, but what is behind shows through sharp. |

Two more things came out of it:

- **Shape.** Cutting the window to a pill with a window region leaves a dark
  square remnant at one end when blur is on. Windows 11's own rounded corners
  work cleanly with the blur, but their radius is fixed by Windows (about
  8 px). So real glass means a rounded rectangle.
- **Risk.** The blur-behind call is not a documented part of Windows.
  Microsoft could change it. The app therefore falls back to see-through
  paint when the call is missing or fails, and in calm mode, where blur would
  be work for the graphics card.

**Decision:** the player is one glass card with rounded corners: real blur
where Windows gives it, paint where it does not. What the blur costs is paid
inside Windows' own compositor, not in the app's processes, so the app's
numbers will not show it; this is noted again with the phase's results.

## 2026-12-02: Phase 4 (the desktop player)

Release build, the stand-in player passing for a well-known song at 3% volume, one 3840 x 2160 display at 150%. Light, icon, lyrics and player all on. The app was tied to the stand-in player for the whole run. Measured with `tools/measure.ps1` through `spike/measure-player.ps1`.

### Results

| State | Memory (average / peak) | Processor (of the whole machine) | Graphics card | Processes |
|---|---|---|---|---|
| Playing, player at rest (its handle) | 125.5 / 129.9 MB | 0.46% | 0.6% | 9 |
| Playing, player's card open (nine covers) | 140.4 / 141.1 MB | 0.38% | 0.47% | 9 |
| Music stopped for ten seconds | 9.1 / 9.1 MB | 0% | 0% | 1 |

Budget: under 200 MB while playing. The player costs about 14 MB at rest and about 29 MB with its card open, over phase 3's 111.7 MB.

### A cost found and removed

The first measurement of the open card read 2.13% of the machine (68% of one core) against 0.82% at rest. The seek line was one long animation from where the song is to its end; a moving line has the whole window drawn sixty times a second, for a movement of a pixel or less a second. The line now moves once a second, together with the time beside it, and only while the bar is in sight. After that the open card reads no more than the player at rest.

### What was checked on screen (stand-in player, through the page's debugging port)

- The window opens as a handle (210 x 12 pixels at 150%), bottom middle, 18 pixels above the taskbar. The mouse coming in makes it the bar (1080 x 96); the cover opens the card (1080 x 510, same bottom edge); the mouse being away four seconds brings back the handle.
- Play/pause, next, previous and a jump to the middle of the song each arrived at the stand-in player; the title, the playing state, the time and the line followed.
- Seven albums came back for the artist, in order of year, with the song's album in the middle; clicking another cover brought it to the middle. An artist the catalogue does not know: the song's own cover alone.
- Switching the lyrics off in the player closed the lyrics window and saved the setting; on again reopened it.
- The source list shows Automatic and every player, with the followed one marked.
- Pause, then ten seconds: every window closed. Play again: all three reopened, the player at rest, and the albums were not asked for again.
- Real glass (blur and rounded corners) with the window never taking focus; in calm mode the page paints its own background instead.

### What the numbers do not show

- The blur itself is drawn by Windows' own compositor (`dwm.exe`), which these numbers do not include.
- Processor readings varied from run to run by a few tenths of a percent (0.82% and 0.46% for the same state), while the computer was in use for other things.

### Still to do (needs a person)

- Hover and click with the real mouse. During the checks the mouse was not moved for the user; one run did open as the bar because the real mouse happened to be over it, which says real hovering works, but every click was made through the debugging port.
- Every button against Spotify, Apple Music and a browser tab. No button was ever pressed on a real player.
- That the keyboard focus stays where it was when the player is clicked.
- The glass over the user's own wallpaper and over light windows; the handle's size and place by eye.
- A song of unknown length (a live stream): the seek line should not be there. Covered by tests of the arithmetic, not seen on screen.
- With two displays: the player follows the screen chosen for the lyrics.

### Not covered

- The list of songs beside the cover flow and playing an album from it: they need the service's own search and queue (phases 5 and 6).

## 2026-12-02: Phase 5 (search and Continue Playing)

### Proof, on paper

- **Spotify's own search is out for an app handed to other people.** Since February 2026 a Spotify developer app works only while its owner pays for Premium, each developer gets one, and it serves five people at most; search returns ten results at most. Every user would have to register their own developer app. So there is no Spotify sign-in: a picked song opens Spotify's own search for it (`spotify:search:`), and the user presses play there. Sources: Spotify's developer blog of 6 February 2026 and its migration guide.
- **Apple Music:** the Apple Music app for Windows is installed on this computer and has the `music:` kind of link registered. Whether opening a song's link makes it play or only shows it was **not tried**: by then the user was at the computer listening to their own music, and trying it would have taken that over. Apple's own help pages say a shared link opens Apple Music on the web, and people report mixed results with the app. The player therefore says "Opened in Apple Music. Press play there."

### Results

Release build, stand-in player, everything on, the app tied to the stand-in player.

| State | Memory (average / peak) | Processor | Graphics card | Processes |
|---|---|---|---|---|
| Playing, player at rest | 126.2 / 128.3 MB | 0.60% | 0.67% | 9 |
| Playing, cover flow open | 139.9 / 141.5 MB | 0.44% | 0.66% | 9 |
| Music stopped for ten seconds | 9.7 / 9.7 MB | 0% | 0% | 1 |
| Search panel open with ten results (test build) | 131.8 / 136.9 MB | 0.81% | 0.54% | 10 |

The search panel was measured in the test build, which can be told to leave the keyboard alone; the release build takes the keyboard when the search opens, and the user was typing elsewhere. The tenth process is the browser engine's own network helper, there because the search results' covers are loaded by the page.

### What was checked on screen (stand-in player; links written to a file, never opened)

- Typing a song and pressing Enter listed ten songs with covers, title, artist and album.
- Picking the first one while "listening on Spotify" produced `spotify:search:Daft%20Punk%20One%20More%20Time` and the words "Opened in Spotify. Press play there."
- Words with no match, full of odd characters: "Nothing found".
- A song joined Continue Playing after fifteen seconds of playing (at the next thing the player reported) and was saved to `history.json` with its names and the app only.
- Picking it from Continue Playing while "listening on Apple Music" produced `music://music.apple.com/search?term=...`.

### Still to do (needs a person)

- **Open a pick for real**, in Spotify and in Apple Music, and see what each app does with it. No link was ever handed to a real app.
- **Type with the real keyboard.** Clicking the search button should give the player the keyboard, and clicking elsewhere should close the search. Never tried: every test left the keyboard alone.
- Search with the internet off: the panel should say it could not search.
- Decide whether "opens, press play" is good enough against the description's "plays right where you listen". If not, the route for Spotify is the user's own developer app (needs Premium); for Apple Music it depends on what the first check above shows.

### Not covered

- Browser players (a song cannot be opened in a tab from here): phase 6.
- Covers in Continue Playing: the history keeps names only, so its rows have no picture.

## 2026-12-02: Phase 6 (browser companion)

### Proof, on paper

The extension reads only what the page already gives the browser (`navigator.mediaSession` and the page's own player) and sends it, when it changes, to a small host program the browser starts (`companion.exe`, 207 KB in the release build). The host passes it on through a pipe that only this user can open. It checks that the program at the other end is the app installed beside it. With no app running it sleeps on a signal and does nothing. Listening is a tray switch ("Music sites in the browser"), off by default; off means no pipe, no thread and no registry entry.

### Results

| State | Memory | Notes |
|---|---|---|
| App listening, no browser connected (test build, before the 10-second rest) | 50.4 MB working set, 13.7 MB private | 48 threads, of which 1 waits for a browser |
| Host program | 207 KB on disk | started and ended by the browser |

No release-build measurement with a tab playing: the test that would have shown it was cut short (see below), and the user asked to leave SoundCloud for later.

### What was checked on screen (test Edge with its own profile, sound muted, extension loaded unpacked)

- YouTube Music, signed out, "One More Time": the app's player said **YouTube Music** as the source, with the song's title, artist and length (5:21). The source list showed "YouTube Music - One More Time" next to Spotify.
- Where the song is, sampled side by side every 1.5 s: the app and the tab agreed within 0.1 s. That held while playing, after a jump from 5:05 to 1:00, and after a pause.
- Search from the player while YouTube Music played: "Searching YouTube Music. Pick the song there." The tab started loading `music.youtube.com/search?q=daft%20punk%20around%20the%20world`.
- Closing the test browser ended the host program by itself.
- In Chrome, the extension loaded with the same fixed id through Chrome's automation pipe. Recent Chrome ignores `--load-extension`.

### Found while testing

- **Edge signed the empty test profile in to the computer's Microsoft account by itself** and synced the user's own add-ons into it. The window and its profile were closed and deleted as soon as this was seen. Pages from that account were not read. Later tests used Chrome, which does not do this. Edge may now list one extra synced device for a few minutes.
- **The YouTube Music line under a music video's title is "Artist • views • likes"**: the view count was being taken as the album. Fixed. An album is now taken only when the third part is a year.
- A program started through WMI saw a different user registry and could not find the host. Not an app problem; the test launcher was changed.

### Still to do (needs a person)

- Install the extension in your own Chrome or Edge (load unpacked from `extension/`, or from the store once it is published), switch on "Music sites in the browser", play something on YouTube Music, and check that the player says YouTube Music.
- **SoundCloud: not tried** (left for later at the user's request). Its reading of the player bar was written from the page's structure and never run against a playing song.
- **Amazon Music: not tried.** It plays only for a signed-in account.
- **Bandcamp: tried in a page, not from the installed extension.** Its site script was run in public album pages (one artist's, and two compilations) with the sound muted: it read each song as the player moved on, split "Artist - Song" titles on the compilations, and named the song, artist, album and cover to the browser. Not yet seen in Windows' media controls through the extension itself, which runs the script in its own copy of the page's scripts. Discover's bar (2.56.0) was read the same way: the song, artist, length, place and play state, with the clock ticking along waking nothing and play and pause waking the reader; a jump along the line was not tried, as the page's line could not be moved from a script.
- A song changing by itself (next in the queue) and a tab closing while the browser stays open: written and covered by the parsing tests, not watched on screen.
- Two browsers playing music sites at once.

### Not covered

- Queue, likes, playlists and Amazon's lyrics (need signed-in accounts; ruling R37).
- Continue Playing for a browser site: the history keeps the browser, not the site.
- Uninstalling does not remove the two registry entries; switch the setting off first. Phase 8.
- Publishing the extension needs the user's own store account.

## 2026-12-02: Phase 7 (moving wallpaper)

### Proof, part (a): a window behind the desktop icons

The desktop on this build (Windows 11, build 26200) is layered the 24H2 way. Inside `Progman`, the icons (`SHELLDLL_DefView`) sit on top and the wallpaper layer (`WorkerW`) underneath. Another wallpaper program's window is already drawing inside `WorkerW` on this computer.

The check never looks at the screen as a picture. It finds one point where no window stands in front of the desktop, and reads that single pixel with a test window of an odd colour (250, 0, 250) placed under it. A control (the same window as an ordinary one at the bottom of the pile) showed the colour every time, so the check works.

| Where the test window went | Plain window | App's real window (WebView2) |
|---|---|---|
| In `Progman`, between the icons and `WorkerW` | not shown | not shown |
| In `WorkerW`, on top of the other program's window | not shown | not shown |
| In `Progman`, above the icons (test only) | not shown | not shown |

In every case the window sat where intended, at full size and visible to Windows, and the page painted the colour. Nothing placed inside the desktop's layers reached the screen. The likely reason is the other wallpaper program, which draws the desktop itself. That was not tested by pausing it: it is the user's program.

### Results (test build, stand-in player, only the wallpaper on)

| | Memory | Processor | Graphics card | Processes |
|---|---|---|---|---|
| Smooth drift (60 moves a second) | 106.5 MB | 0.98% (31% of one core) | 1.52% | 8 |
| Stepped drift (4 moves a second), kept | 109.2 MB | 0% | 0.05% | 8 |

The soft cover is the cover at 24×24 pixels, blurred: under 8 KB, made once per song.

### Still to do (needs a person)

- **Pause the other wallpaper program, switch on "Moving wallpaper", play a song, and look at the desktop.** If the cover shows, behind the icons and dimmed, the feature works and can be switched on by default. If it does not, try the test build with `APP_WALLPAPER_LAYER=worker`.
- With it showing: pause (it should fade out), play (fade in), a full-screen game (it should go), two displays.
- The open decision on music videos (roadmap phase 7): Apple's moving artwork needs a paid developer key; the YouTube Music video would have to be mirrored from the tab.

### Not covered

- Whether the wallpaper and the other wallpaper program can share the desktop at all.
- Moving artwork and music videos.

## 2026-12-02: Phase 8 (ready to hand out)

### Results

| | Result |
|---|---|
| Installer | 2,035,695 bytes (unsigned), with `companion.exe` and the extension folder |
| Release app, nothing playing, welcome already seen | 1 process, 24.9 MB working set (4.2 MB private), 0 ms of processor time over 10 seconds, no web view |
| Welcome on first start (test build) | did not take focus; fits in one screen; extension folder found; "Got it" closed it and its web view exited; second start opened no page |
| Start with Windows | registry test wrote and removed the value; nothing left behind |
| Uninstall hook | with update mode: all three entries kept; without: the `Run` value and both host keys removed |

### Still to do (needs a person)

- **Install it over the old copy** (the earlier installer is still on this computer), then quit and start it: the welcome should show once.
- Tick "Start with Windows" in the tray, sign out and in: the app should be in the tray. Untick it.
- Click "Show the extension's folder" in the welcome and load it in Chrome or Edge.
- Uninstall: the tray icon, the start-up entry and the browser host entries should all be gone.
- On a clean Windows 11 machine: from download to a glowing screen, with a stopwatch. SmartScreen will warn until the installer is signed.

### Not covered

- Signing (needs a code-signing certificate) and automatic updates (need somewhere to publish releases). See the phase 8 plan.
- Running the real installer and uninstaller: that would replace the user's installed copy.

## 2026-12-06: The big screen stays under other windows

**Question:** does the big screen keep under the user's other windows, when
it opens and when it is asked to come up?

**How:** a debug copy (`APP_TEST_ID=dev.appname.stagetest`, big screen on
this monitor, `APP_STAGE_OFFSCREEN`, `APP_NO_KEYBOARD`), its place among the
top-level windows read with `EnumWindows`, then asked to the top with
`SetWindowPos(HWND_TOP, SWP_NOACTIVATE)`. The keyboard and the mouse were
not touched.

| Check | Result |
|---|---|
| With only the handler that refuses to come up, as it opened | on top of the user's apps: 23 visible windows under it, only the always-on-top ones (6) over it |
| The same, asked to the top | back down, just over the desktop |
| With the handler and a push down as it opens, as it opened | just over the desktop: 28 visible windows over it, only the desktop under it |
| The same, asked to the top | the same place, just over the desktop |

### Not covered

- A real click, and real typing in its search: each asks the window to come
  up the way the test did, but neither was tried with the real mouse or
  keyboard.
- That it leaves the taskbar free on the only monitor: the test copy opens
  off every monitor, so its size there was not seen.

## 2026-12-06: Sound, the equaliser and effects

**Question:** do the Sound sheet's rules match RigControl's, does iMusela
find Equalizer APO and the outputs on a real PC, and does the sheet work
with a mouse and keys?

**How:**

- The rules (bands and their limits, presets, the Equalizer APO text, the
  RigControl reader, the ambience impulse, the file writer) by unit tests,
  RigControl's exact-text tests ported among them. The writer only ever
  wrote to temporary folders.
- Equalizer APO and the outputs found on the user's PC by a test that only
  reads: its config folder from the registry, the outputs it is set up on
  (8, the default headphones among them), and the virtual cables told apart.
- The sheet in a browser with a stand-in for the app: a real drag of the
  1 kHz point to 1497 Hz and +9 dB (the moves merged into 3 changes, sent
  one at a time), the curve's keys, the effect sliders by keys, the switch,
  31 bands, presets, Save as, Esc, E, a click outside, and the settings'
  **Sound...** line.

### Not covered

- Hearing it: no test wrote to the real Equalizer APO folder, so the
  equaliser changing the sound on the user's headphones is not yet heard.
- The sheet inside the app on the big screen (only in a browser with the
  stand-in), and its look on a monitor smaller than 1920 x 1080.
- Memory and CPU: nothing new runs while the sheet is closed but one thread
  that waits for a change.


## 2026-12-06: Also play on

**Question:** do Also play on's rules match RigControl's, and does its part
of the sheet work with a mouse and keys?

**How:**

- The rules by unit tests: where the copy may play (never the source, never
  a virtual cable, a ticked output that is away named as it was), the delay
  line (exact at 0 ms, whole frames, a 10 ms fade when moved), the volume
  (exact at 100%, ramped across a block), the drift buffer (filling to its
  cushion, silence while nothing plays, a frame dropped or repeated when
  the clocks drift, cut back past 150 ms; a simulated 3 hours at four
  clock rates stays near the cushion), and the retry waits (1, 2, 5, 10,
  then 30 s, at once when the devices change). RigControl's tests were
  ported among them.
- The sheet in a browser with a stand-in for the app: the switch, ticking
  an output, a delay drag merged into fewer changes with the slider keeping
  its focus, the volume, each state line, the why-not line, the Equalizer
  APO note, the source chosen as one of the copies, Esc from a slider.

### Not covered

- **Not tried on a real output.** No test opened a stream on any device on
  the user's PC, by the rule that tests never play sound on real outputs,
  and a debug build only plays with APP_PLAY_ON set. The capture, the
  output streams and the timing between two real devices are compiled and
  checked by clippy only.
- The section inside the app, and on a monitor smaller than 1920 x 1080.
- Memory and CPU while it plays: at most about a second and a half of
  sound held per output (its buffer and its delay), and one thread for the capture plus one per output.

## 2026-12-07: Playing in iMusela

**Question:** does a song picked with iMusela chosen play inside the app, in
a window that never shows, and do the player's buttons reach it?

### Covered

- In a test copy (its own settings, a debug build, so the video plays
  muted): "One More Time" searched and picked with iMusela chosen answered
  "Playing in iMusela."; the hidden window opened and the video played
  (its time went 31 s to 34 s in 3 s while the window stayed hidden).
- A second session, "iMusela - One More Time", showed beside the player
  already open, and no other new one.
- Followed, its pause paused the video, seek went to 2:00 and play went on
  from there; the app's clock said 2:03 when the video did.
- A second song picked while the first played replaced it ("Dreams").
- By unit tests: the session it makes, YouTube's player states (playing
  while filling its buffer, ended), when the app is told (start, stop, the
  length learnt, a jump of over 1.5 s), and the embedded player's address.

### Not covered

- **Not heard.** By the rule that tests never play sound, the test copy
  played muted. Whether Windows then shows the app itself as one more
  player in its volume flyout (and so in iMusela's list) is not known.
- A video YouTube refuses outside its site was not met; the next is tried.
- The installed app's origin (`tauri.localhost`) with YouTube's player
  playing with sound; the big screen already uses the same player muted.

## 2026-12-07: Signing in to the music pool

**Question:** does signing in to the pool from iMusela work, last, and
give the in-app player the pool's videos?

### Covered

- Against a stand-in for the pool on this computer (the real one was never
  asked), in a test copy: the menu said "Music pool · Not signed in ·
  Sign in..."; choosing Sign in opened the stand-in's page, which set its
  sign-in cookie (30 days, as the pool's); iMusela read it, asked
  `/api/me`, closed the window and said "Signed in as Stand-in".
- After the test copy was closed and started again it was still signed in.
- Playing "One More Time" in iMusela asked the pool for the video by the
  song's Spotify id, title and artist. The pool's first video was one
  YouTube refuses: it was skipped, the pool was told
  (`/api/youtube/bad` with the song's and the video's ids), and the
  backup played.
- Sign out told the pool (`/api/logout`), the menu said Sign in again, and
  the next song played without asking the pool.
- By unit tests against a stand-in server: the cookie sent, the questions
  asked, the pool's pick then its backups, "not found" as no videos, a
  sign-in the pool no longer knows.

### Not covered

- The real pool site, a real invite code and a real Spotify sign-in.
- Spotify's sign-in with Google, Apple or Facebook inside the window: some
  of those refuse to sign in inside an app's own web view.
- The length of the song: iMusela's search gives none, so the pool matches
  without it.

## 2026-12-07: Playlists

**Question:** do the pool friend's playlists show on the big screen and play
in iMusela one after another?

### Covered

- Against stand-ins for the pool and for Spotify on this computer, in a test
  copy signed in to the stand-in pool: the Continue Playing heading became a
  switch, and Playlists listed "Liked Songs" then the stand-in's "Road trip".
- Opening "Road trip" asked the pool for its songs through its Spotify
  proxy; the stand-in refused `/items`, as Spotify does for some accounts,
  and iMusela read `/tracks` instead. The sheet showed the three songs, the
  explicit one marked.
- Play played the first song in iMusela; Next went to the second; Previous
  more than 3 seconds in started the song again, and before that went back
  one; the end of a song played the next.
- With safe mode on, the sheet said "2 songs · plays in iMusela · 1 explicit
  left out" and the explicit song did not play.
- By unit tests against a stand-in server: playlists and their counts,
  following Spotify's next pages (never to another address), liked songs,
  local files skipped without reading a page twice, `/items` falling back to
  `/tracks`, the queue's next, previous and end.

### Not covered

- The real pool and the real Spotify API, with a real account's playlists.
- Playlists on the small desktop player: they are on the big screen only.
- Shuffle and repeat for a playlist played in iMusela.

## 2026-12-08: Next on a list played in iMusela

**Question:** why did Next do nothing on a playlist played in iMusela, while
the end of a song still moved on?

### Covered

- Found: playing with sound, the hidden player window shows up among
  Windows' media sessions as `msedgewebview2.exe` ("Edge"). Browsers rank
  above other apps when iMusela picks what to follow, so it followed that
  session, and Next went to Windows, which the page has no answer for.
  Muted test copies never made that session, which is why 3.26.0's tests
  missed it.
- In a test copy (sound cut by the browser's `--mute-audio`): the end of a
  song moved to the next three times out of three. With the fix, the
  `msedgewebview2.exe` session left the list once an album played in
  iMusela, iMusela was followed, and Next went Aerodynamic → Digital Love →
  Harder Better Faster Stronger.
- Unit tests: the session goes while iMusela plays, and stays while nothing
  does.

### Not covered

- The fix in the installed app with real sound and the real pool.
- Another app built on WebView2 playing at the same time as iMusela: its
  session is left out too while iMusela plays.

## 2026-12-10: The big screen in a window

**Question:** with one monitor, as on a laptop, does the big screen open by
itself in an ordinary window, and does its page fit a laptop's screen?

### Covered

- A test copy told to see only the main monitor (`APP_ONE_MONITOR`, debug
  builds only), its window kept off screen at 1366 x 768 (`APP_STAGE_SIZE`):
  the big screen opened by itself in a window with a title bar, resizable
  edges and a taskbar button, without taking the keyboard.
- At 911 x 512 (1366 x 768 at 150 %), the clock, the buttons, Continue
  Playing, the cover and the bar all fit, with nothing cut off or overlapping.
- The collapse button switched it off and brought back the small player and
  the desktop lyrics; **Big screen in a window** brought it back. **Big screen
  filling this monitor** replaced the window with the big screen filling the
  monitor, and the window came back from its own switch.
- Unit tests: which monitor gets a window (only the only one, not when asked
  to fill it, cast to a TV or switched off); where it opens (three quarters
  of the free screen in the middle, where it was left, brought back when left
  off the screen or bigger than it, never under 900 x 560); the new settings
  are on to begin with and kept.

### Not covered

- Keeping where the window was moved: the test copy's window stays off
  screen, so it keeps nothing. Only the placing rules are tested.
- A real laptop, and the window's own close button and Alt-Tab, which need
  it on screen.
