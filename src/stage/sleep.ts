// What the big screen says of the sleep timer, under the clock. Pure.

/** "Pausing in 12 min", "Pausing in 1 h 45 min", "Pausing after this song",
 *  "Paused by the sleep timer" (`done`, while the music is not `playing`), or
 *  "" when the timer is off. An hour or less is said in minutes. */
export function sleepText(
  untilMs: number | null,
  endOfSong: boolean,
  nowMs: number,
  done = false,
  playing = false,
): string {
  if (done && !playing) return "Paused by the sleep timer";
  if (endOfSong) return "Pausing after this song";
  if (untilMs === null || untilMs <= nowMs) return "";
  const minutes = Math.ceil((untilMs - nowMs) / 60_000);
  if (minutes <= 60) return `Pausing in ${minutes} min`;
  const hours = Math.floor(minutes / 60);
  const past = minutes % 60;
  return past === 0 ? `Pausing in ${hours} h` : `Pausing in ${hours} h ${past} min`;
}
