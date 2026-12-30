import { mainKey, nameKeys, otherKey } from "../lib/system";
import {
  lightState,
  onPalette,
  onPlayerAlbums,
  onPlayerClock,
  onPlayerDj,
  onPlayerHistory,
  onPlayerSettings,
  onHover,
  onPlayerSong,
  onPlayerSources,
  playerCommand,
  playerDj,
  playerDjButton,
  playerHistory,
  playerOpen,
  playerForget,
  playerResume,
  playerSearch,
  playerSetting,
  playerShape,
  playerSource,
  playerState,
  playerTyping,
  stageSleepOff,
  type OpenAnswer,
  type Palette,
  type PlayedSong,
  type PlayerAlbum,
  type PlayerAlbums,
  type PlayerClock,
  type PlayerSettings,
  type PlayerShape,
  type PlayerSong,
  type PlayerSources,
  type PlayerSwitch,
} from "../lib/events";
import { agoText } from "../lib/ago";
import { nothingFound } from "../lib/found";
import { songName } from "../lib/name";
import { matchPlayed } from "../stage/find";
import { sleepText } from "../stage/sleep";
import { layout, nearest } from "./flow";
import { Arranger } from "../lib/arrange";
import { loadPlayOn, onPlayOnChanged, PLAY_ON, savePlayOn, searchHint } from "../lib/playon";
import { clock, fraction, fromFraction, lengthOrLeft, seekDigit, seekKey, seekTip, seekWheel, SHOW_LEFT_KEY, untilNextSecond, WHEEL_NOTCH } from "./time";

type Panel = "flow" | "settings" | "sources" | "search";

/** How long the mouse must be away before the player goes back to its handle. */
const REST_MS = 4000;

const find = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const all = (selector: string) => Array.from(document.querySelectorAll<HTMLElement>(selector));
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
const searchField = find<HTMLInputElement>("search-field");
const searchHeading = find("search-heading");
const searchList = find("search-list");
const searchSaid = find("search-said");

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

function positionNow(): number {
  return songClock.playing
    ? songClock.position + (performance.now() - songClock.at)
    : songClock.position;
}

// ---- The three shapes ----

function setShape(next: PlayerShape, nextPanel: Panel = panel): void {
  const searched = searching();
  panel = nextPanel;
  root.dataset.panel = panel;
  // Each panel button says whether its panel is the one open.
  for (const button of all("#bar [data-panel]")) {
    button.setAttribute("aria-expanded", String(next === "card" && button.dataset.panel === panel));
  }
  if (next !== shape) {
    shape = next;
    root.dataset.shape = shape;
    void playerShape(shape);
    // The seek line only runs while it can be seen.
    drawSeek();
  }
  if (searching() !== searched) setSearching(!searched);
}

/** True while the search panel is open: the one time the player takes the keyboard. */
function searching(): boolean {
  return shape === "card" && panel === "search";
}

function openPanel(wanted: Panel): void {
  if (shape === "card" && panel === wanted) setShape("bar");
  else setShape("card", wanted);
}

function mouseCame(): void {
  window.clearTimeout(restTimer);
  if (shape === "handle") setShape("bar");
}
function mouseLeft(): void {
  window.clearTimeout(restTimer);
  // Someone typing a search is not done because the mouse moved away; the
  // search closes when they click somewhere else instead. Nor is someone
  // arranging the player.
  if (searching() || arranger.arranging) return;
  restTimer = window.setTimeout(() => setShape("handle", "flow"), REST_MS);
}
document.documentElement.addEventListener("mouseenter", mouseCame);
document.documentElement.addEventListener("mouseleave", mouseLeft);
window.addEventListener("blur", () => {
  if (searching()) setShape("handle", "flow");
});

for (const button of all("#bar [data-panel]")) {
  button.addEventListener("click", () => openPanel(button.dataset.panel as Panel));
}

// ---- The buttons ----

for (const button of all("[data-command]")) {
  button.addEventListener("click", () => {
    void playerCommand(button.dataset.command as "previous" | "toggle" | "next");
  });
}

