// What a search says when it shows no songs.

/** "Nothing found", or, when Safe mode left every song out, why the list is empty. */
export function nothingFound(hidden: number): string {
  if (hidden <= 0) return "Nothing found";
  return hidden === 1 ? "Safe mode hid the 1 song found (explicit)" : `Safe mode hid the ${hidden} songs found (explicit)`;
}
