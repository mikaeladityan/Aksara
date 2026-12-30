#!/usr/bin/env node
// sap-fiori skill / inspect: render a page in a real browser, measure Fiori and WCAG 2.2 rules, take screenshots.
//
//   node inspect.mjs <page.html | url> [--out DIR] [--widths 320,390,768,1280,1440] [--mockup] [--label NAME]
//                    [--setup JS] [--root DIR] [--theme attr=value,...|none] [--no-modes] [--no-tab] [--json]
//                    [--browser DIR]
//   node inspect.mjs <url> --login          a page behind a login: opens a browser window for the person to log in
//   node inspect.mjs --close-browser DIR    ends that browser; its folder with the login is deleted
//
//   --mockup    also draws the page plan (data-level L1–L4, button types, observed focus order) and writes
//               mockup frames at 390, 599, 600, 768, 1023, 1024 and 1280 px by default. Exits 0 (findings are advisory)
//   --label     names this run: files become page-NAME-1280.png, report-NAME.md, so several states can share --out
//   --setup     JavaScript run in the page after every load, before measuring (awaited), to reach a state:
//               --setup "document.querySelector('#create').click()" --label create-dialog
//   --root      the folder served as the site root for a local file (default: the nearest folder above the
//               page with .git or package.json, else the page's folder); ../ links inside it work
//   --theme     explicit themes to check besides the OS modes, as attribute=value on <html> ("class=dark" adds
//               a class). Default: detected from the page's CSS when <html> or <body> carries a theme attribute
//               such as data-theme; "none" turns this off
//   --no-modes  skip dark, high-contrast, theme, reduced-motion and text-spacing checks
//   --no-tab    skip the keyboard tab walk
//   --walk F    instead of the checks, perform the steps of the walk file F (JSON: task, steps of wants, do, expect)
//               with real input and record what the page did after each step (scripts/lib/walk.mjs);
//               writes walk[-NAME].json, walk[-NAME].md and walk[-NAME]-NN.png
//   --keyboard  with --walk: every click is made by Tab and Enter or Space, without a pointer; the files are
//               walk-keyboard[-NAME].*, so the pointer run's stay
//   --login     opens a visible browser on the URL with a fresh profile and prints that profile's folder. The person
//               logs in there; nobody types credentials into a command. The command ends when that browser closes
//   --browser D run this check, mockup or walk in the browser --login opened (D is the folder it printed): each run
//               opens its own tab in the logged-in browser and leaves the browser open
//
// Widths below 1024px are emulated as touch devices (coarse pointer), as phones and tablets are.
// Exit code 0 = no FAIL. 1 = at least one FAIL. 2 = the inspection itself failed (page did not load,
// no browser, server error): the message says at which pass and step. From its start a check replaces its report
// with a record that it has no result, so an earlier run's result is never read as this one's. With --walk: 0 = every action was performed and every expectation held, 1 = an action
// failed or an expectation did not hold, 2 = the walk could not run (a bad walk file, or the inspector could not
// perform an action; the report then says where).
// Needs Node 22+ or Bun, and an installed Chrome, Edge or Chromium.
import { readFileSync, writeFileSync, mkdirSync, existsSync, realpathSync, rmSync } from "node:fs";
import { resolve, dirname, join, relative, sep, extname } from "node:path";
import { homedir } from "node:os";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
import { Browser, sleep, loginMark, removeLogin } from "./lib/cdp.mjs";
import { serve } from "./lib/serve.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const args = process.argv.slice(2);
const VALUED = ["--out", "--widths", "--label", "--setup", "--root", "--theme", "--walk", "--browser", "--close-browser"];
const flag = (n) => args.includes(n);
const opt = (n, d) => { const i = args.indexOf(n); return i > -1 ? args[i + 1] : d; };
const target = args.find((a, i) => !a.startsWith("--") && !(i > 0 && VALUED.includes(args[i - 1])));
const USAGE = "usage: node inspect.mjs <page.html | url> [--out DIR] [--widths 320,390,768,1280,1440] [--mockup] [--label NAME] [--setup JS] [--root DIR] [--theme attr=value,...|none] [--no-modes] [--no-tab] [--json] [--browser DIR]\n       node inspect.mjs <page.html | url> --walk walk.json [--keyboard] [--out DIR] [--label NAME] [--widths W] [--setup JS] [--root DIR] [--json] [--browser DIR]\n       node inspect.mjs <url> --login            (a page behind a login: opens a browser window for the person to log in)\n       node inspect.mjs --close-browser DIR";
for (const n of VALUED) if (flag(n) && (!opt(n) || opt(n).startsWith("--"))) { console.error(`${n} needs a value\n${USAGE}`); process.exit(2); }
if (flag("--close-browser")) {
  // Ends the browser --login opened and makes sure the folder with the login is gone, also when the --login command
  // that owns the folder is no longer running. A browser or a folder that --login did not make is left alone.
  if (args.length !== 2) { console.error(`--close-browser takes only the folder\n${USAGE}`); process.exit(2); }
  const dir = resolve(opt("--close-browser"));
  const mark = loginMark(dir);
  if (!mark) { console.error(`inspect failed: ${dir} is not the folder of a browser that --login opened; nothing was closed`); process.exit(2); }
  let closed = true;
  try { const b = await Browser.attach(dir); closed = await b.end(); }
  catch (e) { if (!/^no browser is open/.test(e.message)) { console.error("inspect failed: " + e.message); process.exit(2); } }
  if (!closed) { console.error(`inspect failed: the browser did not close. Quit it yourself; ${dir} still holds the login`); process.exit(2); }
  let owner = false;
  try { process.kill(mark.pid, 0); owner = true; } catch { /* the --login command is gone */ }
  for (let i = 0; owner && i < 50 && existsSync(dir); i++) await sleep(100); // its owner deletes it when the browser goes
  if (!removeLogin(dir)) { console.error(`inspect failed: the browser is closed, but ${dir} could not be deleted. Delete it yourself: it holds the login`); process.exit(2); }
  console.log("The browser is closed and the folder with the login is deleted.");
  process.exit(0);
}
if (!target) { console.log(USAGE); process.exit(2); }
if (flag("--login")) {
  if (args.length !== 2) { console.error(`--login takes only the URL: log in first, then run the check with --browser\n${USAGE}`); process.exit(2); }
  let site;
  try { site = new URL(target); if (!/^https?:$/.test(site.protocol)) throw new Error("not http"); } catch { console.error(`--login needs a URL: a local file has no login\n${USAGE}`); process.exit(2); }
  let b = null;
  const quit = (code) => { if (b) b.kill(); process.exit(code); };
  for (const [sig, code] of [["SIGINT", 130], ["SIGTERM", 143], ["SIGHUP", 129]]) process.on(sig, () => quit(code));
  try { await Browser.launch({ headed: true, url: target, login: { origin: site.origin }, onStart: (started) => { b = started; } }); }
  catch (e) { console.error("inspect failed: " + e.message); if (b) b.kill(); process.exit(2); }
  const remote = site.protocol === "http:" && !/^(localhost|127\.0\.0\.1|\[::1\])$/.test(site.hostname);
  console.log(["A browser window is open on the page.",
    ...(remote ? ["Warning: this address is plain http on another machine. A password typed there travels unencrypted: tell the person."] : []),
    "Ask the person to log in there and to leave the browser open. Never ask for the password.",
    `Then run the check, the mockup run or the walk in that browser by adding: --browser "${b.dir}"`,
    `It is bound to ${site.origin}: a page on another site needs its own --login.`,
    `When you are done, close it with --close-browser "${b.dir}" (or the person quits that browser; closing only its window is not enough on a Mac).`,
    "This command ends when that browser quits, and deletes the folder with the login."].join("\n"));
  await b.exited;
  await b.close();
  if (!removeLogin(b.dir)) { console.error(`inspect failed: ${b.dir} could not be deleted. Delete it yourself: it holds the login`); process.exit(2); }
  process.exit(0);
}
if (flag("--browser") && !/^https?:\/\//i.test(target)) { console.error(`--browser is for a URL: a local file needs no login\n${USAGE}`); process.exit(2); }
if (flag("--keyboard") && !flag("--walk")) { console.error(`--keyboard works only with --walk\n${USAGE}`); process.exit(2); }
// --walk: the walk module is loaded only for a walk, and in walk mode no failure prints a raw error (walkFailure).
let walk = null, W = null, failText = (e) => (e && e.message) || String(e);
if (flag("--walk")) {
  for (const n of ["--mockup", "--theme", "--no-modes", "--no-tab"]) if (flag(n)) { console.error(`${n} has no effect with --walk\n${USAGE}`); process.exit(2); }
  if (flag("--widths") && !/^[1-9]\d*$/.test(opt("--widths").split(",")[0])) { console.error(`--widths needs a width in pixels, such as 390 or 1280\n${USAGE}`); process.exit(2); }
  try { W = await import("./lib/walk.mjs"); } catch { console.error("inspect failed: the walk module (scripts/lib/walk.mjs, walk.js) could not be loaded"); process.exit(2); }
  failText = W.walkFailure;
  try { walk = W.readWalk(resolve(opt("--walk"))); } catch (e) { console.error(W.walkFailure(e)); process.exit(2); }
}
const mockup = flag("--mockup");
const widths = (opt("--widths", mockup ? "390,599,600,768,1023,1024,1280" : "320,390,768,1280,1440")).split(",").map(Number).filter(Boolean);
const rawLabel = opt("--label", "");
// File-name stem for --label: ASCII word characters kept; anything else (e.g. a non-Latin label) is replaced and a
// short hash of the original label is appended, so two different labels never share a file name.
const label = (() => {
  const base = rawLabel.replace(/[^\w.-]+/g, "-").replace(/^-+|-+$/g, "");
  if (!rawLabel || base === rawLabel) return base;
  return (base ? base + "-" : "") + "u" + createHash("sha256").update(rawLabel).digest("hex").slice(0, 12);
})();
const setup = opt("--setup", "");
const isUrl = /^https?:\/\//i.test(target);
// URLs in reports carry no credentials, query or fragment (they can hold tokens).
const safeUrl = (u) => { try { const x = new URL(u); x.username = ""; x.password = ""; x.search = x.search ? "?…" : ""; x.hash = ""; return x.href; } catch { return String(u).split(/[?#]/)[0].replace(/^([a-z][\w+.-]*:\/\/)[^/@]*@/i, "$1"); } };
const file = isUrl ? null : resolve(target);
const outDir = resolve(opt("--out", join(file ? dirname(file) : process.cwd(), ".fiori-inspect")));
const reportBase = `report${label ? "-" + label : ""}`;
if (file && !existsSync(file)) {
  // No folder is made for a page that is not there, and an earlier result for this label does not stay behind as current.
  if (!walk) try {
    const prev = join(outDir, `${reportBase}.json`);
    if (!label || JSON.parse(readFileSync(prev, "utf8")).label === rawLabel) for (const ext of ["md", "json"]) rmSync(join(outDir, `${reportBase}.${ext}`), { force: true });
  } catch { /* no earlier report, or not this label's */ }
  console.error(`not found: ${file}`); process.exit(2);
}
try { mkdirSync(outDir, { recursive: true }); } catch (e) { console.error(`cannot write to ${outDir} (${e.code || "error"}); use another --out`); process.exit(2); }
const PROBE = readFileSync(join(here, "lib", "probe.js"), "utf8");
const OVERLAY = readFileSync(join(here, "lib", "overlay.js"), "utf8");
const FOCUS = readFileSync(join(here, "lib", "focus.js"), "utf8");
// Shared by all three (colour conversion, surfaces, modal layer, button types): evaluated afresh for each call.
const SHARED = readFileSync(join(here, "lib", "shared.js"), "utf8");
// Never overwrite the files of a different state that happens to map to the same name.
if (label && !walk) {
  const prev = join(outDir, `report-${label}.json`);
  if (existsSync(prev)) { let other; try { other = JSON.parse(readFileSync(prev, "utf8")).label; } catch { other = undefined; }
    if (other !== undefined && other !== rawLabel) { console.error(`--label "${rawLabel}" would overwrite the files of label "${other}" in ${outDir}; use another --out or label`); process.exit(2); } }
}
const named = (base, w, ext = "png") => join(outDir, `${base}${label ? "-" + label : ""}${w ? "-" + w : ""}.${ext}`);
// A keyboard walk has its own names (walk-keyboard…), so it never replaces the pointer walk of the same task. A walk
// refuses to replace another walk's files (another label, or the other input) and never writes over its walk file.
const walkBase = flag("--keyboard") ? "walk-keyboard" : "walk";
if (walk) {
  const input = realpathSync(resolve(opt("--walk")));
  if ([named(walkBase, null, "json"), named(walkBase, null, "md")].some((p) => join(realpathSync(outDir), p.slice(outDir.length + 1)) === input)) { console.error("the walk report would overwrite the walk file; use another --out or --label"); process.exit(2); }
  const prev = named(walkBase, null, "json");
  if (existsSync(prev)) { let other = null; try { other = JSON.parse(readFileSync(prev, "utf8")); } catch { /* not a walk report */ }
    if (!other || other.mode !== "walk" || (other.label || "") !== rawLabel || !!other.keyboard !== flag("--keyboard")) { console.error(`${prev} belongs to another run; use another --out or --label`); process.exit(2); } }
}

let server, browser;
// Where the run is, for a failure: the pass (a width, a mode) and the step inside it.
let curAt = "start", step = "";
let phase = "idle"; // "running" while a check has started and has no result yet
let setupRuns = 0;
const shots = [];
const show = (p) => { const r = relative(process.cwd(), p); return r.startsWith("..") ? p : r; };
const FAIL_KINDS = {
  setup: [/^--setup failed/, "The --setup script threw."],
  browser: [/No Chrome|Chrome did not start|Chrome stopped|connection to Chrome|CDP connection|Connecting to Chrome|no browser is open|not a browser that --login opened|was opened to log in to/, "The browser did not start or went away. This says nothing about the page."],
  page: [/could not open|answered HTTP|outside --root/, "The page could not be loaded."],
  timeout: [/timed out after|within \d+s/, "A step did not answer in time. This says nothing about the page unless it repeats at the same step."],
  inspector: [/(?:)/, "The inspector itself failed."],
  interrupted: [null, "The run was stopped, or is still running."],
};
// Replaces this label's report with a record that the run has no result: an earlier run's result must never be
// read as this one's. Written when a check starts, and again with the cause when it fails or is interrupted.
function writeNoResult(failed) {
  const where = `${failed.at}${failed.step ? ` (${failed.step})` : ""}`;
  const rep = { target: isUrl ? safeUrl(target) : target, label: rawLabel || undefined, labelFile: label && label !== rawLabel ? label : undefined, setup: !setup ? undefined : setupRuns ? "ran" : "not run",
    mode: mockup ? "mockup" : "check", widths, failed, screenshots: shots.map(show) };
  writeFileSync(join(outDir, `${reportBase}.json`), JSON.stringify(rep, null, 2));
  writeFileSync(join(outDir, `${reportBase}.md`), [`# Inspection: ${rep.target}${rawLabel ? ` (${rawLabel})` : ""}`, "", `Mode: ${rep.mode} · widths ${widths.join(", ")} · did not finish`, "",
    `- **NO RESULT** at ${where}: ${failed.message}`, `- ${FAIL_KINDS[failed.kind][1]} Nothing here is a pass or a finding; rerun the inspection.`, "",
    shots.length ? "Screenshots this run wrote before it stopped:" : "This run wrote no screenshots.", ...rep.screenshots.map((s) => `- ${s}`)].join("\n") + "\n");
}
const noteInterrupted = () => { if (phase === "running" && !failure) try { writeNoResult({ at: curAt, step: step || undefined, kind: "interrupted", message: "The run did not finish." }); } catch { /* nothing more to do */ } };
// A check that cannot finish says where it stopped. Returns the message for the terminal.
let failure = null;
function failRun(e) {
  if (failure) return failure;
  const message = (e && e.message) || String(e);
  const kind = Object.keys(FAIL_KINDS).find((k) => FAIL_KINDS[k][0] && FAIL_KINDS[k][0].test(message));
  failure = `inspect failed at ${curAt}${step ? ` (${step})` : ""}: ${message}`;
  const md = show(join(outDir, `${reportBase}.md`));
  try {
    writeNoResult({ at: curAt, step: step || undefined, kind, message });
    failure += `\nNo result for this run (${FAIL_KINDS[kind][1].toLowerCase().replace(/\.$/, "").split(". ")[0]}). Report: ${md}`;
  } catch (w) { failure += `\nNo result for this run, and the record of the failure could not be written to ${md} (${(w && w.code) || "error"}).`; }
  return failure;
}
const failLine = (e) => (walk ? "inspect failed: " + failText(e) : failRun(e));
const bail = (code, msg) => {
  if (msg) console.error(msg);
  const done = () => { try { server && server.close(); } catch { /* ignore */ } process.exit(code); };
  // In the person's logged-in browser, close this run's tabs before leaving; the browser itself stays.
  if (browser && browser.attached) { Promise.race([browser.close().catch(() => {}), sleep(2000)]).then(done); return; }
  try { browser && browser.kill(); } catch { /* ignore */ }
  done();
};
process.on("uncaughtException", (e) => bail(2, failLine(e)));
process.on("unhandledRejection", (e) => bail(2, failLine(e)));
process.on("SIGINT", () => { noteInterrupted(); bail(130); });
process.on("SIGTERM", () => { noteInterrupted(); bail(143); });

// The served site root: --root, else the nearest project folder above the page, else the page's folder.
function siteRoot(page) {
  const given = opt("--root");
  if (given) return realpathSync(resolve(given));
  const stop = new Set([realpathSync(homedir()), resolve("/")]);
  for (let d = dirname(page); !stop.has(d); d = dirname(d)) {
    if (existsSync(join(d, ".git")) || existsSync(join(d, "package.json"))) return d;
    if (dirname(d) === d) break;
  }
  return dirname(page);
}

// The host OS may be in dark mode or high contrast; the base pass always emulates light, standard contrast.
const BASE_MEDIA = [{ name: "prefers-color-scheme", value: "light" }, { name: "prefers-contrast", value: "no-preference" }, { name: "prefers-reduced-motion", value: "no-preference" }, { name: "forced-colors", value: "none" }];
const withBase = (features) => BASE_MEDIA.filter((b) => !features.some((f) => f.name === b.name)).concat(features);
const sizeOf = (w) => (w < 600 ? { height: w <= 360 ? 640 : 844, mobile: true, touch: true } : w < 1024 ? { height: 1024, mobile: false, touch: true } : { height: 900, mobile: false, touch: false });
// iPhone/iPad notch and home indicator. Safari exposes the insets only with viewport-fit=cover (Chrome always
// does), so they are emulated on touch widths only when the page asks for cover.
let cover = null;
async function safeArea(page, w, on) {
  const insets = on && w < 600 ? { top: 47, bottom: 34, left: 0, right: 0 } : on && w < 1024 ? { top: 24, bottom: 20, left: 0, right: 0 } : { top: 0, bottom: 0, left: 0, right: 0 };
  try { await page.send("Emulation.setSafeAreaInsetsOverride", { insets }); } catch { /* older Chrome */ }
}
const findings = [];
const addAll = (list, at) => { for (const f of list) findings.push({ ...f, at }); };

// Load the page at a width with media features, run --setup, and settle.
async function load(page, url, w, media = BASE_MEDIA) {
  const s = sizeOf(w);
  step = "loading the page";
  await page.viewport({ width: w, height: s.height, mobile: s.mobile, touch: s.touch });
  await safeArea(page, w, cover !== false);
  await page.media(media);
  await page.goto(url);
  if (cover === null) {
    cover = await page.eval("/viewport-fit\\s*=\\s*cover/.test((document.querySelector('meta[name=viewport]') || {}).content || '')");
    if (!cover && s.touch) { await safeArea(page, w, false); await page.goto(url); }
  }
  await runSetup(page);
  return s;
}
// --setup in the page (after a load, and after a walk's reload). A failure gives only a standard error type.
async function runSetup(page) {
  if (!setup) return;
  step = "running --setup";
  try { await page.eval(`(async () => { ${setup}\n })().then(() => true)`); } catch (e) {
    if (!/^page script failed:/.test(String(e && e.message))) throw e; // the browser went away or did not answer: not the script
    const t = (String(e.message).match(/page script failed: ([A-Za-z]+)\b/) || [])[1];
    throw new Error(`--setup failed (${/^(Error|TypeError|RangeError|ReferenceError|SyntaxError|EvalError|URIError|AggregateError|DOMException)$/.test(t) ? t : "error"}); the message is not shown because it can quote the setup script`);
  }
  setupRuns++;
  await sleep(400);
}
let axNoted = false;
async function measure(page, s, w) {
  step = "measuring";
  const n = await page.axIndex();
  if (!axNoted && (n === -1 || page.axCapped)) {
    axNoted = true;
    findings.push({ rule: "ax-coverage", level: "WARN", msg: n === -1 ? "The browser's accessibility tree could not be read; field and button names were judged by the inspector's own rules only (custom controls with an ARIA role may be missed)" : `The accessibility tree has more than ${page.axLimit} controls; the rest were judged by the inspector's own rules only`, source: "Inspector coverage", el: "", at: "load" });
  }
  return page.eval(`(${PROBE})(${JSON.stringify({ touch: s.touch, width: w })}, (${SHARED})())`);
}

async function tabWalk(page, at) {
  step = "tab walk";
  await page.eval(`(${FOCUS})((${SHARED})()) && window.__fkFocus.done() && window.__fkFocus.prime()`);
  const seen = [];
  let last = "";
  const issues = { none: [], weak: [], subtle: [], hidden: [], partial: [], lost: 0 };
  for (let i = 0; i < 120; i++) {
    await page.key("Tab");
    await sleep(40);
    const info = await page.eval("window.__fkFocus.step()");
    if (info.body) { issues.lost++; if (issues.lost > 1) break; continue; }
    if (info.key === last) continue; // still inside one control (e.g. the segments of a date input)
    last = info.key;
    if (seen.includes(info.key)) break;
    seen.push(info.key);
    const what = `${info.tag} "${info.name}"`;
    if (info.cue === "none") issues.none.push(what);
    else if (info.cue === "weak") issues.weak.push(`${what} (${info.best.toFixed(2)}:1)`);
    else if (info.cue === "subtle" || info.cue === "unverified" || info.cue === "closed") issues.subtle.push(what + ({ subtle: ` (${(info.best || 1).toFixed(2)}:1)`, unverified: " (added during the walk; not compared)", closed: " (inside a closed shadow root; not compared)" }[info.cue] || ""));
    if (info.obscured === "unpainted") issues.partial.push(`${what} under ${info.coverer} (paints nothing; check by eye)`);
    else if (info.obscured === "hidden" || info.obscured === "offscreen") issues.hidden.push(info.obscured === "offscreen" ? `${what} (off screen)` : `${what} under ${info.coverer}`);
    else if (info.obscured === "partial") issues.partial.push(`${what} under ${info.coverer}`);
  }
  await page.eval("window.__fkFocus.done()");
  const list = (a) => a.slice(0, 4).join("; ") + (a.length > 4 ? "; …" : "");
  if (issues.none.length) findings.push({ rule: "focus-visible", level: "FAIL", msg: `Nothing visible changes when ${issues.none.length} elements get keyboard focus (outline, shadow, border, background, colour): ${list(issues.none)}`, source: "WCAG 2.4.7", el: "", at });
  if (issues.weak.length) findings.push({ rule: "focus-contrast", level: "FAIL", msg: `The focus indicator (outline, ring, border or underline) has less than 3:1 contrast against its surroundings and the unfocused look on ${issues.weak.length} elements: ${list(issues.weak)}`, source: "WCAG 1.4.11 (focus indicator)", el: "", at });
  if (issues.subtle.length) findings.push({ rule: "focus-subtle", level: "WARN", msg: `Focus shows only as a colour change below 3:1, or could not be compared, on ${issues.subtle.length} elements; check the screenshots: ${list(issues.subtle)}`, source: "WCAG 2.4.7, 1.4.11 (needs review)", el: "", at });
  if (issues.hidden.length) findings.push({ rule: "focus-obscured", level: "FAIL", msg: `Focused element entirely hidden: ${list(issues.hidden)}`, source: "WCAG 2.4.11", el: "", at });
  if (issues.partial.length) findings.push({ rule: "focus-partly-obscured", level: "WARN", msg: `Focused element partly covered: ${list(issues.partial)}`, source: "WCAG 2.4.12 (AAA; review)", el: "", at });
  return seen.length;
}

// A cheap fingerprint of the page's colours, to tell whether a mode or theme changed anything.
const FINGERPRINT = `(() => { let capped = false; const els = []; const walk = (r) => { for (const el of r.querySelectorAll("*")) { if (els.length >= 6000) { capped = true; return; } if (el.getClientRects().length) els.push(el); if (el.shadowRoot) walk(el.shadowRoot); } };
  els.push(document.documentElement); walk(document);
  let h = 0; for (const el of els) { const cs = getComputedStyle(el); const s = cs.color + cs.backgroundColor + cs.borderTopColor + cs.borderBottomColor + cs.backgroundImage.slice(0, 80);
    for (let i = 0; i < s.length; i++) h = (h * 31 + s.charCodeAt(i)) | 0; } return String(h) + (capped ? "!" : ""); })()`;
// Theme attributes the page's CSS switches on, when <html> or <body> carries one (an explicit theme switch).
const THEMES = `(() => { const found = new Map(); const re = /(?:^|,)\\s*(?::root|html|body)?\\[([\\w-]*(?:theme|scheme|mode|contrast)[\\w-]*)\\s*=\\s*["']?([^"'\\]\\s]+)["']?\\s*(?:i\\s*)?\\]/gi;
  const visit = (rules) => { for (const r of rules) { if (r.selectorText) for (const m of r.selectorText.matchAll(re)) { if (!found.has(m[1])) found.set(m[1], new Set()); found.get(m[1]).add(m[2]); } if (r.cssRules) visit(r.cssRules); } };
  let blocked = 0; for (const s of document.styleSheets) { try { visit(s.cssRules); } catch { blocked++; } }
  const out = []; for (const [attr, vals] of found) { const on = document.documentElement.hasAttribute(attr) ? document.documentElement : document.body.hasAttribute(attr) ? document.body : null; if (!on) continue;
    const cur = on.getAttribute(attr); for (const v of vals) if (v !== cur && !/^(auto|system|os|default|inherit)$/i.test(v)) out.push({ attr, value: v }); }
  const themed = [...document.documentElement.attributes, ...document.body.attributes].some((a) => /theme|scheme|mode|contrast/i.test(a.name));
  return { themes: out, blocked: themed ? blocked : 0 }; })()`;
const applyTheme = (t) => `(() => { const st = document.createElement("style"); st.textContent = "*,*::before,*::after{transition:none!important;animation-duration:0s!important}"; document.head.appendChild(st);
  const attr = ${JSON.stringify(t.attr)}, value = ${JSON.stringify(t.value)};
  if (attr === "class") document.documentElement.classList.add(value);
  else (document.body.hasAttribute(attr) && !document.documentElement.hasAttribute(attr) ? document.body : document.documentElement).setAttribute(attr, value);
  return new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(() => r(true), 150)))); })()`;
// Text spacing (WCAG 1.4.12): text that newly overflows a clipping box (cut off, or truncated with an ellipsis).
const TEXT_SPACING = `(() => {
  const all = []; const roots = [document]; const walk = (r) => { for (const el of r.querySelectorAll("*")) { all.push(el); if (el.shadowRoot) { roots.push(el.shadowRoot); walk(el.shadowRoot); } } }; walk(document.body);
  const ENTRY = "input,textarea,select,[contenteditable]:not([contenteditable=false])";
  const ui = (root) => { let t = ""; const w = (n) => { if (t.length > 400) return; if (n.nodeType === 3) { t += n.nodeValue + " "; return; } if (n.nodeType !== 1 || n.matches(ENTRY) || n.isContentEditable || /^(SCRIPT|STYLE)$/.test(n.tagName)) return; for (const c of n.childNodes) w(c); }; w(root); return t; };
  // An editing host is measured like any text box, but named by structure only (its content is entered data).
  const editRoot = (el) => el.isContentEditable && !(el.parentElement && el.parentElement.isContentEditable);
  const cands = all.filter((el) => el.getClientRects().length && (editRoot(el) || (ui(el).trim() && !el.matches(ENTRY) && !el.isContentEditable)) && !/^(SELECT|TEXTAREA|OPTION|SCRIPT|STYLE|svg)$/.test(el.tagName) && !el.matches(".fk-sr-only") && el.getBoundingClientRect().width > 1);
  const clipX = (cs) => /hidden|clip/.test(cs.overflowX), clipY = (cs) => /hidden|clip/.test(cs.overflowY);
  const state = (el) => { const cs = getComputedStyle(el); return { h: clipX(cs) && el.scrollWidth > el.clientWidth + 2, v: clipY(cs) && el.scrollHeight > el.clientHeight + 2 }; };
  const before = new Map(cands.map((el) => [el, state(el)]));
  const css = "*{line-height:1.5!important;letter-spacing:.12em!important;word-spacing:.16em!important} p{margin-bottom:2em!important}";
  for (const r of roots) { const st = document.createElement("style"); st.textContent = css; (r === document ? document.head : r).appendChild(st); }
  return new Promise((res) => requestAnimationFrame(() => setTimeout(() => {
    const bad = [], review = [];
    const name = (el) => el.tagName.toLowerCase() + (el.id ? "#" + el.id : "") + (typeof el.className === "string" && el.className.trim() ? "." + el.className.trim().split(/\\s+/)[0] : "") + (editRoot(el) ? " (editable field)" : ' "' + ui(el).replace(/\\s+/g, " ").trim().slice(0, 30) + '"');
    for (const el of cands) {
      const b = before.get(el), a = state(el);
      if (!((a.h && !b.h) || (a.v && !b.v))) continue;
      const full = editRoot(el) ? "" : ui(el).replace(/\\s+/g, " ").trim();
      const alt = (el.getAttribute("title") || el.getAttribute("aria-label") || (el.closest("[title]") || { title: "" }).title || "").trim();
      (alt && alt.includes(full.slice(0, 20)) ? review : bad).push(el);
    }
    const inner = (list) => list.filter((el) => !list.some((o) => o !== el && el.contains(o)));
    res({ bad: inner(bad).slice(0, 4).map(name), badCount: inner(bad).length, review: inner(review).slice(0, 4).map(name), reviewCount: inner(review).length });
  }, 150)));
})()`;
const COLOUR_RULES = new Set(["contrast", "contrast-unknown", "field-boundary", "field-boundary-unknown"]);

// Serve a local page from its site root, start the browser, open a tab.
async function start() {
  let url = target;
  const root = file ? siteRoot(realpathSync(file)) : null;
  if (file) {
    const real = realpathSync(file);
    if (real !== root && !real.startsWith(root + sep)) throw new Error(`the page ${file} is outside --root ${root}`);
    step = "starting the local server";
    server = await serve(root, { kitDir: resolve(here, "..", "assets") });
    url = `http://127.0.0.1:${server.address().port}/${relative(root, real).split(sep).map(encodeURIComponent).join("/")}`;
  }
  step = opt("--browser") ? "connecting to the open browser" : "starting the browser";
  browser = opt("--browser") ? await Browser.attach(resolve(opt("--browser")), { origin: new URL(target).origin }) : await Browser.launch();
  return { url, root, page: await browser.newPage() };
}
async function stop() {
  if (browser) await browser.close().catch(() => browser.kill());
  if (server) server.close();
}

if (walk) {
  // --walk: start at the first of --widths (default 1280). Resize keeps this session and input device.
  let started = false;
  try {
    const { url, page } = await start();
    started = true;
    const w = (opt("--widths") && widths[0]) || 1280;
    cover = false; // no safe-area pass: it would load the page a second time at touch widths
    const device = sizeOf(w);
    process.exitCode = await W.walkMode({ page, browser, walk, keyboard: flag("--keyboard"), width: w, touch: device.touch, open: () => load(page, url, w),
      resize: (width) => page.viewport({ width, ...device }),
      reload: async () => { await page.reload(); await runSetup(page); }, named, base: walkBase, outDir, show, json: flag("--json"),
      target: isUrl ? safeUrl(target).replace(/\?…$/, "") : target, label: rawLabel, labelFile: label && label !== rawLabel ? label : undefined, setup: !!setup });
  } catch (e) {
    // A walk that never started must not leave an earlier walk's report behind as this one's.
    if (!started) for (const ext of ["json", "md"]) rmSync(named(walkBase, null, ext), { force: true });
    const own = /no browser is open|not a browser that --login opened|was opened to log in to/.test((e && e.message) || "");
    console.error("inspect failed: " + (own ? e.message : W.walkFailure(e)));
    process.exitCode = 2;
  } finally {
    await stop();
  }
} else try {
  // From its first moment this run replaces the last report, with a record that it has no result yet.
  phase = "running";
  writeNoResult({ at: "start", kind: "interrupted", message: "The run did not finish." });
  const { url, root, page } = await start();
  step = "preparing the page";
  const tabStops = {};
  const plan = {}; // --mockup: what the overlay drew per width (levels, button types, focus stops)
  // Network failures in every load, setup and theme pass, tagged with the pass that sent the request (M15).
  // Keyed by the full URL in memory so two resources never merge (M13); reports show only the redacted URL.
  curAt = "load";
  const reqs = new Map(), netFails = new Map();
  await page.send("Network.enable");
  const origin = isUrl ? new URL(target).origin : null;
  const noteFail = (id, u, kind, type) => {
    const r = reqs.get(id) || {};
    u = u || r.url;
    if (!u || /^(data|blob|about|chrome-extension):/.test(u) || /\/favicon\.ico$/.test(u.split(/[?#]/)[0])) return;
    const cur = netFails.get(u) || { url: safeUrl(u), kind, type: type || r.type || "", at: new Set(), same: true };
    try { cur.same = new URL(u).origin === (origin || new URL(url).origin); } catch { /* keep */ }
    if (/^HTTP/.test(kind) || !/^HTTP/.test(cur.kind)) cur.kind = kind;
    cur.at.add(r.at || curAt); netFails.set(u, cur);
  };
  browser.listeners.add((msg) => {
    if (msg.sessionId !== page.s) return;
    const p = msg.params || {};
    // A page's beforeunload prompt (unsaved edits) or alert would block the next load: accept it.
    if (msg.method === "Page.javascriptDialogOpening") { page.send("Page.handleJavaScriptDialog", { accept: true }).catch(() => {}); return; }
    if (msg.method === "Network.requestWillBeSent") reqs.set(p.requestId, { url: p.request && p.request.url, type: p.type, at: (reqs.get(p.requestId) || {}).at || curAt });
    else if (msg.method === "Network.responseReceived" && p.response && p.response.status >= 400) noteFail(p.requestId, p.response.url, `HTTP ${p.response.status}`, p.type);
    else if (msg.method === "Network.loadingFailed" && !p.canceled) noteFail(p.requestId, null, p.errorText || "failed", p.type);
    else if (msg.method === "Network.loadingFinished") reqs.delete(p.requestId);
  });
  let landed;
  for (const w of widths) {
    curAt = `${w}px`;
    const s = await load(page, url, w);
    if (landed === undefined) {
      // The page that was measured is not always the page that was asked for (a redirect to a sign-in page).
      const at = await page.eval("location.origin + location.pathname"), want = new URL(url), norm = (u) => String(u).replace(/\/+$/, "");
      landed = norm(at) === norm(want.origin + want.pathname) ? null : at;
      if (landed) findings.push({ rule: "redirected", level: "WARN", msg: `The page redirected to ${safeUrl(landed)}: the checks describe that page. If it is a sign-in page, the browser is not logged in`, source: "Inspector", el: "", at: "load" });
    }
    const r = await measure(page, s, w);
    addAll(r.findings, `${w}px`);
    const png = named(mockup ? "mockup-plain" : "page", w);
    step = "taking the screenshot";
    writeFileSync(png, await page.screenshot());
    shots.push(png);
    if (mockup) {
      // The overlay numbers the observed Tab sequence; without the walk it falls back to an approximation.
      if (!flag("--no-tab")) tabStops[w] = await tabWalk(page, `${w}px`);
      step = "drawing the mockup overlay";
      const sum = await page.eval(`(${OVERLAY})({}, (${SHARED})())`);
      step = "taking the screenshot";
      plan[w] = { levels: sum.levels, buttons: sum.buttons, focusables: sum.focusables, focusObserved: sum.focusObserved };
      const ann = named("mockup", w);
      writeFileSync(ann, await page.screenshot());
      shots.push(ann);
      if (w >= 1024) {
        const missing = [1, 2].filter((l) => !sum.levels[l]);
        if (missing.length) findings.push({ rule: "plan-levels", level: "WARN", msg: `No element marked data-level=${missing.join(" or ")}; mark the planned hierarchy`, source: "visual-hierarchy.md §6", el: "", at: `${w}px` });
      }
      if (sum.buttons["?"]) findings.push({ rule: "plan-button-type", level: "WARN", msg: `${sum.buttons["?"]} buttons have a type the overlay cannot tell from classes or colour (marked ?); add data-button="emphasized|standard|ghost|transparent|accept|reject|attention"`, source: "Fiori Button", el: "", at: `${w}px` });
    } else if (!flag("--no-tab") && (w === 390 || w === 768 || w === 1280 || widths.length === 1)) tabStops[w] = await tabWalk(page, `${w}px`);
  }

  const modes = [];
  if (!flag("--no-modes") && !mockup) {
    const w = widths.includes(1280) ? 1280 : widths[widths.length - 1];
    curAt = `${w}px`;
    const s = await load(page, url, w);
    step = "reading the page's colours and themes";
    const base = await page.eval(FINGERPRINT);
    const detected = await page.eval(THEMES);
    const pass = async (name, how) => {
      step = "comparing with the base page";
      const fp = await page.eval(FINGERPRINT);
      if (fp === base && !fp.endsWith("!")) { modes.push({ name, checked: false, note: "the page does not change" }); return; }
      const r = await measure(page, s, w);
      addAll(r.findings.filter((f) => COLOUR_RULES.has(f.rule)), `${w}px ${name}`);
      const png = named("page", w).replace(/\.png$/, `-${name.replace(/[^\w.-]+/g, "_")}.png`);
      step = "taking the screenshot";
      writeFileSync(png, await page.screenshot());
      shots.push(png);
      modes.push({ name, checked: true, how });
    };
    // OS settings: Dark Mode, Increase Contrast (light and dark), Windows forced colors.
    for (const m of [
      { name: "dark", features: [{ name: "prefers-color-scheme", value: "dark" }] },
      { name: "high-contrast", features: [{ name: "prefers-contrast", value: "more" }] },
      { name: "high-contrast-dark", features: [{ name: "prefers-contrast", value: "more" }, { name: "prefers-color-scheme", value: "dark" }] },
      { name: "forced-colors", features: [{ name: "forced-colors", value: "active" }] }, // Windows High Contrast
    ]) { curAt = `${w}px ${m.name}`; await load(page, url, w, withBase(m.features)); await pass(m.name, "OS setting"); }
    // Explicit themes (a theme attribute the app switches): --theme, or detected from the CSS.
    const given = opt("--theme");
    const explicit = given && given !== "none" ? given.split(",").map((t) => { const [attr, ...v] = t.split("="); return { attr: attr.trim(), value: v.join("=").trim() }; }).filter((t) => t.attr && t.value) : [];
    // --theme adds to the themes detected in the CSS (it never replaces them); "none" turns both off.
    const themes = given === "none" ? [] : [...explicit, ...detected.themes].filter((t, i, a) => a.findIndex((o) => o.attr === t.attr && o.value === t.value) === i);
    if (given === "none" && detected.themes.length) modes.push({ name: "themes", checked: false, note: `--theme none: ${detected.themes.map((t) => `${t.attr}=${t.value}`).join(", ")} detected but not checked` });
    for (const t of themes) {
      curAt = `${w}px ${t.attr}=${t.value}`;
      await load(page, url, w);
      step = "applying the theme";
      await page.eval(applyTheme(t));
      await pass(`${t.attr}=${t.value}`, explicit.some((e) => e.attr === t.attr && e.value === t.value) ? "--theme" : "detected in CSS");
    }
    if (given !== "none" && detected.blocked) modes.push({ name: "themes", checked: false, note: `${detected.blocked} cross-origin stylesheets could not be read for theme switches; pass --theme` });
    // Reduced motion: no infinite or long animations should keep running (busy indicators excepted)
    curAt = `${w}px reduced-motion`;
    await load(page, url, w, withBase([{ name: "prefers-reduced-motion", value: "reduce" }]));
    step = "checking animations";
    const moving = await page.eval(`document.getAnimations().filter(a => a.playState === "running" && !(a.effect && a.effect.target && a.effect.target.closest && a.effect.target.closest(".fk-busy,[role=progressbar],[aria-busy=true]"))).map(a => { const t = a.effect && a.effect.getTiming ? a.effect.getTiming() : {}; return (t.iterations === Infinity || (t.duration || 0) > 500) ? (a.effect.target && a.effect.target.className || "?") : null; }).filter(Boolean).slice(0, 3)`);
    if (moving.length) findings.push({ rule: "reduced-motion", level: "WARN", msg: `Animations keep running with Reduce Motion on: ${moving.join("; ")}`, source: "WCAG 2.3.3; Apple HIG Reduce Motion", el: "", at: `${w}px` });
    // Text spacing (WCAG 1.4.12): content must not be cut off or newly truncated
    curAt = `${w}px text-spacing`;
    await load(page, url, w);
    step = "checking text spacing";
    const ts = await page.eval(TEXT_SPACING);
    if (ts.badCount) findings.push({ rule: "text-spacing", level: "FAIL", msg: `Text is cut off or truncated with increased text spacing (${ts.badCount}): ${ts.bad.join("; ")}`, source: "WCAG 1.4.12", el: "", at: `${w}px` });
    if (ts.reviewCount) findings.push({ rule: "text-spacing-truncated", level: "WARN", msg: `Text becomes truncated with increased text spacing; the full text is only in a tooltip or aria-label (${ts.reviewCount}): ${ts.review.join("; ")}`, source: "WCAG 1.4.12 (needs review)", el: "", at: `${w}px` });
  }

  // Resources: missing files, and kit files served from the skill instead of the project.
  curAt = "end"; step = "writing the report";
  const log = server ? server.fk.log : { missing: [], substituted: [] };
  for (const m of log.missing) if (![...netFails.values()].some((f) => f.url.endsWith(m.split(/[?#]/)[0]))) netFails.set("local:" + m, { url: m, kind: "HTTP 404", type: "", at: new Set(["load"]), same: true });
  const isCode = (f) => /^(Stylesheet|Script)$/i.test(f.type || "") || /\.(css|m?js)$/i.test(extname(f.url.split(/[?#]/)[0]));
  const all = [...netFails.values()].map((f) => ({ ...f, level: isCode(f) ? "FAIL" : "WARN", states: [...f.at] }));
  // Required CSS and JS fail the inspection on any origin and by any mechanism (M14): the state was measured
  // without them. A network error (no HTTP status) on another origin may mean this machine is offline.
  const describe = (list) => list.slice(0, 5).map((f) => `${f.url} (${f.kind}; ${f.states.slice(0, 3).join(", ")}${f.states.length > 3 ? ", …" : ""})`).join(", ") + (list.length > 5 ? `, and ${list.length - 5} more (see resources in report.json)` : "");
  const broken = all.filter((f) => f.level === "FAIL"), other = all.filter((f) => f.level === "WARN");
  const offline = broken.some((f) => !f.same && !/^HTTP/.test(f.kind));
  if (broken.length) findings.push({ rule: "resource-missing", level: "FAIL", msg: `Stylesheets or scripts the page loads failed: ${describe(broken)}. The measurements in those states lack these files${offline ? "; a network error on another origin can also mean this machine is offline, so check the connection, then rerun" : ""}`, source: "Page integrity", el: "", at: "load" });
  if (other.length) findings.push({ rule: "resource-missing", level: "WARN", msg: `Files the page requests failed: ${describe(other)}${file ? " (outside the served root? pass --root)" : ""}`, source: "Page integrity", el: "", at: "load" });
  if (log.substituted.length) findings.push({ rule: "kit-fallback", level: "WARN", msg: `Not in the project, served from the skill's assets/ instead: ${log.substituted.slice(0, 6).join(", ")}. Fine before inline-kit.mjs bundles the page; in a project build, copy the kit files or fix the href`, source: "css-kit.md §2", el: "", at: "load" });

  // ---- merge and report ----
  const merged = new Map();
  for (const f of findings) {
    const key = `${f.rule}|${f.level}|${f.msg.replace(/\d+(\.\d+)?/g, "#")}|${f.el}`;
    if (merged.has(key)) { if (!merged.get(key).at.includes(f.at)) merged.get(key).at.push(f.at); } else merged.set(key, { ...f, at: [f.at] });
  }
  const list = [...merged.values()].sort((a, b) => (a.level === b.level ? 0 : a.level === "FAIL" ? -1 : 1));
  const fails = list.filter((f) => f.level === "FAIL").length, warns = list.length - fails;
  const report = { target: isUrl ? safeUrl(target) : target, label: rawLabel || undefined, labelFile: label && label !== rawLabel ? label : undefined, setup: setup ? "ran" : undefined, root: root || undefined, mode: mockup ? "mockup" : "check", widths, landed: landed ? safeUrl(landed) : undefined, fails, warns, modes, findings: list,
    kitFromSkill: log.substituted, resources: all.map(({ url, kind, type, states, level }) => ({ url, kind, type, states, level })), screenshots: shots.map(show), tabStops, plan: mockup ? plan : undefined };
  writeFileSync(join(outDir, `${reportBase}.json`), JSON.stringify(report, null, 2));
  const modeLine = modes.length ? "Modes: " + modes.map((m) => `${m.name} ${m.checked ? "checked" : `not checked (${m.note})`}`).join(" · ") : "";
  const lines = [`# Inspection: ${isUrl ? safeUrl(target) : target}${rawLabel ? ` (${rawLabel})` : ""}`, "", `Mode: ${report.mode} · widths ${widths.join(", ")} · ${fails} FAIL · ${warns} WARN`, ...(modeLine ? [modeLine] : []), ""];
  for (const f of list) lines.push(`- **${f.level}** \`${f.rule}\` (${f.source}) at ${f.at.join(", ")}: ${f.msg}${f.el ? ` — ${f.el}` : ""}`);
  lines.push("", "Screenshots:", ...report.screenshots.map((s) => `- ${s}`));
  writeFileSync(join(outDir, `${reportBase}.md`), lines.join("\n") + "\n");
  phase = "done";
  if (flag("--json")) console.log(JSON.stringify(report, null, 2));
  else {
    console.log(lines.slice(0, modeLine ? 4 : 3).join("\n"));
    for (const f of list) console.log(`${f.level} ${f.rule} [${f.source}] @ ${f.at.join(",")}: ${f.msg}${f.el ? "  <" + f.el + ">" : ""}`);
    console.log(`\nScreenshots (open and look at every one):\n${report.screenshots.map((s) => "  " + s).join("\n")}\nReport: ${show(join(outDir, `${reportBase}.md`))}`);
  }
  process.exitCode = mockup ? 0 : fails ? 1 : 0;
} catch (e) {
  console.error(failRun(e));
  process.exitCode = 2;
} finally {
  await stop();
}
