import { describe, expect, it } from "vitest";
import { BEAT_DEPTH, EDGE_STRENGTH, REST_DEPTH, draw, due, hear, newGlow, type Glow } from "./glow";

const FRAME = 1000 / 60;

/** Feeds the same level for a while, drawing every frame, and returns the last drawing. */
function play(glow: Glow, level: number, from: number, ms: number) {
  let last = draw(glow, from);
  for (let now = from; now <= from + ms; now += FRAME) {
    hear(glow, { level, onset: false }, now);
    last = draw(glow, now);
  }
  return last;
}

describe("how deep the glow reaches", () => {
  it("is 3 percent of the shorter side at rest and 6 percent on a beat", () => {
    expect(REST_DEPTH).toBe(0.03);
    expect(BEAT_DEPTH).toBe(0.06);
  });

  it("rests at 3 percent when no beat has landed", () => {
    expect(draw(newGlow(), 5000).depth).toBeCloseTo(0.03);
  });

  it("jumps to 6 percent on the frame a beat lands", () => {
    const glow = newGlow();
    hear(glow, { level: 0.5, onset: true }, 1000);
    expect(draw(glow, 1000).depth).toBeCloseTo(0.06);
  });

  it("is halfway back 125 ms after the beat and at rest after 250 ms", () => {
    const glow = newGlow();
    hear(glow, { level: 0.5, onset: true }, 1000);
    expect(draw(glow, 1125).depth).toBeCloseTo(0.045);
    expect(draw(glow, 1250).depth).toBeCloseTo(0.03);
    expect(draw(glow, 4000).depth).toBeCloseTo(0.03);
  });
});

describe("how bright the glow is", () => {
  it("is brighter for louder music", () => {
    const quiet = play(newGlow(), 0.2, 0, 500).brightness;
    const loud = play(newGlow(), 0.9, 0, 500).brightness;
    expect(loud).toBeGreaterThan(quiet + 0.2);
  });

  it("stays between 0 and 1 whatever it hears", () => {
    const glow = newGlow();
    for (let now = 0; now < 2000; now += FRAME) {
      hear(glow, { level: 5, onset: true }, now);
      const { brightness } = draw(glow, now);
      expect(brightness).toBeGreaterThanOrEqual(0);
      expect(brightness).toBeLessThanOrEqual(1);
    }
  });

  it("follows a jump in loudness within two frames", () => {
    const glow = newGlow();
    const before = play(glow, 0.1, 0, 500).brightness;
    hear(glow, { level: 1, onset: false }, 520);
    draw(glow, 520);
    hear(glow, { level: 1, onset: false }, 520 + FRAME);
    const after = draw(glow, 520 + FRAME).brightness;
    const settled = play(newGlow(), 1, 0, 500).brightness;
    expect(after - before).toBeGreaterThan((settled - before) / 2);
  });

  it("is brighter on the frame a beat lands", () => {
    const glow = newGlow();
    const before = play(glow, 0.5, 0, 500).brightness;
    hear(glow, { level: 0.5, onset: true }, 520);
    expect(draw(glow, 520).brightness).toBeGreaterThan(before + 0.1);
  });

  it("settles back to its resting brightness when the music stops arriving", () => {
    const rest = draw(newGlow(), 0).brightness;
    const glow = newGlow();
    play(glow, 1, 0, 500);
    let last = draw(glow, 500);
    for (let now = 500; now <= 1500; now += FRAME) last = draw(glow, now);
    expect(last.brightness).toBeCloseTo(rest, 2);
  });

  it("is not thrown by a long gap between drawings", () => {
    const glow = newGlow();
    play(glow, 0.5, 0, 200);
    hear(glow, { level: 0.5, onset: false }, 60_000);
    const { brightness, depth } = draw(glow, 60_000);
    expect(Number.isFinite(brightness)).toBe(true);
    expect(brightness).toBeLessThanOrEqual(1);
    expect(depth).toBeCloseTo(0.03);
  });
});

describe("the four edges", () => {
  it("are strongest along the bottom", () => {
    const { top, bottom, left, right } = EDGE_STRENGTH;
    expect(bottom).toBe(1);
    for (const other of [top, left, right]) expect(other).toBeLessThan(bottom);
  });
});

/** How many drawings one second gets on a display that refreshes `hz` times a second. */
function drawingsInASecond(hz: number, calm: boolean): number {
  let lastDrawn = -Infinity;
  let drawn = 0;
  for (let tick = 0; tick < hz; tick += 1) {
    const now = (tick * 1000) / hz;
    if (due(lastDrawn, now, calm)) {
      lastDrawn = now;
      drawn += 1;
    }
  }
  return drawn;
}

describe("calm mode", () => {
  it("does not swell on a beat: the depth stays at rest", () => {
    const glow = newGlow();
    play(glow, 0.5, 0, 500);
    hear(glow, { level: 0.5, onset: true }, 520);
    expect(draw(glow, 520, true).depth).toBeCloseTo(REST_DEPTH);
    expect(draw(glow, 600, true).depth).toBeCloseTo(REST_DEPTH);
  });

  it("is no brighter on a beat than without one", () => {
    const withBeat = newGlow();
    const without = newGlow();
    play(withBeat, 0.5, 0, 500);
    play(without, 0.5, 0, 500);
    hear(withBeat, { level: 0.5, onset: true }, 520);
    hear(without, { level: 0.5, onset: false }, 520);
    expect(draw(withBeat, 520, true).brightness).toBeCloseTo(draw(without, 520, true).brightness);
  });

  it("still gets brighter with loudness", () => {
    const quiet = newGlow();
    const loud = newGlow();
    play(quiet, 0.1, 0, 500);
    play(loud, 0.9, 0, 500);
    expect(draw(loud, 520, true).brightness).toBeGreaterThan(draw(quiet, 520, true).brightness + 0.2);
  });

  it("swells again as soon as calm is over", () => {
    const glow = newGlow();
    hear(glow, { level: 0.5, onset: true }, 1000);
    expect(draw(glow, 1000, false).depth).toBeCloseTo(BEAT_DEPTH);
  });

  it("draws 30 times a second on a 60 Hz display, against 60 at full", () => {
    expect(drawingsInASecond(60, false)).toBe(60);
    expect(drawingsInASecond(60, true)).toBe(30);
  });

  it("never draws more than 30 times a second on faster displays", () => {
    for (const hz of [75, 120, 144, 240]) {
      expect(drawingsInASecond(hz, true)).toBeLessThanOrEqual(30);
      expect(drawingsInASecond(hz, true)).toBeGreaterThanOrEqual(24);
    }
  });
});
