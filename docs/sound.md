# Sound: the equaliser and effects

The **Sound** sheet changes how the music sounds on your speakers or
headphones: an equaliser, five effects, and presets. It works through
[Equalizer APO](https://equalizerapo.com), a free program that does the
sound itself; iMusela only tells it what to do. It is on the computer's big
screen only: not on a TV, and not on a Mac.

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

The curve is drawn without the small drop in level that keeps big boosts
from distorting, so a boost looks like a boost.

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
switches the equaliser off but keeps your presets.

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
