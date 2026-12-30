// The big screen: the music video (or the cover, drifting huge and soft)
// behind the clock on its pane of glass, the media bar, a shelf of the
// artist's albums (or the lyrics), Continue Playing, and the tools. Everything it shows
// comes from the same events the small player and the lyrics hear.

import {
  lightState,
  lyricsState,
  nudgeLyrics,
  stageSleepOff,
  onBeat,
  onCalm,
  onLyricsClock,
  onLyricsLines,
  onPalette,
  onPlayerAlbums,
  onPlayerClock,
  onPlayerHistory,
  onPlayerSettings,
  onPlayerSong,
  onPlayerSources,
  onPlaying,
  playerCommand,
  playerDjButton,
  playerForget,
  onPlayerDj,
  playerHistory,
  playerOpen,
  playerResume,
  playerSearch,
  playerSetting,
  playerState,
  playerTyping,
  onStageCast,
  onSettingsMenu,
  onSettingsOpen,
  onTv,
  settingsChoose,
  settingsMenu,
  settingsWanted,
  stageCast,
  stageCastState,
  stageClose,
  stageVideo,
  stageVideoTimeline,
  playerVolume,
  playerSetVolume,
  playerAlbum,
  playerAlbumOpen,
  playerPlaylist,
  playerPlaylistOpen,
  playerPlaylists,
  playerPool,
  type PlaylistRow,
  type SearchAnswer,
  type AppVolume,
  type StageCast,
  type SettingsEntry,
  type FoundSong,
  type LyricLine,
  type OpenAnswer,
  type Palette,
  type PlayedSong,
  type PlayerAlbums,
  type PlayerSettings,
  type PlayerSong,
  type PlayerSources,
  type StageVideo,
  type VideoTimeline,
} from "../lib/events";
import { lineAt, positionAt, type SongClock } from "../lyrics/lines";
import {
  clock as timeText,
  fraction,
  fromFraction,
  lengthOrLeft,
  seekDigit,
  seekKey,
  seekTip,
  seekWheel,
  SHOW_LEFT_KEY,
  WHEEL_NOTCH,
} from "../player/time";
import { clockText, untilNextMinute } from "./clock";
import { clockSvg } from "./digits";
import { matchPlayed, stepLine, wheelSteps, stepPick } from "./find";
import { pager, placeAt, shelfLabel, STEP } from "./flow";
import { fitScale, lookClasses, lookFor, room, scribble as scribblePath, songSeed, stageClasses } from "./look";
import { edgeLight } from "./edge";
import { sourceColour } from "./source";
import { KEY_HELP, SHORTCUTS } from "./keys";
import { NUDGE_RESET_KEY, nudgeFor, nudgeText } from "./nudge";
import { sleepText } from "./sleep";
import { settingsRows } from "./settings";
import { CLOCK_HIDDEN_KEY, keep, recall } from "./remember";
import { LYRICS_WAIT_MS, showsLyrics } from "./view";
import { Arranger } from "../lib/arrange";
import { addGlass } from "../lib/glass";
import { entranceFor, wordKeyframes, type Entrance } from "../lib/entrance";
import { agoText } from "../lib/ago";
import { nothingFound } from "../lib/found";
import { emojiFor } from "../lib/emoji";
import { emojiMark } from "../lib/outline";
import { songName } from "../lib/name";
import { dragScroll, restart } from "./motion";
import { tintAt, tintCss } from "./tint";
import { pieces, progress, revealed, sungBefore } from "./words";
import { starting } from "./starting";
import { albumSaid, stepRow } from "./album";
import { paced, speakerGlyph, VOLUME_ASK_MS, VOLUME_SEND_MS, volumeText, wheelVolume } from "./volume";
import { videoFrame, videoHome, videoOrigin } from "../lib/youtube";
import { soundSheet } from "./sound-sheet";
import { keyName, mainKey, nameKeys, onMac, otherKey } from "../lib/system";
import { loadPlayOn, onPlayOnChanged, PLAY_ON, playOnName, savePlayOn, searchHint } from "../lib/playon";

const byId = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T;
/** The light around the big screen, in the clock's colours. */
const edge = edgeLight(byId("edge-light"));

// In a TV's browser (see lib/events.ts) the big screen is only the music
// video (or the cover) and the lyrics: no clock, no bar, no list, no search,
// no buttons, nothing moving with the beat (stage.css hides the rest).
document.body.classList.toggle("on-tv", onTv);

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
/** The cover's colours, for when there is no video to follow. */
let coverColours: Palette | null = null;
/** On a TV, always the lyrics, with the clock slid away; on a monitor, the
 *  lyrics whenever the song has them (see view.ts). */
let lyricsView = onTv;
/** What L chose for this song; null follows the song's lyrics. */
let lyricsChoice: boolean | null = null;
/** The song has been on long enough for its lyrics to have come. */
let lyricsSettled = true;
let settleTimer = 0;
let coverHidden = onTv || recall(localStorage, CLOCK_HIDDEN_KEY);

// ---- Fitting the stage to the monitor ------------------------------------

const stage = byId("stage");
/** Screen pixels to one of the stage's own, drawn at 1920 x 1080. */
let stageScale = 1;
function fit() {
  const scale = Math.min(innerWidth / 1920, innerHeight / 1080);
  stageScale = scale;
  stage.style.setProperty("--fit", String(scale));
  embers.resize();
  video.size();
}

// ---- The clock: once a minute, on the minute ------------------------------

// The time on screen, so the digits that change can be drawn in.
let shownTime = "";
function tickClock() {
  showTime();
  showAgo();
  showSleep();
  setTimeout(tickClock, untilNextMinute(new Date()) + 20);
}

/** The time and date now, on a 12- or 24-hour clock as Windows counts. */
function showTime() {
  const text = clockText(new Date(), look?.hours24 ?? false);
  if (text.time !== shownTime) byId("time").innerHTML = clockSvg(text.time, shownTime);
  shownTime = text.time;
  byId("date").textContent = text.date;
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
  const YOUTUBE = "https://www.youtube-nocookie.com";
  const HOME = videoHome();
  /** The song the videos are for, and the ones still to try. */
  let songKey = "";
  let candidates: StageVideo[] = [];
  let shape = 16 / 9;
  let frame: HTMLIFrameElement | null = null;
  /** The video being shown, and its colours as it plays. */
  let playing: StageVideo | null = null;
  let timeline: VideoTimeline | null = null;
  let ready = false;
  /** Where the video says it is, and how long it is, in seconds. */
  let at = 0;
  let duration = 0;
  let settle = 0;
  /** Safe mode, for children: no video at all. */
  let safe = false;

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
    playing = null;
    timeline = null;
    ready = false;
    at = 0;
    duration = 0;
    retint();
  }

  function tryNext() {
    clear();
    const next = candidates.shift();
    if (!next || !wanted()) return;
    const id = next.id;
    shape = next.shape;
    playing = next;
    void stageVideoTimeline(id).then((found) => {
      if (playing?.id !== id) return;
      timeline = found;
      retint();
    });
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
      // Asks for the best it has (4K and up where there is one); YouTube still
      // has the last word.
      vq: "highres",
      start: String(start),
      origin: videoOrigin(location.origin),
    });
    frame = document.createElement("iframe");
    frame.src = videoFrame(`${YOUTUBE}/embed/${id}?${query}`);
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
    return song !== null && songClock.playing && !calm && !safe;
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
      send("setPlaybackQuality", ["highres"]);
      captionsOff();
      follow();
    } else if (data.event === "onError") {
      // Not allowed outside YouTube, or gone: the next one, or the cover.
      tryNext();
    } else if (data.event === "infoDelivery" || data.event === "onStateChange") {
      const info = (data.event === "onStateChange" ? { playerState: data.info } : data.info) as {
        playerState?: number;
        currentTime?: number;
        duration?: number;
      };
      if (typeof info?.currentTime === "number") at = info.currentTime;
      if (typeof info?.duration === "number" && info.duration > 0) duration = info.duration;
      if (info?.playerState === 1 && !layer.classList.contains("shown")) {
        layer.classList.add("shown");
        // Captions load only once it plays: turn them off again.
        captionsOff();
      }
      // Ended: the song outlasted its video.
      if (info?.playerState === 0) layer.classList.remove("shown");
      retint();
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
      // The DJ talking between songs has no video, nor does safe mode.
      if (!song || song.dj || safe) return;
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
    /** Safe mode switched on or off: the video goes, or is looked for again. */
    safe(on: boolean) {
      if (on === safe) return;
      safe = on;
      songKey = "";
      candidates = [];
      clearTimeout(settle);
      clear();
      this.song();
    },
    /** The shown video's colours and where it is, for the clock's colour. */
    place() {
      const shown = layer.classList.contains("shown");
      return { colours: shown ? playing?.colours : undefined, timeline: shown ? timeline : null, at, duration };
    },
    follow() {
      // Found while paused or calm, and now wanted: start it.
      if (!frame && candidates.length > 0 && wanted()) tryNext();
      else follow();
    },
  };
})();

// ---- The colour -----------------------------------------------------------
// The clock, the date and the accents take the video's colours as it plays,
// or the cover's; the stylesheet fades from one to the next.

let shownTint = "";
function retint() {
  const place = video.place();
  const palette = tintAt(place.colours, place.at, place.duration, coverColours, place.timeline);
  if (!palette) return;
  const css = tintCss(palette);
  const key = `${css["--copper"]} ${css["--copper-2"]}`;
  if (key === shownTint) return;
  shownTint = key;
  embers.tint(palette.primary);
  for (const [name, value] of Object.entries(css)) document.documentElement.style.setProperty(name, value);
}

// ---- The song -------------------------------------------------------------

function picture(element: HTMLElement, cover: string | null | undefined) {
  element.style.backgroundImage = cover ? `url("${cover}")` : "none";
}

