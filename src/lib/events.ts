// Everything the pages hear from, and ask of, the app. The names and shapes
// here must match what the Rust side sends (src-tauri/src/feed.rs).

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

/** Red, green and blue, each 0 to 255. */
export type Rgb = [number, number, number];

export interface Palette {
  primary: Rgb;
  secondary: Rgb;
}

/** One sixtieth of a second of music. */
export interface BeatFrame {
  /** Loudness against the recent loudest moment, 0 to 1. */
  level: number;
  /** True when a beat lands. */
  onset: boolean;
}

export interface LightState {
  palette: Palette;
  playing: boolean;
}

/** What the light should look like right now; asked once when a light opens. */
export function lightState(): Promise<LightState> {
  return invoke<LightState>("light_state");
}

/** The colours changed (a new song, usually). */
export function onPalette(handler: (palette: Palette) => void): Promise<UnlistenFn> {
  return listen<Palette>("light:palette", (event) => handler(event.payload));
}

/** The followed song started or stopped playing. */
export function onPlaying(handler: (playing: boolean) => void): Promise<UnlistenFn> {
  return listen<boolean>("light:playing", (event) => handler(event.payload));
}

/** The music as it plays, up to 60 times a second. Nothing arrives during silence. */
export function onBeat(handler: (frame: BeatFrame) => void): Promise<UnlistenFn> {
  return listen<BeatFrame>("light:beat", (event) => handler(event.payload));
}
