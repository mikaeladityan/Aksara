// sap-fiori skill / serve: a throwaway static server for inspecting local pages.
// Serves regular files inside one root only: symlinks are resolved and must stay inside it, dotfiles
// (.git, .env) are never served, also not through a symlink whose own name has no dot. A missing kit file (fiori-*.css|js|svg) is served from the skill's
// assets/ folder instead, and every such substitution and every missing file is recorded.
import { createServer } from "node:http";
import { realpathSync, statSync, createReadStream } from "node:fs";
import { resolve, relative, extname, basename, sep } from "node:path";

const MIME = { ".html": "text/html; charset=utf-8", ".htm": "text/html; charset=utf-8", ".css": "text/css", ".js": "text/javascript", ".mjs": "text/javascript",
  ".svg": "image/svg+xml", ".png": "image/png", ".jpg": "image/jpeg", ".jpeg": "image/jpeg", ".webp": "image/webp", ".avif": "image/avif", ".gif": "image/gif",
  ".woff2": "font/woff2", ".woff": "font/woff", ".ttf": "font/ttf", ".otf": "font/otf", ".json": "application/json", ".ico": "image/x-icon", ".txt": "text/plain; charset=utf-8",
  ".map": "application/json", ".wasm": "application/wasm", ".mp4": "video/mp4", ".webm": "video/webm" };
const KIT_FILE = /^fiori-[\w-]+\.(css|js|svg)$/;

// The real path of a regular file at URL path `rel` under the real directory `base`, or null.
export function safeFile(base, rel) {
  const full = resolve(base, "." + rel);
  if (full !== base && !full.startsWith(base + sep)) return null;
  let real;
  try { real = realpathSync(full); } catch { return null; }
  if (real !== base && !real.startsWith(base + sep)) return null; // a symlink pointing outside the root
  if (relative(base, real).split(sep).some((s) => s.startsWith("."))) return null; // a symlink to a dotfile or into a dot folder
  let st;
  try { st = statSync(real); } catch { return null; }
  if (st.isDirectory()) return safeFile(base, rel.replace(/\/?$/, "/index.html"));
  return st.isFile() ? real : null;
}

export async function serve(root, { kitDir } = {}) {
  const base = realpathSync(root);
  const kit = kitDir ? realpathSync(kitDir) : null;
  const log = { missing: [], substituted: [] };
  const server = createServer((req, res) => {
    try {
      if (req.method !== "GET" && req.method !== "HEAD") { res.writeHead(405); return res.end(); }
      let path;
      try { path = decodeURIComponent(new URL(req.url, "http://x").pathname); } catch { res.writeHead(400); return res.end(); }
      const dot = path.includes("\0") || path.split("/").some((s) => s.startsWith("."));
      let file = dot ? null : safeFile(base, path);
      if (!file && !dot && kit && KIT_FILE.test(basename(path))) {
        file = safeFile(kit, "/" + basename(path));
        if (file && !log.substituted.includes(path)) log.substituted.push(path);
      }
      if (!file) {
        if (!/\/favicon\.ico$/.test(path) && !log.missing.includes(path)) log.missing.push(path);
        res.writeHead(404); return res.end();
      }
      res.writeHead(200, { "content-type": MIME[extname(file).toLowerCase()] || "application/octet-stream", "cache-control": "no-store" });
      if (req.method === "HEAD") return res.end();
      createReadStream(file).on("error", () => res.destroy()).pipe(res);
    } catch {
      try { res.writeHead(500); res.end(); } catch { res.destroy(); }
    }
  });
  server.on("clientError", (_e, socket) => socket.destroy());
  await new Promise((ok, fail) => {
    server.once("error", (e) => fail(new Error(`could not start the local preview server: ${e.message}`)));
    server.listen(0, "127.0.0.1", ok);
  });
  server.on("error", () => {}); // later socket errors must not end the run
  server.fk = { root: base, log };
  return server;
}
