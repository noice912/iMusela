import { describe, expect, it } from "vitest";
import { KEY_HELP, SHORTCUTS } from "./keys";

describe("the big screen's keys", () => {
  it("lists every one-key shortcut", () => {
    const listed = KEY_HELP.map(([key]) => key.toLowerCase());
    for (const key of Object.keys(SHORTCUTS)) {
      expect(listed).toContain(key === " " ? "space" : key);
    }
  });

  it("lists the keys the page answers besides", () => {
    const listed = KEY_HELP.map(([key]) => key);
    for (const key of ["/", "Esc", "?", "[ ]", "\\"]) expect(listed).toContain(key);
  });
});
