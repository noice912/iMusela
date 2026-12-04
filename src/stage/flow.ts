// Where each card of the big screen's shelf goes. Pure: the page turns these
// into styles. The albums stand flat, side by side, on one line along the
// bottom: the one in the middle full size, the others smaller, three to a side.

export interface Card {
  /** Pixels from the middle of the shelf, on the 1920-wide stage. */
  x: number;
  /** Degrees about the upright axis (the shelf keeps every card flat). */
  turn: number;
  /** Scaled about the card's foot, so every card stands on the shelf. */
  scale: number;
  /** Higher is nearer the eye. */
  depth: number;
  hidden: boolean;
}

/** The most dots under the shelf. */
const MOST_DOTS = 8;
/** The middle card's side, the others' size beside it, and the gaps. */
export const CARD = 236;
const SIDE = 0.66;
const GAP = 24;
const SIDE_GAP = 16;
/** How far apart the cards at the sides stand: one card's width of dragging. */
export const STEP = CARD * SIDE + SIDE_GAP;
/** Cards shown at each side: two, so the shelf stays clear of Continue
 * Playing at the right. */
const EACH_SIDE = 2;

/** Where the card `offset` places from the middle one goes. */
export function place(offset: number): Card {
  const away = Math.abs(offset);
  const side = Math.sign(offset);
  if (away === 0) return { x: 0, turn: 0, scale: 1, depth: 10, hidden: false };
  return {
    x: side * (CARD / 2 + GAP + (CARD * SIDE) / 2 + (away - 1) * STEP),
    turn: 0,
    scale: SIDE,
    depth: 10 - away,
    hidden: away > EACH_SIDE,
  };
}

/** Where a card goes when it is `offset` places from the middle and the flow
 * is part way between cards (while it is dragged): between the places on
 * either side, so the cards slide continuously. */
export function placeAt(offset: number): Card {
  const low = Math.floor(offset);
  const part = offset - low;
  if (part === 0) return place(low);
  const a = place(low);
  const b = place(low + 1);
  const mix = (from: number, to: number) => from + (to - from) * part;
  return {
    x: mix(a.x, b.x),
    turn: mix(a.turn, b.turn),
    scale: mix(a.scale, b.scale),
    depth: Math.round(mix(a.depth, b.depth)),
    hidden: Math.abs(offset) > EACH_SIDE + 0.5,
  };
}

/** How many dots, and which is lit, for `count` cards with card `middle` in the middle. */
export function pager(count: number, middle: number): { dots: number; lit: number } {
  if (count <= 0) return { dots: 0, lit: 0 };
  const dots = Math.min(count, MOST_DOTS);
  if (count <= MOST_DOTS) return { dots, lit: middle };
  // Too many cards: the dots stand for stretches of them.
  return { dots, lit: Math.min(dots - 1, Math.floor((middle / count) * dots)) };
}
