// The in-app player: a window of iMusela's own, never shown, in which
// YouTube's embedded player plays the song's video with its sound. The app
// says what to play and which button was pressed; the page says where the
// song is.

import { engineReady, engineReport, engineSkipped, onEngineCommand, onEnginePlay, type EngineCommand, type EngineSong } from "../lib/events";
import { videoFrame, videoHome, videoOrigin } from "../lib/youtube";
import { embedAddress, hear, START, worthTelling, type Heard, type Now } from "./now";

const HOME = videoHome();
const place = document.getElementById("player")!;
let song: EngineSong | null = null;
/** The videos still to try, should the one playing refuse. */
let ids: string[] = [];
let frame: HTMLIFrameElement | null = null;
/** The video in the frame. */
let playingId = "";
let now: Now = START;
let told: Now = START;
let toldAt = 0;

function send(func: string, args: unknown[] = []) {
  frame?.contentWindow?.postMessage(JSON.stringify({ event: "command", func, args, id: 1, channel: "widget" }), HOME);
}

function tell(force = false) {
  if (!song) return;
  const at = performance.now();
  if (!force && !worthTelling(told, now, at - toldAt)) return;
  told = now;
  toldAt = at;
  void engineReport({
    title: song.title,
    artist: song.artist,
    album: song.album,
    durationMs: now.durationMs ?? song.durationMs,
    positionMs: now.positionMs,
    playing: now.playing,
    ended: now.ended,
  });
}

/** The next of the song's videos; when none is left, the song is given up. */
function tryNext() {
  frame?.remove();
  frame = null;
  now = START;
  const id = ids.shift();
  playingId = id ?? "";
  if (!song || !id) {
    song = null;
    void engineReport(null);
    return;
  }
  frame = document.createElement("iframe");
  frame.src = videoFrame(embedAddress(id, { muted: song.muted, origin: videoOrigin(location.origin) }));
  frame.allow = "autoplay; encrypted-media";
  frame.referrerPolicy = "strict-origin-when-cross-origin";
  frame.addEventListener("load", () => {
    frame?.contentWindow?.postMessage(JSON.stringify({ event: "listening", id: 1, channel: "widget" }), HOME);
  });
  place.append(frame);
}

function play(next: EngineSong) {
  song = next;
  ids = [...next.ids];
  tryNext();
}

function press({ name, positionMs }: EngineCommand) {
  if (!frame) return;
  const resume = () => {
    if (now.ended) send("seekTo", [0, true]);
    send("playVideo");
  };
  if (name === "play") resume();
  else if (name === "pause") send("pauseVideo");
  else if (name === "toggle") (now.playing ? send("pauseVideo") : resume());
  // With nothing queued, previous starts the song again and next stops it.
  else if (name === "previous") send("seekTo", [0, true]);
  else if (name === "next") send("pauseVideo");
  else if (name === "seek" && positionMs !== null) {
    send("seekTo", [positionMs / 1000, true]);
    now = { ...now, positionMs };
    tell(true);
  }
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
    send(song?.muted ? "mute" : "unMute");
    send("playVideo");
  } else if (data.event === "onError") {
    // Not allowed outside YouTube, or gone: the next one.
    void engineSkipped(playingId);
    tryNext();
  } else if (data.event === "infoDelivery" || data.event === "onStateChange") {
    const info = (data.event === "onStateChange" ? { playerState: data.info } : data.info) as Heard | undefined;
    if (!info) return;
    now = hear(now, info);
    tell();
  }
});

void onEnginePlay(play);
void onEngineCommand(press);
void engineReady().then((waiting) => {
  if (waiting) play(waiting);
});
