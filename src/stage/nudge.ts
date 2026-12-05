// Nudging lyrics that run early or late: [ moves them earlier, ] later.

/** How far one press of [ or ] moves the lyrics, in milliseconds. */
export const NUDGE_STEP_MS = 250;

/** The key that puts the lyrics back on their own timing. */
export const NUDGE_RESET_KEY = "\\";

/** How far a press with Shift moves them: a whole second. */
export const NUDGE_BIG_STEP_MS = 1_000;

/** The nudge for a key, or null when the key is not one of them. With Shift,
 *  [ and ] are { and }, and move the lyrics a whole second. */
export function nudgeFor(key: string): number | null {
  if (key === "[") return -NUDGE_STEP_MS;
  if (key === "]") return NUDGE_STEP_MS;
  if (key === "{") return -NUDGE_BIG_STEP_MS;
  if (key === "}") return NUDGE_BIG_STEP_MS;
  return null;
}

/** What the note says about lyrics moved `offsetMs`: "Lyrics 0.5 s later". */
export function nudgeText(offsetMs: number): string {
  if (offsetMs === 0) return "Lyrics on time";
  const seconds = Math.abs(offsetMs) / 1000;
  return `Lyrics ${seconds} s ${offsetMs > 0 ? "later" : "earlier"}`;
}
