# Sound: the equaliser, effects and Also play on, in iMusela

## Why

The user's other app, RigControl, has an Audio part (once the standalone
Audio Controller). Its equaliser, its effects and "Also play on" are wanted
in iMusela, in iMusela's own look, so that everything about how music sounds
sits in the app that is about music. The soundboard and the virtual
microphone stay in RigControl.

## Goals

- **Equaliser:** 10 bands whose centres can be moved (32 Hz to 16 kHz to
  start, Q 1) or 31 fixed third-octave bands (20 Hz to 20 kHz, Q 4.32),
  each -24 to +24 dB, on the speakers or headphones the user picks.
- **Effects:** the five sliders, each 0 to 100 %: Bass Boost (low shelf at
  100 Hz, up to +12 dB), Fidelity (high shelf at 6 kHz up to +8 dB, plus a
  12 kHz peak up to +4 dB), Ambience (a short, light reverb, wet up to
  0.35), Surround (stereo widening, side gain up to x2) and Dynamic Boost (a
  loudness contour: low shelf up to +6 dB, high shelf up to +4 dB).
- **Presets:** Flat, Music, Rock, Pop, Hip-Hop, Electronic, Gaming, Movies,
  Voice & Podcast, Treble Clarity (the same values as RigControl), plus the
  user's own: save as, rename by saving again, delete.
- **Also play on:** a copy of everything on the chosen speakers or
  headphones also plays on any other outputs ticked, each with its own delay
  (0 to 500 ms, to line up with Bluetooth) and volume (0 to 100 %, never a
  boost). The copy carries the equaliser, because it is taken after it.
- **In iMusela's look:** a sheet of glass on the big screen, like the
  album's songs.

## Not goals

- The soundboard, the virtual microphone, the encrypted sound library and
  RigControl's "System EQ" through a virtual cable.
- Installing Equalizer APO or any driver. iMusela only says it is needed,
  with a link to its own site.
- A Mac version. On a Mac the sheet is not offered.

## Anti-goals

- Changing Windows' default speakers, any device's own volume, or another
  app's settings.
- Touching RigControl's files (its `AudioController.txt` or its
  `ambience.wav`); iMusela only reads RigControl's file, to start from it
  and to warn.
- Sending any sound off the computer. The copy for Also play on lives in
  memory only.
- A copy played back into the device it came from (a loop), or into a
  virtual cable (a call would hear the music).

## Approaches considered

- **A (chosen): rewrite in iMusela.** The equaliser and effects become a
  small Equalizer APO file written in Rust; Also play on is written with
  Windows' own audio calls (the `windows` crate iMusela already uses, no new
  crates), and Windows converts the sound to each output's format. One app,
  no .NET. Also play on's clock-drift handling is new code and has to be
  tested again.
- B: RigControl's C# audio code as a helper program driven by iMusela. It
  reuses tested code but adds a .NET program of about 70 MB and a second
  language to keep.
- C: iMusela as a remote for RigControl. Needs RigControl running and
  changes to it.

The user chose A.

## The design

### Where it is

- A **Sound** button on the big screen's bar, beside the volume, and a
  **Sound...** line in the settings, open the **Sound** sheet: glass, like
  the album's songs sheet, over the right half of the big screen. Esc or a
  click outside closes it. Not on a TV (the TV link shows no button): the
  sound is the computer's to change.
