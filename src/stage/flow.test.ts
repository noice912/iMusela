import { describe, expect, it } from "vitest";
import { CARD, place, pager, shelfLabel, STEP } from "./flow";

describe("place", () => {
  it("leaves the middle card full size, in front", () => {
    expect(place(0)).toMatchObject({ x: 0, turn: 0, scale: 1, hidden: false });
    expect(place(0).depth).toBeGreaterThan(place(1).depth);
  });
  it("turns the side cards a little to face the middle, the two sides mirrored", () => {
    expect(place(-1).turn).toBeGreaterThan(0);
    expect(place(1).turn).toBeLessThan(0);
    expect(Math.abs(place(1).turn)).toBeLessThan(35);
    expect(place(-2).turn).toBe(-place(2).turn);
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
  it("shows two cards at each side, clear of Continue Playing, and hides the rest", () => {
    expect(place(2).hidden).toBe(false);
    expect(place(-3).hidden).toBe(true);
    // The shelf's middle is at 960; Continue Playing starts at 1472.
    expect(960 + place(2).x + (CARD * place(2).scale) / 2).toBeLessThan(1472);
    expect(960 + place(-2).x - (CARD * place(-2).scale) / 2).toBeGreaterThan(0);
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

describe("shelfLabel", () => {
  it("names the album, with its year and what it is", () => {
    expect(shelfLabel("Heroes & Villains", 2022)).toEqual({ name: "Heroes & Villains", kind: "2022 · Album" });
  });
  it("takes the catalogue's mark off a single or an EP and says so", () => {
    expect(shelfLabel("Summer Nights - Single", 2021)).toEqual({ name: "Summer Nights", kind: "2021 · Single" });
    expect(shelfLabel("Four Songs - EP", null)).toEqual({ name: "Four Songs", kind: "EP" });
  });
  it("leaves a dash inside a name alone", () => {
    expect(shelfLabel("Up - Down - Around", 2019).name).toBe("Up - Down - Around");
  });
});
