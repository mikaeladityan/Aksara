#!/usr/bin/env node
// sap-fiori skill / inline-kit: make a page that uses the kit self-contained (one HTML file).
//
//   node inline-kit.mjs <page.html> [--out <file>]     (default: rewrites the page in place)
//
// Replaces <link rel="stylesheet" href="…fiori-*.css"> with <style>, <script src="…fiori-kit.js">
// with an inline <script>, and inserts a hidden SVG sprite with only the icons the page uses
// (<use href="#fk-icon-…"> or href="…fiori-icons.svg#fk-icon-…"). Kit files are looked up next to
// the page first, then in the skill's assets/ folder. Zero dependencies. Node 18+ or Bun.
//
// Only real tags in the markup are rewritten: text inside <script>, <style>, <textarea>, <noscript>,
// <title> and comments is left alone, so JSON data and template strings stay byte-for-byte. media,
// nonce, title, id, class and data-* attributes are kept. Icon paths inside JavaScript
// ("…fiori-icons.svg#fk-icon-" + name) become "#fk-icon-…" so icons set at runtime keep working.
import { readFileSync, writeFileSync, existsSync } from "node:fs";
import { dirname, resolve, basename, join } from "node:path";
import { fileURLToPath } from "node:url";

const args = process.argv.slice(2);
if (!args.length || args.includes("-h") || args.includes("--help")) {
  console.log("usage: node inline-kit.mjs <page.html> [--out <file>]");
  process.exit(args.length ? 0 : 1);
}
const page = resolve(args[0]);
if (!existsSync(page)) { console.error(`not found: ${page}`); process.exit(1); }
const outIdx = args.indexOf("--out");
const out = outIdx > -1 ? resolve(args[outIdx + 1]) : page;
const assets = resolve(dirname(fileURLToPath(import.meta.url)), "..", "assets");
const KIT = new Set(["fiori-horizon.css", "fiori-horizon-hc.css", "fiori-components.css", "fiori-kit.js"]);
const RAW = new Set(["script", "style", "textarea", "title", "xmp", "iframe", "noembed", "noframes", "noscript", "plaintext"]);
const KEEP = (n) => n === "media" || n === "nonce" || n === "title" || n === "id" || n === "class" || n.startsWith("data-");
const JS_TYPE = /^(|module|(text|application)\/(x-)?(java|ecma)script)$/i;