// Keys, while the player has the focus and nothing is being typed, as on the
// big screen: Space plays or pauses, N and P go to the next or previous song,
// "/" or Ctrl+F opens the search, "," the settings, and Escape closes the
// panel open. (See
// docs/keyboard.md.)
const COMMAND_KEYS: Record<string, string> = { " ": "toggle", n: "next", p: "previous" };
/** Keys that flip a switch of the settings, as on the big screen: L the
 *  lyrics on the desktop, G the light. */
const SETTING_KEYS: Record<string, string> = { l: "lyrics", g: "light" };
addEventListener("keydown", (event) => {
  const ctrlF = event.key.toLowerCase() === "f" && mainKey(event) && !event.altKey && !otherKey(event);
  // While arranging, the keys move the parts instead (lib/arrange.ts).
  if (event.defaultPrevented || arranger.arranging) return;
  if (copySongKey(event)) return;
  if (!ctrlF && (event.target instanceof HTMLInputElement || event.target instanceof HTMLSelectElement || event.ctrlKey || event.altKey || event.metaKey)) return;
  if (event.key === "Escape" && shape === "card") {
    // Closes the panel open, and rings its button again for the keyboard.
    event.preventDefault();
    const opener = document.querySelector<HTMLButtonElement>(`#bar [data-panel="${panel}"]`);
    setShape("bar");
    opener?.focus();
    return;
  }
  if (event.key === "/" || ctrlF) {
    event.preventDefault();
    if (!searching()) openPanel("search");
    else searchField.focus();
    return;
  }
  if (event.key === ",") {
    // The settings, with the first switch ringed for the keyboard; again closes them.
    event.preventDefault();
    openPanel("settings");
    if (shape === "card") document.querySelector<HTMLButtonElement>("[data-setting]")?.focus();
    return;
  }
  // A opens the artist's albums; again closes them.
  if (event.key.toLowerCase() === "a") {
    event.preventDefault();
    openPanel("flow");
    return;
  }
  // With the albums open, ← → turn them, as the wheel does; Home and End go
  // to the first and the last.
  if (shape === "card" && panel === "flow" && ["ArrowLeft", "ArrowRight", "Home", "End"].includes(event.key)) {
    event.preventDefault();
    const to = { ArrowLeft: middle - 1, ArrowRight: middle + 1, Home: 0, End: covers.length - 1 }[event.key]!;
    bringToMiddle(to);
    return;
  }
  // 0 to 9 go to that tenth of the song: 5 is halfway.
  const tenth = seekDigit(event.key, song?.length_ms ?? null);
  if (tenth !== null) {
    event.preventDefault();
    seekTo(tenth);
    return;
  }
  // A focused button presses itself on Space: not twice.
  if (event.key === " " && event.target instanceof HTMLButtonElement) return;
  const key = event.key.toLowerCase();
  if (key === "t") {
    // The song's length, or the time left, as on the big screen.
    event.preventDefault();
    lengthText.click();
    return;
  }
  if (Object.prototype.hasOwnProperty.call(SETTING_KEYS, key)) {
    event.preventDefault();
    document.querySelector<HTMLButtonElement>(`[data-setting="${SETTING_KEYS[key]}"]`)?.click();
    return;
  }
  if (!Object.prototype.hasOwnProperty.call(COMMAND_KEYS, key)) return;
  event.preventDefault();
  document.querySelector<HTMLButtonElement>(`[data-command="${COMMAND_KEYS[key]}"]`)?.click();
});

/** Ctrl+C with nothing selected and nothing being typed copies the song's
 *  name ("Title - Artist"); the artist's line says "Copied" for a moment. */
let copiedTimer = 0;
function copySongKey(event: KeyboardEvent): boolean {
  if (event.key.toLowerCase() !== "c" || !mainKey(event) || event.altKey || otherKey(event) || event.shiftKey) return false;
  if (event.target instanceof HTMLInputElement || (getSelection()?.toString() ?? "") !== "") return false;
  const name = songName(song);
  if (!name) return false;
  event.preventDefault();
  void navigator.clipboard.writeText(name).then(() => {
    window.clearTimeout(copiedTimer);
    artist.textContent = "Copied";
    copiedTimer = window.setTimeout(() => {
      artist.textContent = song?.dj ? "Talking" : (song?.artist ?? "");
    }, 1200);
  });
  return true;
}

