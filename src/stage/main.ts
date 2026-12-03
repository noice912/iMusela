// The big screen: the clock, Continue Playing, the cover flow (or the lyrics),
// and the control bar, over the cover drifting huge and soft. Everything it
// shows comes from the same events the small player and the lyrics hear.

import {
  lyricsState,
  onBeat,
  onCalm,
  onLyricsClock,
  onLyricsLines,
  onPlayerAlbums,
  onPlayerClock,
  onPlayerHistory,
  onPlayerSettings,
  onPlayerSong,
  onPlayerSources,
  onPlaying,
  playerCommand,
  playerHistory,
  playerOpen,
  playerResume,
  playerSearch,
  playerSetting,
  playerState,
  playerTyping,
  stageClose,
  stageVideo,
  type FoundSong,
  type LyricLine,
  type PlayedSong,
  type PlayerAlbums,
  type PlayerSettings,
  type PlayerSong,
  type PlayerSources,
  type StageVideo,
} from "../lib/events";
import { lineAt, positionAt, type SongClock } from "../lyrics/lines";
import { clock as timeText, fraction, fromFraction } from "../player/time";
import { clockText, untilNextMinute } from "./clock";
import { clockSvg } from "./digits";
import { pager, place } from "./flow";
import { fitScale, room, scribble as scribblePath, styleFor } from "./look";
import { pieces, progress, revealed } from "./words";

const byId = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T;

// ---- What is known -------------------------------------------------------

let song: PlayerSong | null = null;
let songClock: SongClock = { position: 0, at: performance.now(), playing: false };
let albums: PlayerAlbums = { albums: [], current: null };
/** The card the user has turned to; null follows the song. */
let browsing: number | null = null;
let browseTimer = 0;
let history: PlayedSong[] = [];
let sources: PlayerSources | null = null;
let look: PlayerSettings | null = null;
let lines: LyricLine[] = [];
let lyricsClock: SongClock = { position: 0, at: performance.now(), playing: false };
let calm = false;
let lyricsView = false;
let coverHidden = false;

// ---- Fitting the stage to the monitor ------------------------------------

const stage = byId("stage");
function fit() {
  const scale = Math.min(innerWidth / 1920, innerHeight / 1080);
  stage.style.setProperty("--fit", String(scale));
  embers.resize();
  video.size();
}

// ---- The clock: once a minute, on the minute ------------------------------

function tickClock() {
  const now = new Date();
  const text = clockText(now);
  byId("time").innerHTML = clockSvg(text.time);
  byId("date").textContent = text.date;
  setTimeout(tickClock, untilNextMinute(now) + 20);
}

// ---- The background: two layers, faded between songs ----------------------

let shownLayer: "bg-a" | "bg-b" = "bg-a";
let backgroundCover: string | null = null;
function showBackground(cover: string | null) {
  if (cover === backgroundCover) return;
  backgroundCover = cover;
  const next = shownLayer === "bg-a" ? "bg-b" : "bg-a";
  byId(next).style.backgroundImage = cover ? `url("${cover}")` : "none";
  byId(next).classList.toggle("shown", cover !== null);
  byId(shownLayer).classList.remove("shown");
  shownLayer = next;
}

// ---- The music video, when there is one ------------------------------------
//
// YouTube's embedded player, always muted (the app never makes a sound), kept
// at the song's position. It is driven by the embed's own messages, so no
// script of YouTube's runs in this page. It fades in only once it really
// plays; until then, or if the video cannot be shown here, the cover stays.

