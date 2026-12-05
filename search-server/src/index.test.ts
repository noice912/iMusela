import { describe, expect, it, vi } from "vitest";
import { createHandler, songsFrom, MOST_SONGS, SEARCHES_A_MINUTE } from "./index";

const ENV = { SPOTIFY_CLIENT_ID: "id", SPOTIFY_CLIENT_SECRET: "secret" };
const ID = "4cOdK2wGLETKBW3PvgPWqT";

function track(id: string, name: string, cover = "https://i.scdn.co/image/ab67616d00004851aaaa") {
  return {
    id,
    name,
    artists: [{ name: "Calvin Harris" }, { name: "Example" }],
    album: {
      name: "18 Months",
      images: [
        { url: "https://i.scdn.co/image/big", width: 640, height: 640 },
        { url: cover, width: 64, height: 64 },
      ],
    },
  };
}

function answer(items: unknown[]) {
  return { tracks: { items } };
}

function json(body: unknown, status = 200) {
  return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
}

/** A Spotify that gives a token and then the answer `items`, counting what is asked. */
function spotify(items: unknown[], searchStatus: number[] = []) {
  const asked: string[] = [];
  const fetch = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
    const url = String(input);
    asked.push(url);
    if (url === "https://accounts.spotify.com/api/token") {
      expect(init?.method).toBe("POST");
      expect(new Headers(init?.headers).get("authorization")).toBe(`Basic ${btoa("id:secret")}`);
      return json({ access_token: `token${asked.length}`, token_type: "Bearer", expires_in: 3600 });
    }
    const status = searchStatus.shift() ?? 200;
    return status === 200 ? json(answer(items)) : json({ error: { status } }, status);
  });
  return { fetch, asked };
}

function ask(words: string | null, from = "203.0.113.5", path = "/spotify/search") {
  const url = new URL(`https://search.example.workers.dev${path}`);
  if (words !== null) url.searchParams.set("q", words);
  return new Request(url, { headers: { "cf-connecting-ip": from } });
}

describe("a Spotify answer", () => {
  it("gives each song its id, names and small cover", () => {
    expect(songsFrom(answer([track(ID, "We'll Be Coming Back (feat. Example)")]))).toEqual([
      {
        id: ID,
        title: "We'll Be Coming Back (feat. Example)",
        artist: "Calvin Harris, Example",
        album: "18 Months",
        cover: "https://i.scdn.co/image/ab67616d00004851aaaa",
        explicit: false,
      },
    ]);
  });

  it("says which songs Spotify marks explicit", () => {
    const loud = { ...track(ID, "Loud"), explicit: true };
    const odd = { ...track(ID, "Odd"), explicit: "yes" };
    expect(songsFrom(answer([loud, odd])).map((song) => song.explicit)).toEqual([true, false]);
  });

  it("leaves out anything that is not a plain track id, and covers from elsewhere", () => {
    const elsewhere = track(ID, "Good");
    elsewhere.album.images = [
      { url: "https://evil.example/x.jpg", width: 64, height: 64 },
      { url: "https://i.scdn.co/image/x?y=1", width: 300, height: 300 },
    ];
    const songs = songsFrom(
      answer([
        track("not an id!", "Bad"),
        track("short", "Bad"),
        elsewhere,
        null,
        { id: ID },
      ]),
    );
    expect(songs).toEqual([expect.objectContaining({ id: ID, title: "Good", cover: "" })]);
  });

  it("keeps at most ten songs and long names short", () => {
    const many = Array.from({ length: 30 }, () => track(ID, "x".repeat(1000)));
    const songs = songsFrom(answer(many));
    expect(songs).toHaveLength(MOST_SONGS);
    expect(songs[0].title).toHaveLength(200);
  });

  it("gives nothing for an answer of the wrong shape", () => {
    expect(songsFrom(null)).toEqual([]);
    expect(songsFrom({ tracks: "no" })).toEqual([]);
  });
});

describe("the search server", () => {
  it("asks Spotify for tracks with only the words typed", async () => {
    const { fetch, asked } = spotify([track(ID, "Song")]);
    const handle = createHandler({ fetch, now: () => 0 });
    const response = await handle(ask("calvin harris"), ENV);
    expect(response.status).toBe(200);
    expect(await response.json()).toEqual({ songs: [expect.objectContaining({ id: ID })] });
    const search = new URL(asked[1]);
    expect(search.origin + search.pathname).toBe("https://api.spotify.com/v1/search");
    expect(Object.fromEntries(search.searchParams)).toEqual({ q: "calvin harris", type: "track", limit: "10" });
  });

  it("keeps its token until it runs out", async () => {
    let now = 0;
    const { fetch, asked } = spotify([]);
    const handle = createHandler({ fetch, now: () => now });
    await handle(ask("a"), ENV);
    await handle(ask("b"), ENV);
    expect(asked.filter((url) => url.includes("accounts.spotify.com"))).toHaveLength(1);
    now = 3600 * 1000;
    await handle(ask("c"), ENV);
    expect(asked.filter((url) => url.includes("accounts.spotify.com"))).toHaveLength(2);
  });

  it("gets a new token once when Spotify refuses the old one", async () => {
    const { fetch, asked } = spotify([track(ID, "Song")], [401]);
    const handle = createHandler({ fetch, now: () => 0 });
    const response = await handle(ask("a"), ENV);
    expect(response.status).toBe(200);
    expect(asked.filter((url) => url.includes("accounts.spotify.com"))).toHaveLength(2);
  });

  it("says when it is busy or Spotify fails", async () => {
    const handle = createHandler({ fetch: spotify([], [429]).fetch, now: () => 0 });
    expect((await handle(ask("a"), ENV)).status).toBe(503);
    const broken = createHandler({ fetch: spotify([], [500]).fetch, now: () => 0 });
    expect((await broken(ask("a"), ENV)).status).toBe(502);
  });

  it("answers nothing typed with no songs, without asking Spotify", async () => {
    const { fetch } = spotify([]);
    const handle = createHandler({ fetch, now: () => 0 });
    const response = await handle(ask("   "), ENV);
    expect(await response.json()).toEqual({ songs: [] });
    expect(fetch).not.toHaveBeenCalled();
  });

  it("says when it has not been set up", async () => {
    const handle = createHandler({ fetch: spotify([]).fetch, now: () => 0 });
    expect((await handle(ask("a"), {})).status).toBe(503);
  });

  it("answers only its one address", async () => {
    const handle = createHandler({ fetch: spotify([]).fetch, now: () => 0 });
    expect((await handle(ask("a", undefined, "/"), ENV)).status).toBe(404);
    expect((await handle(ask("a", undefined, "/spotify/token"), ENV)).status).toBe(404);
    const post = new Request("https://x.workers.dev/spotify/search?q=a", { method: "POST" });
    expect((await handle(post, ENV)).status).toBe(404);
  });

  it("lets each address search only so often", async () => {
    const handle = createHandler({ fetch: spotify([]).fetch, now: () => 0 });
    for (let n = 0; n < SEARCHES_A_MINUTE; n++) {
      expect((await handle(ask(`a${n}`), ENV)).status).toBe(200);
    }
    expect((await handle(ask("again"), ENV)).status).toBe(429);
    expect((await handle(ask("someone else", "198.51.100.7"), ENV)).status).toBe(200);
  });

  it("sends at most 200 letters of what was typed", async () => {
    const { fetch, asked } = spotify([]);
    const handle = createHandler({ fetch, now: () => 0 });
    await handle(ask("y".repeat(500)), ENV);
    expect(new URL(asked[1]).searchParams.get("q")).toHaveLength(200);
  });
});
