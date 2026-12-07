// The songs of an album on the big screen's shelf: the middle card, clicked,
// lists them, to play one or the whole album in the app chosen to play on.
// Pure: what the sheet says and where the arrow keys go.

/** What the sheet says under the album's name. */
export function albumSaid(
  answer: { songs: number; failed: boolean; hidden: number } | null,
  app: string,
  what: "album" | "playlist" = "album",
): string {
  if (answer === null) return "Finding the songs…";
  if (answer.failed) return "Could not get the songs just now.";
  const left = answer.hidden > 0 ? ` · ${answer.hidden} explicit left out` : "";
  if (answer.songs === 0) return answer.hidden > 0 ? `Every song is explicit${left}` : `No songs found for this ${what}.`;
  return `${answer.songs} ${answer.songs === 1 ? "song" : "songs"} · plays ${app === "iMusela" ? "in" : "on"} ${app}${left}`;
}

/** The row ↑ or ↓ moves to from `at` (-1: none yet), among `count`; it stops at the ends. */
export function stepRow(at: number, down: boolean, count: number): number {
  if (count === 0) return -1;
  if (at < 0) return down ? 0 : count - 1;
  return Math.max(0, Math.min(count - 1, at + (down ? 1 : -1)));
}
