// Which line of the lyrics is being sung, kept apart from the page so it can
// be tested. Times are milliseconds; `position` is from the start of the song.

/** One line and when it is sung. An empty line is a pause in the singing. */
export interface Line {
  at_ms: number;
  text: string;
}

/** The song was at `position` when the page's clock read `at`. */
export interface SongClock {
  position: number;
  at: number;
  playing: boolean;
}

/** One line on screen. `age` is 0 for the line being sung, 1 and 2 for the ones before. */
export interface Shown {
  index: number;
  text: string;
  age: number;
}

/** How many earlier lines stay on screen behind the one being sung. */
const BEHIND = 2;

/** Where the song is at `now`, on the same clock as `clock.at`. */
export function positionAt(_clock: SongClock, _now: number): number {
  return 0;
}

/** The line being sung at `position`: the last one that has started. -1 before the first. */
export function lineAt(_lines: Line[], _position: number): number {
  return -1;
}

/** Milliseconds until another line starts, or null when none will. */
export function untilNext(_lines: Line[], _position: number): number | null {
  return null;
}

/** What is on screen while line `index` is sung: that line first, then the ones before it. */
export function showing(_lines: Line[], _index: number): Shown[] {
  void BEHIND;
  return [];
}
