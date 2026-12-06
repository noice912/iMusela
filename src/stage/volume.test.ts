import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { paced, speakerGlyph, volumeText, wheelVolume } from "./volume";

describe("the volume on the bar", () => {
  it("goes up a step a notch of the wheel turned up, and down turned down", () => {
    expect(wheelVolume(0.4, -100)).toBe(0.45);
    expect(wheelVolume(0.4, 100)).toBe(0.35);
  });

  it("keeps a turned volume on the steps, and between nothing and full", () => {
    expect(wheelVolume(0.42, -100)).toBe(0.45);
    expect(wheelVolume(0.98, -100)).toBe(1);
    expect(wheelVolume(0.02, 100)).toBe(0);
    expect(wheelVolume(0, 100)).toBe(0);
    expect(wheelVolume(1, -100)).toBe(1);
    expect(wheelVolume(0.5, 0)).toBe(0.5);
    expect(wheelVolume(0.5, Number.NaN)).toBe(0.5);
  });

  it("shows a muted speaker when muted or at nothing", () => {
    expect(speakerGlyph(null)).toBe("muted");
    expect(speakerGlyph({ level: 0.8, muted: true })).toBe("muted");
    expect(speakerGlyph({ level: 0, muted: false })).toBe("muted");
    expect(speakerGlyph({ level: 0.2, muted: false })).toBe("low");
    expect(speakerGlyph({ level: 0.7, muted: false })).toBe("high");
  });

  it("says whose volume it is and how loud", () => {
    expect(volumeText({ level: 0.404, muted: false }, "Spotify")).toBe("Spotify's volume: 40%");
    expect(volumeText({ level: 0.4, muted: true }, null)).toBe("Volume: muted");
  });
});

describe("pacing a dragged slider", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it("sends the first change at once and the newest after that, at most one in each wait", () => {
    const sent: number[] = [];
    const send = paced((value: number) => sent.push(value), 60);
    send(1);
    send(2);
    send(3);
    expect(sent).toEqual([1]);
    vi.advanceTimersByTime(60);
    expect(sent).toEqual([1, 3]);
    vi.advanceTimersByTime(200);
    expect(sent).toEqual([1, 3]);
    send(4);
    expect(sent).toEqual([1, 3, 4]);
  });
});
