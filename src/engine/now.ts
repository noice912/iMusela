// What the in-app player knows about its song, from what YouTube's embedded
// player says, and when that is worth telling the app.

export const HOME = "https://www.youtube-nocookie.com";

/** What YouTube's player says, any part of it at a time. */
export type Heard = { playerState?: number; currentTime?: number; duration?: number };

export type Now = { playing: boolean; positionMs: number; durationMs: number | null; ended: boolean };

export const START: Now = { playing: false, positionMs: 0, durationMs: null, ended: false };

/** YouTube's states: playing (1), and filling its buffer to go on playing (3). */
const PLAYING = [1, 3];
const ENDED = 0;

export function hear(now: Now, info: Heard): Now {
  const next = { ...now };
  if (typeof info.playerState === "number") {
    next.playing = PLAYING.includes(info.playerState);
    next.ended = info.playerState === ENDED;
  }
  if (typeof info.currentTime === "number") next.positionMs = Math.round(info.currentTime * 1000);
  if (typeof info.duration === "number" && info.duration > 0) next.durationMs = Math.round(info.duration * 1000);
  return next;
}

/** How far the place may drift from where it should be before the app is told. */
const DRIFT_MS = 1500;

/** Whether `next`, heard `elapsedMs` after `told` was told, says something new. */
export function worthTelling(told: Now, next: Now, elapsedMs: number): boolean {
  if (told.playing !== next.playing || told.ended !== next.ended || told.durationMs !== next.durationMs) return true;
  const expected = told.positionMs + (told.playing ? elapsedMs : 0);
  return Math.abs(next.positionMs - expected) > DRIFT_MS;
}

/** YouTube's own player for video `id`, starting at once, with sound unless `muted`. */
export function embedAddress(id: string, { muted, origin }: { muted: boolean; origin: string }): string {
  const query = new URLSearchParams({
    enablejsapi: "1",
    autoplay: "1",
    mute: muted ? "1" : "0",
    controls: "0",
    disablekb: "1",
    fs: "0",
    iv_load_policy: "3",
    playsinline: "1",
    rel: "0",
    origin,
  });
  return `${HOME}/embed/${id}?${query}`;
}
