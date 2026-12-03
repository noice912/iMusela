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
