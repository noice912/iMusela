import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { chosenPlayOn, PLAY_ON, playOnName, searchHint } from "./playon";

describe("playon", () => {
  it("knows each app by its word, and nothing else", () => {
    expect(chosenPlayOn("spotify")).toBe("spotify");
    expect(chosenPlayOn("youtube-music")).toBe("youtube-music");
    expect(chosenPlayOn("tidal")).toBeNull();
    expect(chosenPlayOn(null)).toBeNull();
    expect(new Set(PLAY_ON.map((app) => app.key)).size).toBe(PLAY_ON.length);
  });
  it("names the app chosen, else the one followed", () => {
    expect(playOnName("apple-music", "Spotify")).toBe("Apple Music");
    expect(playOnName(null, "Spotify")).toBe("Spotify");
    expect(playOnName(null, " ")).toBe("your player");
  });
  it("says in the field what it searches", () => {
    expect(searchHint("soundcloud", "Spotify")).toBe("Search SoundCloud");
    expect(searchHint(null, "Apple Music")).toBe("Search Apple Music");
    expect(searchHint(null, "")).toBe("Search for a song");
  });
  it("has the same apps as the app itself, in the same order", () => {
    const rust = readFileSync(new URL("../../core/src/open/mod.rs", import.meta.url), "utf8");
    const line = /pub const PLAY_ON: \[&str; \d+\] = \[([^\]]*)\]/.exec(rust);
    expect(line).not.toBeNull();
    const keys = [...line![1].matchAll(/"([^"]+)"/g)].map((match) => match[1]);
    expect(keys).toEqual(PLAY_ON.map((app) => app.key));
  });
});
