import { describe, expect, it } from "vitest";
import { LOOK_COUNT, TYPES, fitScale, lookClasses, lookFor, room, scribble, songSeed, type Look } from "./look";

describe("lookFor", () => {
  const song = songSeed("Midnight City", "M83");
  const key = (look: Look) => `${look.type} ${look.paint} ${look.motion} ${look.angle}`;

  it("has three hundred looks", () => {
    expect(LOOK_COUNT).toBe(300);
  });

  it("uses all three hundred before any comes back", () => {
    const seen = new Set(Array.from({ length: LOOK_COUNT }, (_, index) => key(lookFor(song, index))));
    expect(seen.size).toBe(LOOK_COUNT);
  });

  it("never gives two lines in a row the same type, colour or motion", () => {
    for (let index = 0; index < 700; index++) {
      const one = lookFor(song, index);
      const next = lookFor(song, index + 1);
      expect(next.type).not.toBe(one.type);
      expect(next.paint).not.toBe(one.paint);
      expect(next.motion).not.toBe(one.motion);
    }
  });

  it("sets the same line of the same song the same way every time", () => {
    expect(key(lookFor(song, 41))).toBe(key(lookFor(song, 41)));
    expect(key(lookFor(songSeed("Midnight City", "M83"), 41))).toBe(key(lookFor(song, 41)));
  });

  it("gives each song its own order", () => {
    const other = songSeed("Dreams", "Fleetwood Mac");
    const first = Array.from({ length: 12 }, (_, index) => key(lookFor(song, index))).join("|");
    const second = Array.from({ length: 12 }, (_, index) => key(lookFor(other, index))).join("|");
    expect(first).not.toBe(second);
  });

  it("copes with the time before the first line", () => {
    expect(TYPES).toContain(lookFor(song, -1).type);
  });

  it("lists its choices as classes for the words", () => {
    const classes = lookClasses(lookFor(song, 0));
    expect(classes).toMatch(/^style-\S+ paint-\S+ motion-\S+ angle-\S+$/);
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
