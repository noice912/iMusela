import { describe, expect, it } from "vitest";
import { STYLES, fitScale, room, scribble, styleFor } from "./look";

describe("styleFor", () => {
  it("never sets two lines in a row the same way", () => {
    for (let index = 0; index < 60; index++) expect(styleFor(index)).not.toBe(styleFor(index + 1));
  });

  it("sets the same line the same way every time", () => {
    expect(styleFor(7)).toBe(styleFor(7));
  });

  it("uses every style", () => {
    const used = new Set(Array.from({ length: 30 }, (_, index) => styleFor(index)));
    expect(used.size).toBe(STYLES.length);
  });

  it("copes with the time before the first line", () => {
    expect(STYLES).toContain(styleFor(-1));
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
