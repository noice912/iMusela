import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import {
  EXITS,
  AURAS,
  GLASSES,
  GLINTS,
  INKS,
  MARKS,
  SETS,
  KEYED,
  LIVES,
  LOOK_COUNT,
  MOTIONS,
  PAINTS,
  TYPES,
  fitScale,
  lookClasses,
  lookFor,
  room,
  scribble,
  songSeed,
  stageClasses,
  type Look,
} from "./look";

describe("lookFor", () => {
  const song = songSeed("Midnight City", "M83");
  const key = (look: Look) => `${look.type} ${look.paint} ${look.angle}`;
  const all = (look: Look) =>
    `${key(look)} ${look.motion} ${look.life} ${look.exit} ${look.glass} ${look.glint} ${look.set} ${look.ink} ${look.aura} ${look.mark}`;

  it("has many ways in, of moving and out", () => {
    expect(LOOK_COUNT).toBe(84);
    expect(PAINTS).toEqual(expect.arrayContaining(["gold", "aurora"]));
    expect(MOTIONS.length).toBeGreaterThanOrEqual(25);
    expect(MOTIONS).toEqual(expect.arrayContaining(["streak", "punch"]));
    expect(EXITS).toEqual(expect.arrayContaining(["smear", "swipe"]));
    expect(LIVES).toEqual(expect.arrayContaining(["sway", "pulse", "hop"]));
    expect(EXITS).toEqual(expect.arrayContaining(["rise", "fall", "zoom", "flip", "twist", "fade", "slam", "swirl", "dim", "skid"]));
    expect(GLASSES.length).toBe(12);
    expect(GLINTS.length).toBe(12);
    expect(SETS.length).toBe(13);
    for (const list of [INKS, AURAS, MARKS]) expect(list.length).toBe(10);
    for (const list of [PAINTS, MOTIONS, LIVES, EXITS, GLASSES, GLINTS, SETS, INKS, AURAS, MARKS]) {
      expect(new Set(list).size).toBe(list.length);
    }
  });

  it("has a style for every colour, moving and way out", () => {
    const css = readFileSync(new URL("./looks.css", import.meta.url), "utf8");
    const missing = [
      ...PAINTS.filter((paint) => paint !== "plain").map((paint) => `.paint-${paint}`),
      ...LIVES.filter((life) => life !== "still").map((life) => `.life-${life}`),
      ...EXITS.filter((exit) => exit !== "up").map((exit) => `.exit-${exit} {`),
      ...EXITS.filter((exit) => exit !== "up").map((exit) => `@keyframes leave-${exit} {`),
      ...GLASSES.filter((glass) => glass !== "clear").map((glass) => `.glass-${glass}::before`),
      ...GLINTS.filter((glint) => glint !== "none").map((glint) => `.glint-${glint}::after`),
      ...SETS.filter((set) => set !== "own").map((set) => `.set-${set} `),
      ...INKS.filter((ink) => ink !== "plain").map((ink) => `.ink-${ink} .scribble`),
      ...AURAS.filter((aura) => aura !== "none").map((aura) => `.aura-${aura}::before`),
      ...MARKS.filter((mark) => mark !== "none").map((mark) => `.mark-${mark}::after`),
    ].filter((rule) => !css.includes(rule));
    expect(missing).toEqual([]);
  });

  it("can set a line at least 1,000,000,000,000 more ways than version 0.17 could", () => {
    const before = 84 * 27 * 10 * 25 * 12 * 12 * 13;
    const now =
      LOOK_COUNT * MOTIONS.length * LIVES.length * EXITS.length * GLASSES.length * GLINTS.length * SETS.length *
      INKS.length * AURAS.length * MARKS.length;
    expect(now - before).toBeGreaterThanOrEqual(1_000_000_000_000);
  });

  it("can set a line at least 1,000,000,000 more ways than version 0.15 could", () => {
    const before = 84 * 27 * 10 * 25;
    const now = LOOK_COUNT * MOTIONS.length * LIVES.length * EXITS.length * GLASSES.length * GLINTS.length * SETS.length;
    expect(now - before).toBeGreaterThanOrEqual(1_000_000_000);
  });

  it("can set a line at least 200,000 more ways than version 0.14 could", () => {
    const before = 60 * 27 * 7 * 15;
    const now = LOOK_COUNT * MOTIONS.length * LIVES.length * EXITS.length;
    expect(now - before).toBeGreaterThanOrEqual(200_000);
  });

  it("uses every typeface-colour-angle look before any comes back", () => {
    const seen = new Set(Array.from({ length: LOOK_COUNT }, (_, index) => key(lookFor(song, index))));
    expect(seen.size).toBe(LOOK_COUNT);
  });

  it("goes through every way in, of moving and out before any comes back", () => {
    for (const [list, pick] of [
      [MOTIONS, (look: Look) => look.motion],
      [LIVES, (look: Look) => look.life],
      [EXITS, (look: Look) => look.exit],
      [GLASSES, (look: Look) => look.glass],
      [GLINTS, (look: Look) => look.glint],
      [SETS, (look: Look) => look.set],
      [INKS, (look: Look) => look.ink],
      [AURAS, (look: Look) => look.aura],
      [MARKS, (look: Look) => look.mark],
    ] as const) {
      for (let round = 0; round < 4; round++) {
        const seen = new Set(Array.from({ length: list.length }, (_, at) => pick(lookFor(song, round * list.length + at))));
        expect(seen.size).toBe(list.length);
      }
    }
  });

  it("never gives two lines in a row the same type, colour, way in, moving or way out", () => {
    for (const seed of [song, songSeed("Dreams", "Fleetwood Mac"), songSeed("a", "b")]) {
      for (let index = 0; index < 900; index++) {
        const one = lookFor(seed, index);
        const next = lookFor(seed, index + 1);
        expect(next.type).not.toBe(one.type);
        expect(next.paint).not.toBe(one.paint);
        expect(next.motion).not.toBe(one.motion);
        expect(next.life).not.toBe(one.life);
        expect(next.exit).not.toBe(one.exit);
        expect(next.glass).not.toBe(one.glass);
        expect(next.glint).not.toBe(one.glint);
        expect(next.set).not.toBe(one.set);
        expect(next.ink).not.toBe(one.ink);
        expect(next.aura).not.toBe(one.aura);
        expect(next.mark).not.toBe(one.mark);
      }
    }
  });

  it("sets the same line of the same song the same way every time", () => {
    expect(all(lookFor(song, 41))).toBe(all(lookFor(song, 41)));
    expect(all(lookFor(songSeed("Midnight City", "M83"), 41))).toBe(all(lookFor(song, 41)));
  });

  it("gives each song its own order", () => {
    const other = songSeed("Dreams", "Fleetwood Mac");
    const first = Array.from({ length: 12 }, (_, index) => all(lookFor(song, index))).join("|");
    const second = Array.from({ length: 12 }, (_, index) => all(lookFor(other, index))).join("|");
    expect(first).not.toBe(second);
  });

  it("copes with the time before the first line", () => {
    expect(TYPES).toContain(lookFor(song, -1).type);
    expect(MOTIONS).toContain(lookFor(song, -1).motion);
  });

  it("lists its choices as classes for the words", () => {
    const classes = lookClasses(lookFor(song, 0));
    expect(classes).toMatch(
      /^style-\S+ paint-\S+ angle-\S+ motion-\S+ life-\S+ exit-\S+ glass-\S+ glint-\S+ set-\S+( keyed)?$/,
    );
  });

  it("lists the lyrics area's choices as classes of their own", () => {
    expect(stageClasses(lookFor(song, 3))).toMatch(/^ink-\S+ aura-\S+ mark-\S+$/);
  });

  it("marks the ways in that are played through", () => {
    const look = lookFor(song, 0);
    expect(lookClasses({ ...look, motion: "spin" })).toMatch(/ keyed$/);
    expect(lookClasses({ ...look, motion: "rise", made: false })).not.toMatch(/keyed/);
    expect(lookClasses({ ...look, motion: "rise", made: true })).toMatch(/ motion-made .* keyed$/);
    expect(KEYED.has("own")).toBe(false);
  });

  it("gives every other line a way in made for it alone", () => {
    const made = Array.from({ length: 8 }, (_, index) => lookFor(songSeed("a", "b"), index).made);
    expect(made).toEqual([false, true, false, true, false, true, false, true]);
  });
});

