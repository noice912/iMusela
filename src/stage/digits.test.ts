import { describe, expect, it } from "vitest";
import { clockSvg, DIGIT, GAP, COLON } from "./digits";

describe("clockSvg", () => {
  it("lays the digits and the colon side by side", () => {
    const svg = clockSvg("2:30");
    expect(svg).toContain(`viewBox="0 0 ${3 * DIGIT + COLON + 3 * GAP} 270"`);
    // Each shape twice: once for the light edge, once for the copper.
    expect(svg.match(/<path /g)?.length).toBe(6);
    expect(svg.match(/<circle /g)?.length).toBe(4);
  });

  it("draws every digit", () => {
    for (const digit of "0123456789") expect(clockSvg(digit)).toMatch(/<path pathLength="1" d="M/);
  });

  it("marks the digits that changed, in both drawings", () => {
    const svg = clockSvg("10:59", "10:58");
    expect(svg.match(/class="new"/g)?.length).toBe(2);
    expect(clockSvg("11:00", "10:59").match(/class="new"/g)?.length).toBe(6);
    expect(clockSvg("10:59")).not.toContain(`class="new"`);
    // A different length (9:59 to 10:00) draws every digit in.
    expect(clockSvg("10:00", "9:59").match(/class="new"/g)?.length).toBe(8);
  });

  it("skips anything that is not a digit or a colon", () => {
    expect(clockSvg("1x2")).toBe(clockSvg("12"));
  });
});
