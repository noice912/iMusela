# Where iMusela keeps your things

Everything iMusela keeps is on your computer, in two folders. Paste either
address into File Explorer's address bar to open it.

| Folder | What is in it |
| --- | --- |
| `%APPDATA%\dev.appname.desktop` | `settings.json` (your choices in the settings and the player), `history.json` (Continue Playing) and the `covers` folder beside it (Continue Playing's covers). |
| `%LOCALAPPDATA%\dev.appname.desktop` | The `cache` folder: lyrics, covers and video ids already found, and how far you nudged songs' lyrics; also what the big screen and the player remember of their own (the clock beside the lyrics hidden or not, length or time left). |

Once you use the [Sound](sound.md) sheet, iMusela also writes two files of
its own into Equalizer APO's `config` folder (`iMusela.txt` and, while
Ambience is on, `iMusela-ambience.wav`) and one `Include: iMusela.txt` line
into its `config.txt`, so that Equalizer APO hears the equaliser.

## Moving to another computer

Install iMusela there, quit it (settings, **Quit**), copy `settings.json`,
`history.json` and the `covers` folder into the same folder on the new
computer, and start it again.
The cache need not be copied: it fills again as songs play.

## If the settings file is damaged

iMusela never fails to start over its settings: a file it cannot read is
moved aside as `settings.bad.json` in the same folder, and it starts with the
settings as they were at install.

## Clearing things

From the settings, without opening any folder: **Clear Continue Playing**,
**Clear saved lyrics and covers**, and **Reset all settings**. Uninstalling
can also delete both folders, if you choose it. See also the
[Privacy Policy](../legal/PRIVACY_POLICY.md).