// Spotify's DJ's own button, shown while the DJ is on: pressing it presses Spotify's.
const djButton = find("dj-button");
function setDj(on: boolean): void {
  djButton.hidden = !on;
}
djButton.addEventListener("click", () => {
  void playerDjButton().then((answer) => {
    djButton.title = answer.opened ? "DJ X" : answer.said;
  });
});

for (const button of all("[data-setting]")) {
  button.addEventListener("click", () => {
    const on = button.getAttribute("aria-checked") !== "true";
    void playerSetting(button.dataset.setting as PlayerSwitch, on);
  });
}

// ---- The seek line ----

/** Draws the seek line and the time where the song is, and keeps them there. */
function drawSeek(): void {
  window.clearTimeout(secondTimer);
  const length = song?.length_ms ?? null;
  // A song of unknown length has no seek line.
  seek.hidden = fraction(positionNow(), length) === null;
  if (length === null || seek.hidden || shape === "handle") return;
  tellTime();
}

/** Whether the time left is shown in place of the length (shared with the big screen). */
function showLeft(): boolean {
  return localStorage.getItem(SHOW_LEFT_KEY) === "1";
}
lengthText.addEventListener("click", () => {
  localStorage.setItem(SHOW_LEFT_KEY, showLeft() ? "0" : "1");
  tellTime();
});

/**
 * Writes the time and moves the line, then comes back when the time changes:
 * once a second, and only while playing and in sight. A line that glides
 * instead has the whole window drawn sixty times a second (measured in
 * docs/measurements.md), for a movement of a pixel or less a second.
 */
function tellTime(): void {
  const length = song?.length_ms ?? null;
  if (length === null) return;
  const position = Math.min(positionNow(), length);
  elapsed.textContent = clock(position);
  lengthText.textContent = lengthOrLeft(position, length, showLeft());
  done.style.transform = `scaleX(${fraction(position, length) ?? 0})`;
  // For a screen reader, the line is a slider in seconds.
  line.setAttribute("aria-valuemax", String(Math.round(length / 1000)));
  line.setAttribute("aria-valuenow", String(Math.round(position / 1000)));
  line.setAttribute("aria-valuetext", `${clock(position)} of ${clock(length)}`);
  if (songClock.playing && shape !== "handle" && position < length) {
    secondTimer = window.setTimeout(tellTime, untilNextSecond(position) + 4);
  }
}

// The time under the pointer, as the line's tooltip.
line.addEventListener("pointermove", (event) => {
  const box = line.getBoundingClientRect();
  line.title = seekTip((event.clientX - box.left) / box.width, song?.length_ms ?? null);
});

/** Asks the player to go to `wanted`, and shows it there at once; the
 *  player's own report follows and corrects it. */
function seekTo(wanted: number): void {
  void playerCommand("seek", wanted);
  songClock = { ...songClock, position: wanted, at: performance.now() };
  drawSeek();
}

line.addEventListener("click", (event) => {
  const box = line.getBoundingClientRect();
  const wanted = fromFraction((event.clientX - box.left) / box.width, song?.length_ms ?? null);
  if (wanted !== null) seekTo(wanted);
});

// The mouse wheel over the line: five seconds a notch, up on and down back.
let wheelTurned = 0;
line.addEventListener(
  "wheel",
  (event) => {
    event.preventDefault();
    const length = song?.length_ms ?? null;
    // Turned while the length is unknown, it is not saved up for later.
    if (!length) {
      wheelTurned = 0;
      return;
    }
    // A wheel that counts in lines turns about three to a notch.
    wheelTurned += event.deltaMode === WheelEvent.DOM_DELTA_LINE ? (event.deltaY * WHEEL_NOTCH) / 3 : event.deltaY;
    const wanted = seekWheel(wheelTurned, Math.min(positionNow(), length), length);
    if (wanted === null) return;
    wheelTurned %= WHEEL_NOTCH;
    seekTo(wanted);
  },
  { passive: false },
);

line.addEventListener("keydown", (event) => {
  const length = song?.length_ms ?? null;
  const wanted = seekKey(event.key, Math.min(positionNow(), length ?? 0), length);
  if (wanted === null) return;
  event.preventDefault();
  seekTo(wanted);
});

// ---- The song ----

