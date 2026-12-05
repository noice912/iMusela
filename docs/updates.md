# Updating iMusela

iMusela never looks on the internet for a new version. There are two ways
to update it, and both keep your settings and Continue Playing.

## From Releases

Download the newest installer from
[Releases](https://github.com/noice912/iMusela/releases) and run it. It
installs over the copy you have.

## From the updates folder

iMusela also updates itself from a folder on your computer:

```
%LOCALAPPDATA%\dev.appname.desktop\updates
```

Put a newer installer there (named as on Releases, such as
`iMusela_2.0.0_x64-setup.exe`) and iMusela takes it by itself:

- It looks half a minute after it starts, then once a minute.
- It waits until nothing is playing, so a song is never cut off.
- It installs quietly, keeping its shortcuts and starting with Windows as
  before, and starts again as the new version.
- Installers of the version it is on, or older, are deleted from the folder.
- An installer that was tried and did not take is not tried again.

`update-log.txt` in the same folder says what the last look found: nothing
newer, a version waiting until nothing plays, or one being installed.
