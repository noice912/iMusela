// Everything the pages hear from, and ask of, the app. The names and shapes
// here must match what the Rust side sends (src-tauri/src/feed.rs, lyrics.rs and player.rs).

import { invoke as askApp, isTauri } from "@tauri-apps/api/core";
import { listen as hearApp, type UnlistenFn } from "@tauri-apps/api/event";

// ---- In the app's windows, or in a TV's browser ------------------------------
// In the app's own windows the pages talk to it directly. The big screen can
// also be opened in a TV's browser over the home network (src-tauri/src/link.rs):
// there the same questions go to the app as requests, and what it tells the
// page arrives as server-sent events.

/** True when the page is in a TV's browser rather than one of the app's windows. */
export const onTv = !isTauri();

/** What only the computer's big screen does; on the TV, answered here. */
const ANSWERED_HERE: Record<string, unknown> = {
  player_typing: null,
  // The pool's playlists are the computer's own: not on a TV.
  player_pool: false,
  stage_cast: null,
  stage_cast_state: { state: "off" },
  stage_close: null,
  settings_menu: [],
  settings_wanted: false,
  settings_choose: null,
};

function invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!onTv) return askApp<T>(command, args);
  if (command in ANSWERED_HERE) return Promise.resolve(ANSWERED_HERE[command] as T);
  return fetch(`/api/call/${command}`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(args ?? {}),
  }).then((answer) => {
    if (!answer.ok) throw new Error(`${command}: ${answer.status}`);
    return answer.json() as Promise<T>;
  });
}

let events: EventSource | null = null;
/** One line from the app for the whole page. If it drops (the computer went
 * to sleep, say), the page starts again once the app answers, so nothing it
 * shows is stale. */
function appEvents(): EventSource {
  if (events) return events;
  const source = new EventSource("/api/events");
  let dropped = false;
  source.addEventListener("error", () => {
    dropped = true;
  });
  source.addEventListener("open", () => {
    if (dropped) location.reload();
  });
  events = source;
  return source;
}

function listen<T>(name: string, handler: (event: { payload: T }) => void): Promise<UnlistenFn> {
  if (!onTv) return hearApp<T>(name, handler);
  const source = appEvents();
  const heard = (event: Event) => handler({ payload: JSON.parse((event as MessageEvent<string>).data) as T });
  source.addEventListener(name, heard);
  return Promise.resolve(() => source.removeEventListener(name, heard));
}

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
  look: LyricsLook;
}

/** How the lyrics on the desktop look, as chosen in the tray. */
export interface LyricsLook {
  /** How many times the medium size the lines are drawn. */
  scale: number;
  side: "left" | "middle" | "right";
  /** How many lines are shown: the one being sung, and up to two before it. */
  lines: 1 | 2 | 3;
  /** They go while the music is paused (otherwise they dim). */
  hide_paused: boolean;
  /** Safe mode is on, so grown-up words get no emoji. */
  safe: boolean;
}

/** A new size or side chosen in the tray. */
export function onLyricsLook(handler: (look: LyricsLook) => void): Promise<UnlistenFn> {
  return listen<LyricsLook>("lyrics:look", (event) => handler(event.payload));
}

/** The lyrics of the song and where it is right now; asked once when the lyrics window opens. */
export function lyricsState(): Promise<LyricsState> {
  return invoke<LyricsState>("lyrics_state");
}

/**
 * Moves the song's lyrics `byMs` later (earlier when less than nothing), for
 * lyrics that run early or late; remembered for the song. Answers how far
 * they are moved now, or null when there are no lyrics to move.
 */
export function nudgeLyrics(byMs: number, reset = false): Promise<number | null> {
  return invoke<number | null>("nudge_lyrics", { byMs, reset });
}

/** Asked from the tray: show the lyrics' frame, to move and resize them. */
export function onLyricsArrange(handler: () => void): Promise<UnlistenFn> {
  return listen<null>("lyrics:arrange", () => handler());
}

/** Done arranging the lyrics: their window lets every click through again. */
export function lyricsArranged(): Promise<void> {
  return invoke<void>("lyrics_arranged");
}

