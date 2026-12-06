// The light around the big screen as a ragged edge with sparks drifting off
// it: the other way to draw the light (edge.ts), for those who choose Sparks.
// The edge licks in and out along its length, never still, deeper on the beat;
// sparks rise from it and drift in, flickering, and go out. The maths only,
// kept apart from the page so it can be tested.

export type Side = "top" | "bottom" | "left" | "right";
export const SIDES: Side[] = ["top", "bottom", "left", "right"];

/** The most sparks at once, and the most in calm. */
export const MOST_SPARKS = 90;
export const MOST_CALM_SPARKS = 30;

/** How many sparks a second at full brightness, and how many a beat adds. */
const SPARKS_A_SECOND = 26;
const SPARKS_A_BEAT = 10;

/** How far the edge reaches at a point, against the glow's depth: between
 *  about half and one and a half, moving along the edge as time goes. */
export function raggedDepth(along: number, seconds: number, side: Side): number {
  const seed = SIDES.indexOf(side) * 1.7;
  // A few waves of different lengths, each drifting its own way, so the
  // tongues of light rise, part and join without repeating.
  const wave =
    Math.sin(along * 23 + seconds * 2.3 + seed) * 0.5 +
    Math.sin(along * 57 - seconds * 3.7 + seed * 2.1) * 0.3 +
    Math.sin(along * 131 + seconds * 6.1 + seed * 3.3) * 0.2;
  return 1 + wave * 0.5;
}

export interface Spark {
  side: Side;
  /** Where it is, in pixels from the top left of the screen. */
  x: number;
  y: number;
  /** How it moves, in pixels a second. */
  vx: number;
  vy: number;
  born: number;
  /** How long it lives, in milliseconds. */
  life: number;
  /** Its radius, in pixels. */
  size: number;
  /** Its own flicker, so no two blink together. */
  phase: number;
}

/**
 * How many sparks are due after `ms` more milliseconds, with `owed` the part
 * of one left over from before: the whole number to make now, and what is
 * still owed. Brighter music makes more, a beat a burst; calm a third as many.
 */
export function sparksDue(owed: number, ms: number, brightness: number, beat: boolean, calm: boolean): { make: number; owed: number } {
  const rate = (SPARKS_A_SECOND * Math.max(0, Math.min(1, brightness)) * Math.max(0, ms)) / 1000;
  const total = owed + (rate + (beat && !calm ? SPARKS_A_BEAT : 0)) * (calm ? 1 / 3 : 1);
  const make = Math.floor(total);
  return { make, owed: total - make };
}

/** A new spark somewhere along an edge of a `width` by `height` screen, from
 *  as deep in as the light reaches (`reach` pixels), moving in from the edge. */
export function newSpark(random: () => number, width: number, height: number, reach: number, now: number): Spark {
  // The longer edges have more of them.
  const roll = random() * 2 * (width + height);
  const side: Side = roll < width ? "top" : roll < 2 * width ? "bottom" : roll < 2 * width + height ? "left" : "right";
  const along = random();
  const inward = random() * reach * 0.8;
  const speed = 24 + random() * 70;
  const drift = (random() - 0.5) * 60;
  const spark = { side, born: now, life: 900 + random() * 1500, size: 1 + random() * 2.4, phase: random() * Math.PI * 2 };
  switch (side) {
    case "top":
      return { ...spark, x: along * width, y: inward, vx: drift, vy: speed };
    case "bottom":
      return { ...spark, x: along * width, y: height - inward, vx: drift, vy: -speed };
    case "left":
      return { ...spark, x: inward, y: along * height, vx: speed, vy: drift };
    case "right":
      return { ...spark, x: width - inward, y: along * height, vx: -speed, vy: drift };
  }
}

/** The sparks `ms` later: moved on, slowing a little and wandering, and the
 *  ones that have gone out left out. */
export function stepSparks(sparks: Spark[], ms: number, now: number): Spark[] {
  const seconds = Math.max(0, ms) / 1000;
  const slowing = Math.pow(0.55, seconds);
  return sparks
    .filter((spark) => now - spark.born < spark.life)
    .map((spark) => {
      const wander = Math.sin(now / 260 + spark.phase) * 14 * seconds;
      const across = spark.side === "top" || spark.side === "bottom";
      return {
        ...spark,
        x: spark.x + spark.vx * seconds + (across ? wander : 0),
        y: spark.y + spark.vy * seconds + (across ? 0 : wander),
        vx: spark.vx * slowing,
        vy: spark.vy * slowing,
      };
    });
}

/** How bright a spark is: up quickly, then dimming as it goes out, with a flicker. */
export function sparkGlow(spark: Spark, now: number): number {
  const age = (now - spark.born) / spark.life;
  if (age < 0 || age >= 1) return 0;
  const rise = Math.min(1, age / 0.08);
  const fall = 1 - age * age;
  const flicker = 0.75 + 0.25 * Math.sin(now / 45 + spark.phase * 3);
  return Math.max(0, Math.min(1, rise * fall * flicker));
}
