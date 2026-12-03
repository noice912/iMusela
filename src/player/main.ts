import {
  onPlayerAlbums,
  onPlayerClock,
  onPlayerSettings,
  onPlayerSong,
  onPlayerSources,
  playerCommand,
  playerSetting,
  playerShape,
  playerSource,
  playerState,
  type PlayerAlbum,
  type PlayerAlbums,
  type PlayerClock,
  type PlayerSettings,
  type PlayerShape,
  type PlayerSong,
  type PlayerSources,
  type PlayerSwitch,
} from "../lib/events";
import { layout, nearest } from "./flow";
import { clock, fraction, fromFraction, untilNextSecond } from "./time";

type Panel = "flow" | "settings" | "sources";

/** How long the mouse must be away before the player goes back to its handle. */
const REST_MS = 4000;

const find = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const root = find("player");
const title = find("title");
const artist = find("artist");
const cover = find<HTMLImageElement>("cover");
const sourceButton = find("source");
const seek = find("seek");
const line = find("line");
const done = find("done");
const elapsed = find("elapsed");
const lengthText = find("length");
const flow = find("flow");
const albumTitle = find("album-title");
const albumYear = find("album-year");
const sourcesPanel = find("sources-panel");

let shape: PlayerShape = "handle";
let panel: Panel = "flow";
let song: PlayerSong | null = null;
/** Where the song was at `at` (the page's own clock), and whether it is moving. */
let songClock = { position: 0, at: performance.now(), playing: false };
let albums: PlayerAlbums = { albums: [], current: null };
/** The covers in the flow, and which of them is in the middle. */
let covers: { album: PlayerAlbum; picture: HTMLImageElement }[] = [];
let middle = 0;

let restTimer: number | undefined;
let secondTimer: number | undefined;
let lineMoving: Animation | undefined;

function positionNow(): number {
  return songClock.playing
    ? songClock.position + (performance.now() - songClock.at)
    : songClock.position;
}

// ---- The three shapes ----

function setShape(next: PlayerShape, nextPanel: Panel = panel): void {
  panel = nextPanel;
  root.dataset.panel = panel;
  if (next === shape) return;
  shape = next;
  root.dataset.shape = shape;
  void playerShape(shape);
  // The seek line only runs while it can be seen.
  drawSeek();
}

function openPanel(wanted: Panel): void {
  if (shape === "card" && panel === wanted) setShape("bar");
  else setShape("card", wanted);
}

document.documentElement.addEventListener("mouseenter", () => {
  window.clearTimeout(restTimer);
  if (shape === "handle") setShape("bar");
});
document.documentElement.addEventListener("mouseleave", () => {
  window.clearTimeout(restTimer);
  restTimer = window.setTimeout(() => setShape("handle", "flow"), REST_MS);
});

for (const button of document.querySelectorAll<HTMLElement>("#bar [data-panel]")) {
  button.addEventListener("click", () => openPanel(button.dataset.panel as Panel));
}

// ---- The buttons ----

for (const button of document.querySelectorAll<HTMLElement>("[data-command]")) {
  button.addEventListener("click", () => {
    void playerCommand(button.dataset.command as "previous" | "toggle" | "next");
  });
}

for (const button of document.querySelectorAll<HTMLElement>("[data-setting]")) {
  button.addEventListener("click", () => {
    const on = button.getAttribute("aria-checked") !== "true";
    void playerSetting(button.dataset.setting as PlayerSwitch, on);
  });
}

// ---- The seek line ----

/** Draws the seek line where the song is, and lets it run by itself from there. */
function drawSeek(): void {
  window.clearTimeout(secondTimer);
  lineMoving?.cancel();
  lineMoving = undefined;

  const length = song?.length_ms ?? null;
  const position = positionNow();
  const part = fraction(position, length);
  // A song of unknown length has no seek line.
  seek.hidden = part === null;
  if (part === null || length === null || shape === "handle") return;

  lengthText.textContent = clock(length);
  done.style.transform = `scaleX(${part})`;
  if (songClock.playing && part < 1) {
    // One animation to the end of the song; nothing else moves the line.
    lineMoving = done.animate(
      [{ transform: `scaleX(${part})` }, { transform: "scaleX(1)" }],
      { duration: length - position, easing: "linear", fill: "forwards" },
    );
  }
  tellTime();
}

