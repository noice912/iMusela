// The big screen's own colour: the clock, the date and every accent take the
// colours of the music video as it plays: its frame every couple of seconds
// (the timeline, from YouTube's frames for its progress bar), else the
// nearest of the three frames YouTube keeps of it, else the cover's.

import type { Palette, VideoTimeline } from "../lib/events";

/** How many frames either side a frame without a colour may borrow from. */
const REACH = 2;

/** The colour of the timeline's frame at `at` seconds of `duration`, or the
 * nearest frame's near it (the earlier on a tie); null when none is near. */
export function timelineAt(timeline: VideoTimeline | null | undefined, at: number, duration: number): Palette | null {
  const colours = timeline?.colours ?? [];
  if (!timeline || colours.length === 0) return null;
  let index: number;
  if (timeline.every_ms > 0) index = Math.floor((at * 1000) / timeline.every_ms);
  else if (duration > 0) index = Math.floor((at / duration) * colours.length);
  else return null;
  index = Math.min(colours.length - 1, Math.max(0, index));
  for (let step = 0; step <= REACH; step++) {
    const found = colours[index - step] ?? colours[index + step];
    if (found) return found;
  }
  return null;
}

/** Which of the three frames is nearest the video's place, `at` seconds of `duration`. */
export function frameAt(at: number, duration: number): number {
  if (!(duration > 0)) return 0;
  const through = at / duration;
  if (through < 0.375) return 0;
  if (through < 0.625) return 1;
  return 2;
}

/** The colours to show: the nearest frame's, else the nearest frame that has
 * any, else the cover's. */
export function tintAt(
  colours: readonly (Palette | null)[] | undefined,
  at: number,
  duration: number,
  cover: Palette | null,
  timeline?: VideoTimeline | null,
): Palette | null {
  const now = timelineAt(timeline, at, duration);
  if (now) return now;
  if (!colours || colours.length === 0) return cover;
  const near = frameAt(at, duration);
  const order = Array.from(colours.keys()).sort((a, b) => Math.abs(a - near) - Math.abs(b - near) || a - b);
  for (const at of order) {
    const colour = colours[at];
    if (colour) return colour;
  }
  return cover;
}

/** The colours as the stylesheet's properties. */
export function tintCss(palette: Palette): Record<"--copper" | "--copper-2", string> {
  const css = ([r, g, b]: readonly number[]) => `rgb(${r} ${g} ${b})`;
  return { "--copper": css(palette.primary), "--copper-2": css(palette.secondary) };
}
