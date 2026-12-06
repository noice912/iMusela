// The light around the big screen, the only light the app draws: deeper on the
// beat and brighter as the music gets louder (glow.ts), in the big screen's own
// colours, so it is only around the app and is the colour of the clock, the
// date and the accents (--copper and --copper-2).

import type { BeatFrame } from "../lib/events";
import { BEAT_DEPTH, EDGE_STRENGTH, draw, due, hear, newGlow } from "./glow";
import { MOST_CALM_SPARKS, MOST_SPARKS, newSpark, raggedDepth, sparkGlow, sparksDue, stepSparks, type Spark } from "./sparks";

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
  /** A ragged edge with sparks drifting off it, rather than a smooth glow. */
  sparks(on: boolean): void;
}

/** How many points along each edge the ragged light is drawn through. */
const RAGGED_POINTS = 72;
/** How far in the ragged light reaches, against the smooth glow's depth. */
const RAGGED_REACH = 1.7;

/** A colour as the page gives it ("rgb(r, g, b)"), seen through `alpha`. */
function seeThrough(colour: string, alpha: number): string {
  const [r = 243, g = 146, b = 73] = (colour.match(/[\d.]+/g) ?? []).map(Number);
  return `rgb(${r} ${g} ${b} / ${Math.max(0, Math.min(1, alpha)).toFixed(3)})`;
}

/** The ragged edge and its sparks, drawn on two canvases over the screen: the
 *  edge on a soft one at half the size, the sparks on a sharp one. */
