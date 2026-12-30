#!/usr/bin/env node
// sap-fiori skill / check-refs: check that the skill's own links point somewhere real.
//
//   node check-refs.mjs [--docs] [--core-only | --require-media]
//
// Reads every Markdown file in the skill (SKILL.md, references/, assets/), skipping the mirrored
// Web and mobile pages unless --docs is given. That option also verifies both media archives.
// For each relative link, inline
// [text](path#anchor) or a reference definition [label]: path, it checks that the file exists and,
// when an anchor is given, that a heading in that file produces it (GitHub's heading slugs, with the
// -1, -2 suffixes of repeated headings; ATX and Setext headings; <a id>). Links inside code fences and
// inline code are ignored, as are http(s), mailto and other absolute URLs.
// Exit 0 when every link resolves, 1 when any does not. Zero dependencies. Node 18+ or Bun.
import { cacheDirectory, mediaMode, mediaPacks, verifyCached } from "./lib/media.mjs";
import { readFileSync, readdirSync, existsSync, statSync } from "node:fs";
import { basename, dirname, resolve, relative, join, extname } from "node:path";
import { fileURLToPath } from "node:url";

const args = process.argv.slice(2);
if (args.includes("-h") || args.includes("--help")) {
  console.log("usage: node check-refs.mjs [--docs] [--core-only | --require-media]");
  process.exit(0);
}
const requireMedia = args.includes("--require-media");
const withDocs = args.includes("--docs") || requireMedia;
const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const mobileDocs = join(root, "references", "mobile", "docs");
const webDocs = join(root, "references", "web");
const mediaDirs = new Set([join(mobileDocs, "media"), join(webDocs, "media")]);
const mode = mediaMode(root);
const textOnly = mode === "text-only";
const skipMedia = textOnly || args.includes("--core-only");
if (requireMedia && skipMedia) {
  console.error("A text-only check cannot verify complete media packs.");
  process.exit(1);
}
const allowMissing = mode === "on-demand" && !requireMedia;
const mirrors = new Set([join(root, "references", "docs"), mobileDocs]);

function walk(dir, out = []) {
  for (const name of readdirSync(dir)) {
    if (name.startsWith(".") || name === "node_modules") continue;
    const p = join(dir, name);
    if (mediaDirs.has(p)) continue; // Verify only manifest entries, never walk external directories.
    if (statSync(p).isDirectory()) {
      if (!withDocs && mirrors.has(p)) continue;
      walk(p, out);
    } else if (extname(name) === ".md") out.push(p);
  }
  return out;
}

// The file's lines with fenced code blocks blanked and inline code removed, so examples are not checked.
// A fence closes only on the same character repeated at least as many times as it opened.
function prose(text) {
  let fence = null;
  return text.split("\n").map((line) => {
    const m = line.match(/^ {0,3}(`{3,}|~{3,})(.*)$/);
    if (fence) {
      if (m && m[1][0] === fence[0] && m[1].length >= fence.length && !m[2].trim()) fence = null;
      return "";
    }
    if (m && !(m[1][0] === "`" && m[2].includes("`"))) {
      fence = m[1];
      return "";
    }
    return line.replace(/(`+)(?:(?!\1).)*?\1/g, "");
  });
}

// GitHub heading slug, from the rendered text: inline markup and punctuation dropped, lower case,
// spaces to hyphens.
function slug(heading) {
  return heading
    .replace(/!?\[([^\]]*)\]\([^)]*\)/g, "$1")
    .replace(/<[^>]+>/g, "")
    .replace(/(\*{1,3}|_{1,3})(\S(?:.*?\S)?)\1/g, "$2")
    .trim()
    .toLowerCase()
    .replace(/[^\p{L}\p{M}\p{N}\p{Pc} -]/gu, "")
    .replace(/ /g, "-");
}

function decode(s) {
  try {
    return decodeURIComponent(s);
  } catch {
    return null;
  }
}

