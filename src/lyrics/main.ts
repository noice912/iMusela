import { Arranger } from "../lib/arrange";
import {
  lightState,
  lyricsArranged,
  lyricsState,
  onLyricsArrange,
  onLyricsClock,
  onLyricsLines,
  onLyricsLook,
  onPalette,
  type LyricsClock,
  type LyricsLook,
  type Palette,
} from "../lib/events";
import { withEmojis } from "../lib/emoji";
import { entranceFor, wordKeyframes } from "../lib/entrance";
import { songSeed } from "../stage/look";
import { emojiMark } from "../lib/outline";
import { lineAt, positionAt, showing, untilNext, type Line, type SongClock } from "./lines";

/** How long a line takes to rise into place. */
const RISE_MS = 420;
const RISE = "cubic-bezier(0.2, 0.8, 0.2, 1)";

const stack = document.getElementById("lyrics")!;
/** With animations off in Windows, the lines change without rising. */
const stillPlease = matchMedia("(prefers-reduced-motion: reduce)");
/** The lines on screen, by their place in the song. */
const onScreen = new Map<number, HTMLElement>();

let lines: Line[] = [];
let clock: SongClock = { position: 0, at: performance.now(), playing: false };
/** The line on screen as "being sung"; -2 means nothing has been drawn yet. */
let current = -2;
let timer: number | undefined;
/** Safe mode is on: grown-up words get no emoji. */
let safe = true;
/** A number for the song, for the ways in made for its lines. */
let seed = 0;

/** A line's words, each with its emoji beside it when it has one. */
function fill(element: HTMLElement, text: string): void {
  // Lyrics come from the internet: they are only ever set as plain text.
  for (const piece of withEmojis(text, safe)) {
    element.append(piece.text);
    if (piece.emoji) element.append(emojiMark(piece.emoji));
  }
}

/** Puts line `index` on screen. `rise` moves the lines up smoothly; without it they are simply there. */
function show(index: number, rise: boolean): void {
  const before = new Map<HTMLElement, number>();
  if (rise) for (const element of onScreen.values()) before.set(element, element.getBoundingClientRect().top);

  const wanted = showing(lines, index);
  for (const [at, element] of onScreen) {
    if (!wanted.some((line) => line.index === at)) {
      element.remove();
      onScreen.delete(at);
    }
  }
  // Oldest first, so the line being sung ends up at the bottom.
  for (const line of [...wanted].reverse()) {
    let element = onScreen.get(line.index);
    if (!element) {
      element = document.createElement("div");
      fill(element, line.text);
      onScreen.set(line.index, element);
    }
    element.className = `line age-${line.age}`;
    stack.append(element);
  }
  if (!rise || stillPlease.matches) return;

  for (const [at, element] of onScreen) {
    const was = before.get(element);
    // Every other line comes in a way made for it alone (lib/entrance.ts).
    if (was === undefined && at % 2 === 1) {
      const way = entranceFor(seed, at);
      element.animate(wordKeyframes(way, 0), { duration: way.time, easing: way.ease });
      continue;
    }
    const now = element.getBoundingClientRect().top;
    const from =
      was === undefined
        ? { transform: "translateY(60%)", opacity: 0 }
        : { transform: `translateY(${was - now}px)` };
    element.animate([from, { transform: "none" }], { duration: RISE_MS, easing: RISE });
  }
}

/** Brings the screen in line with where the song is, and wakes again when the next line is due. */
function update(): void {
  window.clearTimeout(timer);
  const position = positionAt(clock, performance.now());
  const index = lineAt(lines, position);
  if (index !== current) {
    // One line on from the last is singing along; anything else is a jump.
    show(index, index === current + 1);
    current = index;
  }
  if (!clock.playing) return;
  const wait = untilNext(lines, position);
  if (wait !== null) timer = window.setTimeout(update, Math.max(0, wait));
}

/** Draws the lines on screen afresh, as they are now. */
function redraw(): void {
  for (const element of onScreen.values()) element.remove();
  onScreen.clear();
  current = -2;
  update();
}

function setLines(next: Line[]): void {
  // The same song's lines come again when safe mode is switched, masked or
  // not: the ones on screen are drawn again too.
  lines = next;
  seed = songSeed(next.map((line) => line.text).join(" / "), String(next.length));
  redraw();
}

function setClock(next: LyricsClock): void {
  clock = { position: next.position_ms, at: performance.now(), playing: next.playing };
  stack.classList.toggle("paused", !next.playing);
  update();
}

/** The album's colour, for the bar beside the line and the lines before. */
function setPalette(palette: Palette): void {
  const [r, g, b] = palette.primary;
  document.documentElement.style.setProperty("--accent", `rgb(${r} ${g} ${b})`);
}

/** The size, side and number of lines chosen in the settings. */
function setLook(look: LyricsLook): void {
  document.documentElement.style.setProperty("--scale", String(look.scale));
  document.documentElement.dataset.side = look.side;
  document.documentElement.dataset.lines = String(look.lines);
  document.documentElement.toggleAttribute("data-hide-paused", look.hide_paused);
  if (look.safe !== safe) {
    safe = look.safe;
    redraw();
  }
}

/** The lines can be moved anywhere on the screen and made bigger or smaller;
 *  the tray's "Arrange the lyrics" shows their frame. */
const arranger = new Arranger({
  parts: [{ name: "lyrics", label: "Lyrics", element: stack }],
  storage: localStorage,
  key: "lyrics.arrange",
  // The lines start along the bottom.
  barAt: "top",
  onEnd: () => void lyricsArranged(),
});

async function start(): Promise<void> {
  // Listen first, then ask, so nothing that happens in between is missed.
  await Promise.all([
    onLyricsLines(setLines),
    onLyricsClock(setClock),
    onPalette(setPalette),
    onLyricsLook(setLook),
    onLyricsArrange(() => arranger.start()),
  ]);
  const state = await lyricsState();
  setLook(state.look);
  lines = state.lines;
  seed = songSeed(lines.map((line) => line.text).join(" / "), String(lines.length));
  setClock(state);
  setPalette((await lightState()).palette);
}

void start();