const video = (() => {
  const layer = byId("video");
  const HOME = "https://www.youtube-nocookie.com";
  /** The song the videos are for, and the ones still to try. */
  let songKey = "";
  let candidates: StageVideo[] = [];
  let shape = 16 / 9;
  let frame: HTMLIFrameElement | null = null;
  let ready = false;
  /** Where the video says it is, in seconds. */
  let at = 0;
  let settle = 0;

  function send(func: string, args: unknown[] = []) {
    frame?.contentWindow?.postMessage(JSON.stringify({ event: "command", func, args, id: 1, channel: "widget" }), HOME);
  }

  /** Muted, YouTube turns captions on; the big screen has its own words. */
  function captionsOff() {
    send("unloadModule", ["captions"]);
    send("unloadModule", ["cc"]);
    send("setOption", ["captions", "track", {}]);
  }

  function clear() {
    layer.classList.remove("shown");
    frame?.remove();
    frame = null;
    ready = false;
  }

  function tryNext() {
    clear();
    const next = candidates.shift();
    if (!next || !wanted()) return;
    const id = next.id;
    shape = next.shape;
    const start = Math.floor(positionAt(songClock, performance.now()) / 1000);
    const query = new URLSearchParams({
      enablejsapi: "1",
      autoplay: "1",
      mute: "1",
      controls: "0",
      disablekb: "1",
      fs: "0",
      iv_load_policy: "3",
      playsinline: "1",
      rel: "0",
      // Asks for high definition; YouTube still has the last word.
      vq: "hd1080",
      start: String(start),
      origin: location.origin,
    });
    frame = document.createElement("iframe");
    frame.src = `${HOME}/embed/${id}?${query}`;
    frame.allow = "autoplay; encrypted-media";
    frame.referrerPolicy = "strict-origin-when-cross-origin";
    frame.tabIndex = -1;
    frame.addEventListener("load", () => {
      frame?.contentWindow?.postMessage(JSON.stringify({ event: "listening", id: 1, channel: "widget" }), HOME);
    });
    layer.append(frame);
    size();
  }

  /** Makes the player large enough that the picture inside it, of `shape`,
   * covers the screen; YouTube fits the picture to the player's height when it
   * is narrower than 16:9, and to its width when wider. */
  function size() {
    if (!frame) return;
    const wide = 16 / 9;
    const screen = innerWidth / innerHeight;
    const [pictureWidth, pictureHeight] =
      shape > screen ? [shape * innerHeight, innerHeight] : [innerWidth, innerWidth / shape];
    const [width, height] =
      shape < wide ? [pictureHeight * wide, pictureHeight] : [pictureWidth, pictureWidth / wide];
    // A little over, so YouTube's own corners never show.
    frame.style.width = `${Math.ceil(width * 1.04)}px`;
    frame.style.height = `${Math.ceil(height * 1.04)}px`;
  }

  /** Whether a video belongs on screen: a song playing, and not in calm. */
  function wanted(): boolean {
    return song !== null && songClock.playing && !calm;
  }

  addEventListener("message", (event) => {
    if (event.origin !== HOME || !frame || event.source !== frame.contentWindow) return;
    let data: { event?: string; info?: unknown };
    try {
      data = JSON.parse(String(event.data));
    } catch {
      return;
    }
    if (data.event === "onReady") {
      ready = true;
      send("mute");
      send("setPlaybackQuality", ["hd1080"]);
      captionsOff();
      follow();
    } else if (data.event === "onError") {
      // Not allowed outside YouTube, or gone: the next one, or the cover.
      tryNext();
    } else if (data.event === "infoDelivery" || data.event === "onStateChange") {
      const info = (data.event === "onStateChange" ? { playerState: data.info } : data.info) as {
        playerState?: number;
        currentTime?: number;
      };
      if (typeof info?.currentTime === "number") at = info.currentTime;
      if (info?.playerState === 1 && !layer.classList.contains("shown")) {
        layer.classList.add("shown");
        // Captions load only once it plays: turn them off again.
        captionsOff();
      }
      // Ended: the song outlasted its video.
      if (info?.playerState === 0) layer.classList.remove("shown");
    }
  });

  /** Keeps the video at the song's place, playing when the song plays. */
  function follow() {
    if (!frame) return;
    if (!wanted()) {
      if (ready) send("pauseVideo");
      layer.classList.remove("shown");
      return;
    }
    if (!ready) return;
    const position = positionAt(songClock, performance.now()) / 1000;
    if (Math.abs(position - at) > 2.5) send("seekTo", [position, true]);
    send("playVideo");
  }

  return {
    /** The song changed (or there is none): look for its video once it settles. */
    song() {
      const key = song ? `${song.title}
${song.artist}`.toLowerCase() : "";
      if (key === songKey) return;
      songKey = key;
      candidates = [];
      clear();
      clearTimeout(settle);
      if (!song) return;
      const asked = key;
      settle = window.setTimeout(() => {
        void stageVideo(song!.title, song!.artist).then((ids) => {
          if (asked !== songKey) return;
          candidates = ids;
          if (wanted()) tryNext();
        });
      }, 600);
    },
    size,
    follow() {
      // Found while paused or calm, and now wanted: start it.
      if (!frame && candidates.length > 0 && wanted()) tryNext();
      else follow();
    },
  };
})();

