// Where each card of the big screen's cover flow goes. Pure: the page turns
// these into styles. Measured from the look it copies: the first card at each
// side is turned away a little and stands most of a card's width out.

export interface Card {
  /** Pixels from the centre on the 1920-wide stage. */
  x: number;
  /** Degrees about the upright axis; positive turns the right edge away. */
  turn: number;
  scale: number;
  /** Higher is nearer the eye. */
  depth: number;
  hidden: boolean;
}

/** The most dots under the cover flow. */
const MOST_DOTS = 8;

/** Where the card `offset` places from the middle one goes. */
export function place(offset: number): Card {
  const away = Math.abs(offset);
  const side = Math.sign(offset);
  if (away === 0) return { x: 0, turn: 0, scale: 1, depth: 10, hidden: false };
  return {
    x: side * (205 + (away - 1) * 125),
    turn: side * 30,
    scale: 0.89 - (away - 1) * 0.11,
    depth: 10 - away,
    hidden: away > 2,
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
    hidden: Math.abs(offset) > 2.5,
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
