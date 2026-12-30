// Shared archive metadata. File paths in a manifest are relative to its directory.
import { createHash, randomUUID } from "node:crypto";
import { spawnSync } from "node:child_process";
import { existsSync, linkSync, lstatSync, mkdirSync, readFileSync, readlinkSync, unlinkSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { basename, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

export function mediaMode(root) {
  if (existsSync(join(root, "references", ".text-only"))) return "text-only";
  if (existsSync(join(root, "references", ".full-media"))) return "full";
  return "on-demand";
}

export function sharedDirectory(pack, directory) {
  const parent = directory || join(homedir(), ".local", "share", "sap-fiori", "media");
  return join(parent, pack.platform, pack.edition);
}

// Keep using a custom cache even when its contents were cleared. An uninstalled
// checkout with no local media directory shares the default store.
export function cacheDirectory(pack) {
  const stat = lstatSync(pack.dir, { throwIfNoEntry: false });
  if (!stat) return sharedDirectory(pack);
  return stat.isSymbolicLink() ? resolve(pack.base, readlinkSync(pack.dir)) : pack.dir;
}

export function mediaPacks(root) {
  return [["android", "references/mobile/docs"], ["web", "references/web"]].map(([platform, folder]) => {
    const base = join(root, folder);
    const manifest = JSON.parse(readFileSync(join(base, "manifest.json"), "utf8"));
    if (!/^\d+\.\d+$/.test(manifest.edition) || !manifest.media?.length) {
      throw new Error(`Invalid ${platform} manifest`);
    }
    if (platform === "android" && !manifest.articles?.length) throw new Error("Missing Android articles");
    for (const article of manifest.articles ?? []) {
      if (!/^(?:[\w-]+\/)*[\w-]+\.md$/.test(article.file) || !Number.isInteger(article.visuals) || article.visuals < 0) {
        throw new Error(`Invalid article record: ${article.file}`);
      }
    }
    const names = new Set();
    for (const { file, sha256 } of manifest.media) {
      if (!/^media\/[\w.-]+\.(png|jpg|gif)$/.test(file) || !/^[a-f0-9]{64}$/.test(sha256) || names.has(file)) {
        throw new Error(`Invalid or duplicate media record: ${file}`);
      }
      names.add(file);
    }
    return { ...manifest, platform, base, dir: join(base, "media") };
  });
}

function verifyBytes(data, entry) {
  if (createHash("sha256").update(data).digest("hex") !== entry.sha256) {
    throw new Error(`${entry.file}  checksum mismatch`);
  }
}

export function verifyCached(path, entry) {
  const stat = lstatSync(path, { throwIfNoEntry: false });
  if (!stat) return false;
  if (!stat.isFile()) throw new Error("Expected a regular media file");
  verifyBytes(readFileSync(path), entry);
  return true;
}

// SAP may return 403 to Bun's HTTP client. Prefer Node when it is also installed.
// Hand off the whole command once, before any requests, including for a full sync.
export function preferNode(script) {
  if (!process.versions.bun || process.env.SAP_FIORI_NODE_HANDOFF || process.env.SAP_FIORI_OFFLINE === "1") return;
  const node = Bun.which("node");
  if (!node || node === process.execPath) return;
  const child = spawnSync(node, [fileURLToPath(script), ...process.argv.slice(2)], {
    stdio: "inherit", env: { ...process.env, SAP_FIORI_NODE_HANDOFF: "1" },
  });
  if (child.error) throw child.error;
  process.exit(child.status ?? 1);
}

// Only entries selected from the local manifest reach this function.
export async function ensureMedia(dir, entry, { offline = false } = {}) {
  const path = join(dir, basename(entry.file));
  if (verifyCached(path, entry)) return { path, status: "cached" };
  if (offline || process.env.SAP_FIORI_OFFLINE === "1") throw new Error("Offline and not cached");

  const url = new URL(entry.source);
  if (url.protocol !== "https:" || url.username || url.password || !["www.sap.com", "help.sap.com"].includes(url.host)) {
    throw new Error(`Unexpected media host for ${entry.file}`);
  }
  const response = await fetch(url, { redirect: "error", signal: AbortSignal.timeout(30000) });
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  const data = new Uint8Array(await response.arrayBuffer());
  verifyBytes(data, entry);

  // Publish only complete, verified bytes. Another process may have filled this cache in the meantime.
  mkdirSync(dir, { recursive: true });
  const temp = join(dir, `.${randomUUID()}.tmp`);
  try {
    writeFileSync(temp, data, { flag: "wx" });
    try {
      linkSync(temp, path);
    } catch (error) {
      if (error.code !== "EEXIST" || !verifyCached(path, entry)) throw error;
      return { path, status: "cached" };
    }
  } finally {
    if (existsSync(temp)) unlinkSync(temp);
  }
  return { path, status: "downloaded" };
}
