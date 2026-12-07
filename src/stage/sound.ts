// The Sound sheet's maths: the curve the equaliser and effects make, where
// it is drawn, and where a dragged band may go. The same rules as the app's
// (core/src/sound/mod.rs), so the curve moves at once under the finger and
// the app agrees with it when the change arrives.

import type { EqMode, RouteStatus, Sound, SoundBand, SoundChange, SoundFilter, SoundView } from "../lib/events";

export const MIN_HZ = 20;
export const MAX_HZ = 20000;
export const MAX_DB = 24;
const TEN_BAND_Q = 1;
const THIRD_OCTAVE_Q = 4.32;
/** A band this close to 0 dB gets no filter. */
const FLAT_DB = 0.01;

/** The 31 ISO third-octave centres. */
export const THIRD_OCTAVE = [
  20, 25, 31.5, 40, 50, 63, 80, 100, 125, 160, 200, 250, 315, 400, 500, 630, 800, 1000, 1250, 1600, 2000, 2500, 3150,
  4000, 5000, 6300, 8000, 10000, 12500, 16000, 20000,
];

/** One filter's coefficients (Robert Bristow-Johnson's cookbook). */
function coefficients(filter: SoundFilter, rate: number): [number, number, number, number, number, number] {
  const a = 10 ** (filter.db / 40);
  const w = (2 * Math.PI * filter.hz) / rate;
  const cos = Math.cos(w);
  const alpha = Math.sin(w) / (2 * filter.q);
  const root = 2 * Math.sqrt(a) * alpha;
  switch (filter.kind) {
    case "peaking":
      return [1 + alpha * a, -2 * cos, 1 - alpha * a, 1 + alpha / a, -2 * cos, 1 - alpha / a];
    case "low-shelf":
      return [
        a * (a + 1 - (a - 1) * cos + root),
        2 * a * (a - 1 - (a + 1) * cos),
        a * (a + 1 - (a - 1) * cos - root),
        a + 1 + (a - 1) * cos + root,
        -2 * (a - 1 + (a + 1) * cos),
        a + 1 + (a - 1) * cos - root,
      ];
    default:
      // A high shelf.
      return [
        a * (a + 1 + (a - 1) * cos + root),
        -2 * a * (a - 1 + (a + 1) * cos),
        a * (a + 1 + (a - 1) * cos - root),
        a + 1 - (a - 1) * cos + root,
        2 * (a - 1 - (a + 1) * cos),
        a + 1 - (a - 1) * cos - root,
      ];
  }
}

/** How loud |b0 + b1 z⁻¹ + b2 z⁻²| is at angle `w`, squared. */
function power(b0: number, b1: number, b2: number, w: number): number {
  const real = b0 + b1 * Math.cos(w) + b2 * Math.cos(2 * w);
  const imaginary = b1 * Math.sin(w) + b2 * Math.sin(2 * w);
  return real * real + imaginary * imaginary;
}

/** The change in loudness at `hz`, in dB, that `filters` and `preamp` make together. */
export function response(filters: SoundFilter[], preamp: number, hz: number, rate = 48000): number {
  const w = (2 * Math.PI * hz) / rate;
  let db = preamp;
  for (const filter of filters) {
    const [b0, b1, b2, a0, a1, a2] = coefficients(filter, rate);
    db += 10 * Math.log10(power(b0, b1, b2, w) / power(a0, a1, a2, w));
  }
  return db;
}

const DECADES = Math.log10(MAX_HZ / MIN_HZ);

/** Where `hz` is across `width`: 20 Hz at the left, 20 kHz at the right. */
export function xOf(hz: number, width: number): number {
  return (Math.log10(hz / MIN_HZ) / DECADES) * width;
}

/** The frequency at `x` across `width`. */
export function hzOf(x: number, width: number): number {
  return MIN_HZ * 10 ** ((x / width) * DECADES);
}

/** How far down `height` a gain of `db` is: +24 at the top, -24 at the bottom. */
export function yOf(db: number, height: number): number {
  return ((MAX_DB - db) / (2 * MAX_DB)) * height;
}

/** The gain at `y` down `height`. */
export function dbOf(y: number, height: number): number {
  return MAX_DB - (y / height) * 2 * MAX_DB;
}

/** "32", "31.5", "1k", "1.25k", "16k". */
export function hzLabel(hz: number): string {
  if (hz < 1000) return String(Math.round(hz * 10) / 10);
  return `${Math.round(hz / 10) / 100}k`;
}

