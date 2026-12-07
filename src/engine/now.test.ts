import { describe, expect, it } from "vitest";
import { embedAddress, hear, START, worthTelling } from "./now";

describe("the in-app player", () => {
  it("plays when YouTube plays or is filling its buffer, and not otherwise", () => {
    expect(hear(START, { playerState: 1 }).playing).toBe(true);
    expect(hear(START, { playerState: 3 }).playing).toBe(true);
    for (const state of [-1, 0, 2, 5]) expect(hear({ ...START, playing: true }, { playerState: state }).playing).toBe(false);
  });
  it("keeps what it knew when YouTube says only part of it", () => {
    const now = hear(START, { playerState: 1, currentTime: 61.5, duration: 320 });
    expect(now).toEqual({ playing: true, positionMs: 61_500, durationMs: 320_000, ended: false });
    expect(hear(now, { currentTime: 62 })).toEqual({ ...now, positionMs: 62_000 });
    expect(hear(now, { duration: 0 }).durationMs).toBe(320_000);
  });
  it("knows when the song has ended", () => {
    expect(hear({ ...START, playing: true }, { playerState: 0 }).ended).toBe(true);
    expect(hear({ ...START, ended: true }, { playerState: 1 }).ended).toBe(false);
  });
  it("tells the app when playing starts or stops, the length is learnt, or the place jumps", () => {
    const playing = { playing: true, positionMs: 10_000, durationMs: 200_000, ended: false };
    expect(worthTelling(START, playing, 0)).toBe(true);
    expect(worthTelling(playing, { ...playing, playing: false }, 0)).toBe(true);
    expect(worthTelling({ ...playing, durationMs: null }, playing, 0)).toBe(true);
    // A second later, a second further on: nothing new.
    expect(worthTelling(playing, { ...playing, positionMs: 11_000 }, 1_000)).toBe(false);
    // Sought ahead.
    expect(worthTelling(playing, { ...playing, positionMs: 90_000 }, 1_000)).toBe(true);
    // Paused, the place stands still.
    const paused = { ...playing, playing: false };
    expect(worthTelling(paused, { ...paused }, 5_000)).toBe(false);
  });
  it("asks YouTube's own player for the video, with sound unless muted", () => {
    const address = new URL(embedAddress("dQw4w9WgXcQ", { muted: false, origin: "http://tauri.localhost" }));
    expect(address.origin + address.pathname).toBe("https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ");
    expect(address.searchParams.get("enablejsapi")).toBe("1");
    expect(address.searchParams.get("autoplay")).toBe("1");
    expect(address.searchParams.get("mute")).toBe("0");
    expect(address.searchParams.get("origin")).toBe("http://tauri.localhost");
    expect(new URL(embedAddress("dQw4w9WgXcQ", { muted: true, origin: "x" })).searchParams.get("mute")).toBe("1");
  });
});