// A screen reader says the song when it changes, not at every report of it.
const nowSaid = find("now-said");
function sayNow(next: PlayerSong | null): void {
  const name = songName(next);
  const said = name ? `Now playing: ${name}` : "";
  if (nowSaid.textContent !== said) nowSaid.textContent = said;
}

function setSong(next: PlayerSong | null): void {
  sayNow(next);
  song = next;
  // Titles come from other programs: they are only ever set as plain text.
  title.textContent = next?.dj ? "DJ X" : next?.title || (next ? "Unknown song" : "Nothing playing");
  artist.textContent = next?.dj ? "Talking" : (next?.artist ?? "");
  if (next?.cover) cover.src = next.cover;
  else cover.removeAttribute("src");
  buildFlow();
  drawSeek();
}

function setClock(next: PlayerClock): void {
  songClock = { position: next.position_ms, at: performance.now(), playing: next.playing };
  root.classList.toggle("playing", next.playing);
  // Said by a screen reader as what pressing it does now.
  const toggle = find("toggle");
  const doing = next.playing ? "Pause" : "Play";
  toggle.title = `${doing} (Space)`;
  toggle.setAttribute("aria-label", doing);
  drawSeek();
  showSleep();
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
    picture.classList.toggle("middle", place.offset === 0);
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
  for (const button of all("[data-setting]")) {
    button.setAttribute("aria-checked", String(next[button.dataset.setting as PlayerSwitch]));
  }
  settings = next;
  showSleep();
}

// The sleep timer, under the switches: what it will do, and a way to stop it.
let settings: PlayerSettings | null = null;
const sleepNote = find("sleep-note");

function showSleep(): void {
  const text = settings
    ? sleepText(settings.sleep_until_ms, settings.sleep_end_of_song, Date.now(), settings.sleep_done, songClock.playing)
    : "";
  sleepNote.hidden = !text;
  sleepNote.querySelector("span")!.textContent = text;
}

sleepNote.addEventListener("click", () => void stageSleepOff());
// The minutes go down on their own.
setInterval(() => {
  if (settings?.sleep_until_ms) showSleep();
}, 15_000);

// ---- The app the songs found play on ----

/** The app chosen to search and play on; null for the one listened on. */
let playOn: string | null = loadPlayOn();
let following = "";
const playOnMenu = find<HTMLSelectElement>("play-on");

function showPlayOn(): void {
  const choices: [string, string][] = [["", following ? `Auto · ${following}` : "Auto"], ...PLAY_ON.map((app): [string, string] => [app.key, app.name])];
  playOnMenu.replaceChildren(
    ...choices.map(([key, name]) => {
      const option = document.createElement("option");
      option.value = key;
      option.textContent = name;
      return option;
    }),
  );
  playOnMenu.value = playOn ?? "";
  searchField.placeholder = `${searchHint(playOn, following)}, then press Enter`;
  searchField.setAttribute("aria-label", searchHint(playOn, following));
}

function choosePlayOn(key: string | null, keep = true): void {
  if (key === playOn) return;
  playOn = key;
  if (keep) savePlayOn(key);
  showPlayOn();
  // What was found was for the app before: it is looked for again.
  if (showingFound && searchField.value.trim() !== "") void search();
}
playOnMenu.addEventListener("change", () => choosePlayOn(playOnMenu.value || null));
onPlayOnChanged((key) => choosePlayOn(key, false));

