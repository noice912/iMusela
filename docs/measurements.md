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
