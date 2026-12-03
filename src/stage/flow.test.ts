import { describe, expect, it } from "vitest";
import { place, pager } from "./flow";

describe("place", () => {
  it("leaves the middle card flat and full size, in front", () => {
    expect(place(0)).toMatchObject({ x: 0, turn: 0, scale: 1, hidden: false });
    expect(place(0).depth).toBeGreaterThan(place(1).depth);
  });
  it("mirrors the two sides, each turned away towards its edge", () => {
    expect(place(-1).x).toBe(-place(1).x);
    expect(place(-1).turn).toBe(-place(1).turn);
    expect(place(1).turn).toBeGreaterThan(0);
  });
  it("puts the second card further out, smaller and behind the first", () => {
    expect(place(2).x).toBeGreaterThan(place(1).x);
    expect(place(2).scale).toBeLessThan(place(1).scale);
    expect(place(2).depth).toBeLessThan(place(1).depth);
  });
  it("shows two cards at each side and hides the rest", () => {
    expect(place(2).hidden).toBe(false);
    expect(place(-3).hidden).toBe(true);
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