// ---- The song -------------------------------------------------------------

function picture(element: HTMLElement, cover: string | null | undefined) {
  element.style.backgroundImage = cover ? `url("${cover}")` : "none";
}

function showSong() {
  const playing = song !== null;
  byId("bar-title").textContent = song?.title ?? "Not playing";
  byId("bar-sub").textContent = song ? [song.artist, song.album].filter(Boolean).join(" — ") : "";
  picture(byId("bar-art"), song?.cover);
  byId("nothing").hidden = playing;
  showBackground(song?.cover ?? null);
  video.song();
  showQueue();
  showFlow();
  showLyrics();
}

function showClock() {
  document.body.classList.toggle("playing", songClock.playing);
  document.body.classList.toggle("still", !songClock.playing || calm);
  byId("toggle-glyph").setAttribute(
    "d",
    songClock.playing ? "M7 5h3.6v14H7zM13.4 5H17v14h-3.6z" : "M8 5v14l11-7z",
  );
  showSeek();
  embers.setRunning(songClock.playing && !calm);
  video.follow();
}

let seekTimer = 0;
function showSeek() {
  clearTimeout(seekTimer);
  const length = song?.length_ms ?? null;
  const position = positionAt(songClock, performance.now());
  const part = fraction(position, length);
  byId("seek-done").style.width = `${(part ?? 0) * 100}%`;
  byId("bar-time").textContent = song
    ? length
      ? `${timeText(position)} / ${timeText(length)}`
      : timeText(position)
    : "";
  if (songClock.playing && song) seekTimer = window.setTimeout(showSeek, 500);
}

// ---- The source, and the switches ------------------------------------------

const SOURCE_COLOURS: [string, string][] = [
  ["spotify", "#1db954"],
  ["apple", "#fa2d48"],
  ["youtube", "#ff0033"],
  ["soundcloud", "#ff5500"],
  ["amazon", "#25d1da"],
];
function showSources() {
  const name = sources?.following ?? "";
  const colour = SOURCE_COLOURS.find(([key]) => name.toLowerCase().includes(key))?.[1] ?? "#7c818a";
  byId("badge").style.background = colour;
  byId("badge").title = name;
  byId("queue-sub").textContent = name ? `Playing on ${name}` : "Recently played";
}

function showLook() {
  byId("light-button").classList.toggle("on", look?.light ?? false);
  byId("calm-button").classList.toggle("on", look?.calm ?? false);
  byId("lyrics-button").classList.toggle("on", lyricsView);
}

// ---- Continue Playing ------------------------------------------------------

function same(played: PlayedSong, current: PlayerSong | null): boolean {
  return (
    current !== null &&
    played.title.toLowerCase() === current.title.toLowerCase() &&
    played.artist.toLowerCase() === current.artist.toLowerCase()
  );
}

function showQueue() {
  const now = byId("now-row");
  now.hidden = song === null;
  if (song) {
    picture(byId("now-thumb"), song.cover);
    byId("now-title").textContent = song.title;
    byId("now-artist").textContent = song.artist;
  }
  const rows = byId("rows");
  rows.replaceChildren();
  history.forEach((played, index) => {
    if (same(played, song) || rows.childElementCount >= 7) return;
    const row = document.createElement("div");
    row.className = "row";
    row.title = `Play in ${played.app}`;
    const thumb = document.createElement("div");
    thumb.className = "thumb";
    thumb.textContent = (played.title.trim()[0] ?? "♪").toUpperCase();
    thumb.style.background = tint(played.title);
    const text = document.createElement("div");
    text.className = "row-text";
    const title = document.createElement("div");
    title.className = "row-title";
    title.textContent = played.title;
    const artist = document.createElement("div");
    artist.className = "row-artist";
    artist.textContent = played.artist;
    text.append(title, artist);
    row.append(thumb, text);
    row.addEventListener("click", () => void playerResume(index));
    rows.append(row);
  });
  showCollage();
}

