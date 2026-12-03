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
    for (const digit of "0123456789") expect(clockSvg(digit)).toMatch(/<path d="M/);
  });

  it("skips anything that is not a digit or a colon", () => {
    expect(clockSvg("1x2")).toBe(clockSvg("12"));
  });
});
