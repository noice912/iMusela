import { describe, expect, it } from "vitest";
import { OTHER_SOURCE_COLOUR, sourceColour } from "./source";

describe("the badge's colour", () => {
  it("is each app's and site's own", () => {
    expect(sourceColour("Spotify")).toBe("#1db954");
    expect(sourceColour("Apple Music")).toBe("#fa2d48");
    expect(sourceColour("YouTube Music")).toBe("#ff0033");
    expect(sourceColour("SoundCloud")).toBe("#ff5500");
    expect(sourceColour("Amazon Music")).toBe("#25d1da");
    expect(sourceColour("Bandcamp")).toBe("#1da0c3");
  });

  it("is grey for anything else, or nothing", () => {
    expect(sourceColour("Chrome")).toBe(OTHER_SOURCE_COLOUR);
    expect(sourceColour("")).toBe(OTHER_SOURCE_COLOUR);
  });
});