/** The lyrics changed (another song, usually). An empty list means there are none. */
export function onLyricsLines(handler: (lines: LyricLine[]) => void): Promise<UnlistenFn> {
  return listen<LyricLine[]>("lyrics:lines", (event) => handler(event.payload));
}

/** The song started, stopped or jumped. Between these the page keeps time by itself. */
export function onLyricsClock(handler: (clock: LyricsClock) => void): Promise<UnlistenFn> {
  return listen<LyricsClock>("lyrics:clock", (event) => handler(event.payload));
}

/** How much of the player is showing: a slim tab, the bar, or the bar with a panel above it. */
export type PlayerShape = "handle" | "bar" | "card";

export interface PlayerSong {
  title: string;
  artist: string;
  album: string;
  /** Null when the player does not say how long the song is. */
  length_ms: number | null;
  /** The cover as a picture address the page can show as it is; null when there is none. */
  cover: string | null;
  /** Spotify's DJ talking between songs, not a song. */
  dj: boolean;
}

/** Where the song is at the moment this arrives, and whether it is moving. */
export interface PlayerClock {
  position_ms: number;
  playing: boolean;
}

export interface PlayerAlbum {
  title: string;
  year: number | null;
  cover: string;
}

/** The artist's albums, oldest first, and which of them the song is from. */
export interface PlayerAlbums {
  albums: PlayerAlbum[];
  current: number | null;
}

/** The switches the player shows, and whether its window is real glass. */
export interface PlayerSettings {
  light: boolean;
  /** The light around the big screen as a ragged edge with sparks; missing in older answers. */
  sparks?: boolean;
  lyrics: boolean;
  icon: boolean;
  fullscreen: boolean;
  /** Calm chosen always. */
  calm: boolean;
  glass: boolean;
  /** Safe mode, for children: no music video and no grown-up emojis. */
  safe: boolean;
  /** The clock counts to 24, as Windows' own does. */
  hours24: boolean;
  /** When the sleep timer pauses, in milliseconds since 1970; null unless minutes were chosen. */
  sleep_until_ms: number | null;
  /** The sleep timer pauses at the end of the song. */
  sleep_end_of_song: boolean;
  /** The sleep timer has paused the music, and it has not played since. */
  sleep_done: boolean;
}

export type PlayerSwitch = "light" | "lyrics" | "icon" | "fullscreen" | "calm";

export interface PlayerSource {
  id: string;
  /** The app, and what it is playing. */
  name: string;
  chosen: boolean;
}

export interface PlayerSources {
  sources: PlayerSource[];
  /** True when the app picks the source by itself. */
  automatic: boolean;
  /** The app being followed, in a word or two. */
  following: string;
}

export interface PlayerState {
  song: PlayerSong | null;
  clock: PlayerClock;
  albums: PlayerAlbums;
  settings: PlayerSettings;
  sources: PlayerSources;
  shape: PlayerShape;
  /** Whether Spotify's DJ is on, with its own button to show. */
  dj: boolean;
}

/** Everything the player shows; asked once when its window opens. */
export function playerState(): Promise<PlayerState> {
  return invoke<PlayerState>("player_state");
}

/** Presses a button of the followed player. `positionMs` is only for "seek". */
/** How loud the followed app plays in the Windows mixer, 0 to 1, and whether it is muted. */
export interface AppVolume {
  level: number;
  muted: boolean;
}

/** How loud the followed app plays; null while it has no sound to change. */
export function playerVolume(): Promise<AppVolume | null> {
  return invoke<AppVolume | null>("player_volume");
}

/** Sets how loud the followed app plays (only that app); answers how it is now. */
export function playerSetVolume(level: number, muted: boolean): Promise<AppVolume | null> {
  return invoke<AppVolume | null>("player_set_volume", { level, muted });
}

export function playerCommand(
  name: "play" | "pause" | "toggle" | "next" | "previous" | "seek",
  positionMs?: number,
): Promise<void> {
  return invoke("player_command", { name, positionMs: positionMs ?? null });
}

/** Asks for the window to become this shape. */
export function playerShape(shape: PlayerShape): Promise<void> {
  return invoke("player_shape", { shape });
}

