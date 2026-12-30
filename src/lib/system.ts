// Which computer the page runs on, for the few words and keys that differ:
// a Mac's Command key does what Ctrl does on Windows. Pure, apart from asking
// the browser once.

export const onMac = typeof navigator !== "undefined" && /\bMacintosh\b/.test(navigator.userAgent);

interface Keys {
  ctrlKey: boolean;
  metaKey: boolean;
}

/** Whether the key that makes a shortcut is held: Ctrl, or Command on a Mac. */
export function mainKey(event: Keys, mac = onMac): boolean {
  return mac ? event.metaKey : event.ctrlKey;
}

/** The other one of the two: with it held, it is not our shortcut. */
export function otherKey(event: Keys, mac = onMac): boolean {
  return mac ? event.ctrlKey : event.metaKey;
}

/** A key's name as this computer's keyboard has it: "Ctrl+F" is "⌘F" on a Mac. */
export function keyName(text: string, mac = onMac): string {
  return mac ? text.replace(/Ctrl\+/g, "⌘") : text;
}

/** Puts the keys named in the page's tooltips in this computer's words. */
export function nameKeys(root: ParentNode, mac = onMac): void {
  if (!mac) return;
  for (const part of Array.from(root.querySelectorAll<HTMLElement>('[title*="Ctrl+"]'))) {
    part.title = keyName(part.title, mac);
    part.setAttribute("aria-keyshortcuts", (part.getAttribute("aria-keyshortcuts") ?? "").replace("Control+", "Meta+"));
  }
}