/** Writes the time, and comes back when it changes; only while it can be seen. */
function tellTime(): void {
  const length = song?.length_ms ?? null;
  if (length === null) return;
  const position = Math.min(positionNow(), length);
  elapsed.textContent = clock(position);
  if (songClock.playing && shape !== "handle" && position < length) {
    secondTimer = window.setTimeout(tellTime, untilNextSecond(position) + 4);
  }
}

line.addEventListener("click", (event) => {
  const box = line.getBoundingClientRect();
  const wanted = fromFraction((event.clientX - box.left) / box.width, song?.length_ms ?? null);
  if (wanted === null) return;
  void playerCommand("seek", wanted);
  // Show it at once; the player's own report follows and corrects it.
  songClock = { ...songClock, position: wanted, at: performance.now() };
  drawSeek();
});

// ---- The song ----

function setSong(next: PlayerSong | null): void {
  song = next;
  // Titles come from other programs: they are only ever set as plain text.
  title.textContent = next?.title || (next ? "Unknown song" : "Nothing playing");
  artist.textContent = next?.artist ?? "";
  if (next?.cover) cover.src = next.cover;
  else cover.removeAttribute("src");
  buildFlow();
  drawSeek();
}

function setClock(next: PlayerClock): void {
  songClock = { position: next.position_ms, at: performance.now(), playing: next.playing };
  root.classList.toggle("playing", next.playing);
  drawSeek();
}

// ---- The cover flow ----

function setAlbums(next: PlayerAlbums): void {
  albums = next;
  buildFlow();
}

function buildFlow(): void {
  // With no albums known (none in the catalogue, or no internet) the song's
  // own cover stands alone.
  const shown: PlayerAlbum[] =
    albums.albums.length > 0
      ? albums.albums
      : song?.cover
        ? [{ title: song.album, year: null, cover: song.cover }]
        : [];
  flow.replaceChildren();
  covers = shown.map((album, index) => {
    const picture = document.createElement("img");
    picture.src = album.cover;
    picture.alt = "";
    picture.draggable = false;
    picture.addEventListener("click", () => bringToMiddle(index));
    flow.append(picture);
    return { album, picture };
  });
  // Without knowing which album the song is from, the newest is in the middle.
  bringToMiddle(albums.albums.length > 0 ? (albums.current ?? shown.length - 1) : 0);
}

function bringToMiddle(index: number): void {
  middle = nearest(covers.length, index);
  const places = layout(covers.length, middle);
  for (const [at, { picture }] of covers.entries()) {
    const place = places[at];
    picture.style.transform = `translateX(${place.x}vw) rotateY(${place.turn}deg) scale(${place.scale})`;
    picture.style.zIndex = String(place.depth);
    picture.classList.toggle("away", place.hidden);
  }
  const album = covers[middle]?.album;
  albumTitle.textContent = album?.title ?? "";
  albumYear.textContent = album?.year ? String(album.year) : "";
}

flow.addEventListener(
  "wheel",
  (event) => {
    if (event.deltaY !== 0 || event.deltaX !== 0) {
      bringToMiddle(middle + Math.sign(event.deltaY || event.deltaX));
    }
  },
  { passive: true },
);

// ---- Switches and sources ----

function setSettings(next: PlayerSettings): void {
  root.classList.toggle("painted", !next.glass);
  for (const button of document.querySelectorAll<HTMLElement>("[data-setting]")) {
    button.setAttribute("aria-checked", String(next[button.dataset.setting as PlayerSwitch]));
  }
}

function setSources(next: PlayerSources): void {
  sourceButton.textContent = next.following || "Listen to";
  const entry = (name: string, chosen: boolean, id: string | null) => {
    const button = document.createElement("button");
    button.type = "button";
    button.setAttribute("role", "menuitemradio");
    button.setAttribute("aria-checked", String(chosen));
    const text = document.createElement("span");
    text.textContent = name;
    button.append(text);
    button.addEventListener("click", () => void playerSource(id));
    return button;
  };
  sourcesPanel.replaceChildren(
    entry("Automatic", next.automatic, null),
    ...next.sources.map((source) => entry(source.name, source.chosen, source.id)),
  );
}

async function start(): Promise<void> {
  // Listen first, then ask, so nothing that happens in between is missed.
  await Promise.all([
    onPlayerSong(setSong),
    onPlayerClock(setClock),
    onPlayerAlbums(setAlbums),
    onPlayerSettings(setSettings),
    onPlayerSources(setSources),
  ]);
  const state = await playerState();
  shape = state.shape;
  root.dataset.shape = shape;
  albums = state.albums;
  setSettings(state.settings);
  setSources(state.sources);
  setSong(state.song);
  setClock(state.clock);
}

void start();
