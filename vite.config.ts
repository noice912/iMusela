import { defineConfig } from "vite";
import { resolve } from "node:path";

export default defineConfig({
  // Pages live under src/, so a page at src/stage/index.html is served as stage/index.html.
  root: "src",
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  build: {
    outDir: "../dist",
    emptyOutDir: true,
    rollupOptions: {
      input: {
        lyrics: resolve(import.meta.dirname, "src/lyrics/index.html"),
        player: resolve(import.meta.dirname, "src/player/index.html"),
        wallpaper: resolve(import.meta.dirname, "src/wallpaper/index.html"),
        welcome: resolve(import.meta.dirname, "src/welcome/index.html"),
        stage: resolve(import.meta.dirname, "src/stage/index.html"),
        engine: resolve(import.meta.dirname, "src/engine/index.html"),
      },
    },
  },
});
