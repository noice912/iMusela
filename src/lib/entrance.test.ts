import { describe, expect, it } from "vitest";
import { entranceFor, wordKeyframes } from "./entrance";

describe("entranceFor", () => {
  it("is the same for the same line of the same song", () => {
    expect(entranceFor(42, 7)).toEqual(entranceFor(42, 7));
  });

  it("is different for every line, and every song", () => {
    const seen = new Set<string>();
    for (let song = 0; song < 20; song++) {
      for (let line = 0; line < 200; line++) seen.add(JSON.stringify(entranceFor(song * 7919, line)));
    }
    expect(seen.size).toBe(20 * 200);
  });

  it("stays within its bounds", () => {
    for (let line = 0; line < 2000; line++) {
      const way = entranceFor(123456, line);
      expect(Math.hypot(...way.from)).toBeLessThanOrEqual(2.61);
      expect(Math.hypot(...way.via)).toBeLessThan(Math.hypot(...way.from) * 0.71);
      expect(Math.abs(way.turn)).toBeLessThanOrEqual(740);
      expect(way.grow).toBeGreaterThanOrEqual(0.079);
      expect(way.grow).toBeLessThanOrEqual(3.21);
      expect(Math.abs(way.skew)).toBeLessThanOrEqual(28);
      expect(way.blur).toBeGreaterThanOrEqual(0);
      expect(way.blur).toBeLessThanOrEqual(16);
      expect(way.time).toBeGreaterThanOrEqual(380);
      expect(way.time).toBeLessThanOrEqual(1150);
      expect(way.ease).toMatch(/^cubic-bezier\(0\.\d+, [\d.]+, 0\.\d+, [\d.]+\)$/);
      expect(way.flip === "none").toBe(way.flipBy === 0);
    }
  });

  it("mixes spins, flips and glows across a song", () => {
    const ways = Array.from({ length: 300 }, (_, line) => entranceFor(99, line));
    expect(ways.some((way) => Math.abs(way.turn) > 300)).toBe(true);
    expect(ways.some((way) => way.flip === "x")).toBe(true);
    expect(ways.some((way) => way.flip === "y")).toBe(true);
    expect(ways.some((way) => way.glow === 0)).toBe(true);
    expect(ways.some((way) => way.glow > 0)).toBe(true);
    expect(ways.some((way) => way.grow < 0.3)).toBe(true);
    expect(ways.some((way) => way.grow > 2)).toBe(true);
  });
});

describe("wordKeyframes", () => {
  const way = { ...entranceFor(5, 3), mirror: true, from: [1.5, -0.5] as [number, number] };

  it("starts unseen and ends exactly in place", () => {
    const frames = wordKeyframes(way, 0);
    expect(frames[0].opacity).toBe(0);
    expect(frames.at(-1)).toMatchObject({ offset: 1, opacity: 1 });
    expect(frames.at(-1)!.transform).toBe(
      "perspective(600px) translate(0em, 0em) rotate(0deg) rotateX(0deg) rotateY(0deg) scale(1) skewX(0deg)",
    );
    expect(frames.at(-1)!.filter).toBe("blur(0px) brightness(1) drop-shadow(0 0 0px currentColor)");
  });

  it("starts from where the way in says", () => {
    expect(wordKeyframes(way, 0)[0].transform).toContain("translate(1.5em, -0.5em)");
  });

  it("brings every other word from the other side when it mirrors", () => {
    expect(wordKeyframes(way, 1)[0].transform).toContain("translate(-1.5em, -0.5em)");
    expect(wordKeyframes({ ...way, mirror: false }, 1)[0].transform).toContain("translate(1.5em, -0.5em)");
  });

  it("uses the same transform functions in every keyframe, so they blend", () => {
    const names = (transform: unknown) => String(transform).match(/[a-zA-Z]+(?=\()/g);
    const frames = wordKeyframes(way, 2);
    for (const frame of frames) expect(names(frame.transform)).toEqual(names(frames[0].transform));
  });
});
