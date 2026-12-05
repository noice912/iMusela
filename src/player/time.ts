// Times as text, and the arithmetic of the seek line. Pure.

/** A time in a song as text: "3:07", or "1:02:05" from an hour on. */
export function clock(ms: number): string {
  const seconds = ms > 0 ? Math.floor(ms / 1000) : 0;
  const two = (value: number) => String(value).padStart(2, "0");
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor(seconds / 60) % 60;
  return hours > 0
    ? `${hours}:${two(minutes)}:${two(seconds % 60)}`
    : `${minutes}:${two(seconds % 60)}`;
}

function known(length: number | null): length is number {
  return length !== null && length > 0;
}

function clamp(value: number): number {
  return Math.min(1, Math.max(0, value));
}

/** How far through the song `position` is, 0 to 1; null when the length is unknown. */
export function fraction(position: number, length: number | null): number | null {
  return known(length) ? clamp(position / length) : null;
}

/** The time at `part` (0 to 1) of the way through; null when the length is unknown. */
export function fromFraction(part: number, length: number | null): number | null {
  return known(length) ? Math.round(clamp(part) * length) : null;
}

/** How long until the clock text for `position` changes, in milliseconds. */
export function untilNextSecond(position: number): number {
  return 1000 - (Math.max(0, position) % 1000);
}

/** The song's length as text, or, with `left`, the time still to go: "-1:23". */
export function lengthOrLeft(position: number, length: number, left: boolean): string {
  return left ? `-${clock(Math.max(0, length - position))}` : clock(length);
}

/** Where the choice of length or time left is kept; the player and the big screen share it. */
export const SHOW_LEFT_KEY = "time.left";

/** What the seek line says under the pointer at `part` of the way along:
 *  "Go to 1:23"; nothing when the length is unknown. */
export function seekTip(part: number, length: number | null): string {
  const at = fromFraction(part, length);
  return at === null ? "" : `Go to ${clock(at)}`;
}

/** How far the arrow keys move along the seek line. */
export const SEEK_STEP_MS = 5_000;

/** Where a key pressed on the seek line goes, from `position`: the arrows go
 *  back or on five seconds, Page Up and Down thirty, Home to the start. Null
 *  for any other key, or when the length is unknown. */
export function seekKey(key: string, position: number, length: number | null): number | null {
  if (!known(length)) return null;
  const by: Record<string, number> = {
    ArrowLeft: -SEEK_STEP_MS,
    ArrowDown: -SEEK_STEP_MS,
    ArrowRight: SEEK_STEP_MS,
    ArrowUp: SEEK_STEP_MS,
    PageDown: -6 * SEEK_STEP_MS,
    PageUp: 6 * SEEK_STEP_MS,
  };
  if (key === "Home") return 0;
  if (!Object.prototype.hasOwnProperty.call(by, key)) return null;
  return Math.min(length, Math.max(0, position + by[key]));
}

/** How far the mouse wheel turns in one notch, in its own units. */
export const WHEEL_NOTCH = 100;

/** Where turning the mouse wheel over the seek line goes: on five seconds for
 *  each notch turned up, back five for each turned down. Null when the length
 *  is unknown or not a whole notch has turned yet. */
export function seekWheel(deltaY: number, position: number, length: number | null): number | null {
  if (!known(length)) return null;
  const notches = Math.trunc(-deltaY / WHEEL_NOTCH);
  if (notches === 0) return null;
  return Math.min(length, Math.max(0, position + notches * SEEK_STEP_MS));
}

/** Where a number key goes: 0 to the start, 1 to a tenth of the way through,
 *  5 halfway, 9 nine tenths. Null for any other key, or when the length is
 *  unknown. */
export function seekDigit(key: string, length: number | null): number | null {
  if (!/^[0-9]$/.test(key)) return null;
  return fromFraction(Number(key) / 10, length);
}
