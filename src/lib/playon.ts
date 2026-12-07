// The app songs found by searching are played on: one the user chose, or,
// left to itself, the app they are listening on. The choice is kept on this
// computer and shared by the big screen and the player.

/** The apps a song can be searched for and played on (as the app's PLAY_ON). */
export const PLAY_ON = [
  { key: "spotify", name: "Spotify" },
  { key: "apple-music", name: "Apple Music" },
  { key: "youtube-music", name: "YouTube Music" },
  { key: "soundcloud", name: "SoundCloud" },
  { key: "amazon-music", name: "Amazon Music" },
  { key: "bandcamp", name: "Bandcamp" },
  { key: "imusela", name: "iMusela" },
] as const;

const KEPT = "imusela.playOn";

/** The app chosen, by its word; null when it follows the app listened on. */
export function chosenPlayOn(kept: string | null): string | null {
  return PLAY_ON.some((app) => app.key === kept) ? kept : null;
}

/** The name of the app songs play on: the one chosen, else the one followed. */
export function playOnName(key: string | null, following: string): string {
  return PLAY_ON.find((app) => app.key === key)?.name ?? (following.trim() || "your player");
}

/** What the search field says before anything is typed. */
export function searchHint(key: string | null, following: string): string {
  return key === null && !following.trim() ? "Search for a song" : `Search ${playOnName(key, following)}`;
}

export function loadPlayOn(): string | null {
  try {
    return chosenPlayOn(localStorage.getItem(KEPT));
  } catch {
    return null;
  }
}

export function savePlayOn(key: string | null): void {
  try {
    if (key === null) localStorage.removeItem(KEPT);
    else localStorage.setItem(KEPT, key);
  } catch {
    // Not kept: it holds until the window closes.
  }
}

/** Hears a choice made in another window. */
export function onPlayOnChanged(handler: (key: string | null) => void): void {
  window.addEventListener("storage", (event) => {
    if (event.key === KEPT) handler(chosenPlayOn(event.newValue));
  });
}
