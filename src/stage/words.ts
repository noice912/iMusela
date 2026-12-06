// How a line of lyrics is set on the big screen: one word big, the words
// before it small above, the words after it small below, and words in brackets
// (the backing voice) written by hand. Pure.

import type { Line } from "../lyrics/lines";

export type Role = "lead" | "hero" | "tail" | "script";

export interface Piece {
  text: string;
  role: Role;
}

/** How long the last line stays, having no next line to end it. */
const LAST_LINE_MS = 4000;

/** The words of `line`, each with its part in the set. */
export function pieces(line: string): Piece[] {
  // Brackets mark the backing voice: those words are kept apart.
  const words: { text: string; aside: boolean }[] = [];
  for (const part of line.split(/(\([^)]*\))/)) {
    const aside = part.startsWith("(");
    for (const word of part.replace(/[()]/g, " ").split(/\s+/)) {
      if (word) words.push({ text: word, aside });
    }
  }
  // The longest word, by its letters; a tie goes to the later word, where the
  // stress usually falls.
  const letters = (text: string) => text.replace(/[^\p{L}\p{N}]/gu, "").length;
  let hero = -1;
  words.forEach((word, index) => {
    if (!word.aside && (hero < 0 || letters(word.text) >= letters(words[hero].text))) hero = index;
  });
  if (hero < 0) hero = 0;
  return words.map((word, index) => ({
    text: word.text,
    role: word.aside ? "script" : index === hero ? "hero" : index < hero ? "lead" : "tail",
  }));
}

/** How far through line `index` the song is at `position`, 0 to 1. */
export function progress(lines: Line[], index: number, position: number): number {
  const line = lines[index];
  if (!line) return 0;
  const end = lines[index + 1]?.at_ms ?? line.at_ms + LAST_LINE_MS;
  const span = Math.max(1, end - line.at_ms);
  return Math.min(1, Math.max(0, (position - line.at_ms) / span));
}

/** How many of `count` words are on screen `part` of the way through the line:
 * the first at once, all of them by two thirds. */
export function revealed(count: number, part: number): number {
  return Math.min(count, 1 + Math.floor(part * 1.5 * count));
}

/** The lines sung before line `index` that stay stacked above it, at most
 * `count`, oldest first; the pauses between verses (empty lines) are skipped. */
export function sungBefore(lines: Line[], index: number, count: number): string[] {
  const sung: string[] = [];
  for (let at = Math.min(index, lines.length) - 1; at >= 0 && sung.length < count; at--) {
    const text = lines[at].text.trim();
    if (text) sung.unshift(text);
  }
  return sung;
}
