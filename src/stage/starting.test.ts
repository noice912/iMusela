import { describe, expect, it } from "vitest";
import { starting } from "./starting";

describe("starting", () => {
  it("names the app while it starts, the bars moving", () => {
    expect(starting("Spotify", null)).toEqual({ pill: "Starting on Spotify", waiting: true, trouble: false, stayMs: null });
  });
  it("says it plays once it does, and goes soon", () => {
    const now = starting("Apple Music", { opened: true, said: "Playing in Apple Music." });
    expect(now.pill).toBe("Playing on Apple Music");
    expect(now.waiting).toBe(false);
    expect(now.trouble).toBe(false);
    expect(now.stayMs).toBeGreaterThan(0);
  });
  it("says what to do when it must be started by hand, and stays longer", () => {
    const now = starting("Spotify", { opened: true, said: "Opened in Spotify. Press play there." });
    expect(now.pill).toBe("Opened in Spotify. Press play there");
    expect(now.trouble).toBe(true);
    expect(now.stayMs!).toBeGreaterThan(starting("Spotify", { opened: true, said: "Playing in Spotify." }).stayMs!);
  });
  it("says why when it could not start", () => {
    expect(starting("Spotify", { opened: false, said: "Nothing is playing." }).pill).toBe("Nothing is playing");
    expect(starting("Spotify", { opened: false, said: "" }).pill).toBe("It did not start");
  });
  it("names no app it does not know", () => {
    expect(starting("  ", null).pill).toBe("Starting on your player");
  });
});
