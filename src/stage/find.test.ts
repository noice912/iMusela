import { describe, expect, it } from "vitest";
import { matchPlayed, plain, stepLine, wheelSteps } from "./find";
import { place, placeAt } from "./flow";

const lines = [
  { at_ms: 0, text: "one" },
  { at_ms: 1000, text: "two" },
  { at_ms: 2000, text: "" },
  { at_ms: 3000, text: "three" },
  { at_ms: 4000, text: "four" },
];

describe("stepLine", () => {
  it("steps from a line to the next and back", () => {
    expect(stepLine(lines, 0, 1)).toBe(1);
    expect(stepLine(lines, 1, -1)).toBe(0);
  });
  it("passes over pauses", () => {
    expect(stepLine(lines, 1, 1)).toBe(3);
    expect(stepLine(lines, 3, -1)).toBe(1);
  });
  it("from a pause goes to the lines either side", () => {
    expect(stepLine(lines, 2, 1)).toBe(3);
    expect(stepLine(lines, 2, -1)).toBe(1);
  });
  it("from before the first line goes to the first", () => {
    expect(stepLine(lines, -1, 1)).toBe(0);
    expect(stepLine(lines, -1, 2)).toBe(1);
    expect(stepLine(lines, -1, -1)).toBe(0);
  });
  it("stops at the ends", () => {
    expect(stepLine(lines, 4, 5)).toBe(4);
    expect(stepLine(lines, 0, -5)).toBe(0);
  });
  it("leaves lyrics without words alone", () => {
    expect(stepLine([{ at_ms: 0, text: " " }], 0, 1)).toBe(0);
  });
});

describe("matchPlayed", () => {
  const history = [
    { title: "Never Gonna Give You Up", artist: "Rick Astley" },
    { title: "Halo", artist: "Beyoncé" },
    { title: "Never Gonna Give You Up", artist: "Rick Astley" },
    { title: "Together Forever", artist: "Rick Astley" },
  ];
  it("finds every word typed, in title or artist, in any order", () => {
    expect(matchPlayed(history, "astley never", 5)).toEqual([0]);
    expect(matchPlayed(history, "rick", 5)).toEqual([0, 3]);
  });
  it("ignores case and accents", () => {
    expect(matchPlayed(history, "BEYONCE", 5)).toEqual([1]);
    expect(plain("Beyoncé")).toBe("beyonce");
  });
  it("finds nothing for nothing typed, and stops at the most", () => {
    expect(matchPlayed(history, "  ", 5)).toEqual([]);
    expect(matchPlayed(history, "r", 1)).toEqual([0]);
  });
});

describe("wheelSteps", () => {
  it("makes one step a notch, and adds up small movements", () => {
    expect(wheelSteps(0, 100)).toEqual({ steps: 1, held: 20 });
    expect(wheelSteps(20, 30)).toEqual({ steps: 0, held: 50 });
    expect(wheelSteps(50, 40)).toEqual({ steps: 1, held: 10 });
    expect(wheelSteps(0, -170)).toEqual({ steps: -2, held: -10 });
  });
});

describe("placeAt", () => {
  it("is the card's place at whole offsets", () => {
    expect(placeAt(0)).toEqual(place(0));
    expect(placeAt(2)).toEqual(place(2));
    expect(placeAt(-1)).toEqual(place(-1));
  });
  it("slides between places part way", () => {
    const half = placeAt(0.5);
    expect(half.x).toBeCloseTo((place(0).x + place(1).x) / 2);
    expect(half.turn).toBeCloseTo((place(0).turn + place(1).turn) / 2);
    expect(half.scale).toBeCloseTo((place(0).scale + place(1).scale) / 2);
    expect(placeAt(-0.5).x).toBeCloseTo((place(-1).x + place(0).x) / 2);
  });
  it("hides cards well off to the side", () => {
    expect(placeAt(2.4).hidden).toBe(false);
    expect(placeAt(2.6).hidden).toBe(true);
  });
});
