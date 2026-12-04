import { describe, expect, it } from "vitest";
import { layout, nearest, SIDE_COVERS } from "./flow";

describe("the cover flow", () => {
  it("has one place per cover", () => {
    expect(layout(7, 3)).toHaveLength(7);
    expect(layout(0, 0)).toEqual([]);
  });

  it("shows the middle cover flat, full size and in front", () => {
    const places = layout(7, 3);
    const middle = places[3];
    expect(middle).toMatchObject({ offset: 0, x: 0, turn: 0, scale: 1, hidden: false });
    for (const [index, place] of places.entries()) {
      if (index !== 3) expect(place.depth).toBeLessThan(middle.depth);
    }
  });

  it("stands the covers at the sides flat beside the middle one, mirrored", () => {
    const places = layout(7, 3);
    expect(places[2].x).toBeLessThan(0);
    expect(places[4].x).toBe(-places[2].x);
    for (const place of places) expect(Math.abs(place.turn)).toBe(0);
  });

  it("sets the covers at the sides smaller, further out and further back, none overlapping", () => {
    const places = layout(9, 4);
    // A cover in the middle is about 26 hundredths of the card across.
    const half = (scale: number) => (26 * scale) / 2;
    expect(places[5].scale).toBeLessThan(1);
    expect(places[5].x - half(places[5].scale)).toBeGreaterThan(half(1));
    for (let away = 1; away < SIDE_COVERS; away++) {
      const nearer = places[4 + away];
      const further = places[4 + away + 1];
      expect(further.x).toBeGreaterThan(nearer.x);
      expect(further.scale).toBeLessThanOrEqual(nearer.scale);
      expect(further.depth).toBeLessThan(nearer.depth);
      expect(further.x - half(further.scale)).toBeGreaterThan(nearer.x + half(nearer.scale));
    }
  });

  it("hides covers too far from the middle to fit", () => {
    const places = layout(12, 2);
    expect(places[2 + SIDE_COVERS].hidden).toBe(false);
    expect(places[2 + SIDE_COVERS + 1].hidden).toBe(true);
    expect(places[11].hidden).toBe(true);
    expect(places[0].hidden).toBe(false);
  });

  it("keeps every cover that shows inside the card", () => {
    for (const place of layout(15, 7)) {
      if (!place.hidden) expect(Math.abs(place.x)).toBeLessThanOrEqual(42);
    }
  });

  it("picks the nearest real cover for a middle that is out of range", () => {
    expect(nearest(5, -1)).toBe(0);
    expect(nearest(5, 9)).toBe(4);
    expect(nearest(5, 2)).toBe(2);
    expect(nearest(5, 2.6)).toBe(3);
    expect(nearest(0, 3)).toBe(0);
    expect(nearest(5, Number.NaN)).toBe(0);
  });
});
