// Everything the pages hear from, and ask of, the app. The names and shapes
// here must match what the Rust side sends (src-tauri/src/feed.rs and lyrics.rs).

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
  /** Calm: on battery, in Energy Saver, or because the user chose it. */
  calm: boolean;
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

/** The light went into or out of its calmer mode. */
export function onCalm(handler: (calm: boolean) => void): Promise<UnlistenFn> {
  return listen<boolean>("light:calm", (event) => handler(event.payload));
}

/** The music as it plays, up to 60 times a second (30 in calm, and then without beats). Nothing arrives during silence. */
export function onBeat(handler: (frame: BeatFrame) => void): Promise<UnlistenFn> {
  return listen<BeatFrame>("light:beat", (event) => handler(event.payload));
}

/** One line of lyrics and when it is sung, in milliseconds from the start. */
export interface LyricLine {
  at_ms: number;
  text: string;
}

/** Where the song is at the moment this arrives, and whether it is moving. */
export interface LyricsClock {
  position_ms: number;
  playing: boolean;
}

export interface LyricsState extends LyricsClock {
  lines: LyricLine[];
}

/** The lyrics of the song and where it is right now; asked once when the lyrics window opens. */
export function lyricsState(): Promise<LyricsState> {
  return invoke<LyricsState>("lyrics_state");
}

/** The lyrics changed (another song, usually). An empty list means there are none. */
export function onLyricsLines(handler: (lines: LyricLine[]) => void): Promise<UnlistenFn> {
  return listen<LyricLine[]>("lyrics:lines", (event) => handler(event.payload));
}

/** The song started, stopped or jumped. Between these the page keeps time by itself. */
export function onLyricsClock(handler: (clock: LyricsClock) => void): Promise<UnlistenFn> {
  return listen<LyricsClock>("lyrics:clock", (event) => handler(event.payload));
}
