// Ways in for words that never run out. Rather than pick from a list, each
// line's way in is made from the song and the line's place in it: where the
// words come from and the curve they take, how far they turn and flip, how
// big they start, how they lean, blur and glow, how long they take and how
// they ease. Every line of every song is its own, and the same each time the
// song plays.

/** How the words of one line come in. Distances are in em, angles in degrees. */
export interface Entrance {
  /** Where a word starts, from where it ends. */
  from: [number, number];
  /** A point its path bends through, about halfway. */
  via: [number, number];
  /** How far it turns on the way. */
  turn: number;
  /** Which way it flips over as it comes, if it does, and how far. */
  flip: "none" | "x" | "y";
  flipBy: number;
  /** How big it starts, as a part of its size. */
  grow: number;
  /** How far it leans. */
  skew: number;
  /** How blurred it starts, in pixels. */
  blur: number;
  /** How bright it starts (1 is as it is). */
  bright: number;
  /** How far its glow reaches at its brightest, in pixels; 0 for none. */
  glow: number;
  /** How long it takes, in milliseconds. */
  time: number;
  /** How it eases: a CSS cubic-bezier. */
  ease: string;
  /** Every other word comes from the other side. */
  mirror: boolean;
}

/** A small random number maker that gives the same numbers for the same seed. */
function seeded(seed: number): () => number {
  let state = (seed * 7919 + 104729) >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const round = (value: number, places = 2) => Math.round(value * 10 ** places) / 10 ** places;

/** The way in of line `index` of the song with this seed. */
export function entranceFor(seed: number, index: number): Entrance {
  const random = seeded((seed ^ Math.imul(index + 1, 0x9e3779b1)) >>> 0);
  const between = (low: number, high: number) => low + random() * (high - low);
  const chance = (odds: number) => random() < odds;
  const side = () => (chance(0.5) ? -1 : 1);

  // From somewhere around it, near or far, along a curve.
  const away = between(0.3, 2.6);
  const angle = between(0, Math.PI * 2);
  const from: [number, number] = [Math.cos(angle) * away, Math.sin(angle) * away];
  const bend = side() * between(0.3, 1.4);
  const part = between(0.35, 0.7);
  const via: [number, number] = [
    (Math.cos(angle + bend) * away * part),
    (Math.sin(angle + bend) * away * part),
  ];

  // Mostly a little turn; now and then a spin, or several.
  const spin = random();
  const turn = spin < 0.6 ? between(-25, 25) : spin < 0.85 ? side() * between(90, 200) : side() * between(330, 740);
  const flips = random();
  const flip = flips < 0.72 ? "none" : flips < 0.86 ? "x" : "y";
  const flipBy = flip === "none" ? 0 : side() * between(60, 180);

  // From tiny to huge, evenly on a log scale.
  const grow = Math.exp(between(Math.log(0.08), Math.log(3.2)));
  const skew = chance(0.5) ? 0 : between(-28, 28);
  const blur = chance(0.25) ? 0 : between(1, 16);
  const glow = chance(0.4) ? 0 : between(6, 30);
  const bright = chance(0.35) ? 1 : between(1.2, 2.6);

  const time = between(380, 1150);
  // Ease out, at times overshooting and settling back.
  const ease = `cubic-bezier(${round(between(0.08, 0.5))}, ${round(between(0.5, 1.9))}, ${round(between(0.2, 0.6))}, ${round(between(0.92, 1.12))})`;

  return {
    from: [round(from[0], 3), round(from[1], 3)],
    via: [round(via[0], 3), round(via[1], 3)],
    turn: round(turn),
    flip,
    flipBy: round(flipBy),
    grow: round(grow, 3),
    skew: round(skew),
    blur: round(blur),
    bright: round(bright),
    glow: round(glow),
    time: Math.round(time),
    ease,
    mirror: chance(0.45),
  };
}

/** The transform of a word `along` its way in (0 at the start, 1 placed). */
function transformAt(entrance: Entrance, x: number, y: number, along: number): string {
  const left = 1 - along;
  const size = entrance.grow + (1 - entrance.grow) * along;
  const flipX = entrance.flip === "x" ? entrance.flipBy * left : 0;
  const flipY = entrance.flip === "y" ? entrance.flipBy * left : 0;
  return (
    `perspective(600px) translate(${round(x, 3)}em, ${round(y, 3)}em) rotate(${round(entrance.turn * left)}deg)` +
    ` rotateX(${round(flipX)}deg) rotateY(${round(flipY)}deg) scale(${round(size, 3)}) skewX(${round(entrance.skew * left)}deg)`
  );
}

function filterAt(entrance: Entrance, along: number, glowing: number): string {
  const left = 1 - along;
  const bright = 1 + (entrance.bright - 1) * left;
  return `blur(${round(entrance.blur * left)}px) brightness(${round(bright)}) drop-shadow(0 0 ${round(entrance.glow * glowing)}px currentColor)`;
}

/** The keyframes for word `word` of the line (0 for a line that comes in whole). */
export function wordKeyframes(entrance: Entrance, word: number): Keyframe[] {
  const flipSide = entrance.mirror && word % 2 === 1 ? -1 : 1;
  const [fromX, fromY] = [entrance.from[0] * flipSide, entrance.from[1]];
  const [viaX, viaY] = [entrance.via[0] * flipSide, entrance.via[1]];
  return [
    { offset: 0, opacity: 0, transform: transformAt(entrance, fromX, fromY, 0), filter: filterAt(entrance, 0, 0.6) },
    { offset: 0.5, opacity: 1, transform: transformAt(entrance, viaX, viaY, 0.6), filter: filterAt(entrance, 0.6, 1) },
    { offset: 1, opacity: 1, transform: transformAt(entrance, 0, 0, 1), filter: filterAt(entrance, 1, 0) },
  ];
}
