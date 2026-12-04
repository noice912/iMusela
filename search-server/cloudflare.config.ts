import { defineConfig } from "cf/config";

import * as entrypoint from "./src/index.ts" with { type: "cf-worker" };

export default defineConfig({
  worker: {
    name: "app-name-search",
    entrypoint,
    compatibilityDate: "2026-12-01",
  },
});
