// The card that shows while a picked song starts: what the pill on it says,
// and how long the card stays once the app has answered. Pure.

import type { OpenAnswer } from "../lib/events";

export interface Starting {
  /** What the pill says. */
  pill: string;
  /** Still waiting for the app: the bars on the pill move. */
  waiting: boolean;
  /** It did not start, or must be started by hand: the pill says why. */
  trouble: boolean;
  /** How long the card stays now, in milliseconds; null while waiting. */
  stayMs: number | null;
}

/** The card's pill for a song starting on `app`: while waiting when `answer`
 *  is null, then as the app answered. */
export function starting(app: string, answer: OpenAnswer | null): Starting {
  const where = app.trim() || "your player";
  if (!answer) return { pill: `Starting on ${where}`, waiting: true, trouble: false, stayMs: null };
  // "Playing in Spotify." and the like: it started.
  if (answer.opened && /^playing\b/i.test(answer.said.trim())) {
    return { pill: `Playing on ${where}`, waiting: false, trouble: false, stayMs: 1400 };
  }
  const said = answer.said.trim().replace(/\.$/, "") || (answer.opened ? `Opened on ${where}` : "It did not start");
  return { pill: said, waiting: false, trouble: true, stayMs: 3600 };
}