let shownSong = "";
function showSong() {
  // A screen reader says the song when it changes, not at every report of it.
  const name = songName(song);
  const said = name ? `Now playing: ${name}` : "";
  const nowSaid = byId("now-said");
  if (nowSaid.textContent !== said) nowSaid.textContent = said;
  const playing = song !== null;
  // A new song slides into the bar and Continue Playing.
  const key = song ? `${song.title}|${song.artist}` : "";
  if (key !== shownSong) {
    shownSong = key;
    restart(byId("bar-title").parentElement!, "fresh");
    restart(byId("bar-art"), "fresh");
    restart(byId("now-row"), "fresh");
  }
  byId("bar-title").textContent = song?.dj ? "DJ X" : (song?.title ?? "Not playing");
  byId("bar-sub").textContent = song?.dj ? "Talking" : song ? [song.artist, song.album].filter(Boolean).join(" — ") : "";
  picture(byId("bar-art"), song?.cover);
  byId("nothing").hidden = playing;
  showBackground(song?.cover ?? null);
  video.song();
  showQueue();
  showFlow();
  showLyrics();
}

function showClock() {
  showSleep();
  document.body.classList.toggle("playing", songClock.playing);
  document.body.classList.toggle("still", !songClock.playing || calm);
  byId("toggle-glyph").setAttribute(
    "d",
    songClock.playing ? "M7 5h3.6v14H7zM13.4 5H17v14h-3.6z" : "M8 5v14l11-7z",
  );
  // Said by a screen reader as what pressing it does now.
  const toggle = byId("toggle");
  const doing = songClock.playing ? "Pause" : "Play";
  toggle.title = `${doing} (Space)`;
  toggle.setAttribute("aria-label", doing);
  showSeek();
  embers.setRunning(!onTv && songClock.playing && !calm && !stillPlease.matches);
  showEdge();
  video.follow();
}

// A click on the time shows the time left in place of the length, or back.
byId("bar-time").addEventListener("click", () => {
  localStorage.setItem(SHOW_LEFT_KEY, localStorage.getItem(SHOW_LEFT_KEY) === "1" ? "0" : "1");
  showSeek();
});

let seekTimer = 0;
function showSeek() {
  clearTimeout(seekTimer);
  const length = song?.length_ms ?? null;
  const position = positionAt(songClock, performance.now());
  const part = fraction(position, length);
  byId("seek-done").style.width = `${(part ?? 0) * 100}%`;
  // For a screen reader, the line is a slider in seconds.
  const seek = byId("seek");
  seek.setAttribute("aria-valuemax", String(Math.round((length ?? 0) / 1000)));
  seek.setAttribute("aria-valuenow", String(Math.round(position / 1000)));
  seek.setAttribute("aria-valuetext", length ? `${timeText(position)} of ${timeText(length)}` : timeText(position));
  byId("bar-time").textContent = song
    ? length
      ? `${timeText(position)} / ${lengthOrLeft(position, length, localStorage.getItem(SHOW_LEFT_KEY) === "1")}`
      : timeText(position)
    : "";
  if (songClock.playing && song) seekTimer = window.setTimeout(showSeek, 500);
}

// ---- The source, and the switches ------------------------------------------

function showSources() {
  const name = sources?.following ?? "";
  byId("badge").style.background = sourceColour(name);
  byId("badge").title = name;
  // The badge is only a colour: read aloud, it says where the song plays.
  byId("badge").setAttribute("aria-label", name ? `Playing on ${name}` : "Nothing playing");
  byId("queue-sub").textContent =
    listView === "playlists" ? "Your Spotify playlists, played in iMusela" : name ? `Playing on ${name}` : "Recently played";
  // The volume says whose it is.
  if (volume) showVolume(volume);
}

/** The light around the screen shows while a song plays, if it is switched on. */
function showEdge() {
  edge.calm(calm);
  // Sparks move all the time: not while Windows' animation effects are off.
  edge.sparks((look?.sparks ?? false) && !stillPlease.matches);
  edge.show(!onTv && songClock.playing && (look?.light ?? false));
}

function showLook() {
  showEdge();
  showTime();
  byId("safe").hidden = !(look?.safe ?? false);
  showSleep();
  switchShown("light-button", look?.light ?? false);
  switchShown("calm-button", look?.calm ?? false);
  switchShown("lyrics-button", lyricsView);
}

/** A switch button lit when on, and said to be pressed to a screen reader. */
function switchShown(id: string, on: boolean) {
  const button = byId(id);
  button.classList.toggle("on", on);
  button.setAttribute("aria-pressed", String(on));
}

// ---- Continue Playing ------------------------------------------------------

function same(played: PlayedSong, current: PlayerSong | null): boolean {
  return (
    current !== null &&
    played.title.toLowerCase() === current.title.toLowerCase() &&
    played.artist.toLowerCase() === current.artist.toLowerCase()
  );
}

/** Where the keyboard was in Recently played when a song was forgotten. */
let refocusRow: number | null = null;

function showQueue() {
  const now = byId("now-row");
  if (listView === "playlists") {
    now.hidden = true;
    showPlaylists();
    showCollage();
    return;
  }
  now.hidden = song === null;
  if (song) {
    picture(byId("now-thumb"), song.cover);
    byId("now-title").textContent = song.title;
    byId("now-artist").textContent = song.artist;
  }
  const rows = byId("rows");
  const shown = history
    .map((played, index) => ({ played, index }))
    .filter(({ played }) => !same(played, song))
    .slice(0, MOST_ROWS);
  // Built again only when the list itself changes, so the rows slide in then.
  const key = shown.map(({ played, index }) => `${index}|${played.title}|${played.artist}|${played.cover?.length ?? 0}`).join("\n");
  if (rows.dataset.key !== key) {
    rows.dataset.key = key;
    rows.replaceChildren();
    shown.forEach(({ played, index }, at) => {
      const row = playedRow(played);
      row.title = onTv ? `Play in ${played.app}` : `Play in ${played.app} · Delete forgets it`;
      row.classList.add("enter");
      row.style.animationDelay = `${Math.min(at, 8) * 45}ms`;
      row.style.setProperty("--at", String(at));
      const picked = { title: played.title, artist: played.artist, cover: played.cover, app: played.app };
      row.addEventListener("click", () => startSong(picked, () => playerResume(index)));
      // Reached with Tab, and played with Enter or Space, as a button is;
      // Delete forgets it, as in the player, and the next row is reached.
      row.tabIndex = 0;
      row.setAttribute("role", "button");
      row.addEventListener("keydown", (event) => {
        // On a TV the list is the computer's to change: Delete does nothing there.
        if (event.key === "Delete" && !onTv) {
          event.preventDefault();
          event.stopPropagation();
          refocusRow = at;
          void playerForget(index, played.title);
          return;
        }
        if (event.key !== "Enter" && event.key !== " ") return;
        event.preventDefault();
        event.stopPropagation();
        startSong(picked, () => playerResume(index));
      });
      rows.append(row);
    });
    // After a Delete, the row now in its place takes the keyboard.
    if (refocusRow !== null) {
      const next = rows.children[Math.min(refocusRow, rows.children.length - 1)];
      if (next instanceof HTMLElement) next.focus();
      refocusRow = null;
    }
  }
  showCollage();
}

// ---- Playlists: the music pool's, in Continue Playing's place -------------------
// Signed in to the music pool, the header switches the list down the right
// between Continue Playing and the friend's playlists (Liked Songs first).
// A playlist opens in the album sheet, and plays in iMusela, the rest of it
// following.

let listView: "played" | "playlists" = "played";
let poolOn = false;
let playlists: PlaylistRow[] = [];
/** The playlists could not be listed; null while they are asked for. */
let playlistsFailed: boolean | null = null;
const queueTitle = byId("queue-title");

function showListHead() {
  byId("queue-name").textContent = listView === "playlists" ? "Playlists" : "Continue Playing";
  queueTitle.classList.toggle("switch", poolOn);
  queueTitle.classList.toggle("other", listView === "playlists");
  if (poolOn) {
    queueTitle.setAttribute("role", "button");
    queueTitle.tabIndex = 0;
    queueTitle.title = listView === "playlists" ? "Show Continue Playing" : "Show your playlists";
  } else {
    queueTitle.removeAttribute("role");
    queueTitle.removeAttribute("tabindex");
    queueTitle.removeAttribute("title");
  }
  showSources();
}

/** Finds out whether the friend is signed in to the pool, and so whether the header switches. */
function checkPool() {
  void playerPool().then((on) => {
    if (on === poolOn) return;
    poolOn = on;
    if (!on) listView = "played";
    showListHead();
    showQueue();
  });
}

function switchList() {
  if (!poolOn) return;
  listView = listView === "played" ? "playlists" : "played";
  showListHead();
  if (listView === "playlists") {
    playlistsFailed = null;
    void playerPlaylists()
      .then((answer) => {
        playlists = answer.playlists;
        playlistsFailed = answer.failed;
      })
      .catch(() => {
        playlists = [];
        playlistsFailed = true;
      })
      .finally(() => {
        if (listView === "playlists") showQueue();
      });
  }
  showQueue();
}

queueTitle.addEventListener("click", switchList);
queueTitle.addEventListener("keydown", (event) => {
  if (event.key !== "Enter" && event.key !== " ") return;
  event.preventDefault();
  switchList();
});

function showPlaylists() {
  const rows = byId("rows");
  const key = `playlists|${playlistsFailed}|${playlists.map((list) => `${list.name}|${list.under}`).join("\n")}`;
  if (rows.dataset.key === key) return;
  rows.dataset.key = key;
  rows.replaceChildren();
  if (playlistsFailed !== false || playlists.length === 0) {
    const row = document.createElement("div");
    row.className = "row quiet";
    row.append(
      rowText(
        playlistsFailed === null ? "Finding your playlists…" : playlistsFailed ? "Your playlists could not be got just now" : "No playlists yet",
        playlistsFailed === null ? "From Spotify, through the music pool" : "",
      ),
    );
    rows.append(row);
    return;
  }
  playlists.forEach((list, index) => {
    const row = document.createElement("div");
    row.className = "row enter";
    row.style.animationDelay = `${Math.min(index, 8) * 45}ms`;
    const thumb = document.createElement("div");
    thumb.className = "thumb";
    if (list.cover) picture(thumb, list.cover);
    else {
      thumb.textContent = index === 0 ? "♥" : (list.name.trim()[0] ?? "♪").toUpperCase();
      thumb.style.background = tint(list.name);
      thumb.setAttribute("aria-hidden", "true");
    }
    row.append(thumb, rowText(list.name, list.under));
    row.title = "Open it · plays in iMusela";
    row.tabIndex = 0;
    row.setAttribute("role", "button");
    row.addEventListener("click", () => openPlaylist(index, list));
    row.addEventListener("keydown", (event) => {
      if (event.key !== "Enter" && event.key !== " ") return;
      event.preventDefault();
      event.stopPropagation();
      openPlaylist(index, list);
    });
    rows.append(row);
  });
}

