// Builds the search server for `cf deploy --prebuilt`, without a dev server.
//
// The Worker is one file with no imports, so building it is only taking its
// TypeScript types away (Node does that itself) and writing it, with the
// Worker's settings from cloudflare.config.ts, where cf reads a build from.
// (The Cloudflare Vite plugin would do the same, but it starts the Workers
// runtime to do it, and on this computer that runtime never answers.)

import { mkdir, readFile, writeFile } from "node:fs/promises";
import { stripTypeScriptTypes } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { loadAndParseConfig } from "@cloudflare/config";
import {
  cleanBuildOutputDir,
  getWorkerBundleDir,
  writeRootConfig,
  writeWorkerConfig,
} from "@cloudflare/build-output-utils";

const root = dirname(fileURLToPath(import.meta.url));
const context = { isPreview: false, mode: undefined };

const { result } = await loadAndParseConfig(join(root, "cloudflare.config.ts"), context);
if (!result.success) {
  throw new Error(`cloudflare.config.ts is not valid: ${result.error}`);
}
const worker = result.data.worker;
if (!worker?.name || !worker?.compatibilityDate) {
  throw new Error("cloudflare.config.ts did not give a Worker name and compatibility date");
}

const source = await readFile(join(root, "src", "index.ts"), "utf8");
if (/^\s*import\s/m.test(source)) {
  throw new Error("src/index.ts imports something now: it needs a real bundler");
}
const code = stripTypeScriptTypes(source, { mode: "strip" });

await cleanBuildOutputDir(root);
const bundle = getWorkerBundleDir(root);
await mkdir(bundle, { recursive: true });
// The tests import the handler's parts by name; the Worker shows only its
// handler, so the runtime is not handed those as entrypoints.
await writeFile(join(bundle, "search.js"), code);
await writeFile(join(bundle, "index.js"), 'export { default } from "./search.js";\n');
await writeWorkerConfig({
  root,
  config: { name: worker.name, compatibilityDate: worker.compatibilityDate },
  manifest: {
    type: "complete",
    mainModule: "index.js",
    modules: { "index.js": { type: "esm" }, "search.js": { type: "esm" } },
  },
});
await writeRootConfig({
  root,
  buildContext: context,
  producer: { name: "app-name-search build.mjs", version: "1" },
});
console.log(`built ${worker.name} into .cloudflare/output`);
