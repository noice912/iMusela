import { describe, expect, it } from "vitest";
import { agoText } from "./ago";

const now = Date.UTC(2026, 11, 5, 12, 0, 0);
const minutes = (n: number) => now - n * 60_000;
const hours = (n: number) => minutes(n * 60);
const days = (n: number) => hours(n * 24);

describe("how long ago a song was heard", () => {
  it("says nothing when it is not known", () => {
    expect(agoText(0, now)).toBe("");
    expect(agoText(now + 10 * 60_000, now)).toBe("");
  });

  it("counts minutes, then hours", () => {
    expect(agoText(now, now)).toBe("just now");
    expect(agoText(now - 59_000, now)).toBe("just now");
    expect(agoText(now + 5_000, now)).toBe("just now");
    expect(agoText(minutes(1), now)).toBe("1 min ago");
    expect(agoText(minutes(59), now)).toBe("59 min ago");
    expect(agoText(hours(1), now)).toBe("1 h ago");
    expect(agoText(hours(23), now)).toBe("23 h ago");
  });

  it("counts days, then weeks, then months, then years", () => {
    expect(agoText(hours(30), now)).toBe("yesterday");
    expect(agoText(days(2), now)).toBe("2 days ago");
    expect(agoText(days(6), now)).toBe("6 days ago");
    expect(agoText(days(7), now)).toBe("a week ago");
    expect(agoText(days(20), now)).toBe("2 weeks ago");
    expect(agoText(days(62), now)).toBe("8 weeks ago");
    expect(agoText(days(63), now)).toBe("2 months ago");
    expect(agoText(days(364), now)).toBe("12 months ago");
    expect(agoText(days(400), now)).toBe("a year ago");
    expect(agoText(days(800), now)).toBe("2 years ago");
  });
});