/** A colour of its own for a song with no picture, the same every time. */
function tint(text: string): string {
  let hash = 0;
  for (let i = 0; i < text.length; i++) hash = (hash * 31 + text.charCodeAt(i)) | 0;
  const hue = Math.abs(hash) % 360;
  return `linear-gradient(135deg, hsl(${hue} 45% 38%), hsl(${(hue + 40) % 360} 50% 22%))`;
}

function showCollage() {
  const covers = albums.albums.map((album) => album.cover).filter(Boolean);
  if (song?.cover) covers.unshift(song.cover);
  const collage = byId("collage");
  collage.replaceChildren();
  for (let i = 0; i < 4 && covers.length > 0; i++) {
    const tile = document.createElement("div");
    tile.style.backgroundImage = `url("${covers[i % covers.length]}")`;
    collage.append(tile);
  }
}

// ---- The cover flow ----------------------------------------------------------

interface Shown {
  cover: string | null;
  title: string;
  artist: string;
}

/** The cards: the artist's albums, with the song standing in for its own album;
 * or the song alone when the albums are not known. */
function cards(): { list: Shown[]; current: number } {
  if (!song) return { list: [], current: 0 };
  // The album's own cover from the catalogue is far larger than the little
  // picture players hand Windows, so the song's card takes it when known.
  const large = albums.current !== null ? albums.albums[albums.current]?.cover : null;
  const own = { cover: large || song.cover, title: song.title, artist: song.artist };
  if (albums.albums.length === 0 || albums.current === null) return { list: [own], current: 0 };
  const list = albums.albums.map((album, index) =>
    index === albums.current
      ? own
      : { cover: album.cover, title: album.title, artist: album.year ? `${song!.artist} · ${album.year}` : song!.artist },
  );
  return { list, current: albums.current };
}

function showFlow() {
  const flow = byId("flow");
  const { list, current } = cards();
  const middle = Math.min(list.length - 1, Math.max(0, browsing ?? current));
  // Built afresh only when the cards themselves change.
  const key = list.map((card) => `${card.title}|${card.cover}`).join("\n");
  if (flow.dataset.key !== key) {
    flow.dataset.key = key;
    flow.replaceChildren();
    list.forEach((card, index) => {
      const element = document.createElement("div");
      element.className = "card";
      const art = document.createElement("div");
      art.className = "art";
      picture(art, card.cover);
      const title = document.createElement("div");
      title.className = "t";
      title.textContent = card.title;
      const artist = document.createElement("div");
      artist.className = "a";
      artist.textContent = card.artist;
      element.append(art, title, artist);
      element.addEventListener("click", () => browse(index));
      flow.append(element);
    });
  }
  (Array.from(flow.children) as HTMLElement[]).forEach((element, index) => {
    const offset = index - middle;
    if (lyricsView) {
      // Only the song's own card stays, at the left, turned a little.
      const mine = index === current;
      element.className = `card${mine ? " middle" : " gone"}${mine && coverHidden ? " gone" : ""}`;
      element.style.transform = mine ? "translateX(-186px) translateY(-4px) rotateY(12deg)" : "scale(0.6)";
      element.style.zIndex = mine ? "10" : "0";
      return;
    }
    const spot = place(offset);
    element.className = `card${offset === 0 ? " middle" : " side"}${spot.hidden ? " gone" : ""}`;
    element.style.transform = `translateX(${spot.x}px) rotateY(${spot.turn}deg) scale(${spot.scale})`;
    element.style.zIndex = String(spot.depth);
  });
  const dots = byId("dots");
  const { dots: count, lit } = pager(lyricsView ? 0 : list.length, middle);
  dots.replaceChildren();
  for (let i = 0; i < count; i++) {
    const dot = document.createElement("i");
    if (i === lit) dot.className = "lit";
    dots.append(dot);
  }
  byId("eye").hidden = !lyricsView;
}

