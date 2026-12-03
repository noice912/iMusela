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

  it("turns the covers at the sides towards the middle", () => {
    const places = layout(7, 3);
    // Left of the middle: moved left, turned to face right. Right: the mirror image.
    expect(places[2].x).toBeLessThan(0);
    expect(places[2].turn).toBeGreaterThan(0);
    expect(places[4].x).toBe(-places[2].x);
    expect(places[4].turn).toBe(-places[2].turn);
  });

  it("makes covers smaller, further out and further back the further they are from the middle", () => {
    const places = layout(9, 4);
    for (let away = 1; away < SIDE_COVERS; away++) {
      const nearer = places[4 + away];
      const further = places[4 + away + 1];
      expect(further.x).toBeGreaterThan(nearer.x);
      expect(further.scale).toBeLessThan(nearer.scale);
      expect(further.depth).toBeLessThan(nearer.depth);
    }
    expect(places[5].scale).toBeLessThan(1);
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