function setSources(next: PlayerSources): void {
  following = next.following;
  showPlayOn();
  sourceButton.textContent = next.following || "Listen to";
  // Read aloud, the button says what it opens as well as the app it shows.
  const said = next.following ? `Listen to (now ${next.following})` : "Listen to";
  sourceButton.setAttribute("aria-label", said);
  sourceButton.title = said;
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

// ---- Search and Continue Playing ----

let history: PlayedSong[] = [];

function setSearching(on: boolean): void {
  void playerTyping(on);
  if (!on) {
    searchField.blur();
    return;
  }
  searchField.value = "";
  searchSaid.textContent = "";
  showHistory();
  void playerHistory().then((songs) => {
    history = songs;
    if (!showingFound) showHistory(searchField.value);
  });
  // The window needs a moment to be given the keyboard.
  window.setTimeout(() => searchField.focus(), 80);
}

/** One row of the list: a picture (or a blank tile), a name, and a line under it. */
function row(
  cover: string,
  name: string,
  under: string,
  pick: () => Promise<OpenAnswer>,
  tile = "",
  explicit = false,
): HTMLElement {
  const button = document.createElement("button");
  button.type = "button";
  const picture = document.createElement(cover ? "img" : "div");
  if (picture instanceof HTMLImageElement) {
    picture.src = cover;
    picture.alt = "";
    picture.draggable = false;
  } else {
    picture.className = "no-cover";
    picture.textContent = tile;
    // The initial stands in for a cover: it is not read aloud.
    picture.setAttribute("aria-hidden", "true");
  }
  const names = document.createElement("div");
  names.className = "names";
  const first = document.createElement("div");
  const second = document.createElement("div");
  // Names come from the internet and from other programs: plain text only.
  first.textContent = name;
  if (explicit) first.prepend(explicitMark());
  second.textContent = under;
  names.append(first, second);
  button.append(picture, names);
  button.addEventListener("click", () => {
    void pick().then((answer) => {
      searchSaid.textContent = answer.said;
    });
  });
  return button;
}

/** The small "E" before an explicit song's title, as music apps show it. */
function explicitMark(): HTMLElement {
  const mark = document.createElement("span");
  mark.className = "explicit";
  mark.textContent = "E";
  mark.title = "Explicit";
  // Read aloud as the word, not the letter.
  mark.setAttribute("role", "img");
  mark.setAttribute("aria-label", "Explicit");
  return mark;
}

/** Spotify's DJ, first in the list before anything is searched for. */
function djRow(): HTMLElement {
  const button = row("", "DJ X", "Start the DJ in Spotify", playerDj, "DJ");
  button.classList.add("dj");
  return button;
}

/** True while the list shows the catalogue's songs, not Continue Playing. */
let showingFound = false;

/** Continue Playing; while something is typed, only the songs that match it. */
function showHistory(typed = ""): void {
  showingFound = false;
  const filtered = typed.trim() !== "";
  const shown = filtered ? matchPlayed(history, typed, history.length) : history.map((_, index) => index);
  searchHeading.textContent =
    history.length === 0
      ? "Nothing listened to yet"
      : filtered && shown.length === 0
        ? "Press Enter to search"
        : "Continue Playing";
  searchList.replaceChildren(
    ...(filtered ? [] : [djRow()]),
    ...shown.map((index) => {
      const song = history[index];
      const button = row(
        song.cover ?? "",
        song.title,
        [song.artist, song.app, agoText(song.at_ms, Date.now())].filter(Boolean).join(" \u00b7 "),
        () => playerResume(index),
      );
      // Delete forgets it (see the list's keys below).
      button.dataset.played = String(index);
      button.dataset.title = song.title;
      button.title = "Delete forgets this song";
      return button;
    }),
  );
  // After a song was forgotten, the one now in its place takes the focus.
  if (refocusPlayed !== null) {
    const rows = searchList.querySelectorAll<HTMLButtonElement>("button[data-played]");
    (rows[Math.min(refocusPlayed, rows.length - 1)] ?? searchField).focus();
    refocusPlayed = null;
  }
}

/** Where the focus goes back to in Continue Playing once a forgotten song is gone. */
let refocusPlayed: number | null = null;

async function search(): Promise<void> {
  const text = searchField.value.trim();
  searchSaid.textContent = "";
  if (text === "") {
    showHistory();
    return;
  }
  searchHeading.textContent = "Searching\u2026";
  const on = playOn;
  const answer = await playerSearch(text, on);
  // The field, or the app chosen, may have changed while the answer was on its way.
  if (searchField.value.trim() !== text || on !== playOn) return;
  showingFound = true;
  searchHeading.textContent = answer.failed
    ? "Could not search. Is the internet there?"
    : answer.songs.length === 0
      ? nothingFound(answer.hidden)
      : "Songs";
  searchList.replaceChildren(
    ...answer.songs.map((song, index) =>
      row(
        song.cover,
        song.title,
        [song.artist, song.album].filter(Boolean).join(" \u00b7 "),
        () => playerOpen(index, on),
        "",
        song.explicit,
      ),
    ),
  );
}

searchField.addEventListener("keydown", (event) => {
  if (event.key === "Enter") void search();
  else if (event.key === "Escape" && searchField.value !== "") {
    // First what was typed goes, back to Continue Playing; then the search closes.
    event.preventDefault();
    searchField.value = "";
    searchSaid.textContent = "";
    showHistory();
  } else if (event.key === "Escape") setShape("bar");
  else if (event.key === "ArrowDown") {
    // Down from the field goes into the list; Enter there plays the song.
    event.preventDefault();
    resultButtons()[0]?.focus();
  }
});
searchList.addEventListener("keydown", (event) => {
  const buttons = resultButtons();
  const at = buttons.indexOf(document.activeElement as HTMLButtonElement);
  if (at < 0) return;
  if (event.key === "ArrowDown" || event.key === "ArrowUp") {
    event.preventDefault();
    const next = at + (event.key === "ArrowDown" ? 1 : -1);
    if (next < 0) searchField.focus();
    else buttons[Math.min(next, buttons.length - 1)].focus();
  } else if (event.key === "Home" || event.key === "End") {
    // The first or the last song of the list.
    event.preventDefault();
    buttons[event.key === "Home" ? 0 : buttons.length - 1].focus();
  } else if (event.key === "Escape") {
    // Back to the field; a second Escape there closes the search.
    event.preventDefault();
    searchField.focus();
  } else if (event.key === "Delete" && buttons[at].dataset.played !== undefined) {
    // Forgets a song of Continue Playing; the list comes again without it.
    event.preventDefault();
    const index = Number(buttons[at].dataset.played);
    refocusPlayed = index;
    void playerForget(index, buttons[at].dataset.title ?? "");
  }
});

/** The rows of the list, in order: each one a button. */
function resultButtons(): HTMLButtonElement[] {
  return Array.from(searchList.querySelectorAll<HTMLButtonElement>(":scope > button"));
}
// As it is typed, Continue Playing narrows to the songs that match; Enter
// searches the catalogue.
searchField.addEventListener("input", () => showHistory(searchField.value));

// ---- The colour ----

/** The album's colours, for the accents: kept light enough to read on the
 * dark glass whatever the cover (see player.css). */
function setPalette(palette: Palette): void {
  const css = ([r, g, b]: readonly number[]) => `rgb(${r} ${g} ${b})`;
  document.documentElement.style.setProperty("--accent", css(palette.primary));
  document.documentElement.style.setProperty("--accent-2", css(palette.secondary));
}

async function start(): Promise<void> {
  // Listen first, then ask, so nothing that happens in between is missed.
  await Promise.all([
    onHover((inside) => (inside ? mouseCame() : mouseLeft())),
    onPlayerSong(setSong),
    onPlayerClock(setClock),
    onPlayerAlbums(setAlbums),
    onPlayerSettings(setSettings),
    onPlayerSources(setSources),
    onPlayerDj(setDj),
    onPalette(setPalette),
    onPlayerHistory((songs) => {
      history = songs;
      if (searching() && !showingFound) showHistory(searchField.value);
    }),
  ]);
  const state = await playerState();
  shape = state.shape;
  root.dataset.shape = shape;
  albums = state.albums;
  setSettings(state.settings);
  setSources(state.sources);
  setDj(state.dj);
  setSong(state.song);
  setClock(state.clock);
  setPalette((await lightState()).palette);
}

void start();

// ---- Arranging: every part of the player moved and resized, kept ------------

const arranger = new Arranger({
  parts: [
    { name: "panel", label: "Panel", element: find("top") },
    { name: "source", label: "Listen to", element: find("source") },
    { name: "cover", label: "Cover", element: find("cover-button") },
    { name: "titles", label: "Song", element: find("titles") },
    { name: "transport", label: "Controls", element: find("transport") },
    { name: "seek", label: "Seek line", element: find("seek") },
    { name: "search", label: "Search", element: find("search-button") },
    { name: "settings", label: "Settings", element: find("settings-button") },
  ],
  storage: localStorage,
  key: "player.arrange",
  // The player's own bar is along the bottom.
  barAt: "top",
});
find("arrange-button").addEventListener("click", () => arranger.start());
nameKeys(document);
