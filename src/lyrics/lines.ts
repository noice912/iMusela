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
export function positionAt(clock: SongClock, now: number): number {
  return clock.position + (clock.playing ? Math.max(0, now - clock.at) : 0);
}

/** The line being sung at `position`: the last one that has started. -1 before the first. */
export function lineAt(lines: Line[], position: number): number {
  // The lines are in time order, so halve the search each step.
  let low = 0;
  let high = lines.length;
  while (low < high) {
    const middle = (low + high) >> 1;
    if (lines[middle].at_ms <= position) low = middle + 1;
    else high = middle;
  }
  return low - 1;
}

/** Milliseconds until another line starts, or null when none will. */
export function untilNext(lines: Line[], position: number): number | null {
  const next = lines[lineAt(lines, position) + 1];
  return next ? next.at_ms - position : null;
}

/** What is on screen while line `index` is sung: that line first, then the ones before it. */
export function showing(lines: Line[], index: number): Shown[] {
  const shown: Shown[] = [];
  // A pause clears the screen, and nothing from before a pause comes back.
  for (let age = 0; age <= BEHIND; age += 1) {
    const line = lines[index - age];
    if (!line || line.text === "") break;
    shown.push({ index: index - age, text: line.text, age });
  }
  return shown;
}
