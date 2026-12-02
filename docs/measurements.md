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