/** Turns the cover flow to card `index`; after a while it turns back to the song. */
function browse(index: number) {
  const { list, current } = cards();
  if (list.length === 0) return;
  browsing = Math.min(list.length - 1, Math.max(0, index));
  if (browsing === current) browsing = null;
  clearTimeout(browseTimer);
  browseTimer = window.setTimeout(() => {
    browsing = null;
    showFlow();
  }, 8000);
  showFlow();
}

let wheelHeld = 0;
byId("stage").addEventListener(
  "wheel",
  (event) => {
    if (lyricsView || document.body.classList.contains("searching")) return;
    const now = performance.now();
    if (now < wheelHeld) return;
    wheelHeld = now + 180;
    const { current } = cards();
    browse((browsing ?? current) + (event.deltaY + event.deltaX > 0 ? 1 : -1));
  },
  { passive: true },
);

// ---- The lyrics, set big ----------------------------------------------------

let lyricsTimer = 0;
let shownLine = -2;
function showLyrics() {
  clearTimeout(lyricsTimer);
  document.body.classList.toggle("lyrics-view", lyricsView);
  document.body.classList.toggle("cover-hidden", lyricsView && coverHidden);
  byId("lyrics").hidden = !lyricsView || !song;
  byId("flow").hidden = false;
  if (!lyricsView || !song) return;
  byId("no-lyrics").hidden = lines.length > 0;
  const position = positionAt(lyricsClock, performance.now());
  const index = lineAt(lines, position);
  const words = byId("words");
  if (index !== shownLine) {
    shownLine = index;
    words.replaceChildren();
    const set = pieces(lines[index]?.text ?? "");
    let leadLine: HTMLElement | null = null;
    let tailLine: HTMLElement | null = null;
    for (const piece of set) {
      const span = document.createElement("span");
      span.className = piece.role;
      span.textContent = piece.text;
      if (piece.role === "hero") {
        words.append(span);
      } else if (piece.role === "lead") {
        if (!leadLine) {
          leadLine = document.createElement("div");
          leadLine.className = "line";
          words.append(leadLine);
        }
        leadLine.append(span);
      } else {
        if (!tailLine) {
          tailLine = document.createElement("div");
          tailLine.className = "line tail-line";
        }
        tailLine.append(span);
      }
    }
    if (tailLine) words.append(tailLine);
    // Each line is set its own way, never like the one before.
    words.className = `words style-${styleFor(index)}`;
    // The next line waits behind, written by hand.
    byId("ghost").textContent = lines[index + 1]?.text ?? "";
    // And a squiggle of its own is drawn under it.
    const scribble = byId("scribble");
    const path = scribble.querySelector("path");
    if (path) {
      path.setAttribute("d", scribblePath(index));
      scribble.style.setProperty("--length", String(Math.ceil(path.getTotalLength()) + 2));
      scribble.style.setProperty("--turn", `${((index * 37) % 9) - 4}deg`);
    }
    fitWords();
    scribble.classList.remove("drawn");
    void scribble.getBoundingClientRect();
    if (set.length > 0) scribble.classList.add("drawn");
  }
  // The words come in one by one as the line is sung.
  const spans = Array.from(words.querySelectorAll("span"));
  const order = pieces(lines[index]?.text ?? "").map((piece) => piece.text);
  const count = revealed(order.length, progress(lines, index, position));
  let seen = 0;
  for (const text of order) {
    const span = spans.find((element) => element.textContent === text && !element.dataset.counted);
    if (span) {
      span.dataset.counted = "1";
      span.classList.toggle("on", seen < count);
    }
    seen += 1;
  }
  spans.forEach((span) => delete span.dataset.counted);
  if (lyricsClock.playing) lyricsTimer = window.setTimeout(showLyrics, 120);
}

/** Keeps the line on screen: its words wrap at the room left before the
 * screen's edge, then the whole shrinks only as far as it must to fit. */
function fitWords() {
  const words = byId("words");
  const space = room(coverHidden);
  // On the lyrics box, so the next line (behind) wraps there too.
  byId("lyrics").style.setProperty("--room", `${Math.floor(space.width)}px`);
  const scale = fitScale(words.offsetWidth, words.offsetHeight, space);
  words.style.transform = scale < 1 ? `scale(${scale.toFixed(3)})` : "";
  // The squiggle goes just under the words, wherever they end, but never
  // down into the row of buttons (sooner when the words are set larger).
  const under = 40 + words.offsetHeight * scale + 4;
  byId("scribble").style.top = `${Math.round(Math.min(under, coverHidden ? 184 : 216))}px`;
}

