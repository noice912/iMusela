import { describe, expect, it } from "vitest";
import { songName } from "./name";

describe("songName", () => {
  it("is the title and the artist, as the tray icon's tooltip says them", () => {
    expect(songName({ title: "Levitating", artist: "Dua Lipa", dj: false })).toBe("Levitating - Dua Lipa");
  });
  it("is the title alone when no artist is known", () => {
    expect(songName({ title: "Untitled", artist: " ", dj: false })).toBe("Untitled");
  });
  it("is nothing without a song, a title, or while the DJ talks", () => {
    expect(songName(null)).toBe("");
    expect(songName({ title: "", artist: "Someone", dj: false })).toBe("");
    expect(songName({ title: "DJ", artist: "Spotify", dj: true })).toBe("");
  });
});
