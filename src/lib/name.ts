// The song's name as one line to copy: "Title - Artist", as the tray icon's
// tooltip says it. Pure.

/** "Title - Artist", the title alone when there is no artist, and "" when
 *  there is nothing to copy (no song, no title, or the DJ talking). */
export function songName(song: { title: string; artist: string; dj: boolean } | null): string {
  if (!song || song.dj || !song.title.trim()) return "";
  const artist = song.artist.trim();
  return artist ? `${song.title.trim()} - ${artist}` : song.title.trim();
}
