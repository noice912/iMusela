import { describe, expect, it } from "vitest";
import { lensMap } from "./glass";

const shape = { width: 200, height: 100, radius: 20, bevel: 20 };
const map = lensMap(shape, 200, 100);
const at = (x: number, y: number) => Array.from(map.slice((y * 200 + x) * 4, (y * 200 + x) * 4 + 4));

describe("lensMap", () => {
  it("leaves the light alone in the flat middle", () => {
    expect(at(100, 50)).toEqual([128, 128, 128, 255]);
    expect(at(30, 50)).toEqual([128, 128, 128, 255]);
  });

  it("bends the light at the edges in towards the middle", () => {
    // At the left edge the light comes from the right, and so on.
    const [leftRed, leftGreen] = at(0, 50);
    expect(leftRed).toBeGreaterThan(220);
    expect(leftGreen).toBe(128);
    const [rightRed] = at(199, 50);
    expect(rightRed).toBeLessThan(36);
    const [, topGreen] = at(100, 0);
    expect(topGreen).toBeGreaterThan(220);
    const [, bottomGreen] = at(100, 99);
    expect(bottomGreen).toBeLessThan(36);
  });

  it("bends less the further in from the edge", () => {
    const red = [0, 5, 10, 15].map((x) => at(x, 50)[0]);
    expect(red).toEqual([...red].sort((a, b) => b - a));
    expect(red[3]).toBeGreaterThan(128);
  });

  it("bends a corner diagonally and leaves outside the corner alone", () => {
    const [red, green] = at(8, 8);
    expect(red).toBeGreaterThan(128);
    expect(green).toBeGreaterThan(128);
    expect(at(0, 0).slice(0, 2)).toEqual([128, 128]);
  });

  it("is the same on both sides", () => {
    for (const x of [0, 3, 10]) {
      expect(Math.abs(at(x, 50)[0] - 128 - (128 - at(199 - x, 50)[0]))).toBeLessThanOrEqual(1);
    }
    expect(Math.abs(at(3, 50)[0] - 128 - (128 - at(196, 50)[0]))).toBeLessThanOrEqual(1);
  });

  it("can be drawn smaller than the pane", () => {
    const small = lensMap(shape, 50, 25);
    expect(small.length).toBe(50 * 25 * 4);
    expect(small[(12 * 50 + 25) * 4]).toBe(128);
    expect(small[(12 * 50 + 0) * 4]).toBeGreaterThan(200);
  });
});
