// The glow's maths, kept apart from the page so it can be tested:
// what the light has heard goes in, how deep and how bright to draw comes out.

/** How far the glow reaches in from the edge, as a share of the screen's shorter side. */
export const REST_DEPTH = 0.03;
export const BEAT_DEPTH = 0.06;
/** How long the swell from a beat takes to die away. */
export const SWELL_MS = 250;
/** How strong each edge is against the bottom one. */
export const EDGE_STRENGTH = { top: 0.8, bottom: 1, left: 0.8, right: 0.8 } as const;

/** Brightness while a song plays in silence, and how much loudness and a beat add. */
const REST_BRIGHTNESS = 0.35;
const LEVEL_BRIGHTNESS = 0.45;
const SWELL_BRIGHTNESS = 0.2;
/** How quickly the drawn loudness closes on the heard loudness. */
const SMOOTH_MS = 35;
/** With nothing heard for this long, the music is taken to have stopped. */
const STALE_MS = 150;
/** The least time between two drawings: about 60 a second, and 30 in calm. */
const FULL_FRAME_MS = 13;
const CALM_FRAME_MS = 30;

export interface Heard {
  level: number;
  onset: boolean;
}

export interface Glow {
  heard: number;
  heardAt: number;
  onsetAt: number;
  shown: number;
  drawnAt: number | null;
}

export interface Drawing {
  /** Share of the screen's shorter side. */
  depth: number;
  /** 0 to 1. */
  brightness: number;
}

export function newGlow(): Glow {
  return { heard: 0, heardAt: -Infinity, onsetAt: -Infinity, shown: 0, drawnAt: null };
}

/** Takes in one moment of music. `now` is in milliseconds, on the same clock as `draw`. */
export function hear(glow: Glow, heard: Heard, now: number): void {
  glow.heard = Math.min(1, Math.max(0, heard.level));
  glow.heardAt = now;
  if (heard.onset) glow.onsetAt = now;
}

/** Whether it is time to draw again. Calm draws half as often. */
export function due(lastDrawn: number, now: number, calm: boolean): boolean {
  return now - lastDrawn >= (calm ? CALM_FRAME_MS : FULL_FRAME_MS);
}

/** Works out one frame. In calm the glow follows loudness but does not swell on a beat. */
export function draw(glow: Glow, now: number, calm = false): Drawing {
  const elapsed = glow.drawnAt === null ? 0 : Math.max(0, now - glow.drawnAt);
  glow.drawnAt = now;

  const target = now - glow.heardAt > STALE_MS ? 0 : glow.heard;
  glow.shown += (target - glow.shown) * (1 - Math.exp(-elapsed / SMOOTH_MS));

  // A beat can be stamped a hair after the frame it is drawn in; that counts as "just now".
  const sinceOnset = Math.max(0, now - glow.onsetAt);
  const swell = !calm && sinceOnset < SWELL_MS ? 1 - sinceOnset / SWELL_MS : 0;

  return {
    depth: REST_DEPTH + (BEAT_DEPTH - REST_DEPTH) * swell,
    brightness: Math.min(
      1,
      REST_BRIGHTNESS + LEVEL_BRIGHTNESS * glow.shown + SWELL_BRIGHTNESS * swell,
    ),
  };
}
