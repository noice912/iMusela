import { describe, expect, it } from "vitest";
import {
  EXITS,
  KEYED,
  LIVES,
  LOOK_COUNT,
  MOTIONS,
  TYPES,
  fitScale,
  lookClasses,
  lookFor,
  room,
  scribble,
  songSeed,
  type Look,
} from "./look";

describe("lookFor", () => {
  const song = songSeed("Midnight City", "M83");
  const key = (look: Look) => `${look.type} ${look.paint} ${look.angle}`;
  const all = (look: Look) => `${key(look)} ${look.motion} ${look.life} ${look.exit}`;

  it("has many ways in, of moving and out", () => {
    expect(LOOK_COUNT).toBe(60);
    expect(MOTIONS.length).toBeGreaterThanOrEqual(25);
    expect(LIVES.length).toBeGreaterThanOrEqual(7);
    expect(EXITS.length).toBeGreaterThanOrEqual(15);
    expect(new Set(MOTIONS).size).toBe(MOTIONS.length);
    expect(new Set(EXITS).size).toBe(EXITS.length);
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
    expect(classes).toMatch(/^style-\S+ paint-\S+ angle-\S+ motion-\S+ life-\S+ exit-\S+( keyed)?$/);
  });

  it("marks the ways in that are played through", () => {
    const look = lookFor(song, 0);
    expect(lookClasses({ ...look, motion: "spin" })).toMatch(/ keyed$/);
    expect(lookClasses({ ...look, motion: "rise" })).not.toMatch(/keyed/);
    expect(KEYED.has("own")).toBe(false);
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

  it("has less room with the cover hidden, as the words are set larger", () => {
    const open = room(false);
    const hidden = room(true);
    expect(hidden.width).toBeLessThan(open.width);
    expect(open.width).toBeGreaterThan(800);
  });
});
