import { describe, expect, it } from "vitest";
import { newSpark, raggedDepth, sparkGlow, sparksDue, stepSparks, SIDES } from "./sparks";

/** The same numbers each run. */
function numbers(seed = 1) {
  let state = seed;
  return () => {
    state = (state * 16807) % 2147483647;
    return (state - 1) / 2147483646;
  };
}

describe("the ragged edge", () => {
  it("reaches between about half and one and a half of the glow's depth", () => {
    for (const side of SIDES) {
      for (let along = 0; along <= 1; along += 0.01) {
        for (const seconds of [0, 0.4, 3.7, 120]) {
          const depth = raggedDepth(along, seconds, side);
          expect(depth).toBeGreaterThanOrEqual(0.5);
          expect(depth).toBeLessThanOrEqual(1.5);
        }
      }
    }
  });

  it("is ragged along its length and moves as time goes", () => {
    const along = Array.from({ length: 50 }, (_, i) => raggedDepth(i / 50, 1, "bottom"));
    expect(Math.max(...along) - Math.min(...along)).toBeGreaterThan(0.4);
    expect(raggedDepth(0.3, 1, "bottom")).not.toBeCloseTo(raggedDepth(0.3, 1.25, "bottom"), 2);
  });

  it("is not the same on every side", () => {
    expect(raggedDepth(0.3, 1, "top")).not.toBeCloseTo(raggedDepth(0.3, 1, "left"), 2);
  });
});

describe("the sparks", () => {
  it("come more often with louder music, in a burst on a beat, and fewer in calm", () => {
    const second = (brightness: number, beat: boolean, calm: boolean) => sparksDue(0, 1000, brightness, beat, calm).make;
    expect(second(0, false, false)).toBe(0);
    expect(second(1, false, false)).toBeGreaterThan(second(0.3, false, false));
    expect(second(0.5, true, false)).toBeGreaterThan(second(0.5, false, false));
    expect(second(1, true, true)).toBeLessThan(second(1, false, false));
  });

  it("carry the part of a spark left over to the next frame", () => {
    let owed = 0;
    let made = 0;
    for (let frame = 0; frame < 60; frame++) {
      const due = sparksDue(owed, 1000 / 60, 1, false, false);
      owed = due.owed;
      made += due.make;
    }
    expect(made).toBeGreaterThanOrEqual(25);
    expect(made).toBeLessThanOrEqual(26);
    expect(owed).toBeGreaterThanOrEqual(0);
    expect(owed).toBeLessThan(1);
  });

  it("start along an edge, within the light, and move in from it", () => {
    const random = numbers(7);
    const [width, height, reach] = [1920, 1080, 65];
    const seen = new Set<string>();
    for (let i = 0; i < 400; i++) {
      const spark = newSpark(random, width, height, reach, 0);
      seen.add(spark.side);
      expect(spark.x).toBeGreaterThanOrEqual(0);
      expect(spark.x).toBeLessThanOrEqual(width);
      expect(spark.y).toBeGreaterThanOrEqual(0);
      expect(spark.y).toBeLessThanOrEqual(height);
      const fromEdge = { top: spark.y, bottom: height - spark.y, left: spark.x, right: width - spark.x }[spark.side];
      expect(fromEdge).toBeLessThanOrEqual(reach);
      const inward = { top: spark.vy, bottom: -spark.vy, left: spark.vx, right: -spark.vx }[spark.side];
      expect(inward).toBeGreaterThan(0);
    }
    expect(seen.size).toBe(4);
  });

  it("move on, slow down and go out", () => {
    const spark = newSpark(numbers(3), 1920, 1080, 65, 0);
    const [later] = stepSparks([spark], 100, 100);
    expect(Math.hypot(later.x - spark.x, later.y - spark.y)).toBeGreaterThan(0);
    expect(Math.hypot(later.vx, later.vy)).toBeLessThan(Math.hypot(spark.vx, spark.vy));
    expect(stepSparks([spark], 16, spark.life + 1)).toEqual([]);
  });

  it("flare up, then dim as they go out", () => {
    const spark = { ...newSpark(numbers(5), 1920, 1080, 65, 0), life: 1000, phase: 0 };
    expect(sparkGlow(spark, 0)).toBe(0);
    expect(sparkGlow(spark, 150)).toBeGreaterThan(sparkGlow(spark, 950));
    expect(sparkGlow(spark, 1000)).toBe(0);
    for (let now = 0; now < 1000; now += 37) {
      expect(sparkGlow(spark, now)).toBeGreaterThanOrEqual(0);
      expect(sparkGlow(spark, now)).toBeLessThanOrEqual(1);
    }
  });
});
