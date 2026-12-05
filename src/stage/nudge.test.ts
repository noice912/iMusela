import { describe, expect, it } from "vitest";
import { NUDGE_BIG_STEP_MS, NUDGE_RESET_KEY, NUDGE_STEP_MS, nudgeFor, nudgeText } from "./nudge";

describe("nudging lyrics", () => {
  it("moves them earlier with [ and later with ]", () => {
    expect(nudgeFor("[")).toBe(-NUDGE_STEP_MS);
    expect(nudgeFor("]")).toBe(NUDGE_STEP_MS);
    // With Shift they are { and }, a whole second.
    expect(nudgeFor("{")).toBe(-NUDGE_BIG_STEP_MS);
    expect(nudgeFor("}")).toBe(NUDGE_BIG_STEP_MS);
    expect(nudgeFor("l")).toBeNull();
  });

  it("puts them back with \, which is no nudge of its own", () => {
    expect(NUDGE_RESET_KEY).toBe("\\");
    expect(nudgeFor(NUDGE_RESET_KEY)).toBeNull();
  });

  it("says how far they are moved", () => {
    expect(nudgeText(0)).toBe("Lyrics on time");
    expect(nudgeText(500)).toBe("Lyrics 0.5 s later");
    expect(nudgeText(-1250)).toBe("Lyrics 1.25 s earlier");
    expect(nudgeText(10000)).toBe("Lyrics 10 s later");
  });
});
