import { describe, expect, it } from "vitest";
import { albumSaid, stepRow } from "./album";

describe("the album's songs", () => {
  it("says it is looking, then how many songs and where they play", () => {
    expect(albumSaid(null, "Spotify")).toBe("Finding the songs…");
    expect(albumSaid({ songs: 12, failed: false, hidden: 0 }, "Spotify")).toBe("12 songs · plays on Spotify");
    expect(albumSaid({ songs: 1, failed: false, hidden: 0 }, "Apple Music")).toBe("1 song · plays on Apple Music");
  });

  it("says when the songs could not be had, or there are none", () => {
    expect(albumSaid({ songs: 0, failed: true, hidden: 0 }, "Spotify")).toBe("Could not get the songs just now.");
    expect(albumSaid({ songs: 0, failed: false, hidden: 0 }, "Spotify")).toBe("No songs found for this album.");
  });

  it("says how many safe mode left out", () => {
    expect(albumSaid({ songs: 9, failed: false, hidden: 3 }, "Spotify")).toBe("9 songs · plays on Spotify · 3 explicit left out");
    expect(albumSaid({ songs: 0, failed: false, hidden: 4 }, "Spotify")).toBe("Every song is explicit · 4 explicit left out");
  });

  it("moves between the songs with the arrow keys, stopping at the ends", () => {
    expect(stepRow(-1, true, 5)).toBe(0);
    expect(stepRow(-1, false, 5)).toBe(4);
    expect(stepRow(2, true, 5)).toBe(3);
    expect(stepRow(4, true, 5)).toBe(4);
    expect(stepRow(0, false, 5)).toBe(0);
    expect(stepRow(-1, true, 0)).toBe(-1);
  });
  it("says playlist for a playlist", () => {
    expect(albumSaid({ songs: 0, failed: false, hidden: 0 }, "iMusela", "playlist")).toBe("No songs found for this playlist.");
    expect(albumSaid({ songs: 3, failed: false, hidden: 1 }, "iMusela", "playlist")).toBe("3 songs · plays in iMusela · 1 explicit left out");
  });
});
