// Where each cover goes in the cover flow. Pure: the page turns these into styles.

/** How many covers show at each side of the middle one. */
export const SIDE_COVERS = 3;

/** How far the first cover at each side is from the centre, and each one after it from the last. */
const FIRST_STEP = 21;
const NEXT_STEP = 9;
/** How far the covers at the sides are turned, in degrees. */
const TURN = 58;
/** The size of the first cover at each side, and how much each one after it loses. */
const SIDE_SCALE = 0.74;
const SHRINK = 0.07;

export interface Place {
  /** How many covers this one is from the middle; negative is to the left. */
  offset: number;
  /** How far from the centre, in hundredths of the card's width. */
  x: number;
  /** How far it is turned, in degrees; positive faces right. */
  turn: number;
  scale: number;
  /** Higher is nearer the eye. */
  depth: number;
  hidden: boolean;
}

/** A place for each of `count` covers when cover number `middle` is in the middle. */
export function layout(count: number, middle: number): Place[] {
  const places: Place[] = [];
  for (let index = 0; index < count; index++) {
    const offset = index - middle;
    const away = Math.abs(offset);
    const side = Math.sign(offset);
    places.push({
      offset,
      // The first cover at each side stands clear of the middle one; the rest
      // are packed closer behind it.
      x: away === 0 ? 0 : side * (FIRST_STEP + (Math.min(away, SIDE_COVERS) - 1) * NEXT_STEP),
      turn: away === 0 ? 0 : -side * TURN,
      scale: away === 0 ? 1 : Math.max(0.3, SIDE_SCALE - (away - 1) * SHRINK),
      depth: count - away,
      hidden: away > SIDE_COVERS,
    });
  }
  return places;
}

/** The cover nearest to `middle` that there really is; 0 when there are none. */
export function nearest(count: number, middle: number): number {
  if (count <= 0 || Number.isNaN(middle)) return 0;
  return Math.min(count - 1, Math.max(0, Math.round(middle)));
}
