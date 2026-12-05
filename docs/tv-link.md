# The big screen on a TV (the TV link)

The TV link shows iMusela's big screen in a TV's own web browser: the lyrics,
the cover or the music video, and the clock, drawn by the TV at its own
resolution. It works with any TV or device on your home network that has a
web browser.

> **It is not encrypted yet.** The page and what is playing travel over
> plain HTTP on your home network, so someone else on your Wi-Fi who watches
> its traffic could see what plays. Use it on a network you trust.

## Switching it on

1. In the settings, switch on **Big screen in a TV's browser (not
   encrypted)**.
2. Under it, the menu shows the address to open, such as
   `http://10-0-0-20.nip.io:47920/123456`, and, without the music video,
   one made of the computer's number alone.
3. Open that address in the TV's browser. The six digits at the end are the
   code that lets the TV in; the TV is then remembered, so a bookmark keeps
   working after iMusela or the computer restarts.

## Which address to use

- **The nip.io name** (`10-0-0-20.nip.io`) plays music videos: YouTube plays
  videos only in a page opened by a name. The TV asks the free nip.io
  service to turn that name into your computer's address; your computer
  sends nothing to it.
- **The plain number** (`10.0.0.20`) works without nip.io, but the big screen
  shows the cover instead of the music video.

## Who can open it

- Only devices on your home network: the address answers no one on the
  internet.
- Only with the code. A device that opens the address with the right code
  gets a random session of its own (kept in a cookie); every later request
  is checked against it.
- Wrong codes and wrong sessions are counted, and too many shut the door for
  a minute.
- Up to 8 devices are remembered; the oldest is forgotten first.

## On the TV

- The TV's remote and keys belong to its browser; the page answers none of
  them.
- The music video plays on the TV itself, muted: the music comes from the
  computer.
- Safe mode applies to the TV too (see [safe-mode.md](safe-mode.md)).

## If it does not open

- Check the TV and the computer are on the same network (the same Wi-Fi, or
  a cable into the same router). Guest networks usually keep devices apart.
- Windows may ask, the first time, whether iMusela may be reached on private
  networks: allow it.
- If the settings say "Could not start", another program may be using port
  47920.
