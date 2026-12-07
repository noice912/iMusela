// The big screen's keys: the one-key shortcuts, and the list "?" shows of
// every key (the same as docs/keyboard.md). Pure.

/** The one-key shortcuts: the key, and the id of the button it presses. */
export const SHORTCUTS: Record<string, string> = {
  " ": "toggle",
  n: "next",
  p: "previous",
  l: "lyrics-button",
  c: "calm-button",
  t: "bar-time",
  g: "light-button",
  s: "settings-button",
  a: "arrange-button",
  m: "mute",
  e: "sound-button",
};

/** Every key, as "?" lists it: what to press, and what it does. */
export const KEY_HELP: [string, string][] = [
  ["Space", "Play or pause"],
  ["N", "Next song"],
  ["P", "Previous song"],
  ["L", "Show or hide the lyrics for this song"],
  ["C", "Calm on or off"],
  ["T", "The song's length, or the time left"],
  ["G", "The light around the screen on or off"],
  ["S", "The settings; again to close them"],
  ["A", "Arrange: move and resize every part, kept for next time"],
  ["M", "Mute or unmute the app playing (its own volume, not the computer's)"],
  ["E", "The Sound sheet: the equaliser and effects"],
  ["← → ↑ ↓ on the Sound curve", "Choose a band, and raise or lower it (Shift moves its centre; Home puts it back at 0 dB)"],
  ["← →", "Turn the album covers"],
  ["Home End", "The first or the last album"],
  ["↑ ↓", "Look back or ahead in the lyrics"],
  ["H", "Hide or show the clock beside the lyrics"],
  ["0–9", "Go to that tenth of the song: 5 is halfway"],
  ["[ ]", "Lyrics running late or early: move them earlier or later"],
  ["Shift [ ]", "The same, a whole second at a time"],
  ["\\", "Lyrics back on their own timing"],
  ["/ or Ctrl+F", "Search"],
  ["PgUp PgDn in the search", "The first or the last song found"],
  ["Shift+Del in the search", "Forget a song played before"],
  ["↑ ↓ in an album's songs", "Move between the songs (click the middle album for them)"],
  ["Ctrl+C", "Copy the song's name"],
  ["Esc", "Close, or go back to the line being sung"],
  ["Tab", "Move between the buttons and the seek line"],
  ["← → on the seek line", "Back or on five seconds"],
  ["?", "Show or hide this list"],
];