/** How many songs Continue Playing lists; it scrolls. */
const MOST_ROWS = 40;

/** A row for a song listened to before: its cover as it was kept, or else
 * its initial on a colour of its own. */
function playedRow(played: PlayedSong): HTMLElement {
  const row = document.createElement("div");
  row.className = "row";
  const thumb = document.createElement("div");
  thumb.className = "thumb";
  if (played.cover) {
    picture(thumb, played.cover);
  } else {
    thumb.textContent = (played.title.trim()[0] ?? "♪").toUpperCase();
    thumb.style.background = tint(played.title);
    // The initial stands in for a cover: it is not read aloud.
    thumb.setAttribute("aria-hidden", "true");
  }
  const text = rowText(played.title, played.artist);
  // How long ago it was heard, kept current by the clock.
  if (played.at_ms > 0) {
    const ago = document.createElement("span");
    ago.className = "ago";
    ago.dataset.at = String(played.at_ms);
    text.lastElementChild?.append(ago);
  }
  row.append(thumb, text);
  showAgo(row);
  return row;
}

// Clicking the countdown stops the timer (on the computer; a TV only shows it).
byId("sleep").addEventListener("click", () => {
  if (!onTv) void stageSleepOff();
});

/** Says when the sleep timer pauses, if it is set. */
function showSleep() {
  const text = sleepText(
    look?.sleep_until_ms ?? null,
    look?.sleep_end_of_song ?? false,
    Date.now(),
    look?.sleep_done ?? false,
    songClock.playing,
  );
  const badge = byId("sleep");
  badge.textContent = text;
  badge.hidden = text === "";
}

/** Says again how long ago the songs listed (in `within`) were heard. */
function showAgo(within: ParentNode = document) {
  const now = Date.now();
  within.querySelectorAll<HTMLElement>(".ago[data-at]").forEach((ago) => {
    const text = agoText(Number(ago.dataset.at), now);
    ago.textContent = text ? ` · ${text}` : "";
  });
}

function rowText(top: string, under: string): HTMLElement {
  const text = document.createElement("div");
  text.className = "row-text";
  const title = document.createElement("div");
  title.className = "row-title";
  title.textContent = top;
  const artist = document.createElement("div");
  artist.className = "row-artist";
  artist.textContent = under;
  text.append(title, artist);
  return text;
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
  /** What the card says under its cover: the album, and its year and kind. */
  name: string;
  kind: string;
  /** The album's title as the catalogue has it, to ask for its songs; empty when not known. */
  title: string;
}

// ---- An album's songs: the middle card, clicked ---------------------------------
// Opens over the shelf: the album's songs in its order, each played with a
// click in the app chosen to play on, and Play album to start from the first.

const albumSheet = byId("album");
const albumPlay = byId<HTMLButtonElement>("album-play");
/** Counts the albums opened, so the songs of one opened before are let be. */
let albumAsking = 0;
let albumShown: Shown | null = null;
let albumSongs: FoundSong[] = [];
/** What the sheet holds: an album of the shelf, or one of the pool's playlists. */
let sheetKind: "album" | "playlist" = "album";

function playingOn(): string {
  // A playlist from the pool always plays in iMusela.
  if (sheetKind === "playlist") return "iMusela";
  return playOnName(playOn, sources?.following ?? "");
}

/** Opens the sheet on the songs `asking` finds; `kind` says under the name what they are. */
function openSheet(card: Shown, kind: string, asking: Promise<SearchAnswer>) {
  const mine = ++albumAsking;
  albumShown = card;
  albumSongs = [];
  picture(byId("album-art"), card.cover);
  byId("album-name").textContent = card.name;
  byId("album-kind").textContent = kind;
  byId("album-play-label").textContent = sheetKind === "playlist" ? "Play playlist" : "Play album";
  byId("album-said").textContent = albumSaid(null, playingOn());
  byId("album-songs").replaceChildren();
  albumPlay.disabled = true;
  albumSheet.hidden = false;
  // The shelf stays on this album while its songs are open.
  clearTimeout(browseTimer);
  void asking
    .then((answer) => {
      if (mine !== albumAsking || albumSheet.hidden) return;
      albumSongs = answer.songs;
      byId("album-said").textContent = albumSaid(
        { songs: answer.songs.length, failed: answer.failed, hidden: answer.hidden },
        playingOn(),
        sheetKind,
      );
      const playing = (song?.title ?? "").trim().toLowerCase();
      const rows = answer.songs.map((found, index) => {
        const row = document.createElement("button");
        row.type = "button";
        row.className = "album-song";
        row.setAttribute("role", "listitem");
        row.classList.toggle("now", found.title.trim().toLowerCase() === playing);
        const number = document.createElement("span");
        number.className = "number";
        number.textContent = String(index + 1);
        const name = document.createElement("span");
        name.className = "name";
        name.textContent = found.title;
        row.append(number, name);
        if (found.explicit) {
          const mark = document.createElement("span");
          mark.className = "explicit";
          mark.textContent = "E";
          mark.title = "Explicit";
          row.append(mark);
        }
        row.insertAdjacentHTML("beforeend", '<svg class="go" viewBox="0 0 24 24" aria-hidden="true"><path class="fill" d="M8 5.5v13l10.5-6.5z" /></svg>');
        row.title = `Play in ${playingOn()}`;
        row.addEventListener("click", () => playAlbumSong(index, false));
        return row;
      });
      byId("album-songs").replaceChildren(...rows);
      albumPlay.disabled = rows.length === 0;
      if (rows.length > 0) albumPlay.focus();
    })
    .catch(() => {
      if (mine === albumAsking) byId("album-said").textContent = albumSaid({ songs: 0, failed: true, hidden: 0 }, playingOn(), sheetKind);
    });
}

function openAlbum(card: Shown) {
  if (!song || !card.title) return;
  const artist = song.artist;
  sheetKind = "album";
  openSheet(card, card.kind === artist ? artist : `${artist} · ${card.kind}`, playerAlbum(card.title, artist));
}

/** The playlist at `index` of the pool's list, in the sheet. */
function openPlaylist(index: number, list: PlaylistRow) {
  sheetKind = "playlist";
  openSheet({ cover: list.cover || null, name: list.name, kind: list.under, title: list.name }, list.under, playerPlaylist(index));
}

function closeAlbum() {
  if (albumSheet.hidden) return;
  albumAsking++;
  albumSheet.hidden = true;
  browse(browsing ?? cards().current);
}

/** Plays song `index` of the album open, or the album from it (`whole`). */
function playAlbumSong(index: number, whole: boolean) {
  const found = albumSongs[index];
  if (!found) return;
  const picked = {
    title: whole && albumShown ? albumShown.name : found.title,
    artist: found.artist,
    cover: found.cover || albumShown?.cover || null,
    app: playingOn(),
  };
  byId("album-said").textContent = "Opening…";
  const open = sheetKind === "playlist" ? () => playerPlaylistOpen(index) : () => playerAlbumOpen(index, playOn);
  startSong(picked, open, (answer) => {
    if (answer.opened) closeAlbum();
    else byId("album-said").textContent = answer.said;
  });
}

albumPlay.addEventListener("click", () => playAlbumSong(0, true));
byId("album-close").addEventListener("click", closeAlbum);
// A press anywhere else closes it (the middle card opens it again).
addEventListener("pointerdown", (event) => {
  const target = event.target as Element;
  if (!albumSheet.hidden && !albumSheet.contains(target) && !target.closest?.(".card.middle")) closeAlbum();
});

/** The cards: the artist's albums, with the song standing in for its own album;
 * or the song alone when the albums are not known. */
function cards(): { list: Shown[]; current: number } {
  if (!song) return { list: [], current: 0 };
  // The album's own cover from the catalogue is far larger than the little
  // picture players hand Windows, so the song's card takes it when known.
  const large = albums.current !== null ? albums.albums[albums.current]?.cover : null;
  if (albums.albums.length === 0 || albums.current === null) {
    // The album unknown, the card says what the player says of it.
    return { list: [{ cover: song.cover, name: song.album || song.title, kind: song.artist, title: song.album }], current: 0 };
  }
  const list = albums.albums.map((album, index) => ({
    cover: index === albums.current ? large || song!.cover : album.cover,
    ...shelfLabel(album.title, album.year),
    title: album.title,
  }));
  return { list, current: albums.current };
}

