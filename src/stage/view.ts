// Whether the big screen shows the lyrics or the covers: the lyrics by
// themselves whenever the song has them, unless L was pressed for this song.

/** How long a new song's lyrics are waited for before the covers come back. */
export const LYRICS_WAIT_MS = 4000;

export interface ViewNow {
  /** In a TV's browser, where the big screen is only ever the lyrics. */
  onTv: boolean;
  /** What L chose for this song; null when it was not pressed. */
  chosen: boolean | null;
  /** The song has lines to show (or the DJ is talking). */
  lyrics: boolean;
  /** The song has been on long enough for its lyrics to have been found. */
  settled: boolean;
  /** The lyrics are on screen now. */
  showing: boolean;
}

/** Whether the lyrics should be on screen. */
export function showsLyrics(now: ViewNow): boolean {
  if (now.onTv) return true;
  if (now.chosen !== null) return now.chosen;
  if (now.lyrics) return true;
  // A song just begun keeps the screen as it was until its lyrics come, so
  // going from one song with lyrics to the next does not flash the covers.
  return now.settled ? false : now.showing;
}
