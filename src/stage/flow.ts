// Where each card of the big screen's shelf goes. Pure: the page turns these
// into styles. The albums stand side by side on one line along the bottom: the
// one in the middle full size and square on, the others smaller and turned a
// little to face it, two to a side.

export interface Card {
  /** Pixels from the middle of the shelf, on the 1920-wide stage. */
  x: number;
  /** Degrees about the upright axis: the side cards turn to face the middle. */
  turn: number;
  /** Scaled about the card's foot, so every card stands on the shelf. */
  scale: number;
  /** Higher is nearer the eye. */
  depth: number;
  hidden: boolean;
}

/** The most dots under the shelf. */
const MOST_DOTS = 8;
/** The middle card's width (its cover and the glass around it), the others'
 * size beside it, the gaps, and how far the side cards turn. */
export const CARD = 260;
const SIDE = 0.6;
const GAP = 28;
const SIDE_GAP = 22;
const TURN = 28;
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
    turn: -side * TURN,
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

/** What a card says under its cover: the album's name, without the " - Single"
 * or " - EP" the catalogue adds, and its year and what it is. */
export function shelfLabel(title: string, year: number | null): { name: string; kind: string } {
  const marked = /\s+-\s+(single|ep)$/i.exec(title);
  const name = marked ? title.slice(0, marked.index) : title;
  const what = marked ? (marked[1].toLowerCase() === "ep" ? "EP" : "Single") : "Album";
  return { name, kind: year ? `${year} · ${what}` : what };
}
