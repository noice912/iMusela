import { describe, expect, it } from "vitest";
import { lineAt, positionAt, showing, untilNext, type Line, type SongClock } from "./lines";

const SONG: Line[] = [
  { at_ms: 10_000, text: "First" },
  { at_ms: 14_000, text: "Second" },
  { at_ms: 18_000, text: "Third" },
  { at_ms: 22_000, text: "" },
  { at_ms: 40_000, text: "After the break" },
  { at_ms: 44_000, text: "Last" },
];

describe("where the song is", () => {
  const playing: SongClock = { position: 10_000, at: 5_000, playing: true };
  const paused: SongClock = { position: 10_000, at: 5_000, playing: false };

  it("runs on from the last report while the song plays", () => {
    expect(positionAt(playing, 5_000)).toBe(10_000);
    expect(positionAt(playing, 7_500)).toBe(12_500);
  });

  it("stands still while the song is paused", () => {
    expect(positionAt(paused, 60_000)).toBe(10_000);
  });
});

describe("which line is being sung", () => {
  it("is none before the first line", () => {
    expect(lineAt(SONG, 0)).toBe(-1);
    expect(lineAt(SONG, 9_999)).toBe(-1);
  });

  it("is a line from the moment it starts until the next one starts", () => {
    expect(lineAt(SONG, 10_000)).toBe(0);
    expect(lineAt(SONG, 13_999)).toBe(0);
    expect(lineAt(SONG, 14_000)).toBe(1);
    expect(lineAt(SONG, 30_000)).toBe(3);
  });

  it("stays on the last line to the end", () => {
    expect(lineAt(SONG, 44_000)).toBe(5);
    expect(lineAt(SONG, 999_000)).toBe(5);
  });

  it("is an earlier line after a seek backwards", () => {
    expect(lineAt(SONG, 41_000)).toBe(4);
    expect(lineAt(SONG, 15_000)).toBe(1);
  });

  it("is none when there are no lyrics", () => {
    expect(lineAt([], 5_000)).toBe(-1);
  });

  it("finds the right line among many", () => {
    const many: Line[] = Array.from({ length: 500 }, (_, i) => ({ at_ms: i * 1000, text: `${i}` }));
    for (const position of [0, 1, 999, 1000, 250_500, 499_000, 600_000]) {
      expect(lineAt(many, position)).toBe(Math.min(499, Math.floor(position / 1000)));
    }
  });
});

describe("how long until the line changes", () => {
  it("is the time to the first line before the song's words begin", () => {
    expect(untilNext(SONG, 4_000)).toBe(6_000);
  });

  it("is the time to the next line during a line", () => {
    expect(untilNext(SONG, 10_000)).toBe(4_000);
    expect(untilNext(SONG, 15_500)).toBe(2_500);
  });

  it("is nothing after the last line has started", () => {
    expect(untilNext(SONG, 44_000)).toBeNull();
    expect(untilNext(SONG, 90_000)).toBeNull();
    expect(untilNext([], 0)).toBeNull();
  });
});

describe("what is on screen", () => {
  it("is nothing before the first line", () => {
    expect(showing(SONG, -1)).toEqual([]);
  });

  it("is the line being sung, then the one or two before it, oldest last", () => {
    expect(showing(SONG, 0)).toEqual([{ index: 0, text: "First", age: 0 }]);
    expect(showing(SONG, 1)).toEqual([
      { index: 1, text: "Second", age: 0 },
      { index: 0, text: "First", age: 1 },
    ]);
    expect(showing(SONG, 2)).toEqual([
      { index: 2, text: "Third", age: 0 },
      { index: 1, text: "Second", age: 1 },
      { index: 0, text: "First", age: 2 },
    ]);
  });

  it("is nothing during a pause in the singing", () => {
    expect(showing(SONG, 3)).toEqual([]);
  });

  it("does not reach back across a pause", () => {
    expect(showing(SONG, 4)).toEqual([{ index: 4, text: "After the break", age: 0 }]);
    expect(showing(SONG, 5)).toEqual([
      { index: 5, text: "Last", age: 0 },
      { index: 4, text: "After the break", age: 1 },
    ]);
  });
});