function sparkCanvases(light: HTMLElement) {
  const flame = document.createElement("canvas");
  flame.className = "flame";
  const lit = document.createElement("canvas");
  lit.className = "sparks";
  light.append(flame, lit);
  const flameContext = flame.getContext("2d")!;
  const sparkContext = lit.getContext("2d")!;
  let sparks: Spark[] = [];
  let owed = 0;
  let lastAt: number | null = null;
  let colours = { near: "rgb(255, 196, 107)", far: "rgb(243, 146, 73)", readAt: -Infinity };

  function fit(width: number, height: number) {
    const halfWidth = Math.max(1, Math.round(width / 2));
    const halfHeight = Math.max(1, Math.round(height / 2));
    if (flame.width !== halfWidth || flame.height !== halfHeight) {
      flame.width = halfWidth;
      flame.height = halfHeight;
    }
    if (lit.width !== width || lit.height !== height) {
      lit.width = width;
      lit.height = height;
    }
  }

  function drawEdge(width: number, height: number, deep: number, brightness: number, seconds: number) {
    const context = flameContext;
    context.setTransform(1, 0, 0, 1, 0, 0);
    context.clearRect(0, 0, flame.width, flame.height);
    context.setTransform(flame.width / width, 0, 0, flame.height / height, 0, 0);
    context.globalCompositeOperation = "lighter";
    const reach = deep * RAGGED_REACH;
    for (const side of ["top", "bottom", "left", "right"] as const) {
      const across = side === "top" || side === "bottom";
      const length = across ? width : height;
      // Out from the edge: where a point `in` pixels in from it is.
      const at = (along: number, inward: number): [number, number] => {
        const position = along * length;
        if (side === "top") return [position, inward];
        if (side === "bottom") return [position, height - inward];
        if (side === "left") return [inward, position];
        return [width - inward, position];
      };
      context.beginPath();
      context.moveTo(...at(0, 0));
      for (let point = 0; point <= RAGGED_POINTS; point++) {
        const along = point / RAGGED_POINTS;
        context.lineTo(...at(along, reach * raggedDepth(along, seconds, side)));
      }
      context.lineTo(...at(1, 0));
      context.closePath();
      const [fromX, fromY] = at(0.5, 0);
      const [toX, toY] = at(0.5, reach * 1.5);
      const fill = context.createLinearGradient(fromX, fromY, toX, toY);
      fill.addColorStop(0, colours.near);
      fill.addColorStop(0.22, colours.far);
      fill.addColorStop(0.5, seeThrough(colours.far, 0.45));
      fill.addColorStop(1, seeThrough(colours.far, 0));
      context.fillStyle = fill;
      context.globalAlpha = Math.max(0, Math.min(1, brightness * EDGE_STRENGTH[side] * 1.15));
      context.fill();
    }
    context.globalAlpha = 1;
  }

  function drawSparks(width: number, height: number, deep: number, brightness: number, beat: boolean, calm: boolean, now: number) {
    const ms = lastAt === null ? 0 : Math.min(100, now - lastAt);
    lastAt = now;
    sparks = stepSparks(sparks, ms, now);
    const due = sparksDue(owed, ms, brightness, beat, calm);
    owed = due.owed;
    const most = calm ? MOST_CALM_SPARKS : MOST_SPARKS;
    for (let made = 0; made < due.make && sparks.length < most; made++) {
      sparks.push(newSpark(Math.random, width, height, deep * RAGGED_REACH, now));
    }
    const context = sparkContext;
    context.clearRect(0, 0, lit.width, lit.height);
    context.globalCompositeOperation = "lighter";
    for (const spark of sparks) {
      const glow = sparkGlow(spark, now) * Math.min(1, 0.6 + brightness);
      if (glow <= 0.01) continue;
      const radius = spark.size * 5;
      const halo = context.createRadialGradient(spark.x, spark.y, 0, spark.x, spark.y, radius);
      halo.addColorStop(0, `rgb(255 246 230 / ${glow.toFixed(3)})`);
      halo.addColorStop(0.25, seeThrough(colours.near, glow * 0.95));
      halo.addColorStop(0.55, seeThrough(colours.far, glow * 0.35));
      halo.addColorStop(1, seeThrough(colours.far, 0));
      context.fillStyle = halo;
      context.fillRect(spark.x - radius, spark.y - radius, radius * 2, radius * 2);
    }
  }

  return {
    draw(depth: number, brightness: number, beat: boolean, calm: boolean, now: number) {
      // The clock's colours, which fade from one song's to the next: read
      // now and then, not every frame.
      if (now - colours.readAt > 300) {
        const style = getComputedStyle(light);
        colours = {
          near: style.getPropertyValue("--copper-2").trim() || colours.near,
          far: style.getPropertyValue("--copper").trim() || colours.far,
          readAt: now,
        };
      }
      const width = Math.max(1, light.clientWidth);
      const height = Math.max(1, light.clientHeight);
      fit(width, height);
      const deep = depth * Math.min(width, height);
      drawEdge(width, height, deep, brightness, now / 1000);
      drawSparks(width, height, deep, brightness, beat, calm, now);
    },
    clear() {
      sparks = [];
      owed = 0;
      lastAt = null;
      flameContext.setTransform(1, 0, 0, 1, 0, 0);
      flameContext.clearRect(0, 0, flame.width, flame.height);
      sparkContext.clearRect(0, 0, lit.width, lit.height);
    },
  };
}

export function edgeLight(light: HTMLElement): EdgeLight {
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
  let sparking = false;
  let canvases: ReturnType<typeof sparkCanvases> | null = null;
  // A beat heard since the last drawing: a burst of sparks.
  let beatSince = false;

  function tick(now: number): void {
    frame = requestAnimationFrame(tick);
    if (!due(lastDrawn, now, calm)) return;
    lastDrawn = now;
    const { depth, brightness } = draw(glow, now, calm);
    if (sparking && canvases) {
      canvases.draw(depth, brightness, beatSince, calm, now);
      beatSince = false;
      return;
    }
    const scale = (depth / BEAT_DEPTH).toFixed(4);
    for (const { side, element } of edges) {
      element.style.opacity = (brightness * EDGE_STRENGTH[side]).toFixed(4);
      element.style.transform = side === "top" || side === "bottom" ? `scaleY(${scale})` : `scaleX(${scale})`;
    }
  }

  return {
    beat(heard) {
      hear(glow, heard, performance.now());
      if (heard.onset) beatSince = true;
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
          canvases?.clear();
        }, FADE_OUT_MS);
      }
    },
    calm(on) {
      calm = on;
    },
    sparks(on) {
      if (on === sparking) return;
      sparking = on;
      if (on && !canvases) canvases = sparkCanvases(light);
      if (!on) canvases?.clear();
      light.classList.toggle("sparking", on);
    },
  };
}
