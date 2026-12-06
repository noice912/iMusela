import { describe, expect, it } from "vitest";
import { pieces, progress, revealed, sungBefore } from "./words";

describe("pieces", () => {
  it("makes the longest word the big one, with the words around it small", () => {
    expect(pieces("'Cause maybe her")).toEqual([
      { text: "'Cause", role: "lead" },
      { text: "maybe", role: "hero" },
      { text: "her", role: "tail" },
    ]);
  });
  it("counts letters only, and gives a tie to the later word", () => {
    expect(pieces("baby girl").map((p) => p.role)).toEqual(["lead", "hero"]);
    expect(pieces("tell me").map((p) => p.role)).toEqual(["hero", "tail"]);
  });
  it("writes words in brackets by hand, as the backing voice", () => {
    expect(pieces("Stay close (stay)")).toEqual([
      { text: "Stay", role: "lead" },
      { text: "close", role: "hero" },
      { text: "stay", role: "script" },
    ]);
  });
  it("never makes a bracketed word the big one", () => {
    expect(pieces("oh (whatever)").find((p) => p.role === "hero")?.text).toBe("oh");
  });
  it("gives nothing for an empty line", () => {
    expect(pieces("   ")).toEqual([]);
  });
});

describe("progress", () => {
  const lines = [
    { at_ms: 1000, text: "a" },
    { at_ms: 3000, text: "b" },
  ];
  it("is how far through its own line the song is", () => {
    expect(progress(lines, 0, 2000)).toBe(0.5);
  });
  it("lets the last line last four seconds", () => {
    expect(progress(lines, 1, 5000)).toBe(0.5);
  });
  it("stays between 0 and 1", () => {
    expect(progress(lines, 0, 500)).toBe(0);
    expect(progress(lines, 0, 9000)).toBe(1);
  });
});

describe("revealed", () => {
  it("shows the first word at once and every word by two thirds of the line", () => {
    expect(revealed(3, 0)).toBe(1);
    expect(revealed(3, 0.34)).toBe(2);
    expect(revealed(3, 0.67)).toBe(3);
    expect(revealed(3, 1)).toBe(3);
  });
});

describe("sungBefore", () => {
  const sung = ["One", "", "Two", "Three", "Four", "Five"].map((text, at) => ({ at_ms: at * 1000, text }));
  it("keeps the lines before, oldest first, at most so many", () => {
    expect(sungBefore(sung, 5, 3)).toEqual(["Two", "Three", "Four"]);
  });
  it("skips the pauses between verses", () => {
    expect(sungBefore(sung, 3, 3)).toEqual(["One", "Two"]);
  });
  it("has nothing before the first line, or before the song starts", () => {
    expect(sungBefore(sung, 0, 3)).toEqual([]);
    expect(sungBefore(sung, -1, 3)).toEqual([]);
  });
  it("takes a line past the end as after the last", () => {
    expect(sungBefore(sung, 99, 2)).toEqual(["Four", "Five"]);
  });
});
