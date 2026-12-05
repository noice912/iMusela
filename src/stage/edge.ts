// The light around the big screen, the only light the app draws: deeper on the
// beat and brighter as the music gets louder (glow.ts), in the big screen's own
// colours, so it is only around the app and is the colour of the clock, the
// date and the accents (--copper and --copper-2).

import type { BeatFrame } from "../lib/events";
import { BEAT_DEPTH, EDGE_STRENGTH, draw, due, hear, newGlow } from "./glow";

/** Must match the fade-out time in stage.css. */
const FADE_OUT_MS = 900;

type Side = keyof typeof EDGE_STRENGTH;
const SIDES: Side[] = ["top", "bottom", "left", "right"];

export interface EdgeLight {
  /** One moment of the music. */
  beat(frame: BeatFrame): void;
  /** Shown while a song plays and the light is switched on. */
  show(on: boolean): void;
  /** Calm: half as many drawings and no swell on the beat. */
  calm(on: boolean): void;
}

export interface EdgeOptions {
  /** Half as many drawings (as in calm), still swelling on the beat: for a
   * TV's browser, which has far less to draw with. */
  fewer?: boolean;
}

export function edgeLight(light: HTMLElement, options: EdgeOptions = {}): EdgeLight {
  light.style.setProperty("--reach", `${BEAT_DEPTH * 100}vmin`);
  const edges = SIDES.map((side) => {
    const element = document.createElement("div");
    element.className = `edge ${side}`;
    light.append(element);
    return { side, element };
  });
  const glow = newGlow();
  let frame = 0;
  let lastDrawn = -Infinity;
  let calm = false;
  let shown = false;
  let stopTimer: number | undefined;

  function tick(now: number): void {
    frame = requestAnimationFrame(tick);
    if (!due(lastDrawn, now, calm || (options.fewer ?? false))) return;
    lastDrawn = now;
    const { depth, brightness } = draw(glow, now, calm);
    const scale = (depth / BEAT_DEPTH).toFixed(4);
    for (const { side, element } of edges) {
      element.style.opacity = (brightness * EDGE_STRENGTH[side]).toFixed(4);
      element.style.transform = side === "top" || side === "bottom" ? `scaleY(${scale})` : `scaleX(${scale})`;
    }
  }

  return {
    beat(heard) {
      hear(glow, heard, performance.now());
    },
    show(on) {
      if (on === shown) return;
      shown = on;
      light.classList.toggle("on", on);
      window.clearTimeout(stopTimer);
      if (on) {
        if (!frame) frame = requestAnimationFrame(tick);
      } else {
        // Nothing is drawn once it has faded out.
        stopTimer = window.setTimeout(() => {
          cancelAnimationFrame(frame);
          frame = 0;
        }, FADE_OUT_MS);
      }
    },
    calm(on) {
      calm = on;
    },
  };
}
