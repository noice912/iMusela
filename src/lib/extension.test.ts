// The browser extension's page script, run against a pretended page.
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import { describe, expect, it } from "vitest";

const file = (name: string) => readFileSync(new URL(`../../extension/${name}`, import.meta.url), "utf8");

/** The page of `site` with its script running; `press` is the app's button. */
function page(site: string, playing: boolean, buttons: string[]) {
  const pressed: string[] = [];
  const media = {
    paused: !playing, ended: false, currentSrc: "x", duration: 200, currentTime: 10,
    play: () => (pressed.push("media play"), Promise.resolve()),
    pause: () => void pressed.push("media pause"),
  };
  let hear: (message: unknown, sender: unknown) => void = () => {};
  const world = {
    chrome: {
      runtime: { id: "me", sendMessage: () => Promise.resolve(), onMessage: { addListener: (heard: typeof hear) => (hear = heard) } },
    },
    navigator: { mediaSession: { metadata: { title: "Song", artist: "A", album: "B" }, playbackState: playing ? "playing" : "paused" } },
    document: {
      addEventListener() {},
      documentElement: {},
      querySelectorAll: () => [media],
      querySelector: (wanted: string) => {
        const found = buttons.find((one) => wanted.split(", ").includes(one));
        return found ? { click: () => pressed.push(found) } : null;
      },
    },
    MutationObserver: class { observe() {} disconnect() {} },
    location: { hostname: "x" },
    performance, setTimeout: () => 0, clearTimeout() {}, addEventListener() {},
  };
  runInNewContext(`${file(`sites/${site}.js`)}\n${file("report.js")}`, world);
  const press = (name: string, position_ms: number | null = null, id = "me") =>
    hear({ type: "press", name, position_ms }, { id });
  return { pressed, media, press };
}

describe("the app's buttons in a browser's tab", () => {
  it("YouTube Music: next and previous are the page's, the rest its video's", () => {
    const next = "ytmusic-player-bar .next-button";
    const tab = page("youtube-music", true, [next, "ytmusic-player-bar .previous-button"]);
    tab.press("next");
    tab.press("previous");
    tab.press("toggle");
    tab.press("seek", 61_000);
    expect(tab.pressed).toEqual([next, "ytmusic-player-bar .previous-button", "media pause"]);
    expect(tab.media.currentTime).toBe(61);
  });
  it("play and pause do nothing when it is already so", () => {
    const playing = page("youtube-music", true, []);
    playing.press("play");
    const paused = page("youtube-music", false, []);
    paused.press("pause");
    expect([playing.pressed, paused.pressed]).toEqual([[], []]);
    paused.press("toggle");
    expect(paused.pressed).toEqual(["media play"]);
  });
  it("only the extension itself may press", () => {
    const tab = page("youtube-music", true, []);
    tab.press("pause", null, "someone else");
    expect(tab.pressed).toEqual([]);
  });
  it("a button the page does not have presses nothing", () => {
    const tab = page("amazon-music", true, []);
    tab.press("next");
    expect(tab.pressed).toEqual([]);
  });
});
