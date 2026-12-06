import { describe, expect, it } from "vitest";
import { HOME, MAX_SIZE, MIN_SIZE, movedBy, nudged, readLayout, sizedBy, stacking, writeLayout } from "./arrange";

describe("a saved layout", () => {
  it("is empty when nothing was saved, or it is not a layout", () => {
    expect(readLayout(null, ["clock"])).toEqual({});
    expect(readLayout("not json", ["clock"])).toEqual({});
    expect(readLayout("[1,2]", ["clock"])).toEqual({});
  });

  it("keeps the parts the page has, and drops the rest", () => {
    const text = JSON.stringify({ clock: { x: 10, y: -20, size: 1.5 }, gone: { x: 1, y: 1, size: 1 } });
    expect(readLayout(text, ["clock", "bar"])).toEqual({ clock: { x: 10, y: -20, size: 1.5 } });
  });

  it("drops a part whose numbers are not numbers", () => {
    const text = JSON.stringify({ clock: { x: "10", y: 0, size: 1 }, bar: { x: 0, y: null, size: 1 } });
    expect(readLayout(text, ["clock", "bar"])).toEqual({});
  });

  it("keeps sizes and places within bounds", () => {
    const text = JSON.stringify({ clock: { x: 99999, y: -99999, size: 50 }, bar: { x: 0, y: 0, size: 0.01 } });
    expect(readLayout(text, ["clock", "bar"])).toEqual({
      clock: { x: 4000, y: -4000, size: MAX_SIZE },
      bar: { x: 0, y: 0, size: MIN_SIZE },
    });
  });

  it("is written without the parts left where they were", () => {
    expect(JSON.parse(writeLayout({ clock: { x: 5, y: 6, size: 1 }, bar: { ...HOME } }))).toEqual({
      clock: { x: 5, y: 6, size: 1 },
    });
  });
});

describe("moving and resizing a part", () => {
  it("moves by what the pointer moved, in the page's own units", () => {
    expect(movedBy({ x: 10, y: 10, size: 2 }, 30, -15, 0.5)).toEqual({ x: 70, y: -20, size: 2 });
  });

  it("grows as the corner is pulled away from the middle", () => {
    expect(sizedBy({ x: 0, y: 0, size: 1 }, 100, 150)).toEqual({ x: 0, y: 0, size: 1.5 });
  });

  it("does not grow or shrink past its bounds", () => {
    expect(sizedBy({ x: 0, y: 0, size: 2 }, 10, 1000).size).toBe(MAX_SIZE);
    expect(sizedBy({ x: 0, y: 0, size: 1 }, 1000, 1).size).toBe(MIN_SIZE);
    expect(sizedBy({ x: 0, y: 0, size: 1 }, 0, 50).size).toBe(1);
  });

  it("moves with the arrow keys, ten at a time with Shift, and sizes with + and -", () => {
    expect(nudged(HOME, "ArrowLeft", false)).toEqual({ x: -1, y: 0, size: 1 });
    expect(nudged(HOME, "ArrowDown", true)).toEqual({ x: 0, y: 10, size: 1 });
    expect(nudged(HOME, "+", false)?.size).toBeCloseTo(1.05);
    expect(nudged(HOME, "-", false)?.size).toBeCloseTo(1 / 1.05);
    expect(nudged(HOME, "q", false)).toBeNull();
  });
});

describe("stacking", () => {
  it("puts the smallest frame on top, so a big part never hides a small one", () => {
    const z = stacking(new Map([["clock", 200 * 150], ["albums", 1800 * 300], ["tools", 40 * 300], ["screen", 1920 * 1080]]));
    expect(z.get("screen")).toBe(1);
    expect(z.get("albums")).toBe(2);
    expect(z.get("clock")).toBe(3);
    expect(z.get("tools")).toBe(4);
  });

  it("has nothing to stack without frames", () => {
    expect(stacking(new Map()).size).toBe(0);
  });
});
