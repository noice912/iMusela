import { describe, expect, it } from "vitest";
import { showsLyrics, type ViewNow } from "./view";

const now = (over: Partial<ViewNow>): ViewNow => ({
  onTv: false,
  chosen: null,
  lyrics: false,
  settled: true,
  showing: false,
  ...over,
});

describe("whether the big screen shows the lyrics", () => {
  it("shows them by itself when the song has them", () => {
    expect(showsLyrics(now({ lyrics: true }))).toBe(true);
  });

  it("shows the covers when the song has none", () => {
    expect(showsLyrics(now({ lyrics: false, showing: true }))).toBe(false);
  });

  it("stays as it is while a new song's lyrics are still being looked for", () => {
    expect(showsLyrics(now({ lyrics: false, settled: false, showing: true }))).toBe(true);
    expect(showsLyrics(now({ lyrics: false, settled: false, showing: false }))).toBe(false);
  });

  it("keeps what L chose for the song, lyrics or not", () => {
    expect(showsLyrics(now({ chosen: false, lyrics: true }))).toBe(false);
    expect(showsLyrics(now({ chosen: true, lyrics: false }))).toBe(true);
  });

  it("always shows them on a TV", () => {
    expect(showsLyrics(now({ onTv: true, chosen: false, lyrics: false }))).toBe(true);
  });
});
