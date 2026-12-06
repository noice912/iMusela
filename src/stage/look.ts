// How each line of the big lyrics looks: a typeface, a colour and an angle,
// a way for its words to come in, a way for the line to move while it is
// sung and a way for it to go, the liquid glass behind it, the light over it
// and how its letters are set; and around it, the squiggle's ink, the light
// behind the lyrics and what marks the line. A song goes through every typeface-colour-angle
// look, every way in, every way of moving and every way out in its own order
// before any of them comes back, and no line shares its typeface, colour, way
// in, moving or way out with the line before. Then the squiggle drawn under
// it, and how much it must shrink to stay on screen.

/** The typefaces; each is a class on the words (style-..., see stage.css). */
export const TYPES = ["impact", "thin", "serif", "heavy", "hand", "outline"] as const;
/** How the big words are coloured (paint-...). */
/** (Seven, so that next to the six typefaces every pairing comes once a round.) */
export const PAINTS = ["plain", "fire", "neon", "block", "ice", "gold", "aurora"] as const;
/** Level, or leaning (angle-...). */
export const ANGLES = ["level", "lean"] as const;
/** How the words come in as they are sung (motion-...); "own" is the
 * typeface's own way. The first five ease in; the rest are played through
 * (they are listed in KEYED). */
export const MOTIONS = [
  "own", "rise", "pop", "swing", "slide",
  "drop", "zoom", "spin", "flip", "unfold", "stretch", "squash", "glitch",
  "flicker", "bounce", "tumble", "whip", "shake", "jelly", "focus", "smash",
  "rollup", "wipe", "split", "swirl", "rubber", "fly", "streak", "punch",
] as const;
/** The ways in that are played through as a whole, not eased in. */
export const KEYED: ReadonlySet<string> = new Set(MOTIONS.slice(5));
/** How the line moves while it is sung (life-...). */
export const LIVES = [
  "still", "float", "drift", "breathe", "orbit", "wobble", "ripple", "sway", "pulse", "hop",
] as const;
/** How the line goes when the next comes (exit-...). */
export const EXITS = [
  "up", "grow", "drop", "left", "right", "shrink", "spin", "blur",
  "smash", "tilt", "squeeze", "stretch", "burn", "sink", "float",
  "rise", "fall", "zoom", "flip", "twist", "fade", "slam", "swirl", "dim", "skid",
  "smear", "swipe",
] as const;
/** The liquid glass behind the line, if any (glass-...). */
export const GLASSES = [
  "clear", "pill", "slab", "tilted", "bubble", "bar", "halo", "frame", "drop", "corner", "ribbon", "lens",
] as const;
/** The light playing over the words (glint-...). */
export const GLINTS = [
  "none", "sweep", "return", "flash", "sparkle", "beam", "rain", "scan", "spin", "glow", "bloom", "grain",
] as const;
/** How the letters are set: spacing, capitals, slant and weight (set-...). */
export const SETS = [
  "own", "tight", "wide", "airy", "caps", "caps-wide", "lower", "small-caps", "italic", "italic-wide",
  "heavy", "light", "spaced",
] as const;
/** How the squiggle under the line is drawn (ink-..., on the lyrics area). */
export const INKS = ["plain", "thick", "hairline", "neon", "gold", "ink", "marker", "glow", "echo", "rainbow"] as const;
/** The light behind the lyrics, in the video's colour (aura-...). */
export const AURAS = ["none", "spot", "dawn", "vignette", "rays", "rings", "grid", "stars", "smoke", "prism"] as const;
/** What marks the line: quotes, a bar, notes and so on (mark-...). */
export const MARKS = ["none", "quotes", "bar", "notes", "stars", "arrow", "sweep", "corners", "slashes", "sparks"] as const;

export interface Look {
  type: (typeof TYPES)[number];
  paint: (typeof PAINTS)[number];
  angle: (typeof ANGLES)[number];
  motion: (typeof MOTIONS)[number];
  life: (typeof LIVES)[number];
  exit: (typeof EXITS)[number];
  glass: (typeof GLASSES)[number];
  glint: (typeof GLINTS)[number];
  set: (typeof SETS)[number];
  ink: (typeof INKS)[number];
  aura: (typeof AURAS)[number];
  mark: (typeof MARKS)[number];
  /** The words come in a way made for this line alone (lib/entrance.ts),
   *  in place of `motion`: every other line. */
  made: boolean;
}

/** How many typeface-colour-angle looks there are. */
export const LOOK_COUNT = TYPES.length * PAINTS.length * ANGLES.length;

/** A number for a song, the same every time it plays. */
export function songSeed(title: string, artist: string): number {
  let hash = 2166136261;
  for (const char of `${title.toLowerCase()}\n${artist.toLowerCase()}`) {
    hash ^= char.codePointAt(0) ?? 0;
    hash = Math.imul(hash, 16777619);
  }
  return hash >>> 0;
}