describe("scribble", () => {
  it("is the same for the same line", () => {
    expect(scribble(3)).toBe(scribble(3));
  });

  it("differs from line to line", () => {
    const shapes = new Set(Array.from({ length: 12 }, (_, index) => scribble(index)));
    expect(shapes.size).toBe(12);
  });

  it("stays inside its 300 x 90 box", () => {
    for (let index = 0; index < 40; index++) {
      const path = scribble(index);
      expect(path.startsWith("M")).toBe(true);
      const numbers = (path.match(/-?\d+(\.\d+)?/g) ?? []).map(Number);
      const xs = numbers.filter((_, at) => at % 2 === 0);
      const ys = numbers.filter((_, at) => at % 2 === 1);
      expect(Math.min(...xs)).toBeGreaterThanOrEqual(0);
      expect(Math.max(...xs)).toBeLessThanOrEqual(300);
      expect(Math.min(...ys)).toBeGreaterThanOrEqual(0);
      expect(Math.max(...ys)).toBeLessThanOrEqual(90);
    }
  });
});

describe("fitting", () => {
  it("leaves words that fit as they are", () => {
    expect(fitScale(500, 200, { width: 900, height: 270 })).toBe(1);
  });

  it("shrinks words too wide or too tall just enough", () => {
    expect(fitScale(1800, 200, { width: 900, height: 270 })).toBeCloseTo(0.5);
    expect(fitScale(500, 540, { width: 900, height: 270 })).toBeCloseTo(0.5);
  });

  it("has the width beside the rail, and more with the rail slid away, set larger", () => {
    const open = room(false);
    const hidden = room(true);
    expect(open.width).toBe(1660);
    expect(open.height).toBe(510);
    expect(hidden.height).toBeGreaterThan(open.height);
    expect(hidden.width).toBeGreaterThan(1200);
  });
});
