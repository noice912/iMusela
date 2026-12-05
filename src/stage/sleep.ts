// What the big screen says of the sleep timer, under the clock. Pure.

/** "Pausing in 12 min", "Pausing after this song", or "" when the timer is off. */
export function sleepText(untilMs: number | null, endOfSong: boolean, nowMs: number): string {
  if (endOfSong) return "Pausing after this song";
  if (untilMs === null || untilMs <= nowMs) return "";
  const minutes = Math.ceil((untilMs - nowMs) / 60_000);
  return `Pausing in ${minutes} min`;
}
