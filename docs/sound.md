# Sound: the equaliser, effects and Also play on

The **Sound** sheet changes how the music sounds on your speakers or
headphones: an equaliser, five effects, and presets. They work through
[Equalizer APO](https://equalizerapo.com), a free program that does the
sound itself; iMusela only tells it what to do. **Also play on** plays the
same sound on other outputs at once, each with its own delay and volume;
iMusela does that itself, with or without Equalizer APO. The sheet is on the
computer's big screen only: not on a TV, and not on a Mac.

## Opening it

- On the big screen, click the **Sound** button on the bar (the three
  sliders, beside the volume), or press **E**.
- Or, in the [settings](settings.md), click **Sound...**.

**Esc**, the close button or a click anywhere else closes it.

## What is on it

From the top:

- **Speakers or headphones:** which output the equaliser and effects are
  for. The first time, it is the one Windows plays on at that moment; after
  that it stays as you chose, even when the Windows default changes.
- **Equaliser:** the switch for all of it. Off, the sound is as it was, and
  the rest of the sheet stays as you left it for next time.
- **Presets:** Flat, Music, Rock, Pop, Hip-Hop, Electronic, Gaming, Movies,
  Voice & Podcast and Treble Clarity, then yours. **Save as...** keeps the
  sheet as it is now under a name (saving under the same name again
  replaces it); **Delete** takes away the one chosen, if it is yours. A
  change to a band or an effect makes the list say **Custom**.
- **10 bands or 31 bands:** 10 bands whose centres you can move (32 Hz to
  16 kHz to start), or 31 fixed bands a third of an octave apart (20 Hz to
  20 kHz). Each band goes from -24 to +24 dB.
- **The curve:** what the equaliser and effects do together, low notes at
  the left and high ones at the right, in the song's colours. Drag a point
  up or down for its band's level; with 10 bands, sideways too for its
  centre (it stays between its neighbours). Double-click a point to put it
  back at 0 dB.
- **Effects,** each from 0 (off) to 100:
  - **Bass Boost:** more of the low notes.
  - **Fidelity:** brighter, clearer highs.
  - **Ambience:** a short, light room around the music.
  - **Surround:** a wider stereo picture.
  - **Dynamic Boost:** fuller lows and highs at once, for listening quietly.
- **Also play on:** its own switch, then every other output that is on
  (see below).

The curve is drawn without the small drop in level that keeps big boosts
from distorting, so a boost looks like a boost.

## Also play on

Everything your speakers or headphones play, the music and every other
sound, also plays on the other outputs you tick: a TV over HDMI, a second
pair of speakers, a Bluetooth speaker.

- **The switch** starts and stops all of it. It plays whenever iMusela
  runs and the switch is on, with the big screen open or not.
- **A tick** beside each other output that is on. Ticked outputs that are
  away (unplugged, or a Bluetooth speaker that is off) stay on the list,
  saying **Not connected**, and start again by themselves when they are
  back.
- **Delay,** 0 to 500 ms: holds that output back, to line it up with the
  others. A TV usually needs some; move it until the two sound as one.
- **Volume,** 0 to 100%: never louder than the original.
- **The line beside each one** says how it is doing: **Playing**,
  **Starting...**, **Not connected**, or **Trying again...** when it
  failed. A failed output is tried again after a second, then less often,
  up to every 30 seconds, and at once when Windows says a device came or
  went. If your speakers or headphones themselves go away, all the copies
  stop, and start again when they are back.

What it never plays on: the speakers or headphones it copies from, and
virtual devices such as VB-Audio's **CABLE Input** (a call or a recording
could hear the music there).

The copy is taken after Equalizer APO, so it already has your equaliser and
effects. If Equalizer APO is set up on an output you tick as well, the
sheet says so: iMusela's file only changes the speakers or headphones
chosen at the top, so that output stays flat and the equaliser isn't
applied twice.

The sound stays in the computer: Also play on keeps no recording and sends
nothing anywhere but the outputs you tick.

## Keys on the curve

Click the curve (or Tab to it), then:

| Key | What it does |
| --- | --- |
| ← → | Choose the band before or after |
| ↑ ↓ | That band half a decibel up or down |
| Page Up, Page Down | Three decibels up or down |
| Shift with ← → | Move the band's centre a semitone (10 bands only) |
| Home | Put the band back at 0 dB |

## What it needs

- **Equalizer APO,** installed and set up for the speakers or headphones
  chosen. When it is not installed, the sheet says so and nothing changes
  the sound. When it is installed but not set up for that output, the sheet
  says to open its Device Selector and tick it (Equalizer APO then asks for
  a restart).
- Nothing else: no administrator rights and no other drivers.

## Where it is kept

The sheet's choices and your presets are in iMusela's settings (see
[Where iMusela keeps your things](your-files.md)). **Reset all settings**
switches the equaliser and Also play on off and forgets the ticked outputs,
but keeps your presets.

So that Equalizer APO hears them, iMusela writes two files of its own into
Equalizer APO's `config` folder: `iMusela.txt` (the filters, for the chosen
output only) and, while Ambience is on, `iMusela-ambience.wav` (the short
room it adds). It also keeps one line, `Include: iMusela.txt`, in
Equalizer APO's `config.txt`, and leaves every other line there as it is.
With the equaliser off, `iMusela.txt` stays but says nothing.

## With RigControl

If RigControl's own equaliser is on as well, both change the sound and the
two add up; the sheet says so. iMusela never changes RigControl's files. It
can read RigControl's equaliser once to start from it: click **Start from
RigControl's equaliser**, and its bands come across (its effects can't be
read back, so iMusela's stay as they were). Then turn Effects off in
RigControl.
