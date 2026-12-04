import { describe, expect, it } from "vitest";
import { CARD, place, pager, STEP } from "./flow";

describe("place", () => {
  it("leaves the middle card full size, in front", () => {
    expect(place(0)).toMatchObject({ x: 0, turn: 0, scale: 1, hidden: false });
    expect(place(0).depth).toBeGreaterThan(place(1).depth);
  });
  it("keeps every card flat on the shelf, the two sides mirrored", () => {
    for (const offset of [-3, -2, -1, 1, 2, 3]) expect(place(offset).turn).toBe(0);
    expect(place(-1).x).toBe(-place(1).x);
    expect(place(-2).x).toBe(-place(2).x);
  });
  it("sets the cards side by side, smaller, none overlapping the middle one", () => {
    expect(place(1).scale).toBeLessThan(1);
    const half = (offset: number) => (CARD * place(offset).scale) / 2;
    expect(place(1).x - half(1)).toBeGreaterThan(half(0));
    expect(place(2).x - place(1).x).toBeCloseTo(STEP);
    expect(place(2).x - half(2)).toBeGreaterThan(place(1).x + half(1));
  });
  it("shows three cards at each side, all on the screen beside the rail, and hides the rest", () => {
    expect(place(3).hidden).toBe(false);
    expect(place(-4).hidden).toBe(true);
    // The shelf's middle is at 1260; the rail ends at 600, the screen at 1920.
    expect(1260 + place(3).x + (CARD * place(3).scale) / 2).toBeLessThanOrEqual(1920);
    expect(1260 + place(-3).x - (CARD * place(-3).scale) / 2).toBeGreaterThanOrEqual(600);
  });
});

describe("pager", () => {
  it("has a dot per card, eight at most, with the middle card's dot lit", () => {
    expect(pager(5, 2)).toEqual({ dots: 5, lit: 2 });
    expect(pager(20, 0)).toEqual({ dots: 8, lit: 0 });
  });
  it("keeps the lit dot in range when there are more cards than dots", () => {
    expect(pager(20, 19)).toEqual({ dots: 8, lit: 7 });
    expect(pager(20, 10).lit).toBe(4);
  });
  it("has no dots without cards", () => {
    expect(pager(0, 0)).toEqual({ dots: 0, lit: 0 });
  });
});