const anchorCache = new Map();
function anchors(file) {
  if (anchorCache.has(file)) return anchorCache.get(file);
  const set = new Set();
  const lines = prose(readFileSync(file, "utf8"));
  const raw = readFileSync(file, "utf8").split("\n");
  const add = (text) => {
    const base = slug(text);
    let id = base;
    for (let n = 1; set.has(id); n++) id = `${base}-${n}`;
    set.add(id);
  };
  lines.forEach((line, i) => {
    const h = line.match(/^ {0,3}#{1,6}\s+(.*?)(?:\s+#+)?\s*$/);
    if (h) add(h[1]);
    else if (/^ {0,3}(=+|-+)\s*$/.test(line) && i > 0 && lines[i - 1].trim() && !/^\s*([-*+]|\d+\.|>|\|)/.test(lines[i - 1]) && !/^ {0,3}#/.test(lines[i - 1]))
      add(lines[i - 1].trim());
    for (const a of raw[i].matchAll(/<a\s+(?:id|name)="([^"]+)"/g)) set.add(a[1]);
  });
  anchorCache.set(file, set);
  return set;
}

// Link destinations on one line: inline links [text](dest "title"), with dest optionally in <angle
// brackets> (spaces allowed) and balanced parentheses, and reference definitions [label]: dest.
function destinations(line) {
  const out = [];
  for (const m of line.matchAll(/\]\(\s*(?:<([^>\n]*)>|((?:[^\s()]|\([^\s()]*\))+))(?:\s+(?:"[^"]*"|'[^']*'|\([^)]*\)))?\s*\)/g))
    out.push(m[1] ?? m[2]);
  const def = line.match(/^ {0,3}\[[^\]]+\]:\s*(?:<([^>\n]*)>|(\S+))/);
  if (def) out.push(def[1] ?? def[2]);
  return out;
}

const problems = [];
const linkedMedia = new Set();
const visualCounts = new Map();
let checked = 0;
for (const file of walk(root)) {
  const article = relative(mobileDocs, file).replaceAll("\\", "/");
  const inMobileDocs = withDocs && !article.startsWith("..") && article !== "INDEX.md";
  const inVisualGuide = inMobileDocs || file === join(webDocs, "visuals.md");
  if (inMobileDocs) visualCounts.set(article, 0);
  prose(readFileSync(file, "utf8")).forEach((line, i) => {
    if (inVisualGuide && /!\[[^\]]*\]\(\s*<?(?:https?:)?\/\//i.test(line)) {
      problems.push(`${article}:${i + 1}  remote image in offline article`);
    }
    const targets = destinations(line);
    if (textOnly && inVisualGuide) {
      for (const match of line.matchAll(/<!-- offline: ((?:\.\.\/)*media\/[\w.-]+) -->/g)) targets.push(match[1]);
    }
    for (const target of targets) {
      if (!target || /^[a-z][a-z0-9+.-]*:/i.test(target) || target.startsWith("//")) continue;
      checked++;
      const where = `${relative(root, file)}:${i + 1}`;
      const hash = target.indexOf("#");
      const pathPart = hash < 0 ? target : target.slice(0, hash);
      const anchor = hash < 0 ? "" : target.slice(hash + 1);
      const decodedPath = decode(pathPart);
      const decodedAnchor = decode(anchor);
      if (decodedPath == null || decodedAnchor == null) {
        problems.push(`${where}  bad escape  ${target}`);
        continue;
      }
      const dest = pathPart ? resolve(dirname(file), decodedPath) : file;
      if (inVisualGuide && mediaDirs.has(dirname(dest))) {
        linkedMedia.add(dest);
        if (inMobileDocs) visualCounts.set(article, visualCounts.get(article) + 1);
        // Match these against the manifests below, even if the cache is empty.
        if (withDocs || skipMedia || allowMissing) continue;
      }
      if (!existsSync(dest)) {
        problems.push(`${where}  missing file  ${target}`);
        continue;
      }
      if (anchor && extname(dest) === ".md" && !anchors(dest).has(decodedAnchor.toLowerCase())) {
        problems.push(`${where}  missing heading  ${target}`);
      }
    }
  });
}

function checkArchives() {
  for (const pack of mediaPacks(root)) {
    for (const { file, visuals } of pack.articles ?? []) {
      const count = visualCounts.get(file);
      if (count !== visuals) problems.push(`${file}  expected ${visuals} visuals, found ${count ?? "no article"}`);
      visualCounts.delete(file);
    }
    const dir = cacheDirectory(pack);
    let missing = 0;
    let verified = 0;
    for (const entry of pack.media) {
      if (!linkedMedia.delete(join(pack.base, entry.file))) problems.push(`${entry.file}  unreferenced media entry`);
      if (skipMedia) continue;
      const path = join(dir, basename(entry.file));
      try {
        if (verifyCached(path, entry)) verified++;
        else missing++;
      } catch (error) {
        problems.push(error.message);
      }
    }
    if (missing && !allowMissing) problems.push(`${pack.platform}: ${missing} required media files missing`);
    const status = skipMedia ? "text only, image files not checked" : `${verified} verified, ${missing} not cached`;
    console.log(`${pack.platform} ${pack.edition}: ${pack.media.length} media entries (${status})`);
  }
  for (const file of visualCounts.keys()) problems.push(`${file}  article missing from manifest`);
  for (const file of linkedMedia) problems.push(`${file}  media missing from manifest`);
}

if (withDocs) {
  try {
    checkArchives();
  } catch (error) {
    problems.push(`Media archive: ${error.message}`);
  }
}
for (const p of problems) console.log(p);
console.log(`${checked} links checked, ${problems.length} broken${withDocs ? "" : " (SAP mirrors skipped; --docs to include)"}`);
process.exit(problems.length ? 1 : 0);
