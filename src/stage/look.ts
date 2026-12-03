// How each line of the big lyrics looks: one of three hundred looks, made of
// a typeface, a colour, a way for the words to arrive and an angle; a song
// goes through all of them in its own order before any comes back, and no
// line shares its typeface, colour or arrival with the line before. Then the
// squiggle drawn under it, and how much it must shrink to stay on screen.

/** The typefaces; each is a class on the words (style-..., see stage.css). */
export const TYPES = ["impact", "thin", "serif", "heavy", "hand", "outline"] as const;
/** How the big words are coloured (paint-...). */
export const PAINTS = ["plain", "fire", "neon", "block", "ice"] as const;
/** How the words arrive as they are sung (motion-...); "own" is the typeface's own way. */
export const MOTIONS = ["own", "rise", "pop", "swing", "slide"] as const;
/** Level, or leaning (angle-...). */
export const ANGLES = ["level", "lean"] as const;

export interface Look {
  type: (typeof TYPES)[number];
  paint: (typeof PAINTS)[number];
  motion: (typeof MOTIONS)[number];
  angle: (typeof ANGLES)[number];
}

export const LOOK_COUNT = TYPES.length * PAINTS.length * MOTIONS.length * ANGLES.length;

/** A number for a song, the same every time it plays. */
export function songSeed(title: string, artist: string): number {
  let hash = 2166136261;
  for (const char of `${title.toLowerCase()}\n${artist.toLowerCase()}`) {
    hash ^= char.codePointAt(0) ?? 0;
    hash = Math.imul(hash, 16777619);
  }
  return hash >>> 0;
}

/** A song's own order of looks. Line n of a round of 300 (n = 30 b + r)
 * takes typeface types[b][r % 6], colour paints[r % 5], arrival
 * motions[(b + r) % 5] and angle angles[b / 5]: every one of the 300 comes
 * once, and next to each other no two share a typeface, colour or arrival.
 * Each song shuffles every list (the typefaces anew for every 30 lines) and
 * starts somewhere of its own. */
interface Plan {
  types: (typeof TYPES)[number][][];
  paints: (typeof PAINTS)[number][];
  motions: (typeof MOTIONS)[number][];
  angles: (typeof ANGLES)[number][];
  start: number;
}

const BLOCK = TYPES.length * PAINTS.length;
const BLOCKS = LOOK_COUNT / BLOCK;
const plans = new Map<number, Plan>();

function shuffle<T>(list: readonly T[], random: () => number): T[] {
  const all = [...list];
  for (let at = all.length - 1; at > 0; at--) {
    const other = Math.floor(random() * (at + 1));
    [all[at], all[other]] = [all[other], all[at]];
  }
  return all;
}

function planFor(seed: number): Plan {
  const known = plans.get(seed);
  if (known) return known;
  const random = seeded(seed);
  const types = Array.from({ length: BLOCKS }, () => shuffle(TYPES, random));
  // Where one block of 30 meets the next (and the last meets the first),
  // the typeface must change too.
  const last = TYPES.length - 1;
  const meet = (block: (typeof TYPES)[number][], before: (typeof TYPES)[number][]) => {
    if (block[0] === before[last]) [block[0], block[1]] = [block[1], block[0]];
  };
  for (let at = 1; at < BLOCKS; at++) meet(types[at], types[at - 1]);
  meet(types[0], types[BLOCKS - 1]);
  const plan: Plan = {
    types,
    paints: shuffle(PAINTS, random),
    motions: shuffle(MOTIONS, random),
    angles: shuffle(ANGLES, random),
    start: Math.floor(random() * LOOK_COUNT),
  };
  // Only a few songs are kept.
  if (plans.size > 16) plans.clear();
  plans.set(seed, plan);
  return plan;
}

/** The look of line `index` of the song with this seed: the same each time it is sung. */
export function lookFor(seed: number, index: number): Look {
  const plan = planFor(seed);
  const n = (plan.start + Math.max(0, index)) % LOOK_COUNT;
  const block = Math.floor(n / BLOCK);
  const r = n % BLOCK;
  return {
    type: plan.types[block][r % TYPES.length],
    paint: plan.paints[r % PAINTS.length],
    motion: plan.motions[(block + r) % MOTIONS.length],
    angle: plan.angles[Math.floor(block / (BLOCKS / ANGLES.length))],
  };
}

/** The look as classes for the words. */
export function lookClasses(chosen: Look): string {
  return `style-${chosen.type} paint-${chosen.paint} motion-${chosen.motion} angle-${chosen.angle}`;
}

// ---- The squiggle ---------------------------------------------------------

const WIDTH = 300;
const HEIGHT = 90;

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

/** A point as path text, kept inside the box. */
function pt(x: number, y: number): string {
  const cx = Math.min(WIDTH, Math.max(0, x));
  const cy = Math.min(HEIGHT, Math.max(0, y));
  return `${Math.round(cx * 10) / 10},${Math.round(cy * 10) / 10}`;
}

type Draw = (random: () => number) => string;

