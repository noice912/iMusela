# App Name's search server

A tiny Cloudflare Worker that runs Spotify's song search for the desktop app,
so a song picked in the app's search plays in Spotify itself. Nobody signs in:
it uses the app's own Spotify key, which stays here and never goes into the
app. It answers one address, `GET /spotify/search?q=<what was typed>`.

## Set it up (once)

1. **Make the Spotify key.** At <https://developer.spotify.com/dashboard>
   (your account needs Spotify Premium), choose **Create app**. Any name;
   redirect URI `http://127.0.0.1:8888/callback` (it is never used); tick
   **Web API**. Open the app's **Settings** and copy the **Client ID** and
   **Client secret**.
2. **Write them here**, in a file named `secrets.json` in this folder (it is
   ignored by git, never commit it):

   ```json
   { "SPOTIFY_CLIENT_ID": "paste the client id", "SPOTIFY_CLIENT_SECRET": "paste the secret" }
   ```

3. **Deploy**, from this folder:

   ```powershell
   npm install
   npx cf auth login
   npm run deploy
   ```

   `npx cf auth login` opens Cloudflare in the browser: approve it there.
   The deploy prints the Worker's address, something like
   `https://app-name-search.<your-name>.workers.dev`. (A Cloudflare account
   that has never had a Worker may first be asked to pick its
   `workers.dev` name.)
4. **Check it** by opening
   `https://app-name-search.<your-name>.workers.dev/spotify/search?q=calvin%20harris`
   in a browser: it should list songs.
5. **Build the app with that address**, so search uses it:

   ```powershell
   $env:APP_SEARCH_SERVER = "https://app-name-search.<your-name>.workers.dev"
   npm run release
   ```

## Limits

- Ten songs a search, Spotify's limit for apps in development mode.
- Each search is kept for an hour, and each address may search 30 times a
  minute, so no one can use up the key's quota.
- If the Worker is not set up or fails, the app searches Apple's catalogue as
  before.

## How it is built

`npm run deploy` runs `build.mjs`, which takes the TypeScript types out of
`src/index.ts` (Node does this itself) and writes the Worker where cf reads
a build from (`.cloudflare/output/`), then `cf deploy --prebuilt` uploads it
with the two secrets. There is no Vite or Wrangler: the Worker is one file
with no imports, and the Cloudflare Vite plugin hung on this computer
starting the Workers runtime. If `src/index.ts` ever imports something, the
build stops and says so.

## Tests

```powershell
npx vitest run --root search-server
```