function showFlow() {
  const flow = byId("flow");
  const { list, current } = cards();
  const middle = Math.min(list.length - 1, Math.max(0, browsing ?? current));
  // Built afresh only when the cards themselves change.
  const key = list.map((card) => `${card.name}|${card.kind}|${card.cover}`).join("\n");
  if (flow.dataset.key !== key) {
    flow.dataset.key = key;
    flow.replaceChildren();
    list.forEach((card, index) => {
      const element = document.createElement("div");
      element.className = "card";
      const art = document.createElement("div");
      art.className = "art";
      picture(art, card.cover);
      // Under the cover, on the card's glass: the album, then its year and kind.
      const name = document.createElement("div");
      name.className = "t";
      name.textContent = card.name;
      name.title = card.name;
      const kind = document.createElement("div");
      kind.className = "a";
      kind.textContent = card.kind;
      element.append(art, name, kind);
      // A card at the side turns the shelf to it; the middle one opens its songs.
      element.addEventListener("click", () => {
        const now = cards();
        const middle = Math.min(now.list.length - 1, Math.max(0, browsing ?? now.current));
        if (index === middle && now.list[index]) openAlbum(now.list[index]);
        else browse(index);
      });
      flow.append(element);
    });
  }
  (Array.from(flow.children) as HTMLElement[]).forEach((element, index) => {
    const offset = index - middle;
    if (lyricsView) {
      // The words take the shelf's place; the cover is in the bar.
      element.className = "card gone";
      element.style.transform = `translateX(${placeAt(offset).x}px) translateY(60px) scale(0.9)`;
      return;
    }
    // While dragged, the cards slide part way between their places.
    const spot = placeAt(offset - dragShift);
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

/** How far the cards are dragged from their places, in cards. */
let dragShift = 0;
/** One card's width of dragging. */
const CARD_STEP = STEP;

{
  const flow = byId("flow");
  let pressed = false;
  let startX = 0;
  let lastX = 0;
  let lastAt = 0;
  let speed = 0;
  let dragged = false;
  flow.addEventListener("pointerdown", (event) => {
    if (lyricsView || event.button !== 0) return;
    pressed = true;
    dragged = false;
    startX = lastX = event.clientX;
    lastAt = performance.now();
    speed = 0;
  });
  addEventListener("pointermove", (event) => {
    if (!pressed) return;
    const moved = event.clientX - startX;
    if (!dragged && Math.abs(moved) < 6) return;
    if (!dragged) {
      dragged = true;
      flow.classList.add("dragging");
      clearTimeout(browseTimer);
    }
    // Dragging left brings the cards on the right in.
    const { list, current } = cards();
    const middle = browsing ?? current;
    dragShift = Math.max(-middle - 0.4, Math.min(list.length - 1 - middle + 0.4, -moved / CARD_STEP));
    const now = performance.now();
    if (now > lastAt) speed = 0.7 * ((event.clientX - lastX) / (now - lastAt)) + 0.3 * speed;
    lastX = event.clientX;
    lastAt = now;
    showFlow();
  });
  const release = () => {
    if (!pressed) return;
    pressed = false;
    flow.classList.remove("dragging");
    if (!dragged) return;
    const { current } = cards();
    // A flick carries on a card or two further.
    const flung = -speed * 0.9;
    const target = Math.round((browsing ?? current) + dragShift + flung);
    dragShift = 0;
    browse(target);
  };
  addEventListener("pointerup", release);
  addEventListener("pointercancel", release);
  flow.addEventListener(
    "click",
    (event) => {
      if (dragged) {
        event.stopPropagation();
        dragged = false;
      }
    },
    true,
  );
}

let wheelHeld = 0;
byId("stage").addEventListener(
  "wheel",
  (event) => {
    if (document.body.classList.contains("searching")) return;
    // Lists scroll themselves.
    if ((event.target as HTMLElement).closest(".rows, .search-results")) return;
    const turn = wheelSteps(wheelHeld, event.deltaY + event.deltaX);
    wheelHeld = turn.held;
    if (turn.steps === 0) return;
    if (lyricsView) {
      peekLines(turn.steps);
      return;
    }
    const { current } = cards();
    browse((browsing ?? current) + turn.steps);
  },
  { passive: true },
);

// ---- The lyrics, set big ----------------------------------------------------

let lyricsTimer = 0;
let shownLine = -2;
/** The way in made for the line on screen, when it has one. */
let madeEntrance: Entrance | null = null;

function showLyrics() {
  clearTimeout(lyricsTimer);
  document.body.classList.toggle("lyrics-view", lyricsView);
  document.body.classList.toggle("cover-hidden", lyricsView && coverHidden);
  byId("lyrics").hidden = !lyricsView || !song;
  byId("flow").hidden = false;
  if (!lyricsView || !song) return;
  const noLyrics = byId("no-lyrics");
  noLyrics.hidden = lines.length > 0;
  noLyrics.textContent = song.dj ? "DJ X is talking" : "No lyrics for this song";
  noLyrics.classList.toggle("dj", song.dj);
  const position = positionAt(lyricsClock, performance.now());
  const sung = lineAt(lines, position);
  // Scrolled to another line, it shows that one whole until it goes back.
  const index = peek ?? sung;
  document.body.classList.toggle("peeking", peek !== null);
  showPeekHint(sung);
  const words = byId("words");
  if (index !== shownLine) {
    const forward = index >= shownLine;
    // Sung on to the next line or two: the stack above glides up to take the
    // last one in. Scrolled or jumped, it is set again where it is.
    const onward = peek === null && shownLine >= 0 && index > shownLine && index - shownLine <= 2;
    if (shownLine >= -1 && words.childElementCount > 0) leave(words, forward);
    shownLine = index;
    words.replaceChildren();
    const set = pieces(lines[index]?.text ?? "");
    let leadLine: HTMLElement | null = null;
    let tailLine: HTMLElement | null = null;
    for (const [at, piece] of set.entries()) {
      const span = document.createElement("span");
      span.className = piece.role;
      span.textContent = piece.text;
      // A word with an emoji has it beside it (an <i>, so the line's words
      // are still counted by their spans).
      const emoji = emojiFor(piece.text, look?.safe ?? false);
      if (emoji) span.append(emojiMark(emoji));
      // Its place in the line, so moving words ripple along it, and so it
      // comes in when its turn is sung.
      span.style.setProperty("--i", String(at));
      span.dataset.at = String(at);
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
    // Each line is set its own way, with its own way in, of moving and out,
    // in the song's own order, sharing nothing much with the line before.
    const seed = songSeed(song.title, song.artist);
    const chosen = lookFor(seed, index);
    words.className = `words ${lookClasses(chosen)}`;
    madeEntrance = chosen.made ? entranceFor(seed, index) : null;
    // And around it: the squiggle's ink, the light behind, what marks it.
    const area = byId("lyrics");
    for (const name of Array.from(area.classList)) {
      if (/^(ink|aura|mark)-/.test(name)) area.classList.remove(name);
    }
    area.classList.add(...stageClasses(chosen).split(" "));
    words.classList.toggle("back", !forward);
    // The next line waits behind, written by hand, and drifts in.
    byId("ghost").textContent = lines[index + 1]?.text ?? "";
    restart(byId("ghost"), "arrive");
    // And a squiggle of its own is drawn under it.
    const scribble = byId("scribble");
    const path = scribble.querySelector("path");
    if (path) {
      path.setAttribute("d", scribblePath(index, seed));
      scribble.style.setProperty("--length", String(Math.ceil(path.getTotalLength()) + 2));
      scribble.style.setProperty("--turn", `${((index * 37) % 9) - 4}deg`);
    }
    fitWords();
    showSung(index, onward);
    scribble.classList.remove("drawn");
    void scribble.getBoundingClientRect();
    if (set.length > 0) scribble.classList.add("drawn");
  }
  // The words come in one by one as the line is sung, by their place in it
  // (not their text, which for a word with an emoji has the emoji in it too).
  const spans = Array.from(words.querySelectorAll<HTMLElement>("span[data-at]"));
  const count = peek !== null ? spans.length : revealed(spans.length, progress(lines, index, position));
  // A line with a way in made for it plays it on each word as it comes;
  // words that come together follow one another closely.
  const moving = madeEntrance && !stillPlease.matches && !document.body.classList.contains("still");
  // Each word lights up as it is sung, once it is in, then settles.
  const lighting = peek === null && !stillPlease.matches && !document.body.classList.contains("still");
  let arriving = 0;
  for (const span of spans) {
    const on = Number(span.dataset.at) < count;
    const was = span.classList.contains("on");
    span.classList.toggle("on", on);
    if (!on || was) continue;
    const after = arriving * 70;
    if (moving && madeEntrance && !span.classList.contains("script")) {
      span.animate(wordKeyframes(madeEntrance, Number(span.dataset.at)), {
        duration: madeEntrance.time,
        easing: madeEntrance.ease,
        delay: after,
        fill: "backwards",
      });
    }
    if (lighting) lightUp(span, after + (moving && madeEntrance ? madeEntrance.time * 0.6 : 220));
    arriving += 1;
  }
  if (lyricsClock.playing) lyricsTimer = window.setTimeout(showLyrics, 120);
}

/** How many sung lines stay stacked above the one being sung. */
const SUNG_LINES = 4;

/** Sets the stack of lines sung before line `index`; `glide`, it slides up
 * from where it was, the newest line growing out of the words below. */
function showSung(index: number, glide: boolean) {
  const stack = byId("sung");
  const texts = sungBefore(lines, index, SUNG_LINES);
  const said = texts.join(" / ");
  if (stack.dataset.said === said) return;
  stack.dataset.said = said;
  stack.replaceChildren(
    ...texts.map((text) => {
      const line = document.createElement("p");
      line.textContent = text;
      return line;
    }),
  );
  const newest = stack.lastElementChild as HTMLElement | null;
  if (!glide || !newest || stillPlease.matches || document.body.classList.contains("still")) return;
  const ease = "cubic-bezier(0.2, 0.8, 0.2, 1)";
  stack.animate([{ translate: `0 ${newest.offsetHeight + 6}px` }, { translate: "0 0" }], { duration: 700, easing: ease });
  newest.animate([{ opacity: 0, scale: 1.4, filter: "blur(8px)" }, {}], { duration: 700, easing: ease });
}

/** A word lights up, `after` milliseconds from now, and settles back. */
function lightUp(word: HTMLElement, after: number) {
  const base = getComputedStyle(word).textShadow;
  const settled = base === "none" ? "0 0 0 transparent" : base;
  const lit = `0 0 0.25em currentColor, 0 0 0.7em currentColor, ${settled}`;
  word.animate(
    [{ textShadow: settled }, { textShadow: lit, offset: 0.25 }, { textShadow: settled }],
    { duration: 900, delay: after, easing: "ease-out" },
  );
}

/** The line going: a copy of it drifts away (up as the song goes on, down
 * when scrolling back) while the next comes in. */
function leave(words: HTMLElement, forward: boolean) {
  const going = words.cloneNode(true) as HTMLElement;
  going.removeAttribute("id");
  going.classList.add("leaving", forward ? "ahead" : "behind");
  going.setAttribute("aria-hidden", "true");
  words.after(going);
  setTimeout(() => going.remove(), 900);
}

// ---- Scrolling the lyrics -----------------------------------------------------

/** The line scrolled to, or null to follow the song. */
let peek: number | null = null;
let peekTimer = 0;
/** How long a scrolled-to line stays before the lyrics go back to the song. */
const PEEK_MS = 6000;

function peekLines(steps: number) {
  if (lines.length === 0) return;
  const sung = lineAt(lines, positionAt(lyricsClock, performance.now()));
  const next = stepLine(lines, peek ?? sung, steps);
  peek = next === sung ? null : next;
  clearTimeout(peekTimer);
  if (peek !== null) peekTimer = window.setTimeout(endPeek, PEEK_MS);
  showLyrics();
}

function endPeek() {
  clearTimeout(peekTimer);
  if (peek === null) return;
  peek = null;
  showLyrics();
}

function showPeekHint(sung: number) {
  const hint = byId("peek");
  hint.hidden = peek === null;
  if (peek === null) return;
  // Counted in sung lines, so the pauses between verses do not count.
  let apart = 0;
  const [from, to] = peek > sung ? [sung, peek] : [peek, sung];
  for (let i = Math.max(0, from + 1); i <= to; i++) if (lines[i]?.text.trim()) apart += 1;
  const way = peek > sung ? "ahead" : "back";
  hint.textContent = `${apart} line${apart === 1 ? "" : "s"} ${way} · click to play from here`;
}

byId("words").addEventListener("click", () => {
  if (peek === null) return;
  const line = lines[peek];
  endPeek();
  if (line) void playerCommand("seek", line.at_ms);
});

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
  // out of the lyrics box (440 high, the squiggle 90).
  const under = 40 + words.offsetHeight * scale + 4;
  byId("scribble").style.top = `${Math.round(Math.min(under, 350))}px`;
}

// ---- Search ---------------------------------------------------------------------

// Results come as the user types: songs listened to before at once, from the
// history kept here, and songs from Apple's catalogue a moment after typing
// stops. Only what was typed is sent, one search at a time, so the results on
// screen are always the ones the app would open.

/** Songs listened to before that match, shown first. */
const MOST_PLAYED_MATCHES = 4;
/** How long typing must pause before the catalogue is asked. */
const TYPING_PAUSE_MS = 280;

let found: FoundSong[] = [];
/** What the catalogue results on screen were found for. */
let foundFor = "";
/** How many songs found Safe mode left out. */
let foundHidden = 0;
let searchBusy = false;
let searchWaiting: string | null = null;
let typingTimer = 0;
/** The result picked with the arrow keys; -1 for none. */
let picked = -1;

function openSearch(open: boolean) {
  document.body.classList.toggle("searching", open);
  byId("search").hidden = !open;
  void playerTyping(open);
  clearTimeout(typingTimer);
  if (open) {
    showPlayOn();
    const field = byId<HTMLInputElement>("search-field");
    field.value = "";
    found = [];
    foundFor = "";
    picked = -1;
    pickAfterForget = null;
    byId("search-said").textContent = "Type a song or an artist";
    showResults();
    restart(byId("search"), "arrive");
    setTimeout(() => field.focus(), 50);
  }
}

function typed(): string {
  return byId<HTMLInputElement>("search-field").value.trim();
}

/** Asks the catalogue for `text`, or for it after the search under way. */
function searchFor(text: string) {
  if (searchBusy) {
    searchWaiting = text;
    return;
  }
  searchBusy = true;
  byId("search").classList.add("busy");
  const on = playOn;
  void playerSearch(text, on).then((answer) => {
    searchBusy = false;
    // Another app was chosen meanwhile: these songs are not for it.
    if (on !== playOn) {
      searchWaiting = null;
      if (typed().length >= 2) searchFor(typed());
      else byId("search").classList.remove("busy");
      return;
    }
    // Always shown, even if typing has gone on: these are what the app holds.
    found = answer.songs;
    foundHidden = answer.hidden;
    foundFor = text;
    const waiting = searchWaiting;
    searchWaiting = null;
    if (waiting !== null && waiting !== text && waiting === typed()) {
      showResults(answer.failed);
      searchFor(waiting);
      return;
    }
    byId("search").classList.remove("busy");
    showResults(answer.failed);
    // Enter was pressed before these came: it plays the one now picked.
    if (enterFor === text) {
      enterFor = null;
      if (picked >= 0) choose(picked);
    }
  });
}

// ---- The app the songs found play on ------------------------------------------------

/** The app chosen to search and play on; null for the one listened on. */
let playOn: string | null = loadPlayOn();

/** The choices over the results: the app listened on, or one of the others. */
function showPlayOn() {
  const following = sources?.following ?? "";
  const field = byId<HTMLInputElement>("search-field");
  field.placeholder = searchHint(playOn, following);
  field.setAttribute("aria-label", field.placeholder);
  const holder = byId("play-on");
  const choices: { key: string | null; name: string; title: string }[] = [
    {
      key: null,
      name: following ? `Auto · ${following}` : "Auto",
      title: "The app you are listening on",
    },
    ...PLAY_ON.map((app) => ({ key: app.key as string, name: app.name as string, title: `Search and play on ${app.name}` })),
  ];
  const key = choices.map((choice) => `${choice.key}|${choice.name}`).join(",") + `|${playOn}`;
  if (holder.dataset.key === key) return;
  holder.dataset.key = key;
  holder.replaceChildren(
    ...choices.map((choice) => {
      const button = document.createElement("button");
      button.type = "button";
      button.className = "chip";
      button.textContent = choice.name;
      button.title = choice.title;
      button.setAttribute("role", "radio");
      button.setAttribute("aria-checked", String(choice.key === playOn));
      button.classList.toggle("on", choice.key === playOn);
      button.addEventListener("click", () => {
        choosePlayOn(choice.key);
        byId<HTMLInputElement>("search-field").focus();
      });
      return button;
    }),
  );
}

/** Another app chosen: what was found for the last is let go, and looked for again. */
function choosePlayOn(key: string | null, keep = true) {
  if (key === playOn) return;
  playOn = key;
  if (keep) savePlayOn(key);
  found = [];
  foundFor = "";
  showPlayOn();
  const text = typed();
  if (!byId("search").hidden && text.length >= 2) searchFor(text);
  showResults();
}
onPlayOnChanged((key) => choosePlayOn(key, false));

/** What was typed when Enter was pressed before its results had come. */
let enterFor: string | null = null;

interface Result {
  row: HTMLElement;
  /** The song, for its card while it starts. */
  song: Picked;
  /** From the history, which needs no search to be current. */
  played: boolean;
  open: () => Promise<OpenAnswer>;
  /** Takes a song played before out of Continue Playing. */
  forget?: () => Promise<void>;
}
let results: Result[] = [];
/** Where the songs found start among the results, set as tiles. */
let firstTile = 0;
/** The songs found, so many to a row. */
const TILE_COLUMNS = 6;
/** The tiles that stand in for the songs found while they are looked for. */
const WAITING_TILES = 12;
/** The place in the list to choose again once a forgotten song has gone. */
let pickAfterForget: number | null = null;

/** Shows what matches now: songs played before, then the catalogue's. */
function showResults(failed = false) {
  const text = typed();
  const list = byId("search-results");
  const before = list.dataset.key ?? "";
  const playedMatches = matchPlayed(history, text, MOST_PLAYED_MATCHES);
  const catalogue = text.length >= 2 && foundFor !== "" ? found : [];
  // Looking, with nothing found yet: tiles stand in for the songs to come.
  const waiting = catalogue.length === 0 && text.length >= 2 && !failed && (searchBusy || typingTimer !== 0);
  const key = `${playedMatches.join(",")}|${foundFor}|${catalogue.length}|${waiting}`;
  if (key !== before) {
    list.dataset.key = key;
    list.replaceChildren();
    results = [];
    let at = 0;
    const add = (
      row: HTMLElement,
      song: Picked,
      played: boolean,
      open: () => Promise<OpenAnswer>,
      forget?: () => Promise<void>,
      into: HTMLElement = list,
    ) => {
      row.classList.add("enter");
      row.style.animationDelay = `${Math.min(at++, 12) * 30}ms`;
      const index = results.length;
      row.addEventListener("click", () => choose(index));
      row.addEventListener("pointermove", () => pick(index, false));
      results.push({ row, song, played, open, forget });
      into.append(row);
    };
    if (playedMatches.length > 0) list.append(heading("Played before"));
    for (const index of playedMatches) {
      const played = history[index];
      const row = playedRow(played);
      // On a TV the list is the computer's to change: no forgetting there.
      row.title = onTv ? `Play in ${played.app}` : `Play in ${played.app} · Shift+Delete forgets it`;
      const song = { title: played.title, artist: played.artist, cover: played.cover, app: played.app };
      add(row, song, true, () => playerResume(index), onTv ? undefined : () => playerForget(index, played.title));
    }
    firstTile = results.length;
    const tiles = document.createElement("div");
    tiles.className = "tiles";
    if (catalogue.length > 0 || waiting) list.append(heading("Songs"), tiles);
    if (waiting) {
      for (let i = 0; i < WAITING_TILES; i++) {
        const tile = document.createElement("div");
        tile.className = "tile waiting";
        tile.style.setProperty("--i", String(i));
        tile.innerHTML = '<div class="thumb"></div><i></i><i></i>';
        tiles.append(tile);
      }
    }
    catalogue.forEach((item, index) => {
      // Each song found is a tile: its cover, its name, and that it is a song, by whom.
      const row = document.createElement("div");
      row.className = "tile";
      row.title = [item.title, item.artist, item.album].filter(Boolean).join(" — ");
      const thumb = document.createElement("div");
      thumb.className = "thumb";
      picture(thumb, item.cover || null);
      const text = rowText(item.title, item.artist ? `Song · ${item.artist}` : "Song");
      // The small "E" before an explicit song's title, as music apps show it.
      if (item.explicit) {
        const mark = document.createElement("span");
        mark.className = "explicit";
        mark.textContent = "E";
        mark.title = "Explicit";
        mark.setAttribute("role", "img");
        mark.setAttribute("aria-label", "Explicit");
        text.firstElementChild?.prepend(mark);
      }
      row.append(thumb, text);
      const on = playOn;
      const song = { title: item.title, artist: item.artist, cover: item.cover || null, app: playOnName(on, sources?.following ?? "") };
      add(row, song, false, () => playerOpen(index, on), undefined, tiles);
    });
    list.scrollTop = 0;
    picked = results.length > 0 && text ? 0 : -1;
    if (pickAfterForget !== null) {
      picked = Math.min(pickAfterForget, results.length - 1);
      pickAfterForget = null;
    }
  }
  pick(picked, false);
  const said = byId("search-said");
  if (!text) said.textContent = "Type a song or an artist";
  else if (failed) said.textContent = "Could not search just now.";
  else if (results.length > 0) said.textContent = "↑ ↓ to choose · Enter to play";
  else if (searchBusy || typingTimer) said.textContent = "Searching…";
  else if (foundFor === text) said.textContent = `${nothingFound(foundHidden)}.`;
}

function heading(text: string): HTMLElement {
  const element = document.createElement("div");
  element.className = "results-head";
  element.textContent = text;
  return element;
}

function pick(index: number, scroll = true) {
  picked = results.length === 0 ? -1 : Math.max(0, Math.min(results.length - 1, index));
  results.forEach((result, at) => result.row.classList.toggle("picked", at === picked));
  if (scroll && picked >= 0) results[picked].row.scrollIntoView({ block: "nearest", behavior: "smooth" });
}

function choose(index: number) {
  const result = results[index];
  if (!result) return;
  pick(index, false);
  byId("search-said").textContent = "Opening…";
  startSong(result.song, result.open, (answer) => {
    byId("search-said").textContent = answer.said;
    if (answer.opened) setTimeout(() => openSearch(false), 1400);
  });
}

// ---- A song picked: its card while it starts ---------------------------------------

/** A song picked to play, and the app it is to start on. */
interface Picked {
  title: string;
  artist: string;
  cover: string | null;
  app: string;
}

let startingTimer = 0;
/** Counts the songs picked, so an answer for one picked before is let be. */
let startingCount = 0;

/** Starts `song` by `open`, showing its card over the screen until the app
 *  has answered, and a moment after; `then` hears the answer too. */
function startSong(song: Picked, open: () => Promise<OpenAnswer>, then?: (answer: OpenAnswer) => void) {
  const card = byId("starting");
  const mine = ++startingCount;
  clearTimeout(startingTimer);
  picture(byId("starting-art"), song.cover);
  byId("starting-title").textContent = song.title;
  byId("starting-artist").textContent = song.artist;
  const say = (answer: OpenAnswer | null) => {
    const now = starting(song.app, answer);
    byId("starting-said").textContent = now.pill;
    const pill = byId("starting-pill");
    pill.classList.toggle("waiting", now.waiting);
    pill.classList.toggle("trouble", now.trouble);
    return now;
  };
  say(null);
  card.classList.remove("going");
  card.hidden = false;
  restart(card, "shown");
  void open().then((answer) => {
    then?.(answer);
    if (mine !== startingCount) return;
    const now = say(answer);
    startingTimer = window.setTimeout(() => {
      card.classList.add("going");
      startingTimer = window.setTimeout(() => (card.hidden = true), 380);
    }, now.stayMs ?? 1400);
  });
}

const field = byId<HTMLInputElement>("search-field");
field.addEventListener("input", () => {
  clearTimeout(typingTimer);
  typingTimer = 0;
  const text = typed();
  if (text.length >= 2) {
    typingTimer = window.setTimeout(() => {
      typingTimer = 0;
      searchFor(typed());
    }, TYPING_PAUSE_MS);
  }
  showResults();
});
field.addEventListener("keydown", (event) => {
  if (event.key === "Escape" && field.value !== "") {
    // First what was typed goes, back to the songs heard; then the search closes.
    event.preventDefault();
    field.value = "";
    field.dispatchEvent(new Event("input"));
  } else if (event.key === "Escape") {
    openSearch(false);
  } else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
    event.preventDefault();
    pick(stepPick(picked, event.key === "ArrowDown", results.length, firstTile, TILE_COLUMNS));
  } else if (event.key === "Delete" && event.shiftKey && results[picked]?.forget) {
    // Shift+Delete forgets the song of Continue Playing chosen, as it takes
    // a suggestion out of a list in Windows; the list comes again without it.
    event.preventDefault();
    pickAfterForget = picked;
    void results[picked].forget!();
  } else if (event.key === "PageUp" || event.key === "PageDown") {
    // The first or the last song (Home and End stay the field's own).
    event.preventDefault();
    pick(event.key === "PageUp" ? 0 : results.length - 1);
  } else if (event.key === "Enter") {
    const text = typed();
    if (picked >= 0 && (results[picked].played || foundFor === text)) {
      choose(picked);
    } else if (text && foundFor !== text) {
      // Its results are not here yet: search now, and play when they come.
      clearTimeout(typingTimer);
      typingTimer = 0;
      enterFor = text;
      searchFor(text);
      showResults();
    }
  }
});
dragScroll(byId("search-results"));
dragScroll(byId("rows"));

// ---- Embers along the edges, while music plays ----------------------------------

interface Ember {
  x: number;
  y: number;
  vx: number;
  vy: number;
  life: number;
  size: number;
  /** Where in its flicker it starts. */
  phase: number;
}

const embers = (() => {
  const canvas = byId<HTMLCanvasElement>("embers");
  const context = canvas.getContext("2d")!;
  const sparks: Ember[] = [];
  let running = false;
  let frame = 0;
  let last = 0;
  let boost = 0;
  /** The video's colour (see retint), which the embers burn in. */
  let tint: [number, number, number] = [255, 150, 70];
  /** Their motion is reckoned per thirtieth of a second, drawn at every
   * frame the screen shows. */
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
        ? { x: Math.random() * w, y: h - Math.random() * 6, vx: (Math.random() - 0.5) * 0.4, vy: -0.4 - Math.random() * 0.9, life: 1, size: 0.6 + Math.random() * 1.4, phase: Math.random() * 6.3 }
        : edge < 0.8
          ? { x: edge < 0.675 ? Math.random() * 6 : w - Math.random() * 6, y: Math.random() * h, vx: (edge < 0.675 ? 1 : -1) * (0.2 + Math.random() * 0.5), vy: -0.2 - Math.random() * 0.3, life: 1, size: 0.5 + Math.random() * 1.2, phase: Math.random() * 6.3 }
          : { x: Math.random() * w, y: Math.random() * 6, vx: (Math.random() - 0.5) * 0.4, vy: 0.2 + Math.random() * 0.4, life: 1, size: 0.5 + Math.random() * 1.1, phase: Math.random() * 6.3 };
    sparks.push(spark);
  }

  function draw(now: number) {
    frame = requestAnimationFrame(draw);
    // How many thirtieths of a second this frame stands for (at most a few,
    // after a pause).
    const steps = last === 0 ? 1 : Math.min(4, (now - last) / STEP);
    last = now;
    const target = 220 + boost * 300;
    for (let i = 0; i < Math.ceil(12 * steps) && sparks.length < target; i++) spawn();
    boost *= 0.9 ** steps;
    context.setTransform(1, 0, 0, 1, 0, 0);
    context.clearRect(0, 0, canvas.width, canvas.height);
    context.setTransform(2, 0, 0, 2, 0, 0);
    context.globalCompositeOperation = "lighter";
    for (let i = sparks.length - 1; i >= 0; i--) {
      const spark = sparks[i];
      spark.x += spark.vx * steps;
      spark.y += spark.vy * steps;
      spark.life -= 0.012 * steps;
      if (spark.life <= 0) {
        sparks.splice(i, 1);
        continue;
      }
      const flicker = 0.7 + 0.3 * Math.sin(now / 70 + spark.phase);
      // Hotter (whiter) while young.
      const [r, g, b] = tint.map((part) => Math.round(part + (255 - part) * 0.45 * spark.life));
      context.fillStyle = `rgba(${r}, ${g}, ${b}, ${spark.life * flicker})`;
      context.beginPath();
      context.arc(spark.x, spark.y, spark.size, 0, Math.PI * 2);
      context.fill();
    }
  }

  return {
    resize,
    /** The colour to burn in: the video's. */
    tint(rgb: readonly number[]) {
      tint = [rgb[0], rgb[1], rgb[2]];
    },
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
        last = 0;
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
// Spotify's DJ's own button, shown while the DJ plays: pressing it presses Spotify's.
const djButton = byId("dj-button");
function showDj(on: boolean): void {
  djButton.hidden = onTv || !on;
}
djButton.addEventListener("click", () => {
  void playerDjButton().then((answer) => {
    djButton.title = answer.opened ? "DJ X" : answer.said;
  });
});
void onPlayerDj(showDj);
byId("seek").addEventListener("click", (event) => {
  const line = byId("seek").getBoundingClientRect();
  const at = fromFraction((event.clientX - line.left) / line.width, song?.length_ms ?? null);
  if (at !== null) void playerCommand("seek", at);
});
// The time under the pointer, as the line's tooltip.
byId("seek").addEventListener("pointermove", (event) => {
  const line = byId("seek").getBoundingClientRect();
  byId("seek").title = seekTip((event.clientX - line.left) / line.width, song?.length_ms ?? null);
});
// The mouse wheel over the line: five seconds a notch, up on and down back,
// as in the player. The page's own wheel (the covers, the lyrics) waits. The
// player reports where it went a moment later, so notches turned quickly go
// on from the last one.
let seekTurned = 0;
let seekWent: { at: number; when: number } | null = null;
byId("seek").addEventListener(
  "wheel",
  (event) => {
    event.preventDefault();
    event.stopPropagation();
    const length = song?.length_ms ?? null;
    if (!length) {
      seekTurned = 0;
      return;
    }
    seekTurned += event.deltaMode === WheelEvent.DOM_DELTA_LINE ? (event.deltaY * WHEEL_NOTCH) / 3 : event.deltaY;
    const now = performance.now();
    const from = seekWent && now - seekWent.when < 1500 ? seekWent.at : Math.min(positionAt(songClock, now), length);
    const at = seekWheel(seekTurned, from, length);
    if (at === null) return;
    seekTurned %= WHEEL_NOTCH;
    seekWent = { at, when: now };
    void playerCommand("seek", at);
  },
  { passive: false },
);
// From the keyboard: ← → five seconds, Page Up and Down thirty, Home to the
// start. The page's own arrow keys (the covers) wait while it has the focus.
byId("seek").addEventListener("keydown", (event) => {
  const length = song?.length_ms ?? null;
  const at = seekKey(event.key, Math.min(positionAt(songClock, performance.now()), length ?? 0), length);
  if (at === null) return;
  event.preventDefault();
  event.stopPropagation();
  void playerCommand("seek", at);
});
// ---- The volume ---------------------------------------------------------------
// How loud the app playing is in the Windows mixer, and only that app. It is
// asked for now and then (it may be changed in the mixer) and whenever the song
// or the app changes; null means the app has no sound to change yet, and the
// slider goes away. A TV's page has none: it is the computer's to change.
let volume: AppVolume | null = null;
// While the slider is being moved, and a moment after, what it is asked
// answers late: the slider is not put back by an answer from before.
let volumeTouched = 0;
let volumeAsking = 0;
const volumeBox = byId("volume");
const volumeLevel = byId("volume-level") as HTMLInputElement;
const muteButton = byId("mute");

function showVolume(next: AppVolume | null) {
  volume = next;
  volumeBox.hidden = next === null;
  if (!next) return;
  const glyph = speakerGlyph(next);
  volumeBox.classList.toggle("muted", glyph === "muted");
  volumeBox.classList.toggle("low", glyph === "low");
  const percent = Math.round(next.level * 100);
  if (document.activeElement !== volumeLevel || performance.now() - volumeTouched > 1000) {
    volumeLevel.value = String(percent);
  }
  volumeLevel.style.setProperty("--level", `${volumeLevel.value}%`);
  const said = volumeText(next, sources?.following ?? null);
  volumeLevel.title = said;
  volumeLevel.setAttribute("aria-valuetext", said);
  muteButton.setAttribute("aria-pressed", String(next.muted));
  muteButton.setAttribute("aria-label", next.muted ? "Unmute" : "Mute");
  muteButton.title = next.muted ? "Unmute (M)" : "Mute (M)";
}

function askVolume() {
  if (onTv) return;
  const asked = ++volumeAsking;
  const sentAt = performance.now();
  void playerVolume()
    .then((answer) => {
      // A newer question, or the slider moved since: this answer is old.
      if (asked !== volumeAsking || volumeTouched > sentAt) return;
      showVolume(answer);
    })
    .catch(() => showVolume(null));
}

const sendVolume = paced((wanted: AppVolume) => {
  void playerSetVolume(wanted.level, wanted.muted).then((answer) => {
    // Shown only once the slider has rested, so a drag is not pulled back.
    if (answer && performance.now() - volumeTouched > 300) showVolume(answer);
  });
}, VOLUME_SEND_MS);

function setVolume(level: number, muted: boolean) {
  if (!volume) return;
  volumeTouched = performance.now();
  volumeAsking++;
  showVolume({ level, muted });
  sendVolume({ level, muted });
}

volumeLevel.addEventListener("input", () => {
  // Turning it up from muted unmutes, as the mixer does.
  setVolume(Number(volumeLevel.value) / 100, false);
});
volumeLevel.addEventListener(
  "wheel",
  (event) => {
    event.preventDefault();
    event.stopPropagation();
    if (!volume) return;
    setVolume(wheelVolume(volume.level, event.deltaY), false);
  },
  { passive: false },
);
// The wheel over the speaker turns it too.
muteButton.addEventListener(
  "wheel",
  (event) => {
    event.preventDefault();
    event.stopPropagation();
    if (!volume) return;
    setVolume(wheelVolume(volume.level, event.deltaY), false);
  },
  { passive: false },
);
muteButton.addEventListener("click", () => {
  if (!volume) return;
  // Unmuting at nothing would still be silent: it comes back a little.
  const level = volume.muted && volume.level <= 0 ? 0.25 : volume.level;
  setVolume(level, !volume.muted);
});
if (!onTv) {
  askVolume();
  window.setInterval(() => {
    if (!document.hidden) askVolume();
  }, VOLUME_ASK_MS);
  document.addEventListener("visibilitychange", () => {
    if (!document.hidden) askVolume();
  });
}

/** Shows the lyrics or the covers, as the song and L have it. */
function showView() {
  const wanted = showsLyrics({
    onTv,
    chosen: lyricsChoice,
    lyrics: lines.length > 0 || (song?.dj ?? false),
    settled: lyricsSettled,
    showing: lyricsView,
  });
  if (wanted === lyricsView) return;
  lyricsView = wanted;
  shownLine = -2;
  peek = null;
  showLook();
  showFlow();
  showLyrics();
}
byId("lyrics-button").addEventListener("click", () => {
  // Chosen for this song; the next one follows its own lyrics again.
  lyricsChoice = !lyricsView;
  showView();
});
// ---- Arranging: every part moved and resized where you like, kept ---------

/** Where the album covers are on screen, all together; null with none showing. */
function coversSeen(): DOMRect | null {
  const boxes = Array.from(byId("flow").querySelectorAll<HTMLElement>(".card:not(.gone)"))
    .map((card) => card.getBoundingClientRect())
    .filter((box) => box.width > 0 && box.height > 0);
  if (boxes.length === 0) return null;
  const left = Math.min(...boxes.map((box) => box.left));
  const top = Math.min(...boxes.map((box) => box.top));
  const right = Math.max(...boxes.map((box) => box.right));
  const bottom = Math.max(...boxes.map((box) => box.bottom));
  return new DOMRect(left, top, right - left, bottom - top);
}

const arranger = new Arranger({
  parts: [
    { name: "clock", label: "Clock", element: document.querySelector<HTMLElement>(".rail")! },
    { name: "tools", label: "Buttons", element: document.querySelector<HTMLElement>(".tools")! },
    { name: "queue", label: "Continue Playing", element: byId("queue") },
    // The albums' element covers the screen; their frame goes round the covers.
    { name: "albums", label: "Albums", element: byId("flow"), seen: () => coversSeen() },
    { name: "dots", label: "Album dots", element: byId("dots") },
    { name: "lyrics", label: "Lyrics", element: byId("lyrics") },
    { name: "bar", label: "Media bar", element: document.querySelector<HTMLElement>(".bar")! },
  ],
  storage: localStorage,
  key: "stage.arrange",
  unit: () => stageScale,
  onEnd: () => byId("arrange-button").classList.remove("on"),
});
byId("arrange-button").addEventListener("click", () => {
  if (arranger.arranging) return;
  showSettings(false);
  byId("arrange-button").classList.add("on");
  arranger.start();
});

byId("eye").addEventListener("click", () => {
  coverHidden = !coverHidden;
  if (!onTv) keep(localStorage, CLOCK_HIDDEN_KEY, coverHidden);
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

nameKeys(document);
if (onMac) byId("sound-button").hidden = true;

/** How long the pointer rests before it hides (and, on a TV, the full-screen button fades). */
const IDLE_AFTER_MS = 3000;

// The pointer hides when it has not moved for a few seconds, so it does not
// sit on the video; moving it or clicking brings it back.
let idleTimer = 0;
const wake = () => {
  document.body.classList.remove("idle");
  clearTimeout(idleTimer);
  idleTimer = window.setTimeout(() => document.body.classList.add("idle"), IDLE_AFTER_MS);
};
addEventListener("pointermove", wake);
addEventListener("pointerdown", wake);
wake();

// Full screen, in a TV's browser (the app's own big screen already fills its
// monitor). Older TV browsers know it only by its WebKit name.
const page = document as Document & { webkitFullscreenEnabled?: boolean; webkitFullscreenElement?: Element | null; webkitExitFullscreen?: () => void };
const root = document.documentElement as HTMLElement & { webkitRequestFullscreen?: () => void };
const isFull = () => Boolean(document.fullscreenElement ?? page.webkitFullscreenElement);
if (onTv && (document.fullscreenEnabled || page.webkitFullscreenEnabled)) {
  const button = byId("fullscreen-button");
  button.hidden = false;
  button.addEventListener("click", () => {
    if (isFull()) {
      if (document.exitFullscreen) void document.exitFullscreen().catch(() => {});
      else page.webkitExitFullscreen?.();
    } else if (root.requestFullscreen) {
      void root.requestFullscreen().catch(() => {});
    } else {
      root.webkitRequestFullscreen?.();
    }
  });
  const showFull = () => {
    document.body.classList.toggle("full", isFull());
    button.title = isFull() ? "Leave full screen" : "Full screen";
  };
  document.addEventListener("fullscreenchange", showFull);
  document.addEventListener("webkitfullscreenchange", showFull);
}

// Cast: Windows' own list of TVs opens; the big screen moves to the one picked.
// Lit while it is on a TV, breathing while a TV is being picked and connects.
const CAST_LIST = onMac ? "System Settings, Displays" : "Windows' Cast list";
const castButton = byId("cast-button");
function showCast(cast: StageCast): void {
  castButton.classList.toggle("on", cast.state === "on");
  castButton.classList.toggle("looking", cast.state === "looking");
  castButton.title =
    cast.state === "on"
      ? `On ${cast.tv}. Disconnect it in ${CAST_LIST} to come back`
      : cast.state === "looking"
        ? `Pick your TV in ${CAST_LIST}`
        : "Cast to a TV";
}
castButton.addEventListener("click", () => void stageCast());
void stageCastState().then(showCast);
void onStageCast(showCast);

// The settings: everything the app can be asked to do, in a panel at the top
// right (the tray icon by the clock opens it too). Not on a TV: the settings
// are the computer's to change.
const settingsPanel = byId("settings");
const settingsButton = byId("settings-button");
function drawSettings(menu: SettingsEntry[]): void {
  // Redrawn whole on every change; the focus stays on the line it was on.
  const focused = (document.activeElement as HTMLElement | null)?.dataset.id ?? null;
  const scrolled = settingsPanel.scrollTop;
  const title = document.createElement("h2");
  title.textContent = "Settings";
  const rows = settingsRows(menu).map((row) => {
    if (row.kind === "check" || row.kind === "action") {
      const line = document.createElement("button");
      line.type = "button";
      line.className = `setting ${row.kind}`;
      line.dataset.id = row.id;
      line.disabled = !row.enabled;
      line.style.setProperty("--depth", String(row.depth));
      if (row.kind === "check") {
        line.setAttribute("role", "menuitemcheckbox");
        line.setAttribute("aria-checked", String(row.checked));
        const tick = document.createElement("span");
        tick.className = "tick";
        tick.setAttribute("aria-hidden", "true");
        line.append(tick);
      }
      line.append(row.label);
      line.addEventListener("click", () => void settingsChoose(row.id));
      return line;
    }
    const line = document.createElement(row.kind === "heading" ? "h3" : "div");
    line.className = row.kind === "heading" ? "setting-heading" : row.kind === "gap" ? "setting-gap" : "setting-text";
    line.classList.toggle("off", !row.enabled);
    line.style.setProperty("--depth", String(row.depth));
    line.textContent = row.label;
    return line;
  });
  settingsPanel.replaceChildren(title, ...rows);
  settingsPanel.scrollTop = scrolled;
  if (focused) settingsPanel.querySelector<HTMLElement>(`[data-id="${CSS.escape(focused)}"]`)?.focus();
}
/** Opens or closes the settings. */
function showSettings(on: boolean): void {
  if (on === !settingsPanel.hidden) return;
  settingsPanel.hidden = !on;
  settingsButton.classList.toggle("on", on);
  settingsButton.setAttribute("aria-expanded", String(on));
  if (on) {
    void settingsMenu().then((menu) => {
      drawSettings(menu);
      settingsPanel.querySelector<HTMLElement>("button:not([disabled])")?.focus();
    });
  } else if (settingsPanel.contains(document.activeElement)) {
    settingsButton.focus();
  }
}
// Sound: the equaliser and effects. Opening it closes what else is open
// over the shelf (its "Sound..." line in the settings opens it too).
soundSheet(() => {
  closeAlbum();
  showSettings(false);
  showKeys(false);
});
if (!onTv) {
  settingsButton.addEventListener("click", () => showSettings(settingsPanel.hidden));
  // A click anywhere else closes them.
  addEventListener("pointerdown", (event) => {
    const target = event.target as Node;
    if (!settingsPanel.hidden && !settingsPanel.contains(target) && !settingsButton.contains(target)) showSettings(false);
  });
  void onSettingsMenu((menu) => {
    if (!settingsPanel.hidden) drawSettings(menu);
    // Signing in to the music pool, or out, changes the settings too.
    checkPool();
  });
  checkPool();
  void onSettingsOpen(() => showSettings(true));
  // Asked for from the tray icon while this page was still opening.
  void settingsWanted().then((wanted) => wanted && showSettings(true));
}

/** Windows' "Animation effects" switched off: nothing moves that need not. */
const stillPlease = matchMedia("(prefers-reduced-motion: reduce)");
stillPlease.addEventListener("change", showClock);
stillPlease.addEventListener("change", showEdge);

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
  video.safe(look.safe ?? false);
  showDj(state.dj);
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
  showView();
  showLyrics();
});

void onPlayerSong((next) => {
  song = next;
  browsing = null;
  shownLine = -2;
  peek = null;
  // A new song: its lyrics are waited for a moment before the covers come.
  lyricsChoice = null;
  lyricsSettled = false;
  clearTimeout(settleTimer);
  settleTimer = window.setTimeout(() => {
    lyricsSettled = true;
    showView();
  }, LYRICS_WAIT_MS);
  showSong();
  showClock();
  showView();
  askVolume();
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
  showPlayOn();
  askVolume();
});
void onPlayerSettings((next) => {
  const safeChanged = (next.safe ?? false) !== (look?.safe ?? false);
  look = next;
  video.safe(look.safe ?? false);
  showLook();
  // The emojis beside the words change with safe mode.
  if (safeChanged) {
    shownLine = -2;
    showLyrics();
  }
});
void onPlayerHistory((rows) => {
  history = rows;
  showQueue();
  if (!byId("search").hidden) showResults();
});
void onLyricsLines((next) => {
  lines = next;
  shownLine = -2;
  peek = null;
  showView();
  showLyrics();
});
void onLyricsClock((next) => {
  // Told where the song is (every second while it plays, to keep in step):
  // the line is set again only when that is another line, so a jump in the
  // song moves it at once and keeping in step costs nothing on screen.
  lyricsClock = { position: next.position_ms, at: performance.now(), playing: next.playing };
  showLyrics();
});
void lightState().then((state) => {
  coverColours = state.palette;
  retint();
});
void onPalette((palette) => {
  coverColours = palette;
  retint();
});
void onCalm((next) => {
  calm = next;
  showClock();
});
void onPlaying(() => showClock());
void onBeat((frame) => {
  embers.beat(frame.level, frame.onset);
  edge.beat(frame);
  // The big word kicks with the beat (not when calm, or while scrolled away).
  if (frame.onset && frame.level > 0.35 && lyricsView && peek === null && !document.body.classList.contains("still")) {
    restart(byId("words"), "thump");
  }
});

// ---- Lyrics that run early or late ------------------------------------------

let nudgeTimer = 0;

/** Says `text` for a moment in the note at the top right. */
function flashNote(text: string) {
  const note = byId("nudge");
  clearTimeout(nudgeTimer);
  note.textContent = text;
  note.hidden = false;
  nudgeTimer = window.setTimeout(() => (note.hidden = true), 1600);
}

/** Moves the lyrics a step with [ or ], and says for a moment how far they are moved. */
async function nudge(byMs: number, reset = false) {
  const offset = await nudgeLyrics(byMs, reset);
  flashNote(offset === null ? "No lyrics to move" : nudgeText(offset));
}

// Keys, when the big screen has them: arrows turn the covers (or scroll the
// lyrics), "/" searches, Escape goes back; Space plays or pauses, N and P go
// to the next or previous song, L shows the lyrics, C is calm, [ and ] move
// lyrics that run early or late, and "?" lists them all. (See docs/keyboard.md.)
/** Shows or hides the list of keys. */
function showKeys(on: boolean) {
  const keys = byId("keys");
  if (on && keys.childElementCount === 0) {
    for (const [name, what] of KEY_HELP) {
      // The Sound sheet works through a program that only Windows has.
      if (onMac && what.startsWith("The Sound sheet")) continue;
      if (onMac && name.includes("Sound curve")) continue;
      const key = keyName(name);
      const kbd = document.createElement("kbd");
      kbd.textContent = key;
      const text = document.createElement("span");
      text.textContent = what;
      keys.append(kbd, text);
    }
  }
  keys.hidden = !on;
}
addEventListener("pointerdown", () => showKeys(false));
addEventListener("keydown", (event) => {
  // A TV's remote is for its own browser: nothing on the page answers keys.
  // While arranging, the keys move the parts instead (lib/arrange.ts).
  if (onTv || arranger.arranging) return;
  if (document.body.classList.contains("searching") || event.target instanceof HTMLInputElement) return;
  // Ctrl+C with nothing selected copies the song's name, "Title - Artist".
  if (event.key.toLowerCase() === "c" && mainKey(event) && !event.altKey && !otherKey(event) && !event.shiftKey) {
    const name = songName(song);
    if (name && (getSelection()?.toString() ?? "") === "") {
      event.preventDefault();
      void navigator.clipboard.writeText(name).then(() => flashNote("Copied"));
    }
    return;
  }
  if (event.key === "?") {
    event.preventDefault();
    showKeys(byId("keys").hidden);
    return;
  }
  if (event.key === "Escape" && !byId("keys").hidden) {
    showKeys(false);
    return;
  }
  // The album's songs: Esc closes them, ↑ ↓ move between them.
  if (!albumSheet.hidden && event.key === "Escape") {
    event.preventDefault();
    closeAlbum();
    return;
  }
  if (!albumSheet.hidden && (event.key === "ArrowUp" || event.key === "ArrowDown")) {
    event.preventDefault();
    const rows = Array.from(albumSheet.querySelectorAll<HTMLElement>(".album-song"));
    rows[stepRow(rows.indexOf(document.activeElement as HTMLElement), event.key === "ArrowDown", rows.length)]?.focus();
    return;
  }
  if (event.key === "Escape" && !settingsPanel.hidden) {
    showSettings(false);
    return;
  }
  // In the settings, ↑ and ↓ move between their lines.
  if (!settingsPanel.hidden && (event.key === "ArrowUp" || event.key === "ArrowDown")) {
    event.preventDefault();
    const lines = Array.from(settingsPanel.querySelectorAll<HTMLElement>("button:not([disabled])"));
    const at = lines.indexOf(document.activeElement as HTMLElement);
    lines[Math.max(0, Math.min(lines.length - 1, at + (event.key === "ArrowDown" ? 1 : -1)))]?.focus();
    return;
  }
  // Ctrl+F with Caps Lock on says "F".
  if (event.key === "/" || (event.key.toLowerCase() === "f" && mainKey(event))) {
    event.preventDefault();
    openSearch(true);
  } else if (event.key === "Escape") {
    endPeek();
  } else if (lyricsView && event.key === NUDGE_RESET_KEY) {
    event.preventDefault();
    void nudge(0, true);
  } else if (lyricsView && nudgeFor(event.key) !== null) {
    event.preventDefault();
    void nudge(nudgeFor(event.key)!);
  } else if (lyricsView && event.key.toLowerCase() === "h" && !event.ctrlKey && !event.altKey && !event.metaKey) {
    // H hides or shows the clock beside the lyrics, as the eye button does.
    event.preventDefault();
    byId("eye").click();
  } else if (lyricsView && (event.key === "ArrowUp" || event.key === "ArrowDown")) {
    peekLines(event.key === "ArrowDown" ? 1 : -1);
  } else if (!lyricsView && (event.key === "ArrowLeft" || event.key === "ArrowRight")) {
    const { current } = cards();
    browse((browsing ?? current) + (event.key === "ArrowRight" ? 1 : -1));
  } else if (!lyricsView && (event.key === "Home" || event.key === "End")) {
    // The first album, or the last.
    event.preventDefault();
    browse(event.key === "Home" ? 0 : cards().list.length - 1);
  } else if (!event.ctrlKey && !event.altKey && !event.metaKey && seekDigit(event.key, song?.length_ms ?? null) !== null) {
    // 0 to 9 go to that tenth of the song: 5 is halfway.
    event.preventDefault();
    void playerCommand("seek", seekDigit(event.key, song?.length_ms ?? null)!);
  } else if (!event.ctrlKey && !event.altKey && !event.metaKey) {
    // A focused button presses itself on Space: not twice.
    if (event.key === " " && event.target instanceof HTMLButtonElement) return;
    const key = event.key.toLowerCase();
    if (!Object.prototype.hasOwnProperty.call(SHORTCUTS, key)) return;
    // The equaliser works through a program that only Windows has.
    if (onMac && SHORTCUTS[key] === "sound-button") return;
    const button = SHORTCUTS[key];
    event.preventDefault();
    byId(button).click();
  }
});

// Every pane of glass bends the light at its edges with a lens of its own. A
// TV's browser has too little to draw with for that.
if (!onTv) {
  for (const pane of Array.from(document.querySelectorAll<HTMLElement>(".rail, .bar, .queue, .search, .keys, .settings, .peek, .round, .starting, .album, .sound"))) {
    addGlass(pane);
  }
}