/** Follows this source; null lets the app pick. */
export function playerSource(id: string | null): Promise<void> {
  return invoke("player_source", { id });
}

/** Switches a feature on or off. */
export function playerSetting(name: PlayerSwitch, on: boolean): Promise<void> {
  return invoke("player_setting", { name, on });
}

/** The mouse came over this window or left it. Only a Mac says so, where a
 * page does not notice by itself while another app is in front. */
export function onHover(handler: (inside: boolean) => void): Promise<UnlistenFn> {
  return listen<boolean>("hover", (event) => handler(event.payload));
}

export function onPlayerSong(handler: (song: PlayerSong | null) => void): Promise<UnlistenFn> {
  return listen<PlayerSong | null>("player:song", (event) => handler(event.payload));
}

/** The song started, stopped or jumped. Between these the page keeps time by itself. */
export function onPlayerClock(handler: (clock: PlayerClock) => void): Promise<UnlistenFn> {
  return listen<PlayerClock>("player:clock", (event) => handler(event.payload));
}

export function onPlayerAlbums(handler: (albums: PlayerAlbums) => void): Promise<UnlistenFn> {
  return listen<PlayerAlbums>("player:albums", (event) => handler(event.payload));
}

export function onPlayerSettings(handler: (settings: PlayerSettings) => void): Promise<UnlistenFn> {
  return listen<PlayerSettings>("player:settings", (event) => handler(event.payload));
}

export function onPlayerSources(handler: (sources: PlayerSources) => void): Promise<UnlistenFn> {
  return listen<PlayerSources>("player:sources", (event) => handler(event.payload));
}

/** A song found by searching. */
export interface FoundSong {
  title: string;
  artist: string;
  album: string;
  /** A small picture on Apple's picture servers; empty when there is none. */
  cover: string;
  /** Marked explicit by the catalogue. */
  explicit: boolean;
}

export interface SearchAnswer {
  songs: FoundSong[];
  /** True when the catalogue could not be asked (no internet, say). */
  failed: boolean;
  /** How many songs found Safe mode left out, as explicit. */
  hidden: number;
}

/** One of the friend's playlists from the music pool. */
export interface PlaylistRow {
  name: string;
  /** How many songs, and whose. */
  under: string;
  /** Its picture; empty when there is none. */
  cover: string;
}

export interface PlaylistsAnswer {
  playlists: PlaylistRow[];
  /** True when the pool or Spotify could not be asked. */
  failed: boolean;
}

/** Whether the friend is signed in to the music pool. */
export function playerPool(): Promise<boolean> {
  return invoke<boolean>("player_pool");
}

/** The friend's playlists, Liked Songs first. */
export function playerPlaylists(): Promise<PlaylistsAnswer> {
  return invoke<PlaylistsAnswer>("player_playlists");
}

/** The songs of the playlist at `index` of the list. */
export function playerPlaylist(index: number): Promise<SearchAnswer> {
  return invoke<SearchAnswer>("player_playlist", { index });
}

/** Plays the playlist opened in iMusela, from its song at `index`. */
export function playerPlaylistOpen(index: number): Promise<OpenAnswer> {
  return invoke<OpenAnswer>("player_playlist_open", { index });
}

/** A song that was listened to, for Continue Playing. */
export interface PlayedSong {
  title: string;
  artist: string;
  /** The app it played in, by name. */
  app: string;
  /** The cover the player showed while it played, as a picture address; null when there was none. */
  cover: string | null;
  /** When it was last heard, in milliseconds since 1970; 0 when not known. */
  at_ms: number;
}

export interface OpenAnswer {
  opened: boolean;
  /** What to tell the user, in a few words. */
  said: string;
}

/** Searches for songs, to play on the app `on` (see playon.ts), or the one
 *  listened on. Only `text` leaves the computer, and only when this is called. */
export function playerSearch(text: string, on: string | null = null): Promise<SearchAnswer> {
  return invoke<SearchAnswer>("player_search", { text, on });
}

/** The songs of the album called `title` by `artist`, in the album's order. */
export function playerAlbum(title: string, artist: string): Promise<SearchAnswer> {
  return invoke<SearchAnswer>("player_album", { title, artist });
}