// ---- Search ---------------------------------------------------------------------

function openSearch(open: boolean) {
  document.body.classList.toggle("searching", open);
  byId("search").hidden = !open;
  void playerTyping(open);
  if (open) {
    const field = byId<HTMLInputElement>("search-field");
    field.value = "";
    byId("search-said").textContent = "";
    byId("search-results").replaceChildren();
    setTimeout(() => field.focus(), 50);
  }
}

function showFound(found: FoundSong[]) {
  const results = byId("search-results");
  results.replaceChildren();
  found.slice(0, 6).forEach((item, index) => {
    const row = document.createElement("div");
    row.className = "row";
    const thumb = document.createElement("div");
    thumb.className = "thumb";
    picture(thumb, item.cover || null);
    const text = document.createElement("div");
    text.className = "row-text";
    const title = document.createElement("div");
    title.className = "row-title";
    title.textContent = item.title;
    const artist = document.createElement("div");
    artist.className = "row-artist";
    artist.textContent = [item.artist, item.album].filter(Boolean).join(" — ");
    text.append(title, artist);
    row.append(thumb, text);
    row.addEventListener("click", () => {
      void playerOpen(index).then((answer) => {
        byId("search-said").textContent = answer.said;
        if (answer.opened) setTimeout(() => openSearch(false), 1400);
      });
    });
    results.append(row);
  });
}

byId<HTMLInputElement>("search-field").addEventListener("keydown", (event) => {
  if (event.key === "Escape") openSearch(false);
  if (event.key !== "Enter") return;
  const text = byId<HTMLInputElement>("search-field").value.trim();
  if (!text) return;
  byId("search-said").textContent = "Searching…";
  void playerSearch(text).then((answer) => {
    byId("search-said").textContent = answer.failed
      ? "Could not search just now."
      : answer.songs.length === 0
        ? "Nothing found."
        : "";
    showFound(answer.songs);
  });
});

// ---- Embers along the edges, while music plays ----------------------------------

interface Ember {
  x: number;
  y: number;
  vx: number;
  vy: number;
  life: number;
  size: number;
}

const embers = (() => {
  const canvas = byId<HTMLCanvasElement>("embers");
  const context = canvas.getContext("2d")!;
  const sparks: Ember[] = [];
  let running = false;
  let frame = 0;
  let last = 0;
  let boost = 0;
  const STEP = 1000 / 30;

  function resize() {
    canvas.width = Math.round(innerWidth * devicePixelRatio);
    canvas.height = Math.round(innerHeight * devicePixelRatio);
  }

  function spawn() {
    // Embers move in half-size units, drawn twice as large: the same look as
    // before, at the screen's full sharpness.
    const w = canvas.width / 2;
    const h = canvas.height / 2;
    const edge = Math.random();
    // Most rise from the bottom; some drift in from the sides and the top.
    const spark: Ember =
      edge < 0.55
        ? { x: Math.random() * w, y: h - Math.random() * 6, vx: (Math.random() - 0.5) * 0.4, vy: -0.4 - Math.random() * 0.9, life: 1, size: 0.6 + Math.random() * 1.4 }
        : edge < 0.8
          ? { x: edge < 0.675 ? Math.random() * 6 : w - Math.random() * 6, y: Math.random() * h, vx: (edge < 0.675 ? 1 : -1) * (0.2 + Math.random() * 0.5), vy: -0.2 - Math.random() * 0.3, life: 1, size: 0.5 + Math.random() * 1.2 }
          : { x: Math.random() * w, y: Math.random() * 6, vx: (Math.random() - 0.5) * 0.4, vy: 0.2 + Math.random() * 0.4, life: 1, size: 0.5 + Math.random() * 1.1 };
    sparks.push(spark);
  }

  function draw(now: number) {
    frame = requestAnimationFrame(draw);
    if (now - last < STEP) return;
    last = now;
    const target = 70 + boost * 90;
    for (let i = 0; i < 4 && sparks.length < target; i++) spawn();
    boost *= 0.9;
    context.setTransform(1, 0, 0, 1, 0, 0);
    context.clearRect(0, 0, canvas.width, canvas.height);
    context.setTransform(2, 0, 0, 2, 0, 0);
    context.globalCompositeOperation = "lighter";
    for (let i = sparks.length - 1; i >= 0; i--) {
      const spark = sparks[i];
      spark.x += spark.vx;
      spark.y += spark.vy;
      spark.life -= 0.012;
      if (spark.life <= 0) {
        sparks.splice(i, 1);
        continue;
      }
      const flicker = 0.6 + Math.random() * 0.4;
      context.fillStyle = `rgba(255, ${150 + Math.round(spark.life * 70)}, 70, ${spark.life * flicker})`;
      context.beginPath();
      context.arc(spark.x, spark.y, spark.size, 0, Math.PI * 2);
      context.fill();
    }
  }

  return {
    resize,
    beat(level: number, onset: boolean) {
      if (onset) boost = Math.min(1, boost + level);
    },
    setRunning(on: boolean) {
      if (on === running) return;
      running = on;
      if (on) {
        frame = requestAnimationFrame(draw);
      } else {
        cancelAnimationFrame(frame);
        sparks.length = 0;
        context.clearRect(0, 0, canvas.width, canvas.height);
      }
    },
  };
})();

