// The big screen's settings panel: everything the tray icon's menu used to
// hold, as the app sends it (src-tauri/src/tray.rs). Pure: the list in, rows out.

import type { SettingsEntry } from "../lib/events";

/** One row of the panel. */
export type SettingsRow = {
  kind: "heading" | "text" | "check" | "action" | "gap";
  label: string;
  /** What is sent back when the row is clicked; empty for headings, words and gaps. */
  id: string;
  enabled: boolean;
  checked: boolean;
  /** 0 at the top, 1 under a heading, and so on. */
  depth: number;
};

/** The rows for `entries`, a group's lines under its heading; a group that is
 * off greys out every line in it. */
export function settingsRows(entries: SettingsEntry[], depth = 0, enabled = true): SettingsRow[] {
  return entries.flatMap((entry): SettingsRow[] => {
    const row = { id: "", label: "", enabled, checked: false, depth };
    switch (entry.kind) {
      case "gap":
        return [{ ...row, kind: "gap" }];
      case "text":
        return [{ ...row, kind: "text", label: entry.label }];
      case "action":
        return [{ ...row, kind: "action", id: entry.id, label: entry.label, enabled: enabled && entry.enabled }];
      case "check":
        return [
          { ...row, kind: "check", id: entry.id, label: entry.label, enabled: enabled && entry.enabled, checked: entry.checked },
        ];
      case "group": {
        const on = enabled && entry.enabled;
        return [{ ...row, kind: "heading", label: entry.label, enabled: on }, ...settingsRows(entry.items, depth + 1, on)];
      }
    }
  });
}