/** Plays song `index` of the album last asked for, in the app `on`, or the one listened on. */
export function playerAlbumOpen(index: number, on: string | null = null): Promise<OpenAnswer> {
  return invoke<OpenAnswer>("player_album_open", { index, on });
}

/** Opens the search result at `index` in the app `on`, or the one listened on. */
export function playerOpen(index: number, on: string | null = null): Promise<OpenAnswer> {
  return invoke<OpenAnswer>("player_open", { index, on });
}

/** Starts Spotify's DJ in Spotify. */
export function playerDj(): Promise<OpenAnswer> {
  return invoke<OpenAnswer>("player_dj");
}

/** What was listened to, newest first. */
export function playerHistory(): Promise<PlayedSong[]> {
  return invoke<PlayedSong[]>("player_history");
}

/** Opens the song at `index` of Continue Playing in the app it played in. */
export function playerResume(index: number): Promise<OpenAnswer> {
  return invoke<OpenAnswer>("player_resume", { index });
}

/** Forgets the song at `index` of Continue Playing, shown as `title`. The list comes again. */
export function playerForget(index: number, title: string): Promise<void> {
  return invoke("player_forget", { index, title });
}

/** Says whether the search field is open; only then may the player take the keyboard. */
export function playerTyping(on: boolean): Promise<void> {
  return invoke("player_typing", { on });
}

/** Spotify's DJ came on or went off. */
export function onPlayerDj(handler: (on: boolean) => void): Promise<UnlistenFn> {
  return listen<boolean>("player:dj", (event) => handler(event.payload));
}

/** Presses Spotify's own DJ button. */
export function playerDjButton(): Promise<OpenAnswer> {
  return invoke<OpenAnswer>("player_dj_button");
}

export function onPlayerHistory(handler: (songs: PlayedSong[]) => void): Promise<UnlistenFn> {
  return listen<PlayedSong[]>("player:history", (event) => handler(event.payload));
}

/** What a wallpaper window shows. */
export interface WallpaperState {
  /** The cover made tiny and soft, as a data: address; null without one. */
  cover: string | null;
  playing: boolean;
  calm: boolean;
  /** Debug builds only: one flat test colour. */
  test: boolean;
}

/** What to show; asked once when a wallpaper window opens. */
export function wallpaperState(): Promise<WallpaperState> {
  return invoke<WallpaperState>("wallpaper_state");
}

/** The song, its playing or the calm mode changed. */
export function onWallpaperState(handler: (state: WallpaperState) => void): Promise<UnlistenFn> {
  return listen<WallpaperState>("wallpaper:state", (event) => handler(event.payload));
}

/** What the first-run welcome shows. */
export interface WelcomeState {
  start_with_windows: boolean;
  /** The browser extension's folder came with the app. */
  has_extension: boolean;
}

export function welcomeState(): Promise<WelcomeState> {
  return invoke<WelcomeState>("welcome_state");
}

/** Switches starting with Windows; answers whether it is on now. */
export function welcomeStartup(on: boolean): Promise<boolean> {
  return invoke<boolean>("welcome_startup", { on });
}

/** Opens the extension's folder in Explorer; answers whether it could. */
export function welcomeExtension(): Promise<boolean> {
  return invoke<boolean>("welcome_extension");
}

export function welcomeClose(): Promise<void> {
  return invoke("welcome_close");
}

/** The big screen's collapse button: it goes away (switched off, or off the only monitor). */
/** A music video on YouTube, and its picture's shape (width over height). */
export interface StageVideo {
  id: string;
  shape: number;
  /** The colours of its frames from a quarter, half and three quarters
   * through; null for a frame with no vivid colour. Possibly empty. */
  colours?: (Palette | null)[];
}

/** A video's colours as it plays: one frame's every `every_ms` (0: spread
 * evenly over the video), null for a frame with no vivid colour. */
export interface VideoTimeline {
  every_ms: number;
  colours: (Palette | null)[];
}

/** The colours of video `id` as it plays, or null when it has none to give. */
export function stageVideoTimeline(id: string): Promise<VideoTimeline | null> {
  return invoke("stage_video_timeline", { id });
}

