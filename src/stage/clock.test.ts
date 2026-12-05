import { describe, expect, it } from "vitest";
import { clockText, untilNextMinute } from "./clock";

describe("clockText", () => {
  it("reads like the big clock: hour without a leading zero, no AM or PM", () => {
    expect(clockText(new Date(2026, 10, 10, 14, 30, 12))).toEqual({ time: "2:30", date: "Tue Nov 10" });
  });
  it("shows noon and midnight as 12", () => {
    expect(clockText(new Date(2026, 0, 1, 0, 5)).time).toBe("12:05");
    expect(clockText(new Date(2026, 0, 1, 12, 0)).time).toBe("12:00");
  });
  it("keeps two digits for the minutes", () => {
    expect(clockText(new Date(2026, 0, 1, 9, 7)).time).toBe("9:07");
  });
  it("counts to 24, with two digits for the hour, when Windows does", () => {
    expect(clockText(new Date(2026, 0, 1, 14, 30), true).time).toBe("14:30");
    expect(clockText(new Date(2026, 0, 1, 0, 5), true).time).toBe("00:05");
    expect(clockText(new Date(2026, 0, 1, 9, 7), true).time).toBe("09:07");
  });
});

describe("untilNextMinute", () => {
  it("counts to the start of the next minute", () => {
    expect(untilNextMinute(new Date(2026, 0, 1, 9, 7, 59, 500))).toBe(500);
    expect(untilNextMinute(new Date(2026, 0, 1, 9, 7, 0, 0))).toBe(60_000);
  });
});
