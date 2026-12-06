// Small decisions for the big screen's scrolling and searching, kept apart
// from the page so they can be tested.

interface Sung {
  at_ms: number;
  text: string;
}

/** The line `steps` sung lines away from `from` (back when negative),
 * passing over the pauses between verses; it stops at the first and last. */
export function stepLine(lines: Sung[], from: number, steps: number): number {
  const sung: number[] = [];
  lines.forEach((line, index) => {
    if (line.text.trim() !== "") sung.push(index);
  });
  if (sung.length === 0) return from;
  // Where `from` falls among the sung lines: on one, or in the pause after one
  // (or before the first, at -1).
  let at = -1;
  for (let i = 0; i < sung.length && sung[i] <= from; i++) at = i;
  const onLine = at >= 0 && sung[at] === from;
  // From a pause, one step back is the line just before it.
  const target = onLine || steps > 0 ? at + steps : at + steps + 1;
  return sung[Math.max(0, Math.min(sung.length - 1, target))];
}

/** Letters only, lower case, accents taken off: "Beyoncé" finds "beyonce". */
export function plain(text: string): string {
  return text
    .normalize("NFD")
    .replace(/[̀-ͯ]/g, "")
    .toLowerCase();
}

interface Played {
  title: string;
  artist: string;
}

/** Which songs listened to before match what was typed: every word typed is
 * in the title or the artist. In the order they were listened to, at most `most`. */
export function matchPlayed(history: Played[], typed: string, most: number): number[] {
  const words = plain(typed).split(/\s+/).filter(Boolean);
  if (words.length === 0) return [];
  const found: number[] = [];
  const seen = new Set<string>();
  history.forEach((song, index) => {
    if (found.length >= most) return;
    const both = plain(`${song.title} ${song.artist}`);
    const key = plain(`${song.title}|${song.artist}`);
    if (seen.has(key)) return;
    if (words.every((word) => both.includes(word))) {
      seen.add(key);
      found.push(index);
    }
  });
  return found;
}

/** Wheel movement adds up until it is worth a whole step: a mouse wheel's
 * notch is one step, a touchpad's small movements make one between them. */
export function wheelSteps(held: number, delta: number, size = 80): { steps: number; held: number } {
  const total = held + delta;
  const steps = Math.trunc(total / size);
  return { steps, held: total - steps * size };
}

/**
 * The result chosen after ↑ or ↓ (`down`) from `picked`, with `count` results
 * in all: the songs played before one to a row, then the songs found from
 * `firstTile` on, `columns` to a row. Up and down move a row at a time and
 * stop at either end; -1 picks nothing.
 */
export function stepPick(picked: number, down: boolean, count: number, firstTile: number, columns: number): number {
  if (count <= 0) return -1;
  if (picked < 0) return down ? 0 : count - 1;
  const inTiles = picked >= firstTile;
  if (down) {
    if (!inTiles) return Math.min(count - 1, picked + 1);
    const next = picked + columns;
    // Down from the next-to-last row, to a shorter last row: its last song.
    if (next >= count) return Math.ceil((picked - firstTile + 1) / columns) < Math.ceil((count - firstTile) / columns) ? count - 1 : picked;
    return next;
  }
  if (!inTiles) return Math.max(0, picked - 1);
  const back = picked - columns;
  // Up from the first row of songs: the last song played before, if any.
  if (back < firstTile) return firstTile > 0 ? firstTile - 1 : picked;
  return back;
}