/** The song's music videos, best first; empty when none were found. */
export function stageVideo(title: string, artist: string): Promise<StageVideo[]> {
  return invoke("stage_video", { title, artist });
}

export function stageClose(): Promise<void> {
  return invoke("stage_close");
}

/** Stops the sleep timer (its countdown on the big screen was clicked). */
export function stageSleepOff(): Promise<void> {
  return invoke("stage_sleep_off");
}

/** Casting the big screen to a TV: off, waiting for one to be picked, or on one. */
export type StageCast = { state: "off" } | { state: "looking" } | { state: "on"; tv: string };

/** Opens Windows' list of TVs nearby; the big screen moves to the one picked. */
export function stageCast(): Promise<void> {
  return invoke("stage_cast");
}

export function stageCastState(): Promise<StageCast> {
  return invoke("stage_cast_state");
}

export function onStageCast(handler: (cast: StageCast) => void): Promise<UnlistenFn> {
  return listen<StageCast>("stage:cast", (event) => handler(event.payload));
}

// ---- The settings, on the big screen -------------------------------------------

/** One line of the settings (`Entry` in src-tauri/src/tray.rs). */
export type SettingsEntry =
  | { kind: "text"; label: string }
  | { kind: "action"; id: string; label: string; enabled: boolean }
  | { kind: "check"; id: string; label: string; enabled: boolean; checked: boolean }
  | { kind: "group"; label: string; enabled: boolean; items: SettingsEntry[] }
  | { kind: "gap" };

/** Every setting, in order. Asking counts as showing them. */
export function settingsMenu(): Promise<SettingsEntry[]> {
  return invoke("settings_menu");
}

/** Whether the tray icon asked for the settings before this page was there to hear it. */
export function settingsWanted(): Promise<boolean> {
  return invoke("settings_wanted");
}

/** Does what the line with `id` says. */
export function settingsChoose(id: string): Promise<void> {
  return invoke("settings_choose", { id });
}

/** The settings changed: all of them again. */
export function onSettingsMenu(handler: (menu: SettingsEntry[]) => void): Promise<UnlistenFn> {
  return listen<SettingsEntry[]>("settings-menu", (event) => handler(event.payload));
}

/** The tray icon was clicked: show the settings. */
export function onSettingsOpen(handler: () => void): Promise<UnlistenFn> {
  return listen<null>("settings-open", () => handler());
}

// ---- The Sound sheet, on the big screen ------------------------------------------
// The equaliser and effects, which Equalizer APO applies (src-tauri/src/sound.rs).

export type EqMode = "ten" | "thirty-one";

/** One of the 10 bands: its centre and its gain. */
export interface SoundBand {
  hz: number;
  db: number;
}

/** One filter, as Equalizer APO takes it. */
export interface SoundFilter {
  kind: "peaking" | "low-shelf" | "high-shelf";
  hz: number;
  db: number;
  q: number;
}

/** The five effects, each 0 to 100 (0 is off). */
export interface SoundEffects {
  bass: number;
  fidelity: number;
  ambience: number;
  surround: number;
  dynamic: number;
}

export interface SoundPreset {
  name: string;
  mode: EqMode;
  bands: SoundBand[];
  third_octave: number[];
  effects: SoundEffects;
}

/** Everything the sheet keeps (`Sound` in core/src/sound/mod.rs). */
export interface Sound {
  device: string | null;
  eq_on: boolean;
  mode: EqMode;
  bands: SoundBand[];
  third_octave: number[];
  effects: SoundEffects;
  /** The preset loaded last, while nothing has changed since. */
  preset: string | null;
  own_presets: SoundPreset[];
  /** Also play on's switch. */
  also_on: boolean;
  /** The outputs Also play on has been told about, in the order ticked. */
  also_outputs: AlsoOutput[];
}

/** An output Also play on copies to, kept while unticked or away. */
export interface AlsoOutput {
  id: string;
  /** Its name when last seen. */
  name: string;
  ticked: boolean;
  /** 0 to 500. */
  delay_ms: number;
  /** 0 to 100. */
  volume: number;
}