- From the top of the sheet:
  1. **Speakers or headphones:** which output the equaliser and effects are
     for, and Also play on copies (a list of the active playback devices;
     the first time, the Windows default at that moment). This choice is
     kept; it does not follow later changes of the Windows default.
  2. **Equaliser** switch, the preset list, **Save as...** and **Delete**
     (own presets only), and **10 bands / 31 bands**.
  3. **The curve:** the equaliser's real response, drawn as a glowing line
     in the song's colours over a faint grid (20 Hz to 20 kHz on a log
     scale, -24 to +24 dB), with one point per band. Drag a point up or
     down for its gain; with 10 bands, sideways too for its centre (kept
     between its neighbours). Arrow keys move the chosen point; Home sets
     it to 0 dB.
  4. **Effects:** the five sliders.
  5. **Also play on:** a switch, then every other playback device with a
     tick, and for each ticked one its delay and volume sliders and a line
     saying whether it is playing ("Playing", "Not connected", "Trying
     again...").
- What cannot work is said in one plain line where it applies: "Equalizer
  APO isn't installed. It's free: equalizerapo.com." / "Equalizer APO isn't
  set up for these headphones. Open its Device Selector and tick them." /
  "RigControl's equaliser is on too, so the two add up. Turn Effects off in
  RigControl." Also play on works without Equalizer APO.

### Equaliser and effects: Equalizer APO's files

- iMusela finds Equalizer APO in `HKLM\SOFTWARE\EqualizerAPO` (ConfigPath)
  and whether it is attached to the chosen device (that device's
  `FxProperties` naming Equalizer APO's APO), reading only, as RigControl
  does. Its config folder is writable by every user, so no administrator
  rights are needed (checked on the user's PC).
- iMusela writes its own `iMusela.txt` (and, while Ambience is on,
  `iMusela-ambience.wav`, the impulse at the device's sample rate) in that
  folder, and keeps exactly one `Include: iMusela.txt` line in Equalizer
  APO's `config.txt`, leaving every other byte of it as it is.
- `iMusela.txt` is scoped to the chosen device by its endpoint GUID in
  braces (`Device: {guid}`), then `Channel: all`, the preamp, one peaking
  filter per band that is not 0 dB, the effects' filters and the
  convolution, and ends with `Device: all`. The text is generated exactly
  as RigControl's `EqualizerApoConfig` does (same syntax, invariant
  numbers, same preamp rule), ported with its tests.
- Writes are atomic (a `.tmp` file, then replace, retried for about a
  second while Equalizer APO is reading), debounced about 150 ms while a
  point or slider moves, and skipped when nothing changed. Equalizer APO
  reloads by itself.
- Equaliser off, or another device chosen: `iMusela.txt` becomes neutral
  (no filters), so nothing lingers. iMusela never writes a file it has not
  written before just to say nothing.
- **Starting from RigControl:** the first time the sheet opens, when
  RigControl's `AudioController.txt` is included and holds peaking filters,
  a line offers **Start from RigControl's equaliser**: its band
  frequencies and gains are read into the 10 bands (or the 31, when they
  match that series). Effects are not read back (their filters cannot be
  told apart reliably); the line says so.

### Also play on

- Runs inside iMusela whenever iMusela runs and the switch is on, big
  screen or not.
- An event-driven WASAPI **loopback** capture of the chosen device (after
  Equalizer APO). For each ticked output: a buffer that fills to a cushion
  of about 40 ms, pads silence while nothing plays, and drops or repeats one
  frame now and then so the two devices' clocks never make the delay grow
  or the buffer run dry; then the delay line (0 to 500 ms), then the gain
  (0 to 100 %), then a shared-mode, event-driven render stream opened with
  Windows' own format conversion (`AUTOCONVERTPCM`), then a hard limit at
  +/-1.0. The buffer and drift rules are ported from RigControl's
  `MirrorBuffer` and `DelayLine`, with their tests.
- Never an output: the chosen device itself, or any virtual cable's
  endpoint (VB-Audio "CABLE Input" and "CABLE In 16ch", renamed or not, and
  other virtual devices RigControl's rules know).
- An output that fails or is unplugged stops on its own while the others
  keep playing, and is tried again after 1 s, growing to 30 s, and at once
  when Windows says the device is back. Losing the chosen device stops all
  of them the same way.

### Kept in settings.json

`sound_device` (endpoint id), `eq_on`, `eq_mode` (ten or thirty-one),
`eq_bands` (10 x frequency and gain), `eq_third_octave` (31 gains),
`effects` (five levels), `preset` (name of the one loaded), `own_presets`,
`also_on`, `also_outputs` (endpoint id, delay, volume, ticked). Every value
is clamped on load, as RigControl's `FxSettings` does.

### Where the code goes

- `core/src/sound/`: the pure rules, tested without hardware: bands and
  their clamping, presets, the Equalizer APO text, the RigControl file
  reader, the ambience impulse, which outputs may be played on, the
  buffer and delay maths.
- `core/src/sound/windows.rs` (or beside the existing `audio/windows.rs`):
  finding Equalizer APO, listing devices, the file writer, and the
  loopback and render streams.
- `src-tauri/src/sound.rs`: the commands the page calls, and running Also
  play on.
- `src/stage/sound.ts` and its sheet in the big screen's page, with the
  curve drawn on a canvas.
- Docs: a new `docs/sound.md`, and lines in `big-screen.md`, `settings.md`,
  `keyboard.md` and `credits.md` (Equalizer APO is named, not shipped).

### Versions

Two minor versions, each shipped and tagged on its own: first the
equaliser and effects, then Also play on.

## Testing and its limits

- Unit tests for every pure rule, ported from RigControl's tests where
  they exist.
- The file writer is tested on a temporary folder; the real Equalizer APO
  folder is only written by the app the user runs.
- The sheet is checked in the browser with the usual stand-ins.
- Not testable without the user: hearing the equaliser change, and Also
  play on playing on a real second output (it would be heard). Those go in
  measurements.md as not covered until the user tries them.

## Left to the builder

- Exact sizes and motion of the sheet and the curve, in the big screen's
  existing style.
- The keys inside the sheet beyond those named here.
- The wording of status lines, in the docs' plain style.

## Calls made without asking (correct any)

- The sheet is on the big screen only, like the settings.
- iMusela writes its own file next to RigControl's and warns, rather than
  taking over RigControl's.
- RigControl's headphone-specific "Crusher Sensory" preset is left out.
- Also play on runs whenever the switch is on, not only while the big
  screen shows.