const SHAPES: Draw[] = [
  // A wave, with a long stroke under it.
  (random) => {
    const amplitude = 10 + random() * 16;
    const wave = 30 + random() * 22;
    const middle = 34 + random() * 14;
    let path = `M${pt(8, middle)}`;
    let up = true;
    for (let x = 8; x + wave / 2 <= 290; x += wave / 2) {
      path += ` Q${pt(x + wave / 4, middle + (up ? -amplitude : amplitude))} ${pt(x + wave / 2, middle)}`;
      up = !up;
    }
    const low = middle + amplitude + 8 + random() * 8;
    return `${path} M${pt(14, low)} C${pt(90, low - 6)} ${pt(190, low + 4)} ${pt(262 + random() * 30, low - 10)}`;
  },
  // Joined-up loops, like handwriting.
  (random) => {
    const base = 52 + random() * 16;
    const step = 32 + random() * 14;
    let path = `M${pt(6, base)}`;
    for (let x = 6; x + step <= 294; x += step) {
      const tall = 26 + random() * 22;
      path += ` C${pt(x + step * 0.9, base - tall)} ${pt(x + step * 0.1, base - tall)} ${pt(x + step * 0.5, base)}`;
      path += ` C${pt(x + step * 0.7, base + 6)} ${pt(x + step * 0.9, base + 4)} ${pt(x + step, base)}`;
    }
    return path;
  },
  // A zigzag.
  (random) => {
    const top = 14 + random() * 14;
    const bottom = 58 + random() * 20;
    const step = 16 + random() * 14;
    let path = `M${pt(6, bottom)}`;
    let high = true;
    for (let x = 6 + step; x <= 294; x += step) {
      path += ` L${pt(x, (high ? top : bottom) + (random() - 0.5) * 8)}`;
      high = !high;
    }
    return path;
  },
  // A swoosh, underlined twice.
  (random) => {
    const y = 40 + random() * 16;
    const end = 250 + random() * 44;
    return (
      `M${pt(4, y + 18)} C${pt(70, y - 26)} ${pt(150, y + 30)} ${pt(end, y - 22)}` +
      ` M${pt(20, y + 26)} C${pt(100, y + 14)} ${pt(180, y + 22)} ${pt(end - 30, y + 10)}` +
      ` M${pt(40, y + 36)} C${pt(110, y + 28)} ${pt(170, y + 34)} ${pt(end - 70, y + 26)}`
    );
  },
  // A scratch: quick strokes back and forth, leaning.
  (random) => {
    const lean = 10 + random() * 14;
    const step = 7 + random() * 5;
    let path = `M${pt(20, 76)}`;
    let down = false;
    for (let x = 20; x <= 270; x += step) {
      path += down ? ` L${pt(x, 74 - random() * 10)}` : ` L${pt(x + lean, 16 + random() * 12)}`;
      down = !down;
    }
    return path;
  },
  // A lasso: a loop round nothing, with a tail.
  (random) => {
    const cx = 120 + random() * 60;
    const rx = 90 + random() * 30;
    const ry = 26 + random() * 10;
    const cy = 44;
    return (
      `M${pt(cx - rx, cy + 6)}` +
      ` C${pt(cx - rx, cy - ry * 1.3)} ${pt(cx + rx, cy - ry * 1.4)} ${pt(cx + rx, cy)}` +
      ` C${pt(cx + rx, cy + ry * 1.3)} ${pt(cx - rx * 0.8, cy + ry * 1.4)} ${pt(cx - rx * 0.9, cy - 4)}` +
      ` C${pt(cx - rx * 0.7, cy - ry)} ${pt(cx + rx * 0.4, cy - ry * 0.9)} ${pt(cx + rx * 0.6, cy - ry * 0.4)}` +
      ` M${pt(cx + rx * 0.9, cy + ry * 0.6)} C${pt(cx + rx + 20, cy + ry + 6)} ${pt(285, cy + ry + 14)} ${pt(296, cy + ry + 20)}`
    );
  },
];

/** Which shape line `index` gets: mixed by the song, never the line before's. */
function shapeAt(index: number, seed: number): number {
  const pick = (at: number) => Math.floor(seeded((seed ^ Math.imul(at + 3, 0x85ebca6b)) >>> 0)() * SHAPES.length);
  const own = pick(index);
  return own === pick(index - 1) ? (own + 1) % SHAPES.length : own;
}

/** The squiggle under line `index` of the song with this seed: a path in a
 * 300 x 90 box, new for every line but the same each time it comes round. */
export function scribble(index: number, seed = 0): string {
  const random = seeded((index + 1 + Math.imul(seed, 31)) >>> 0);
  return SHAPES[shapeAt(index, seed)](random);
}

// ---- Staying on screen -------------------------------------------------------

export interface Room {
  width: number;
  height: number;
}

/** The space the words have on the 1920 x 1080 stage, in their own pixels:
 * from where they start to the screen's right edge (less a margin), and down
 * to the row of buttons. With the cover hidden they start further left but are
 * set 1.4 times larger, so they have fewer of their own pixels. */
export function room(coverHidden: boolean): Room {
  const right = 1860;
  const bottom = 750;
  if (coverHidden) {
    // The lyrics box (left 880, top 440, 300 high) is moved 170 left and 20
    // up, and enlarged 1.4 times about its left middle; the words sit 40 in.
    const left = 880 - 170 + 40 * 1.4;
    const top = 440 + 150 - 20 + (40 - 150) * 1.4;
    return { width: (right - left) / 1.4, height: (bottom - top) / 1.4 };
  }
  return { width: right - (880 + 40), height: bottom - (440 + 40) };
}

/** How much words `width` by `height` must shrink to fit `space`; 1 when they fit. */
export function fitScale(width: number, height: number, space: Room): number {
  if (width <= 0 || height <= 0) return 1;
  return Math.min(1, space.width / width, space.height / height);
}
