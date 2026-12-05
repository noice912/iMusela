// How long ago a song was heard, for Continue Playing: "5 min ago". Pure.

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

/** How long before `nowMs` the time `atMs` was, in a few words; "" when it is not known. */
export function agoText(atMs: number, nowMs: number): string {
  // 0 is a song kept by an older version, which did not note the time; a time
  // ahead of now is a clock that was changed.
  if (atMs <= 0 || atMs > nowMs + MINUTE) return "";
  const since = Math.max(0, nowMs - atMs);
  if (since < MINUTE) return "just now";
  if (since < HOUR) return `${Math.floor(since / MINUTE)} min ago`;
  if (since < DAY) return `${Math.floor(since / HOUR)} h ago`;
  if (since < 2 * DAY) return "yesterday";
  if (since < 7 * DAY) return `${Math.floor(since / DAY)} days ago`;
  const weeks = Math.floor(since / (7 * DAY));
  if (weeks < 9) return weeks === 1 ? "a week ago" : `${weeks} weeks ago`;
  const years = Math.floor(since / (365 * DAY));
  if (years >= 1) return years === 1 ? "a year ago" : `${years} years ago`;
  const months = Math.floor(since / (30 * DAY));
  return `${months} months ago`;
}
