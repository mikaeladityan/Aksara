#!/usr/bin/env node
// Resolve only the illustrations selected for the current design decision.
import { existsSync } from "node:fs";
import { basename, join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { cacheDirectory, ensureMedia, mediaMode, mediaPacks, preferNode } from "./lib/media.mjs";

const root = fileURLToPath(new URL("../", import.meta.url));
const usage = "Usage: node scripts/media.mjs [--offline] <android|web> <filename> [filename ...]";

async function main() {
  const { positionals, values } = parseArgs({ allowPositionals: true, options: {
    offline: { type: "boolean" }, help: { type: "boolean", short: "h" },
  } });
  if (values.help) return console.log(usage);
  const [platform, ...files] = positionals;
  const pack = mediaPacks(root).find(p => p.platform === platform);
  if (!pack || !files.length) throw new Error(usage);
  const mode = mediaMode(root);
  if (mode === "text-only") throw new Error("Images disabled by --core-only. Use the local text and mark visual checks pending.");

  // Resolve the entire request before making any network call. Never accept a URL or arbitrary path.
  const index = new Map(pack.media.map(entry => [basename(entry.file), entry]));
  const entries = [...new Set(files)].map(file => {
    const entry = index.get(file);
    if (!entry) throw new Error(`Unknown ${platform} media filename: ${file}`);
    return entry;
  });
  const offline = values.offline || mode === "full";
  const dir = cacheDirectory(pack);
  if (!offline && entries.some(entry => !existsSync(join(dir, basename(entry.file))))) preferNode(import.meta.url);
  for (const entry of entries) {
    try {
      const { status, path } = await ensureMedia(dir, entry, { offline });
      console.log(`${status}\t${path}`);
    } catch (error) {
      console.error(`pending\t${entry.file}\t${error.message}`);
      process.exitCode = 1;
    }
  }
}

main().catch(error => {
  console.error(error.message);
  process.exitCode = 2;
});
