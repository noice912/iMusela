import { lightState, onBeat, onPalette, onPlaying, type Palette, type Rgb } from "../lib/events";
import { BEAT_DEPTH, EDGE_STRENGTH, draw, hear, newGlow } from "./glow";

/** Must match the fade-out time in light.css. */
const FADE_OUT_MS = 900;
/** Displays faster than 60 Hz still get about 60 drawings a second. */
const MIN_FRAME_MS = 13;

type Side = keyof typeof EDGE_STRENGTH;
const SIDES: Side[] = ["top", "bottom", "left", "right"];

const light = document.getElementById("light")!;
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
let stopTimer: number | undefined;

function css(colour: Rgb): string {
  return `rgb(${colour[0]} ${colour[1]} ${colour[2]})`;
}

/** `glide` moves from the old colours to the new ones; without it they change at once. */
function setPalette(palette: Palette, glide: boolean): void {
  light.classList.toggle("still", !glide);
  light.style.setProperty("--primary", css(palette.primary));
  light.style.setProperty("--secondary", css(palette.secondary));
  if (!glide) {
    void light.offsetWidth; // apply the colours before transitions come back on
    light.classList.remove("still");
  }
}

function tick(now: number): void {
  frame = requestAnimationFrame(tick);
  if (now - lastDrawn < MIN_FRAME_MS) return;
  lastDrawn = now;

  const { depth, brightness } = draw(glow, now);
  const scale = (depth / BEAT_DEPTH).toFixed(4);
  for (const { side, element } of edges) {
    element.style.opacity = (brightness * EDGE_STRENGTH[side]).toFixed(4);
    element.style.transform =
      side === "top" || side === "bottom" ? `scaleY(${scale})` : `scaleX(${scale})`;
  }
}

/** Fades the light in or out. Nothing is drawn once it has faded out. */
function setPlaying(playing: boolean): void {
  light.classList.toggle("on", playing);
  window.clearTimeout(stopTimer);
  if (playing) {
    if (!frame) frame = requestAnimationFrame(tick);
  } else {
    stopTimer = window.setTimeout(() => {
      cancelAnimationFrame(frame);
      frame = 0;
    }, FADE_OUT_MS);
  }
}

async function start(): Promise<void> {
  // Listen first, then ask, so nothing that happens in between is missed.
  await Promise.all([
    onPalette((palette) => setPalette(palette, true)),
    onPlaying(setPlaying),
    onBeat((heard) => hear(glow, heard, performance.now())),
  ]);
  const state = await lightState();
  setPalette(state.palette, false);
  setPlaying(state.playing);
}

void start();
