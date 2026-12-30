import { describe, expect, it } from "vitest";
import { videoFrame, videoHome, videoOrigin } from "./youtube";

const address = "https://www.youtube-nocookie.com/embed/abc?mute=1&origin=x";
const own = "http://tauri.localhost";

describe("where YouTube's player lives", () => {
  it("is right in the page when no page is served for it, as on Windows", () => {
    for (const none of [undefined, null, "", "http://evil.example:1", "http://localhost:1/x"]) {
      expect([videoHome(none), videoOrigin(own, none), videoFrame(address, none)]).toEqual([
        "https://www.youtube-nocookie.com",
        own,
        address,
      ]);
    }
  });
  it("is inside the served page on a Mac", () => {
    const home = "http://localhost:4321";
    expect([videoHome(home), videoOrigin(own, home)]).toEqual([home, home]);
    const frame = new URL(videoFrame(address, home));
    expect(frame.origin).toBe(home);
    expect(decodeURIComponent(frame.hash.slice(1))).toBe(address);
  });
});
