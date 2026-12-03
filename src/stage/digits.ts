// The big clock's digits, drawn rather than typeset: very tall and narrow,
// with strokes of one even width and round ends, as no installed font is.
// Each digit sits in a box DIGIT wide and 270 tall; the stroke runs 11 in
// from its edges.

export const DIGIT = 64;
export const COLON = 22;
export const GAP = 12;
const HEIGHT = 270;

// L = left, R = right, r = the radius of the round ends (half the inner width).
const L = 11;
const R = 53;
const r = 21;
const TOP = 11;
const BOTTOM = 259;
const up = (y: number) => `A${r},${r} 0 0 1 ${R},${y}`; // over the top, left to right
const down = (y: number) => `A${r},${r} 0 0 1 ${L},${y}`; // under the bottom, right to left

const PATHS: Record<string, string> = {
  "0": `M${L},${TOP + r} ${up(TOP + r)} V${BOTTOM - r} ${down(BOTTOM - r)} Z`,
  "1": `M17,44 L37,${TOP} V${BOTTOM}`,
  "2": `M${L},${TOP + r} ${up(TOP + r)} V92 L${L},226 V${BOTTOM} H${R}`,
  "3": `M${L},${TOP + r} ${up(TOP + r)} V106 A${r},${r} 0 0 1 32,127 H26 M32,127 A${r},${r} 0 0 1 ${R},148 V${BOTTOM - r} ${down(BOTTOM - r)}`,
  "4": `M41,${BOTTOM} V${TOP} L${L},178 H${R + 4}`,
  "5": `M${R},${TOP} H${L} V122 H32 A${r},${r} 0 0 1 ${R},143 V${BOTTOM - r} ${down(BOTTOM - r)}`,
  "6": `M${R},${TOP + r} A${r},${r} 0 0 0 ${L},${TOP + r} V${BOTTOM - r} A${r},${r} 0 0 0 ${R},${BOTTOM - r} V150 A${r},${r} 0 0 0 ${L},150`,
  "7": `M${L},${TOP} H${R} L22,${BOTTOM}`,
  "8": `M${L},${TOP + r} ${up(TOP + r)} V104 ${down(104)} Z M${L},${152} ${up(152)} V${BOTTOM - r} ${down(BOTTOM - r)} Z`,
  "9": `M${L},${BOTTOM - r} A${r},${r} 0 0 0 ${R},${BOTTOM - r} V${TOP + r} A${r},${r} 0 0 0 ${L},${TOP + r} V120 A${r},${r} 0 0 0 ${R},120`,
};

/** The time as an SVG: each digit drawn twice, a light edge under the copper.
 * Digits that differ from `before` (the time shown until now) are marked
 * "new", so the page can draw them in as the minute turns. */
export function clockSvg(text: string, before = text): string {
  const parts: string[] = [];
  let x = 0;
  const old = Array.from(before);
  Array.from(text).forEach((char, at) => {
    if (char === ":") {
      const middle = x + COLON / 2;
      parts.push(`<circle cx="${middle}" cy="76" r="10"/>`, `<circle cx="${middle}" cy="187" r="10"/>`);
      x += COLON + GAP;
    } else if (PATHS[char]) {
      // Measured as one long, so drawing it in is the same for every digit.
      const fresh = old.length !== text.length || old[at] !== char ? ` class="new"` : "";
      parts.push(`<g transform="translate(${x} 0)"${fresh}><path pathLength="1" d="${PATHS[char]}"/></g>`);
      x += DIGIT + GAP;
    }
  });
  const width = Math.max(0, x - GAP);
  const shapes = parts.join("");
  return (
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${HEIGHT}" width="${width}" height="${HEIGHT}">` +
    `<g class="edge">${shapes}</g><g class="body">${shapes}</g></svg>`
  );
}