/** How a ticked output is doing. */
export interface RouteStatus {
  id: string;
  name: string;
  state: "playing" | "starting" | "trying-again" | "not-connected" | "cant-play";
  /** Why it can't have the copy, for "cant-play". */
  reason: string | null;
}

/** A playback device that is on. */
export interface SoundOutput {
  id: string;
  name: string;
  channels: number;
  rate: number;
  virtual_device: boolean;
}

export interface SoundView {
  sound: Sound;
  outputs: SoundOutput[];
  /** Equalizer APO: not installed, not on the chosen device, or ready. */
  apo: "missing" | "not-attached" | "ready";
  /** RigControl's own equaliser: on, and whether it can be started from. */
  rigcontrol: { on: boolean; importable: boolean };
  /** The built-in presets' names. */
  presets: string[];
  /** Why the last change or write failed, while it still does. */
  problem: string | null;
  /** The effects as filters, for the curve. */
  fx: { effects: SoundFilter[] };
  also: {
    /** The outputs it can copy to: every real one but the source, by name. */
    choices: SoundOutput[];
    statuses: RouteStatus[];
    /** While switched on but not playing: why. */
    why_not: string | null;
    notes: string[];
  };
}

export type SoundChange =
  | { kind: "device"; id: string }
  | { kind: "eq-on"; on: boolean }
  | { kind: "mode"; mode: EqMode }
  | { kind: "band"; index: number; hz?: number; db: number }
  | { kind: "third-octave"; index: number; db: number }
  | { kind: "effect"; name: keyof SoundEffects; level: number }
  | { kind: "preset"; name: string }
  | { kind: "save-preset"; name: string }
  | { kind: "delete-preset"; name: string }
  | { kind: "import-rig-control" }
  | { kind: "also-on"; on: boolean }
  | { kind: "also-output"; id: string; name?: string; ticked?: boolean; delay_ms?: number; volume?: number };

/** The sheet as it is now, the devices looked up again. */
export function soundState(): Promise<SoundView> {
  return invoke("sound_state");
}

/** One change from the sheet; the answer is the sheet after it. */
export function soundChange(change: SoundChange): Promise<SoundView> {
  return invoke("sound_change", { change });
}

/** The sheet changed (here, or by a reset of the settings). */
export function onSoundChanged(handler: (view: SoundView) => void): Promise<UnlistenFn> {
  return listen<SoundView>("sound-changed", (event) => handler(event.payload));
}

/** The settings' "Sound..." line was clicked: show the sheet. */
export function onSoundOpen(handler: () => void): Promise<UnlistenFn> {
  return listen<null>("sound-open", () => handler());
}

// ---- The in-app player (src-tauri/src/engine.rs) -----------------------------

/** A song to play in iMusela: its videos on YouTube, best first, to try in turn. */
export interface EngineSong {
  ids: string[];
  title: string;
  artist: string;
  album: string;
  durationMs: number | null;
  /** A test copy plays without sound. */
  muted: boolean;
}

/** What the in-app player says about its song. */
export interface EngineReport {
  title: string;
  artist: string;
  album: string;
  durationMs: number | null;
  positionMs: number;
  playing: boolean;
  /** The song has played to its end, so the next of the list may start. */
  ended: boolean;
}

/** The song waiting for the player as its window opens, if any. */
export function engineReady(): Promise<EngineSong | null> {
  return invoke<EngineSong | null>("engine_ready");
}

/** Tells the app where the song is; null when none of its videos would play. */
export function engineReport(report: EngineReport | null): Promise<void> {
  return invoke<void>("engine_report", { report });
}

/** Video `id` would not play outside YouTube and was skipped. */
export function engineSkipped(id: string): Promise<void> {
  return invoke<void>("engine_skipped", { id });
}

export function onEnginePlay(handler: (song: EngineSong) => void): Promise<UnlistenFn> {
  return listen<EngineSong>("engine:play", (event) => handler(event.payload));
}

/** A button pressed for the in-app player: play, pause, toggle, next, previous or seek. */
export interface EngineCommand {
  name: string;
  positionMs: number | null;
}

export function onEngineCommand(handler: (command: EngineCommand) => void): Promise<UnlistenFn> {
  return listen<EngineCommand>("engine:command", (event) => handler(event.payload));
}