function find(href) {
  const clean = href.split(/[?#]/)[0];
  if (!/^[a-z][\w+.-]*:/i.test(clean)) { const local = resolve(dirname(page), clean); if (existsSync(local)) return local; }
  const name = basename(clean);
  if (KIT.has(name) || name === "fiori-icons.svg") {
    const p = join(assets, name);
    if (existsSync(p)) return p;
  }
  return null;
}
const decode = (s) => s.replace(/&(amp|quot|apos|lt|gt|#\d+|#x[\da-f]+);/gi, (m, e) => ({ amp: "&", quot: '"', apos: "'", lt: "<", gt: ">" })[e.toLowerCase()] ??
  String.fromCodePoint(e[1].toLowerCase() === "x" ? parseInt(e.slice(2), 16) : parseInt(e.slice(1), 10)));
const esc = (s) => s.replace(/&/g, "&amp;").replace(/"/g, "&quot;");
const attrText = (attrs, keep = (n) => KEEP(n)) => attrs.filter((a) => a.name !== "data-fk" && keep(a.name, a)).map((a) => (a.value === null ? ` ${a.name}` : ` ${a.name}="${esc(a.value)}"`)).join("");
const get = (t, n) => { const a = t.attrs.find((x) => x.name === n); return a ? a.value ?? "" : null; };

// A start or end tag at html[i] === "<", with HTML attribute syntax: quoted, unquoted, spaces around "=".
function parseTag(html, i) {
  let j = i + 1, closing = false;
  if (html[j] === "/") { closing = true; j++; }
  const m = /^[A-Za-z][^\s/>]*/.exec(html.slice(j, j + 64));
  if (!m) return null;
  const name = m[0].toLowerCase();
  j += m[0].length;
  const attrs = [];
  const ws = () => { while (j < html.length && /\s/.test(html[j])) j++; };
  while (j < html.length) {
    ws();
    if (html[j] === ">") return { name, closing, attrs, end: j + 1 };
    if (html[j] === "/") { j++; continue; }
    let k = j + 1;
    while (k < html.length && !/[\s/>=]/.test(html[k])) k++;
    const an = html.slice(j, k).toLowerCase();
    j = k; ws();
    let value = null;
    if (html[j] === "=") {
      j++; ws();
      if (html[j] === '"' || html[j] === "'") { const q = html[j], e = html.indexOf(q, j + 1); value = html.slice(j + 1, e < 0 ? html.length : e); j = e < 0 ? html.length : e + 1; }
      else { let e = j; while (e < html.length && !/[\s>]/.test(html[e])) e++; value = html.slice(j, e); j = e; }
      value = decode(value);
    }
    if (!attrs.some((a) => a.name === an)) attrs.push({ name: an, value }); // the first of duplicate attributes wins
  }
  return null;
}

const src = readFileSync(page, "utf8");
const edits = []; // { start, end, text }
const inlined = [];
const warnings = [];
let usesKitJs = /<script\b[^>]*\bdata-fk=["']?fiori-kit\.js/i.test(src);
let bodyAt = -1, htmlEndAt = -1;
const oldSprites = [];
const iconPath = /[\w./:-]*fiori-icons\.svg#(?=fk-icon-)/g;

for (let i = 0; i < src.length;) {
  const lt = src.indexOf("<", i);
  if (lt < 0) break;
  if (src.startsWith("<!--", lt)) { const e = src.indexOf("-->", lt + 4); i = e < 0 ? src.length : e + 3; continue; }
  if (src[lt + 1] === "!" || src[lt + 1] === "?") { const e = src.indexOf(">", lt); i = e < 0 ? src.length : e + 1; continue; }
  const t = parseTag(src, lt);
  if (!t) { i = lt + 1; continue; }
  i = t.end;
  if (t.closing) { if (t.name === "html" && htmlEndAt < 0) htmlEndAt = lt; continue; }

  // Raw-text elements: their content is not markup. Only a kit script tag and icon paths in JavaScript change.
  if (RAW.has(t.name)) {
    const close = new RegExp(`</${t.name}(?=[\\s/>])`, "ig");
    close.lastIndex = t.end;
    const c = close.exec(src);
    const cStart = c ? c.index : src.length;
    const cEnd = c ? (src.indexOf(">", cStart) + 1 || src.length) : src.length;
    i = cEnd;
    if (t.name !== "script") continue;
    const type = (get(t, "type") ?? "").trim();
    const s = get(t, "src");
    if (s !== null && basename(s.split(/[?#]/)[0]) === "fiori-kit.js") {
      const file = find(s);
      if (!file) { warnings.push(`${s} not found; left as a script tag`); continue; }
      const code = readFileSync(file, "utf8").replace(/<\/(script)/gi, "<\\/$1");
      const keep = (n, a) => KEEP(n) || (n === "type" && /module/i.test(a.value || "")); // defer/async/integrity do not apply inline; the kit waits for the DOM itself
      edits.push({ start: lt, end: cEnd, text: `<script data-fk="fiori-kit.js"${attrText(t.attrs, keep)}>\n${code}\n</script>` });
      inlined.push("fiori-kit.js");
      usesKitJs = true;
    } else if (s === null && JS_TYPE.test(type)) {
      const body = src.slice(t.end, cStart);
      const next = body.replace(iconPath, "#");
      if (next !== body) edits.push({ start: t.end, end: cStart, text: next });
    }
    continue;
  }

  if (t.name === "body" && bodyAt < 0) bodyAt = t.end;
  // A sprite from an earlier run: drop it (it is rebuilt below).
  if (t.name === "svg" && get(t, "data-fk-sprite") !== null) {
    const e = src.toLowerCase().indexOf("</svg>", t.end);
    let end = e < 0 ? src.length : e + 6;
    while (/\s/.test(src[end] || "")) end++;
    edits.push({ start: lt, end, text: "" });
    oldSprites.push([lt, end]);
    i = end;
    continue;
  }
  if (t.name === "link") {
    const rel = (get(t, "rel") || "").toLowerCase().split(/\s+/);
    const href = get(t, "href");
    if (rel.includes("stylesheet") && href && KIT.has(basename(href.split(/[?#]/)[0]))) {
      if (rel.includes("alternate") || get(t, "disabled") !== null) { warnings.push(`${href} is an alternate or disabled stylesheet; left as a link`); continue; }
      const file = find(href);
      if (!file) { warnings.push(`${href} not found; left as a link`); continue; }
      const css = readFileSync(file, "utf8").replace(/<\/(style)/gi, "<\\/$1");
      edits.push({ start: lt, end: t.end, text: `<style data-fk="${basename(file)}"${attrText(t.attrs)}>\n${css}\n</style>` });
      inlined.push(basename(file) + (get(t, "media") ? ` (media ${get(t, "media")})` : ""));
      continue;
    }
  }
  // External sprite references in attributes (href, xlink:href) of real tags become local ids.
  const tagText = src.slice(lt, t.end);
  const next = tagText.replace(/(\b(?:xlink:)?href\s*=\s*["']?)[^"'\s>]*fiori-icons\.svg#(fk-icon-[a-z0-9-]+)/gi, "$1#$2");
  if (next !== tagText) edits.push({ start: lt, end: t.end, text: next });
}

// Icons in use: any literal fk-icon-<name> in the page (markup, scripts, data, an <!-- icons: … --> comment).
let scan = src;
for (const [a, b] of oldSprites.reverse()) scan = scan.slice(0, a) + scan.slice(b);
const used = new Set([...scan.matchAll(/\b(fk-icon-[a-z0-9][a-z0-9-]*)/g)].map((m) => m[1]));
// Icons the kit script sets at runtime (message box, header toggle, overflow).
if (usesKitJs && existsSync(join(assets, "fiori-kit.js"))) for (const m of readFileSync(join(assets, "fiori-kit.js"), "utf8").matchAll(/\b(fk-icon-[a-z0-9][a-z0-9-]*)/g)) used.add(m[1]);
let block = "";
if (used.size) {
  const sprite = readFileSync(join(assets, "fiori-icons.svg"), "utf8");
  const symbols = [];
  const missing = [];
  for (const id of [...used].sort()) {
    const m = sprite.match(new RegExp(`<symbol id="${id}"[\\s\\S]*?<\\/symbol>`));
    if (m) symbols.push(m[0]); else missing.push(id);
  }
  if (missing.length) warnings.push(`icons not in the kit sprite: ${missing.join(", ")}`);
  if (symbols.length) block = `<svg xmlns="http://www.w3.org/2000/svg" data-fk-sprite aria-hidden="true" style="display:none">\n${symbols.join("\n")}\n</svg>\n`;
}
// Insert the sprite right after <body>, else before </html>, else at the end (never before the doctype).
if (block) {
  const at = bodyAt >= 0 ? bodyAt : htmlEndAt >= 0 ? htmlEndAt : src.length;
  edits.push({ start: at, end: at, text: bodyAt >= 0 ? "\n" + block : block });
}

edits.sort((a, b) => a.start - b.start || a.end - b.end);
let html = "", pos = 0;
for (const e of edits) { if (e.start < pos) continue; html += src.slice(pos, e.start) + e.text; pos = e.end; }
html += src.slice(pos);
writeFileSync(out, html);
for (const w of warnings) console.error("warn: " + w);
console.log(`inline-kit: ${out}\n  inlined: ${inlined.join(", ") || "nothing"}\n  icons: ${block ? (block.match(/<symbol /g) || []).length : 0}`);
