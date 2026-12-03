// The big screen's own colour: the clock, the date and every accent take the
// colours of the music video as it plays (from the frames YouTube keeps of it
// at a quarter, half and three quarters through), or the cover's without one.

import type { Palette } from "../lib/events";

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
): Palette | null {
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
