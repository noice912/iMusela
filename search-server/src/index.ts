// iMusela's search server: Spotify's song search for the desktop app, so a
// picked song can be played in Spotify itself. It runs Spotify's search with
// the app's own key (no one signs in), and keeps that key and its token here:
// the desktop app only ever sees songs.
//
// It answers one address, GET /spotify/search?q=<what was typed>, with
// { songs: [{ id, title, artist, album, cover, explicit }] }. Nothing is written down
// about who asked or what.

export interface Env {
  SPOTIFY_CLIENT_ID?: string;
  SPOTIFY_CLIENT_SECRET?: string;
}

export interface Song {
  id: string;
  title: string;
  artist: string;
  album: string;
  /** A small cover on Spotify's picture server; empty when there is none to trust. */
  cover: string;
  /** Marked explicit by Spotify (the app leaves these out in safe mode). */
  explicit: boolean;
}

/** Spotify gives at most ten results a search to apps like this one. */
export const MOST_SONGS = 10;
/** How many searches one address may make in a minute. */
export const SEARCHES_A_MINUTE = 30;
const MOST_WORDS = 200;
const MOST_NAME = 200;
/** How long a search's answer is kept, in seconds. */
const KEEP_FOR = 3600;
const TOKEN = "https://accounts.spotify.com/api/token";
const SEARCH = "https://api.spotify.com/v1/search";

type Fetch = (input: RequestInfo | URL, init?: RequestInit) => Promise<Response>;

interface Deps {
  fetch: Fetch;
  now: () => number;
  /** Where answers are kept between searches; none in tests. */
  cache?: Cache;
}

const isId = (id: unknown): id is string => typeof id === "string" && /^[0-9A-Za-z]{22}$/.test(id);
const name = (value: unknown) => (typeof value === "string" ? value.trim().slice(0, MOST_NAME) : "");
const isCover = (url: unknown): url is string =>
  typeof url === "string" && /^https:\/\/i\.scdn\.co\/image\/[0-9A-Za-z]+$/.test(url);

/** The songs in Spotify's answer to a track search, in its order. */
export function songsFrom(answer: unknown): Song[] {
  const items = (answer as { tracks?: { items?: unknown } } | null)?.tracks?.items;
  if (!Array.isArray(items)) return [];
  const songs: Song[] = [];
  for (const item of items) {
    const track = item as Record<string, any> | null;
    if (!track || !isId(track.id) || !name(track.name)) continue;
    const artists = Array.isArray(track.artists) ? track.artists.map((one: any) => name(one?.name)).filter(Boolean) : [];
    const images: any[] = Array.isArray(track.album?.images) ? track.album.images : [];
    // The smallest picture is plenty for a row in a list.
    const smallest = [...images].filter((image) => isCover(image?.url)).sort((a, b) => (a.width ?? 0) - (b.width ?? 0))[0];
    songs.push({
      id: track.id,
      title: name(track.name),
      artist: artists.join(", ").slice(0, MOST_NAME),
      album: name(track.album?.name),
      cover: smallest ? smallest.url : "",
      explicit: track.explicit === true,
    });
    if (songs.length === MOST_SONGS) break;
  }
  return songs;
}

function reply(status: number, body: unknown, keep = 0): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: {
      "content-type": "application/json; charset=utf-8",
      "cache-control": keep ? `public, max-age=${keep}` : "no-store",
      "x-content-type-options": "nosniff",
    },
  });
}

export function createHandler(deps: Deps) {
  let token: { value: string; until: number } | null = null;
  // Searches by address in the current minute; forgotten each minute.
  let minute = -1;
  let counts = new Map<string, number>();

  async function getToken(env: Env): Promise<string | null> {
    if (token && deps.now() < token.until) return token.value;
    const response = await deps.fetch(TOKEN, {
      method: "POST",
      headers: {
        authorization: `Basic ${btoa(`${env.SPOTIFY_CLIENT_ID}:${env.SPOTIFY_CLIENT_SECRET}`)}`,
        "content-type": "application/x-www-form-urlencoded",
      },
      body: "grant_type=client_credentials",
    });
    if (!response.ok) return null;
    const body = (await response.json()) as { access_token?: unknown; expires_in?: unknown };
    if (typeof body.access_token !== "string") return null;
    const seconds = typeof body.expires_in === "number" ? body.expires_in : 3600;
    // A minute early, so a token never runs out on the way.
    token = { value: body.access_token, until: deps.now() + (seconds - 60) * 1000 };
    return token.value;
  }

  function tooOften(address: string): boolean {
    const now = Math.floor(deps.now() / 60_000);
    if (now !== minute) {
      minute = now;
      counts = new Map();
    }
    const count = (counts.get(address) ?? 0) + 1;
    counts.set(address, count);
    return count > SEARCHES_A_MINUTE;
  }

  return async function handle(request: Request, env: Env): Promise<Response> {
    const url = new URL(request.url);
    if (request.method !== "GET" || url.pathname !== "/spotify/search") return reply(404, { error: "not found" });
    const words = (url.searchParams.get("q") ?? "").trim().slice(0, MOST_WORDS);
    if (!words) return reply(200, { songs: [] });
    if (!env.SPOTIFY_CLIENT_ID || !env.SPOTIFY_CLIENT_SECRET) return reply(503, { error: "not set up" });
    if (tooOften(request.headers.get("cf-connecting-ip") ?? "")) return reply(429, { error: "too many searches" });

    // The same words, however they were written, are one search.
    const key = new Request(`https://search.cache/spotify?q=${encodeURIComponent(words.toLowerCase())}`);
    const kept = deps.cache ? await deps.cache.match(key) : undefined;
    if (kept) return kept;

    const search = new URL(SEARCH);
    search.searchParams.set("q", words);
    search.searchParams.set("type", "track");
    search.searchParams.set("limit", String(MOST_SONGS));
    for (let attempt = 0; attempt < 2; attempt++) {
      const bearer = await getToken(env);
      if (!bearer) return reply(502, { error: "spotify refused the key" });
      const response = await deps.fetch(search, { headers: { authorization: `Bearer ${bearer}` } });
      if (response.status === 401) {
        token = null;
        continue;
      }
      if (response.status === 429) return reply(503, { error: "spotify is busy" });
      if (!response.ok) return reply(502, { error: "spotify failed" });
      const answer = reply(200, { songs: songsFrom(await response.json()) }, KEEP_FOR);
      if (deps.cache) await deps.cache.put(key, answer.clone());
      return answer;
    }
    return reply(502, { error: "spotify refused the token" });
  };
}

let handler: ReturnType<typeof createHandler> | null = null;

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    // Workers give every Worker one shared cache, `caches.default`.
    const cache = (caches as unknown as { default: Cache }).default;
    handler ??= createHandler({ fetch: (input, init) => fetch(input, init), now: () => Date.now(), cache });
    return handler(request, env);
  },
};
