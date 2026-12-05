import { describe, expect, it } from "vitest";
import { settingsRows } from "./settings";
import type { SettingsEntry } from "../lib/events";

const menu: SettingsEntry[] = [
  { kind: "text", label: "Following: Spotify - Levitating" },
  {
    kind: "group",
    label: "Light",
    enabled: true,
    items: [
      { kind: "check", id: "light", label: "On", enabled: true, checked: true },
      { kind: "gap" },
      { kind: "text", label: "Calm mode" },
      { kind: "check", id: "calm:auto", label: "Always", enabled: true, checked: false },
    ],
  },
  {
    kind: "group",
    label: "Lyrics size, side and lines",
    enabled: false,
    items: [{ kind: "check", id: "lyrics-small", label: "Small", enabled: true, checked: true }],
  },
  { kind: "check", id: "safe-mode", label: "Safe mode for kids", enabled: true, checked: false },
  { kind: "gap" },
  { kind: "action", id: "quit", label: "Quit", enabled: true },
];

describe("the settings panel", () => {
  it("lays the settings out as rows, a group's lines under its heading", () => {
    expect(settingsRows(menu).map((row) => [row.kind, row.label, row.depth])).toEqual([
      ["text", "Following: Spotify - Levitating", 0],
      ["heading", "Light", 0],
      ["check", "On", 1],
      ["gap", "", 1],
      ["text", "Calm mode", 1],
      ["check", "Always", 1],
      ["heading", "Lyrics size, side and lines", 0],
      ["check", "Small", 1],
      ["check", "Safe mode for kids", 0],
      ["gap", "", 0],
      ["action", "Quit", 0],
    ]);
  });

  it("keeps each line's id and tick", () => {
    const on = settingsRows(menu).find((row) => row.id === "light");
    expect(on).toMatchObject({ kind: "check", checked: true, enabled: true });
    expect(settingsRows(menu).find((row) => row.id === "quit")).toMatchObject({ kind: "action", checked: false });
  });

  it("greys out every line of a group that is off", () => {
    const small = settingsRows(menu).find((row) => row.id === "lyrics-small");
    expect(small?.enabled).toBe(false);
    expect(settingsRows(menu).find((row) => row.label === "Lyrics size, side and lines")?.enabled).toBe(false);
  });

  it("shows nothing for no settings", () => {
    expect(settingsRows([])).toEqual([]);
  });
});
