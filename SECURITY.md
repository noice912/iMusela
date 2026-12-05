# Security

## Which versions are safe

Use the newest release. Every release is tagged `vX.Y.Z` except one with a
known security problem:

| Version | Status |
| --- | --- |
| 0.24.6 | **Do not use. Not tagged.** Its TV link accepted the nip.io name of *any* address on the home network, not only the computer's own, which trusted more than it needed to (the six-digit code and sessions still guarded it). Fixed in 0.24.7, which accepts only the name of the address the computer was reached at. |
| Every other release | No known security problem. |

## What the app protects, and how

- **The TV link** (the big screen in a TV's browser) answers only devices on
  the home network, only to the computer's own names, and lets a device in
  only with the six-digit code shown on the computer. Each device then gets
  its own random 128-bit session; wrong codes and wrong sessions are counted,
  and too many shut the door for a while. Its traffic is plain HTTP on the
  home network and is **not encrypted yet** (see the
  [Privacy Policy](legal/PRIVACY_POLICY.md#the-tv-link)).
- **Everything the app asks of the internet** goes over HTTPS.
- **The app opens only links it builds itself** (a song's page in Spotify or
  Apple Music, Spotify's DJ), checked again right before they are opened.
- **The search server** holds Spotify's key so the app never contains it, and
  limits how many searches each address may make.

## Reporting a problem

Please report security problems privately, through GitHub's
[private vulnerability reporting](https://github.com/noice912/iMusela/security/advisories/new),
not in a public issue. Say what you found and how to reproduce it. You will
get an answer, and a fixed release, as soon as possible.
