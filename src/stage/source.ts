/** The colour of the badge that says where the song plays: the app's or the site's own. */
const SOURCE_COLOURS: [string, string][] = [
  ["spotify", "#1db954"],
  ["apple", "#fa2d48"],
  ["youtube", "#ff0033"],
  ["soundcloud", "#ff5500"],
  ["amazon", "#25d1da"],
  ["bandcamp", "#1da0c3"],
];

/** Grey for anything else (a browser, a video player). */
export const OTHER_SOURCE_COLOUR = "#7c818a";

export function sourceColour(name: string): string {
  const lower = name.toLowerCase();
  return SOURCE_COLOURS.find(([key]) => lower.includes(key))?.[1] ?? OTHER_SOURCE_COLOUR;
}
