import { describe, expect, it } from "vitest";
import { sleepText } from "./sleep";

const now = 1_800_000_000_000;

describe("the sleep timer under the clock", () => {
  it("says nothing when it is off or done", () => {
    expect(sleepText(null, false, now)).toBe("");
    expect(sleepText(now, false, now)).toBe("");
    expect(sleepText(now - 5_000, false, now)).toBe("");
  });

  it("counts the minutes left, rounding up", () => {
    expect(sleepText(now + 30 * 60_000, false, now)).toBe("Pausing in 30 min");
    expect(sleepText(now + 29 * 60_000 + 1, false, now)).toBe("Pausing in 30 min");
    expect(sleepText(now + 10_000, false, now)).toBe("Pausing in 1 min");
  });

  it("counts hours and minutes past the hour", () => {
    expect(sleepText(now + 60 * 60_000, false, now)).toBe("Pausing in 60 min");
    expect(sleepText(now + 61 * 60_000, false, now)).toBe("Pausing in 1 h 1 min");
    expect(sleepText(now + 105 * 60_000, false, now)).toBe("Pausing in 1 h 45 min");
    expect(sleepText(now + 120 * 60_000, false, now)).toBe("Pausing in 2 h");
  });

  it("says it paused the music, until the music plays again", () => {
    expect(sleepText(null, false, now, true, false)).toBe("Paused by the sleep timer");
    expect(sleepText(null, false, now, true, true)).toBe("");
    expect(sleepText(now + 30 * 60_000, false, now, true, true)).toBe("Pausing in 30 min");
  });

  it("says when it waits for the end of the song", () => {
    expect(sleepText(null, true, now)).toBe("Pausing after this song");
  });
});