/** A band's centre, said: "32 Hz", "1.5 kHz". */
export function bandHz(hz: number): string {
  return hz < 1000 ? `${hzLabel(hz)} Hz` : `${hzLabel(hz).slice(0, -1)} kHz`;
}

/** Band `index` dragged to (`x`, `y`) on a curve of `size`: in whole hertz,
 * a hertz short of its neighbours, a tenth of a decibel, within ±24 dB. */
export function dragBand(
  bands: SoundBand[],
  index: number,
  x: number,
  y: number,
  size: { width: number; height: number },
): SoundBand[] {
  const low = Math.max(MIN_HZ, index === 0 ? MIN_HZ : Math.ceil(bands[index - 1].hz + 1));
  const high = Math.min(MAX_HZ, index === bands.length - 1 ? MAX_HZ : Math.floor(bands[index + 1].hz - 1));
  const wanted = Math.round(hzOf(x, size.width));
  const hz = low > high ? bands[index].hz : Math.min(high, Math.max(low, wanted));
  const db = Math.round(Math.min(MAX_DB, Math.max(-MAX_DB, dbOf(y, size.height))) * 10) / 10;
  return bands.map((band, at) => (at === index ? { hz, db } : band));
}

/** The equaliser's bands as filters, as the app makes them. */
export function eqFilters(mode: EqMode, bands: SoundBand[], thirdOctave: number[]): SoundFilter[] {
  const gains =
    mode === "ten"
      ? bands.map((band) => ({ hz: band.hz, db: band.db, q: TEN_BAND_Q }))
      : THIRD_OCTAVE.map((hz, at) => ({ hz, db: thirdOctave[at] ?? 0, q: THIRD_OCTAVE_Q }));
  return gains
    .filter((gain) => Math.abs(gain.db) >= FLAT_DB)
    .map((gain) => ({ kind: "peaking" as const, hz: gain.hz, db: Math.min(MAX_DB, Math.max(-MAX_DB, gain.db)), q: gain.q }));
}

/** One output on Also play on's list. */
export interface AlsoRow {
  id: string;
  name: string;
  ticked: boolean;
  delay_ms: number;
  volume: number;
  /** How it is doing, in words; nothing while unticked or switched off. */
  said: string;
}

const STATE_WORDS: Record<RouteStatus["state"], string> = {
  playing: "Playing",
  starting: "Starting...",
  "trying-again": "Trying again...",
  "not-connected": "Not connected",
  "cant-play": "",
};

function words(status: RouteStatus | undefined): string {
  if (!status) return "";
  if (status.state === "cant-play" && status.reason) return status.reason[0].toUpperCase() + status.reason.slice(1);
  return STATE_WORDS[status.state];
}

/** Also play on's list: every output it can copy to, then the ticked ones
 * that are away or can't have it now, under the name they had. */
export function alsoRows(view: { sound: Pick<Sound, "also_on" | "also_outputs">; also: SoundView["also"] }): AlsoRow[] {
  const { sound, also } = view;
  const same = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();
  const keptFor = (id: string) => sound.also_outputs.find((kept) => same(kept.id, id));
  const statusFor = (id: string) => also.statuses.find((status) => same(status.id, id));
  const row = (id: string, name: string): AlsoRow => {
    const kept = keptFor(id);
    const ticked = kept?.ticked ?? false;
    return {
      id,
      name,
      ticked,
      delay_ms: kept?.delay_ms ?? 0,
      volume: kept?.volume ?? 100,
      said: sound.also_on && ticked ? words(statusFor(id)) : "",
    };
  };
  const offered = also.choices.map((output) => row(output.id, output.name));
  const away = sound.also_outputs
    .filter((kept) => kept.ticked && !also.choices.some((output) => same(output.id, kept.id)))
    .map((kept) => row(kept.id, kept.name || statusFor(kept.id)?.name || "An output from before"));
  return [...offered, ...away];
}

/** Whether `b` makes the waiting change `a` pointless: the same slider or
 * switch, on the same band, effect, preset or output. */
export function sameChange(a: SoundChange, b: SoundChange): boolean {
  const key = (change: SoundChange) => {
    if (change.kind === "also-output") return `${change.id}|${Object.keys(change).sort().join()}`;
    return "index" in change ? String(change.index) : "name" in change ? change.name : "";
  };
  return a.kind === b.kind && key(a) === key(b);
}