/** A song's own order of looks. Line n of a round of 84 (n = 42 b + r)
 * takes typeface types[b][r % 6], colour paints[r % 7] and angle angles[b]:
 * every one of the 84 comes once, and next to each other no two share a
 * typeface or colour. Each song shuffles every list (the typefaces anew for
 * every 42 lines) and starts somewhere of its own. */
interface Plan {
  types: (typeof TYPES)[number][][];
  paints: (typeof PAINTS)[number][];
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
  // Where one block of 42 meets the next (and the last meets the first),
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
    angles: shuffle(ANGLES, random),
    start: Math.floor(random() * LOOK_COUNT),
  };
  // Only a few songs are kept.
  if (plans.size > 16) plans.clear();
  plans.set(seed, plan);
  return plan;
}

/** The list's own order for round `round` of the song with this seed. */
function roundOf<T>(list: readonly T[], seed: number, salt: number, round: number): T[] {
  return shuffle(list, seeded((seed ^ Math.imul(salt, 0x9e3779b1) ^ Math.imul(round + 1, 0x85ebca6b)) >>> 0));
}

/** Item `index` of a list the song goes through in rounds: every item once
 * a round, each round in an order of its own, and never the same item twice
 * in a row, even where one round meets the next. */
function cycled<T>(list: readonly T[], seed: number, salt: number, index: number): T {
  const size = list.length;
  const round = Math.floor(index / size);
  const at = index - round * size;
  const order = roundOf(list, seed, salt, round);
  // A round may not begin with what the round before ended on (the swap only
  // moves its first two, so the round before's last is its own unswapped one).
  if (round > 0 && order[0] === roundOf(list, seed, salt, round - 1)[size - 1]) {
    [order[0], order[1]] = [order[1], order[0]];
  }
  return order[at];
}

/** The look of line `index` of the song with this seed: the same each time it is sung. */
export function lookFor(seed: number, index: number): Look {
  const plan = planFor(seed);
  const line = Math.max(0, index);
  const n = (plan.start + line) % LOOK_COUNT;
  const block = Math.floor(n / BLOCK);
  const r = n % BLOCK;
  return {
    type: plan.types[block][r % TYPES.length],
    paint: plan.paints[r % PAINTS.length],
    angle: plan.angles[block],
    motion: cycled(MOTIONS, seed, 1, line),
    life: cycled(LIVES, seed, 2, line),
    exit: cycled(EXITS, seed, 3, line),
    glass: cycled(GLASSES, seed, 4, line),
    glint: cycled(GLINTS, seed, 5, line),
    set: cycled(SETS, seed, 6, line),
    ink: cycled(INKS, seed, 7, line),
    aura: cycled(AURAS, seed, 8, line),
    mark: cycled(MARKS, seed, 9, line),
    made: line % 2 === 1,
  };
}

/** The look's choices for the lyrics area around the words, as its classes. */
export function stageClasses(chosen: Look): string {
  return `ink-${chosen.ink} aura-${chosen.aura} mark-${chosen.mark}`;
}

/** The look as classes for the words. */
export function lookClasses(chosen: Look): string {
  const motion = chosen.made ? "made" : chosen.motion;
  const keyed = chosen.made || KEYED.has(chosen.motion) ? " keyed" : "";
  return (
    `style-${chosen.type} paint-${chosen.paint} angle-${chosen.angle} motion-${motion}` +
    ` life-${chosen.life} exit-${chosen.exit} glass-${chosen.glass} glint-${chosen.glint} set-${chosen.set}${keyed}`
  );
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
 * from where they start to near the screen's right edge, and down to just
 * above the media bar, less margins. With the clock slid away they move up
 * into its room and are set 1.15 times larger: more room on screen, and
 * more of their own pixels down. */
export function room(clockHidden: boolean): Room {
  const right = 1840;
  // The media bar starts at 916 (stage.css).
  const bottom = 890;
  // The lyrics box (stage.css): left 140, top 340, 440 high; the words sit 40 in.
  const [boxLeft, boxTop, boxHeight, inset] = [140, 340, 440, 40];
  if (clockHidden) {
    // Moved 130 up, and enlarged 1.15 times about its left middle.
    const grow = 1.15;
    const left = boxLeft + inset * grow;
    const middle = boxTop + boxHeight / 2 - 130;
    const top = middle + (inset - boxHeight / 2) * grow;
    return { width: (right - left) / grow, height: (bottom - top) / grow };
  }
  return { width: right - (boxLeft + inset), height: bottom - (boxTop + inset) };
}

/** How much words `width` by `height` must shrink to fit `space`; 1 when they fit. */
export function fitScale(width: number, height: number, space: Room): number {
  if (width <= 0 || height <= 0) return 1;
  return Math.min(1, space.width / width, space.height / height);
}