// ---- Buttons ----------------------------------------------------------------------

byId("previous").addEventListener("click", () => void playerCommand("previous"));
byId("next").addEventListener("click", () => void playerCommand("next"));
byId("toggle").addEventListener("click", () => void playerCommand("toggle"));
byId("seek").addEventListener("click", (event) => {
  const line = byId("seek").getBoundingClientRect();
  const at = fromFraction((event.clientX - line.left) / line.width, song?.length_ms ?? null);
  if (at !== null) void playerCommand("seek", at);
});
byId("lyrics-button").addEventListener("click", () => {
  lyricsView = !lyricsView;
  shownLine = -2;
  showLook();
  showFlow();
  showLyrics();
});
byId("eye").addEventListener("click", () => {
  coverHidden = !coverHidden;
  fitWords();
  showFlow();
  showLyrics();
});
byId("calm-button").addEventListener("click", () => void playerSetting("calm", !(look?.calm ?? false)));
byId("light-button").addEventListener("click", () => void playerSetting("light", !(look?.light ?? true)));
byId("search-button").addEventListener("click", () =>
  openSearch(!document.body.classList.contains("searching")),
);
byId("collapse").addEventListener("click", () => void stageClose());

// ---- Listening ------------------------------------------------------------------------

addEventListener("resize", fit);
fit();
tickClock();

void playerState().then((state) => {
  song = state.song;
  songClock = { position: state.clock.position_ms, at: performance.now(), playing: state.clock.playing };
  albums = state.albums;
  sources = state.sources;
  look = state.settings;
  showSources();
  showLook();
  showSong();
  showClock();
});
void playerHistory().then((rows) => {
  history = rows;
  showQueue();
});
void lyricsState().then((state) => {
  lines = state.lines;
  lyricsClock = { position: state.position_ms, at: performance.now(), playing: state.playing };
  showLyrics();
});

void onPlayerSong((next) => {
  song = next;
  browsing = null;
  shownLine = -2;
  showSong();
  showClock();
});
void onPlayerClock((next) => {
  songClock = { position: next.position_ms, at: performance.now(), playing: next.playing };
  showClock();
});
void onPlayerAlbums((next) => {
  albums = next;
  showFlow();
  showCollage();
});
void onPlayerSources((next) => {
  sources = next;
  showSources();
});
void onPlayerSettings((next) => {
  look = next;
  showLook();
});
void onPlayerHistory((rows) => {
  history = rows;
  showQueue();
});
void onLyricsLines((next) => {
  lines = next;
  shownLine = -2;
  showLyrics();
});
void onLyricsClock((next) => {
  lyricsClock = { position: next.position_ms, at: performance.now(), playing: next.playing };
  shownLine = -2;
  showLyrics();
});
void onCalm((next) => {
  calm = next;
  showClock();
});
void onPlaying(() => showClock());
void onBeat((frame) => embers.beat(frame.level, frame.onset));
