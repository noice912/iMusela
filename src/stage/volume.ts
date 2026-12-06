// The volume on the big screen's bar: how loud the app playing is in the
// Windows mixer (only that app, never the whole computer). Pure, but for the
// pacing of what is sent while the slider is dragged.

import type { AppVolume } from "../lib/events";

/** How far a notch of the wheel, or a press of an arrow key, moves it. */
export const VOLUME_STEP = 0.05;

/** At most one change sent this often while the slider is dragged. */
export const VOLUME_SEND_MS = 60;

/** How often it asks how loud the app is, for a change made in the mixer. */
export const VOLUME_ASK_MS = 2000;

const clamp = (level: number) => Math.min(1, Math.max(0, level));

/** The level after a turn of the wheel: up is louder, a step a notch, kept on
 *  the steps so that it can come back to exactly where it was. */
export function wheelVolume(level: number, deltaY: number): number {
  if (deltaY === 0 || !Number.isFinite(deltaY)) return clamp(level);
  const steps = Math.round(level / VOLUME_STEP) + (deltaY < 0 ? 1 : -1);
  return clamp(Math.round(steps * VOLUME_STEP * 100) / 100);
}

/** Which speaker the button shows. */
export function speakerGlyph(volume: AppVolume | null): "muted" | "low" | "high" {
  if (!volume || volume.muted || volume.level <= 0) return "muted";
  return volume.level < 0.5 ? "low" : "high";
}

/** What the slider says, for its tooltip and a screen reader. */
export function volumeText(volume: AppVolume, app: string | null): string {
  const of = app ? `${app}'s volume` : "Volume";
  return volume.muted ? `${of}: muted` : `${of}: ${Math.round(volume.level * 100)}%`;
}

/**
 * Sends the latest of quickly made changes: the first at once, then at most one
 * each `ms`, the last always. `send` gets the newest value only.
 */
export function paced<T>(send: (value: T) => void, ms: number, timers: Pick<typeof globalThis, "setTimeout" | "clearTimeout"> = globalThis) {
  let last = -Infinity;
  let waiting: { value: T } | null = null;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const flush = () => {
    timer = undefined;
    if (!waiting) return;
    const { value } = waiting;
    waiting = null;
    last = Date.now();
    send(value);
  };
  return (value: T) => {
    waiting = { value };
    const since = Date.now() - last;
    if (since >= ms && timer === undefined) flush();
    else if (timer === undefined) timer = timers.setTimeout(flush, Math.max(0, ms - since));
  };
}
