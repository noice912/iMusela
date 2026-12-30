// Where YouTube's embedded player lives. On Windows it is a frame right in
// the app's page. On a Mac the app's pages have no web address, which YouTube
// insists on, so the frame is inside a small page the app serves to this
// computer alone (src-tauri/src/frame.rs), whose address it leaves here.

const YOUTUBE = "https://www.youtube-nocookie.com";

const served = (globalThis as { __VIDEO_HOME__?: unknown }).__VIDEO_HOME__;

/** Who the player's words come from, and where words to it go. */
export function videoHome(home: unknown = served): string {
  return typeof home === "string" && /^http:\/\/localhost:\d+$/.test(home) ? home : YOUTUBE;
}

/** The page YouTube is told it plays in. */
export function videoOrigin(own: string, home: unknown = served): string {
  const from = videoHome(home);
  return from === YOUTUBE ? own : from;
}

/** What a frame loads to show the player at `address`. */
export function videoFrame(address: string, home: unknown = served): string {
  const from = videoHome(home);
  return from === YOUTUBE ? address : `${from}/#${encodeURIComponent(address)}`;
}
