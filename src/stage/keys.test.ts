import { describe, expect, it } from "vitest";
import { KEY_HELP, SHORTCUTS } from "./keys";

describe("the big screen's keys", () => {
  it("lists every one-key shortcut", () => {
    const listed = KEY_HELP.map(([key]) => key.toLowerCase());
    for (const key of Object.keys(SHORTCUTS)) {
      expect(listed).toContain(key === " " ? "space" : key);
    }
  });

  it("has T show the time left, as a click on the time does", () => {
    expect(SHORTCUTS.t).toBe("bar-time");
  });

  it("lists the keys the page answers besides", () => {
    const listed = KEY_HELP.map(([key]) => key);
    for (const key of ["/ or Ctrl+F", "Ctrl+C", "Esc", "?", "[ ]", "\\", "0–9"]) expect(listed).toContain(key);
  });

  it("has E open the Sound sheet, and lists the curve's keys", () => {
    expect(SHORTCUTS.e).toBe("sound-button");
    const listed = KEY_HELP.map(([key]) => key);
    expect(listed).toContain("← → ↑ ↓ on the Sound curve");
  });

  it("lists the search's own keys", () => {
    const listed = KEY_HELP.map(([key]) => key);
    expect(listed).toContain("PgUp PgDn in the search");
    expect(listed).toContain("Shift+Del in the search");
  });
});
