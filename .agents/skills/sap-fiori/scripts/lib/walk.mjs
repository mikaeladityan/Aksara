// sap-fiori skill / walk: `inspect.mjs --walk`. Performs the steps of a task in the page with real input (mouse
// clicks, or taps below 1024px; key events; inserted text) and records what the interface did after each step:
// whether every action was performed and reached its target, how long the page took to settle, focus, dialogs,
// live-region messages, new and removed text, native dialogs and how they were answered, page errors, failed
// requests, the URL, a screenshot, and the step's expectations.
// It never writes what was typed, the `is` of a value expectation, an eval script, --setup, a field's value, or a
// URL's query or fragment; an observed string that contains one shows "[entered text]" there instead.
import { readFileSync, writeFileSync, existsSync, readdirSync, rmSync } from "node:fs";
import { join, dirname, basename } from "node:path";
import { fileURLToPath } from "node:url";
import { sleep, parseKey } from "./cdp.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const WALK = readFileSync(join(here, "walk.js"), "utf8");
const SHARED = readFileSync(join(here, "shared.js"), "utf8");
const QUIET = 300, SETTLE_CAP = 5000, EXPECT_MS = 3000, WAIT_CAP = 10000, LOCATE_RETRY = 1000, MAX_TABS = 150, REPORT_MS = 600;
const NET = {
  offline: { offline: true, latency: 0, downloadThroughput: -1, uploadThroughput: -1 },
  slow: { offline: false, latency: 2000, downloadThroughput: 50000, uploadThroughput: 50000 }, // about "Slow 3G"
  online: { offline: false, latency: 0, downloadThroughput: -1, uploadThroughput: -1 },
};
// Errors of an evaluation that a navigation interrupted (the document went away): retried, not reported.
const NAVIGATING = /context|destroyed|navigat|Cannot find|Target closed|timed out/i;
const FLAG_WORDS = /^(true|false|checked|unchecked|on|off|yes|no|mixed)$/i;

// ---- The walk file ----
const isTarget = (v) => typeof v === "string" && v.trim() !== "" && !/^(text|label)=\s*$/.test(v);
const isCss = (v) => typeof v === "string" && v.trim() !== "" && !/^(text|label)=/.test(v);
const isObj = (v) => !!v && typeof v === "object" && !Array.isArray(v);
const only = (v, keys) => isObj(v) && Object.keys(v).every((k) => keys.includes(k));
const str = (v) => typeof v === "string" && v.trim() !== "";
const ACTIONS = {
  click: [(v) => isTarget(v), 'a target: "#save", "text=Save" or "label=Name"'],
  type: [(v) => only(v, ["into", "text", "clear"]) && isTarget(v.into) && typeof v.text === "string" && (v.clear === undefined || typeof v.clear === "boolean"), '{ "into": target, "text": "…", "clear": true|false }'],
  press: [(v) => typeof v === "string" && !!parseKey(v), 'a key or chord such as "Enter", "Escape", "Tab", "Shift+Tab", "Space", "ArrowDown"'],
  select: [(v) => only(v, ["in", "option"]) && isTarget(v.in) && str(v.option), '{ "in": target, "option": "visible label" }'],
  wait: [(v) => typeof v === "number" && Number.isFinite(v) && v >= 0, "milliseconds"],
  waitFor: [(v) => only(v, ["text", "gone", "timeout"]) && (str(v.text) ? v.gone === undefined : str(v.gone) && v.text === undefined) && (v.timeout === undefined || (typeof v.timeout === "number" && Number.isFinite(v.timeout) && v.timeout > 0)), '{ "text": "…" } or { "gone": "…" }, with an optional "timeout" in milliseconds'],
  reload: [(v) => v === true, "true"],
  resize: [(v) => Number.isInteger(v) && v > 0 && v <= 10000, "a viewport width from 1 to 10000 CSS pixels"],
  network: [(v) => typeof v === "string" && Object.hasOwn(NET, v), '"offline", "slow" or "online"'],
  dialog: [(v) => v === "accept" || v === "dismiss", '"accept" or "dismiss" (how native dialogs are answered for the rest of the step)'],
  eval: [(v) => str(v), "JavaScript as text"],
};
const EXPECTS = {
  text: [str, "text"],
  gone: [str, "text"],
  visible: [isTarget, "a target"],
  hidden: [isTarget, "a target"],
  focus: [isTarget, "a target"],
  url: [(v) => typeof v === "string" && v !== "", "part of the path"],
  value: [(v) => only(v, ["of", "is"]) && isTarget(v.of) && typeof v.is === "string", '{ "of": target, "is": "…" }'],
  count: [(v) => only(v, ["of", "is"]) && isCss(v.of) && Number.isInteger(v.is) && v.is >= 0, '{ "of": "CSS selector", "is": number }'],
};
const safeError = (msg) => Object.assign(new Error(msg), { walkSafe: true });
// Reads and checks a walk file. Errors name the place and the expected shape, never a key or value from the file.
export function readWalk(path) {
  if (!existsSync(path)) throw safeError(`walk file not found: ${path}`);
  let src;
  try { src = readFileSync(path, "utf8"); } catch { throw safeError(`the walk file could not be read: ${path}`); }
  let w;
  try { w = JSON.parse(src); } catch (e) {
    const at = String(e && e.message).match(/position (\d+)/);
    throw safeError(`the walk file is not valid JSON${at ? ` (line ${src.slice(0, Number(at[1])).split("\n").length})` : ""}: ${path}`);
  }
  const bad = (where, what) => { throw safeError(`walk file ${path}: ${where} ${what}`); };
  if (!isObj(w)) bad("the top level", 'must be an object with "steps"');
  if (Object.keys(w).some((k) => !["task", "steps"].includes(k))) bad("the top level", 'has a key other than "task" and "steps"');
  if (w.task !== undefined && typeof w.task !== "string") bad('"task"', "must be text");
  if (!Array.isArray(w.steps) || !w.steps.length) bad('"steps"', "must be a list of at least one step");
  w.steps.forEach((s, i) => {
    const at = `step ${i + 1}`;
    if (!isObj(s)) bad(at, 'must be an object with "wants", "do" and "expect"');
    if (Object.keys(s).some((k) => !["wants", "do", "expect"].includes(k))) bad(at, 'has a key other than "wants", "do" and "expect"');
    if (s.wants !== undefined && typeof s.wants !== "string") bad(`${at}: "wants"`, "must be text");
    for (const [list, kinds, noun] of [["do", ACTIONS, "action"], ["expect", EXPECTS, "expectation"]]) {
      if (s[list] === undefined) continue;
      if (!Array.isArray(s[list])) bad(`${at}: "${list}"`, "must be a list");
      s[list].forEach((a, j) => {
        const where = `${at}, ${noun} ${j + 1}`;
        if (!isObj(a) || Object.keys(a).length !== 1) bad(where, `must be an object with one ${noun} (one of: ${Object.keys(kinds).join(", ")})`);
        const k = Object.keys(a)[0];
        if (!Object.hasOwn(kinds, k)) bad(where, `is not one of: ${Object.keys(kinds).join(", ")}`);
        if (!kinds[k][0](a[k])) bad(where, `("${k}") needs ${kinds[k][1]}`);
      });
    }
  });
  return w;
}

// ---- Privacy ----
const clip = (s, n) => { s = String(s ?? "").replace(/\s+/g, " ").trim(); return s.length > n ? s.slice(0, n - 1) + "…" : s; };
const safeUrl = (u) => { try { const x = new URL(u); return x.origin === "null" ? x.protocol + x.pathname : x.origin + x.pathname + (x.search || x.hash ? "?…" : ""); } catch { return String(u).split(/[?#]/)[0]; } };
// A query or fragment after an absolute URL or a path ("/edit?ticket=…") becomes "?…".
const noQueries = (s) => String(s)
  .replace(/(\b[a-z][\w+.-]*:\/\/[^\s?#'"<>]*)[?#][^\s'"<>)]+/gi, "$1?…")
  .replace(/((?:^|[\s("'=])\.{0,2}\/[^\s?#'"<>]*)[?#][^\s'"<>)]+/g, "$1?…");
const STD_ERRORS = /^(Error|TypeError|RangeError|ReferenceError|SyntaxError|EvalError|URIError|AggregateError|DOMException)$/;
const errorType = (m) => { const t = (String(m).match(/page script failed: ([A-Za-z]+)\b/) || [])[1]; return t && STD_ERRORS.test(t) ? t : "error"; };
const esc = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
const addVariants = (t, min, out) => { t = String(t); for (const v of [t, t.replace(/\s+/g, " ").trim(), ...t.split(/\r?\n/).map((l) => l.trim())]) if (v.length >= min) out.add(v); };
// hard: typed texts and value expectations, anywhere (3 characters or more, any case). soft: field values and URL
// parts the page reported, as whole words of 4 characters or more.
function redactor(hard, soft) {
  const res = [];
  if (hard.size) res.push(new RegExp([...hard].sort((a, b) => b.length - a.length).map(esc).join("|"), "gi"));
  if (soft.size) res.push(new RegExp(`(?<![\\p{L}\\p{N}])(?:${[...soft].sort((a, b) => b.length - a.length).map(esc).join("|")})(?![\\p{L}\\p{N}])`, "giu"));
  return (s) => res.reduce((acc, re) => acc.replace(re, "[entered text]"), noQueries(s));
}
// Applies a redactor to every string of a report except file paths and the report's own words (status, kinds).
const KEEP = new Set(["target", "screenshot", "screenshots", "label", "labelFile", "status", "mode", "input", "type", "reply", "kind", "key", "query", "problems"]);
function redactDeep(v, r, key) {
  if (typeof v === "string") return KEEP.has(key) ? v : r(v);
  if (Array.isArray(v)) return v.map((x) => redactDeep(x, r, KEEP.has(key) ? key : undefined));
  if (isObj(v)) return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, redactDeep(x, r, k)]));
  return v;
}
// A failure message that is safe to print: the walk's own messages, the browser and loading messages the inspector
// writes itself (URLs without query), or only the kind of error. A page's error text is never printed.
const SAFE = [/^walk file /, /^the walk file /, /^No Chrome/, /^Chrome (did not start|stopped)/, /^Node 22/, /^The connection to Chrome/, /^CDP connection failed/, /^could not open /, / did not finish loading/, / answered HTTP \d+/, /^--setup failed \(/, /^the page /, / timed out after \d+s$/, /^E[A-Z]+: /];
export function walkFailure(e) {
  const m = String((e && e.message) || e || "");
  if (e && e.walkSafe) return m;
  if (/^page script failed/.test(m)) return `a script in the page failed (${errorType(m)})`;
  if (SAFE.some((r) => r.test(m))) return clip(noQueries(m), 300);
  return "an unexpected error in the inspector (no details are shown, as they could quote the page)";
}

// ---- Running it ----
// o: { page, browser, walk, keyboard, width, touch, open(), resize(width), reload(), named, base, outDir, show, json, target, label,
// labelFile, setup }. open() loads the page and runs --setup at the walk's width; reload() reloads it and runs --setup.
// Returns the exit code: 0 every action was performed and every expectation held, 1 an action failed or an expectation
// did not hold, 2 the inspector could not perform an action or check an expectation (the report says which).
export async function walkMode(o) {
  const { page, browser, walk, keyboard, width, touch } = o;
  const hard = new Set(), soft = new Set();
  for (const s of walk.steps) {
    for (const a of s.do || []) if (a.type) addVariants(a.type.text, 3, hard);
    for (const x of s.expect || []) if (x.value && !FLAG_WORDS.test(x.value.is.trim())) addVariants(x.value.is, 3, hard);
  }
  const secrets = [...hard];
  const noteUrl = (u) => { try { const x = new URL(u); for (const part of [x.search.slice(1), x.hash.slice(1)]) { if (!part) continue; addVariants(decodeURIComponent(part.replace(/\+/g, " ")), 4, soft); for (const [, v] of new URLSearchParams(part)) addVariants(v, 4, soft); } } catch { /* not a URL */ } };

  // Earlier files of this run's name go first, so a report never sits beside screenshots of another run.
  const stem = basename(o.named(o.base, null, "json")).replace(/\.json$/, "");
  for (const f of readdirSync(o.outDir)) if (f === `${stem}.json` || f === `${stem}.md` || new RegExp(`^${esc(stem)}-\\d{2}\\.png$`).test(f)) rmSync(join(o.outDir, f), { force: true });

  const reqs = new Map(), reports = [];
  const logs = [{ native: [], errors: [], failed: [] }]; // logs[0]: while the page loads; logs[n]: step n and after it
  let stepNo = 0, answer = "accept";
  const logOf = (n) => logs[n] || logs[stepNo];
  const failed = (id, url, kind) => {
    const r = reqs.get(id) || {};
    const u = url || r.url;
    if (!u || /^(data|blob|about|chrome-extension):/.test(u) || /\/favicon\.ico$/.test(u.split(/[?#]/)[0])) return;
    noteUrl(u);
    const from = r.step ?? stepNo, list = logOf(from).failed;
    if (!list.some((f) => f.url === safeUrl(u) && f.kind === kind)) list.push({ url: safeUrl(u), kind, ...(from !== stepNo ? { late: true } : {}) });
  };
  const errorText = (d) => {
    const frames = (d && d.stackTrace && d.stackTrace.callFrames) || [];
    // Code the walk itself ran (an eval action, --setup) has no script URL: its message can quote that code.
    if (!d || (!d.url && !frames.some((f) => f.url))) return "an error in a script the walk ran (eval or --setup); the message is not shown";
    return String((d.exception && d.exception.description) || d.text || "error").split("\n")[0].slice(0, 5000);
  };
  const listener = (msg) => {
    if (msg.sessionId !== page.s) return;
    const p = msg.params || {};
    if (msg.method === "Page.javascriptDialogOpening") {
      // Native alert, confirm, prompt and beforeunload dialogs would block the page: answered as the step says
      // (accepted unless a "dialog": "dismiss" action came before), and the reply is checked.
      const accept = answer !== "dismiss";
      const entry = { type: p.type, message: String(p.message || "").slice(0, 5000), reply: accept ? "accepted" : "dismissed" };
      logOf(stepNo).native.push(entry);
      page.send("Page.handleJavaScriptDialog", accept && p.type === "prompt" ? { accept, promptText: p.defaultPrompt || "" } : { accept }).catch(() => { entry.reply = "not answered (the reply failed)"; });
    } else if (msg.method === "Runtime.bindingCalled" && p.name === "__fkWalkReport") { try { reports.push(JSON.parse(p.payload)); } catch { /* not ours */ } }
    else if (msg.method === "Runtime.exceptionThrown") logOf(stepNo).errors.push(errorText(p.exceptionDetails));
    else if (msg.method === "Network.requestWillBeSent") reqs.set(p.requestId, { url: p.request && p.request.url, step: (reqs.get(p.requestId) || {}).step ?? stepNo, waits: /^(XHR|Fetch)$/.test(p.type || "") });
    else if (msg.method === "Network.responseReceived" && p.response && p.response.status >= 400) failed(p.requestId, p.response.url, `HTTP ${p.response.status}`);
    else if (msg.method === "Network.loadingFinished") reqs.delete(p.requestId);
    else if (msg.method === "Network.loadingFailed") {
      const r = reqs.get(p.requestId) || {};
      if (!p.canceled) failed(p.requestId, null, p.errorText || "failed");
      else if (r.waits) failed(p.requestId, null, "cancelled"); // an aborted fetch or XHR (also by a navigation)
      reqs.delete(p.requestId);
    }
  };
  browser.listeners.add(listener);
  let infra = null; // the first thing the inspector itself could not do
  try {
    await page.send("Network.enable");
    await page.send("Runtime.addBinding", { name: "__fkWalkReport" });
    // Every CSS target is checked on the blank tab before the page loads: a selector the browser rejects is an error
    // in the walk file, found before the page (or --setup) can do anything.
    const css = [];
    walk.steps.forEach((s, i) => {
      (s.do || []).forEach((a, j) => { const [k, v] = Object.entries(a)[0]; const t = k === "click" ? v : k === "type" ? v.into : k === "select" ? v.in : null; if (t) css.push([t, `step ${i + 1}, action ${j + 1}`]); });
      (s.expect || []).forEach((x, j) => { const [k, v] = Object.entries(x)[0]; const t = ["visible", "hidden", "focus"].includes(k) ? v : k === "value" || k === "count" ? v.of : null; if (t) css.push([t, `step ${i + 1}, expectation ${j + 1}`]); });
    });
    const plain = css.filter(([t]) => !/^(text|label)=/.test(t));
    const bad = plain.length ? await page.eval(`${JSON.stringify(plain.map(([t]) => t))}.map((s) => { try { document.querySelector(s); return false; } catch { return true; } })`) : [];
    const firstBad = plain.find((_, i) => bad[i]);
    if (firstBad) throw safeError(`walk file: ${firstBad[1]}: the target is not a valid CSS selector`);

    await o.open();
    try { noteUrl(await page.eval("location.href", 5000)); } catch { /* navigating */ }

    // The walk's helpers, installed in the current document (again after a navigation or reload).
    const install = `(${WALK})((${SHARED})(), ${JSON.stringify({ secrets })})`;
    async function kit(wait = 10000) {
      const t0 = Date.now();
      for (;;) {
        let st = "loading";
        try { st = await page.eval("window.__fkWalk ? 'ready' : document.readyState", 5000); } catch { /* navigating */ }
        if (st === "ready") return true;
        if (st === "complete" || (st === "interactive" && Date.now() - t0 > 3000)) {
          try { await page.eval(install, 10000); return true; } catch (e) { if (!NAVIGATING.test(e.message)) throw e; /* navigated meanwhile */ }
        }
        if (Date.now() - t0 >= wait) return false;
        await sleep(100);
      }
    }
    async function call(expr, timeout = 30000) {
      for (let tries = 0; ; tries++) {
        if (!(await kit())) throw safeError("the page did not finish loading");
        try { return await page.eval(`window.__fkWalk.${expr}`, timeout); } catch (e) {
          if (tries >= 2 || !(NAVIGATING.test(e.message) || /undefined/.test(e.message))) throw e;
          await sleep(200);
        }
      }
    }
    const busy = () => [...reqs.values()].some((r) => r.waits && r.step === stepNo);
    // Settled: no DOM change for 300 ms, and no request (fetch, XHR) or short timer the step started still pending
    // for 300 ms. ms: from the end of the actions to the last change or the last pending work.
    async function settle() {
      const t0 = Date.now();
      let lastBusy = t0;
      for (;;) {
        let q = null;
        try { q = await page.eval("window.__fkWalk ? window.__fkWalk.quiet() : null", 5000); } catch { /* navigating */ }
        const now = Date.now();
        if (!q) { await kit(0); lastBusy = Date.now(); }
        else if (q.timers || busy()) lastBusy = now;
        else if (q.quiet >= QUIET && now - lastBusy >= QUIET) return { ms: Math.max(0, Math.max(now - q.quiet, lastBusy) - t0), settled: true };
        if (now - t0 >= SETTLE_CAP) return { ms: now - t0, settled: false };
        await sleep(50);
      }
    }
    async function locate(target, pointer) {
      const t0 = Date.now();
      for (;;) {
        const r = await call(`locate(${JSON.stringify(target)}, ${pointer})`);
        if (r.ok || Date.now() - t0 >= LOCATE_RETRY) return r;
        await sleep(100);
      }
    }
    // Keyboard only: Tab from wherever focus is until the target has it. A focus stop seen again (not just staying
    // in one control, such as the parts of a date field) means focus went round without reaching it.
    async function tabTo(target) {
      const r = await locate(target, false);
      if (!r.ok) return r;
      let f = await call("focusInfo()");
      if (f.on) return { ...r, tabs: 0 };
      const seen = new Set([f.id]);
      let last = f.id;
      for (let i = 1; i <= MAX_TABS; i++) {
        await page.key("Tab");
        f = await call("focusInfo()");
        if (!f.found) return { ok: false, reason: "not found (it went away while tabbing)", desc: r.desc };
        if (f.on) return { ...r, tabs: i };
        if (f.id !== last && seen.has(f.id)) return { ok: false, reason: `not reachable by Tab (focus went round after ${i} presses)`, desc: r.desc };
        seen.add(f.id);
        last = f.id;
      }
      return { ok: false, reason: `not reachable by Tab (not reached in ${MAX_TABS} presses)`, desc: r.desc };
    }
    const reach = (target) => (keyboard ? tabTo(target) : locate(target, true));
    const tabsNote = (r) => (keyboard ? `, reached with ${r.tabs} × Tab` : "");
    const point = (r) => (touch ? page.tap(r.x, r.y) : page.click(r.x, r.y));
    async function received(kind, ms) {
      const t0 = Date.now();
      for (;;) {
        const r = reports.find((x) => x.kind === kind);
        if (r || Date.now() - t0 >= ms) return r || null;
        await sleep(20);
      }
    }
    const newDocument = async () => { try { return await page.eval("!window.__fkWalk", 3000); } catch { return true; } };

    async function act(a) {
      const [k, v] = Object.entries(a)[0];
      if (k === "click") {
        const did = `click ${v}`;
        const r = await reach(v);
        if (!r.ok) return { did, ok: false, reason: r.reason, on: r.desc };
        reports.length = 0;
        if (keyboard) {
          const key = await call("activationKey()");
          await call(`arm(["key", "click"])`);
          await page.key(key);
          const kr = await received("key", REPORT_MS);
          if (kr && !kr.ok) return { did: `${did}${tabsNote(r)}, then ${key}`, ok: false, reason: `the ${key} key reached ${kr.desc} instead`, on: r.desc, tabs: r.tabs, key };
          const cr = await received("click", 400);
          const base = { did: `${did}${tabsNote(r)}, then ${key}`, on: r.desc, tabs: r.tabs, key };
          if (cr) return cr.ok ? { ...base, ok: true } : { ...base, ok: false, reason: `the click from ${key} reached ${cr.desc} instead` };
          // No click event: a custom control may act on the key itself. It counts only when the page changed.
          await settle();
          if (await newDocument() || (await call("changedSinceArm()"))) return { ...base, ok: true, note: "no click event followed; the page changed after the key" };
          return { ...base, ok: false, reason: `${key} reached it, but no click event followed and nothing changed` };
        }
        await call(`arm(["click"])`);
        await point(r);
        const cr = await received("click", REPORT_MS);
        if (cr) return cr.ok ? { did, ok: true, on: r.desc, input: cr.pointer || undefined } : { did, ok: false, reason: `the click reached ${cr.desc} instead`, on: r.desc };
        if (await newDocument()) return { did, ok: true, on: r.desc, note: "a new page loaded before the click could be confirmed" };
        return { did, ok: false, reason: "no click event reached the page", on: r.desc };
      }
      if (k === "type") {
        const did = `type into ${v.into}${v.clear ? " (cleared first)" : ""}`;
        const r = await reach(v.into);
        if (!r.ok) return { did, ok: false, reason: r.reason, on: r.desc };
        if (!keyboard) await point(r);
        const p = await call(`prepType(${!!v.clear})`);
        const base = { did: did + tabsNote(r), on: r.desc, tabs: r.tabs };
        if (!p.ok) return { ...base, ok: false, reason: p.reason };
        if (p.set) await call(`setValue(${JSON.stringify(v.text)})`);
        else {
          if (p.backspace) await page.key("Backspace");
          if (p.endKey) await page.key("End");
          if (!(await call("focusOk()"))) return { ...base, ok: false, reason: "focus left the field before the text was typed" };
          if (v.text) await page.insertText(v.text);
        }
        const t = await call(`typedOk(${JSON.stringify(v.text)})`);
        return t.ok ? { ...base, ok: true } : { ...base, ok: false, reason: t.reason || "the field does not hold the typed text (rejected or changed by the page)" };
      }
      if (k === "press") {
        const pk = parseKey(v);
        // A typed character is not written (a PIN pressed key by key); named keys and shortcuts are.
        const shown = pk.text && pk.text.trim() && !(pk.modifiers & 7) ? "a character key" : v;
        await page.key(v);
        return { did: `press ${shown}`, ok: true };
      }
      if (k === "select") {
        const did = `select "${v.option}" in ${v.in}`;
        const r = await reach(v.in);
        if (!r.ok) return { did, ok: false, reason: r.reason, on: r.desc };
        const c = await call(`choose(${JSON.stringify(v.option)})`);
        return { did: did + tabsNote(r) + (c.unchanged ? " (it was already chosen)" : ""), ok: c.ok, reason: c.reason, on: r.desc, tabs: r.tabs };
      }
      if (k === "wait") { const ms = Math.min(v, WAIT_CAP); await sleep(ms); return { did: `wait ${ms} ms`, ok: true }; }
      if (k === "waitFor") {
        const want = typeof v.text === "string", s = want ? v.text : v.gone, limit = Math.min(v.timeout ?? 5000, 30000);
        const did = want ? `wait for "${s}"` : `wait for "${s}" to go`;
        const t0 = Date.now();
        for (;;) {
          if ((await call(`hasText(${JSON.stringify(s)})`)) === want) return { did: `${did} (${((Date.now() - t0) / 1000).toFixed(1)} s)`, ok: true };
          if (Date.now() - t0 >= limit) return { did, ok: false, reason: `timed out after ${(limit / 1000).toFixed(1)} s` };
          await sleep(100);
        }
      }
      if (k === "reload") { await o.reload(); return { did: "reload", ok: true }; }
      if (k === "resize") {
        await o.resize(v);
        const actual = await page.eval("window.innerWidth");
        const did = `resize to ${v}px`;
        return actual === v ? { did, ok: true } : { did, ok: false, reason: `layout viewport is ${actual}px` };
      }
      if (k === "network") { await page.send("Network.emulateNetworkConditions", NET[v]); return { did: `network ${v}`, ok: true }; }
      if (k === "dialog") { answer = v; return { did: `answer native dialogs: ${v}`, ok: true }; }
      // eval: the escape hatch. Its source never appears anywhere; a failure gives only a standard error type.
      try { await page.eval(`(async () => { ${v}\n })().then(() => true)`, 15000); return { did: "eval (script not shown)", ok: true }; } catch (e) {
        return { did: "eval (script not shown)", ok: false, reason: `the script failed (${errorType(e.message)})` };
      }
    }
    async function expectAll(list) {
      if (!list.length) return [];
      const t0 = Date.now();
      let res = null, err = null;
      for (;;) {
        try { res = await call(`expect(${JSON.stringify(list)})`); err = null; } catch (e) { res = null; err = e; }
        if ((res && res.every((r) => r.pass)) || Date.now() - t0 >= EXPECT_MS) break;
        await sleep(100);
      }
      if (!res) { infra = infra || { step: stepNo, what: `its expectations could not be checked (${walkFailure(err)})` }; return list.map((x) => ({ check: describeExpect(x), pass: null, error: "could not be checked" })); }
      return list.map((x, i) => ({ check: describeExpect(x), pass: !!res[i].pass, ...(res[i].found !== undefined && !res[i].pass ? { found: res[i].found } : {}) }));
    }

    const steps = [];
    let stopped = false;
    for (let i = 0; i < walk.steps.length; i++) {
      const spec = walk.steps[i], rec = { n: i + 1, wants: spec.wants };
      if (stopped) { steps.push({ ...rec, status: "not run" }); continue; }
      stepNo = i + 1;
      answer = "accept";
      logs[stepNo] = { native: [], errors: [], failed: [] };
      const log = logs[stepNo];
      const before = await call("begin()");
      let urlBefore = "";
      try { urlBefore = await page.eval("location.href", 5000); } catch { /* navigating */ }
      const actions = [];
      for (let j = 0; j < (spec.do || []).length; j++) {
        let unsettled = false;
        if (j) unsettled = !(await settle()).settled; // a person waits for the page to respond before the next action
        let r;
        try { r = await act(spec.do[j]); } catch (e) {
          // The inspector could not perform the action (the page did not load again, the browser failed): not a
          // finding about the page, so the walk stops with exit 2.
          r = { did: Object.keys(spec.do[j])[0], ok: false, reason: `the inspector could not perform it (${walkFailure(e)})` };
          infra = infra || { step: stepNo, what: `action ${j + 1} could not be performed` };
        }
        if (unsettled) r.afterUnsettled = true;
        actions.push(r);
        if (!r.ok) { rec.failed = { action: j + 1, reason: r.reason }; break; }
      }
      const s = await settle();
      rec.status = rec.failed ? "failed" : "performed";
      rec.actions = actions;
      rec.settled = s.settled;
      rec.settledMs = s.ms;
      // Expectations of a step whose action failed are not checked; the observation still is.
      rec.expect = rec.failed ? (spec.expect || []).map((x) => ({ check: describeExpect(x), pass: null })) : await expectAll(spec.expect || []);
      const ob = await call(`end(${JSON.stringify(before)})`);
      for (const v of await call("softSecrets()")) soft.add(v);
      let urlAfter = urlBefore;
      try { urlAfter = await page.eval("location.href", 5000); } catch { /* navigating */ }
      noteUrl(urlBefore); noteUrl(urlAfter);
      Object.assign(rec, { width: ob.width, focus: ob.focus, dialogs: { opened: ob.opened, closed: ob.closed }, live: ob.live, moreLive: ob.moreLive || undefined, newText: ob.newText, moreNewText: ob.moreNew || undefined,
        goneText: ob.goneText, moreGoneText: ob.moreGone || undefined, changed: ob.changed || urlAfter !== urlBefore, newDocument: ob.newDocument || undefined,
        nativeDialogs: log.native, errors: log.errors, failedRequests: log.failed, url: urlChange(urlBefore, urlAfter) });
      const png = o.named(o.base, String(i + 1).padStart(2, "0"));
      writeFileSync(png, await page.screenshot({ viewport: true }));
      rec.screenshot = o.show(png);
      steps.push(rec);
      if (rec.failed) stopped = true;
    }
    // Problems are attached once every late event has arrived (a request that fails after its step ended).
    for (const s of steps) if (s.status !== "not run") s.problems = problemsOf(s);
    const atLoad = { errors: logs[0].errors, failedRequests: logs[0].failed, nativeDialogs: logs[0].native };
    const r = redactor(hard, soft);
    const report = finish(redactDeep({ target: o.target, label: o.label || undefined, labelFile: o.labelFile, mode: "walk", input: keyboard ? "keyboard" : touch ? "touch" : "mouse", width, keyboard, setup: o.setup ? "ran" : undefined,
      task: walk.task, summary: summaryOf(steps, infra), atLoad, steps, screenshots: steps.filter((s) => s.screenshot).map((s) => s.screenshot) }, r));
    const jsonPath = o.named(o.base, null, "json"), mdPath = o.named(o.base, null, "md");
    writeFileSync(jsonPath, JSON.stringify(report, null, 2));
    const md = markdown(report);
    writeFileSync(mdPath, md.join("\n") + "\n");
    if (o.json) console.log(JSON.stringify(report, null, 2));
    else {
      console.log(md.slice(0, 5).join("\n"));
      for (const s of report.steps) console.log(stepLine(s));
      console.log(`\nScreenshots (open and look at every one):\n${report.screenshots.map((p) => "  " + p).join("\n")}\nReport: ${o.show(mdPath)}`);
    }
    const s = report.summary;
    return infra ? 2 : s.failed || s.expectations.failed ? 1 : 0;
  } finally {
    browser.listeners.delete(listener);
  }
}

function urlChange(a, b) {
  if (a === b) return { changed: false };
  try {
    const x = new URL(a), y = new URL(b);
    if (x.origin + x.pathname === y.origin + y.pathname) return { changed: true, query: "changed" };
    return { changed: true, to: x.origin === y.origin ? y.pathname : y.origin + y.pathname, ...(y.search || y.hash ? { query: "present" } : {}) };
  } catch { return { changed: true }; }
}
const problemsOf = (s) => [...(s.errors.length ? ["page error"] : []), ...(s.failedRequests.length ? ["failed request"] : []), ...(s.settled ? [] : ["did not settle"]),
  ...(s.nativeDialogs.some((n) => /^not answered/.test(n.reply)) ? ["native dialog not answered"] : [])];
function summaryOf(steps, infra) {
  const ran = steps.filter((s) => s.status !== "not run"), exp = ran.flatMap((s) => s.expect);
  const at = (p) => ran.filter((s) => s.problems.includes(p)).map((s) => s.n);
  return { steps: steps.length, performed: steps.filter((s) => s.status === "performed").length, failed: steps.filter((s) => s.status === "failed").length, notRun: steps.filter((s) => s.status === "not run").length,
    expectations: { total: steps.reduce((n, s) => n + (s.expect ? s.expect.length : 0), 0), held: exp.filter((x) => x.pass === true).length, failed: exp.filter((x) => x.pass === false).length },
    pageErrorsAt: at("page error"), failedRequestsAt: at("failed request"), notSettledAt: at("did not settle"), ...(infra ? { inspectorError: `step ${infra.step}: ${infra.what}` } : {}) };
}
// Shortens the free-text fields after redaction (never before it).
function finish(r) {
  const fix = (o) => { if (!o) return; o.errors = o.errors.map((e) => clip(e, 200)); for (const n of o.nativeDialogs) n.message = clip(n.message, 200); };
  fix(r.atLoad);
  for (const s of r.steps) if (s.status !== "not run") { fix(s); for (const a of s.actions) { a.did = clip(a.did, 300); if (a.reason) a.reason = clip(a.reason, 300); } if (s.failed) s.failed.reason = clip(s.failed.reason, 300); }
  return r;
}

// ---- Reports ----
function describeExpect(x) {
  const [k, v] = Object.entries(x)[0];
  if (k === "text") return `text "${v}"`;
  if (k === "gone") return `gone "${v}"`;
  if (k === "visible" || k === "hidden") return `${k} ${v}`;
  if (k === "focus") return `focus on ${v}`;
  if (k === "url") return `path contains "${v}"`;
  if (k === "value") return `value of ${v.of}`; // what it should be is never written
  return `count of ${v.of} is ${v.is}`;
}
const sec = (ms) => `${(ms / 1000).toFixed(1)} s`;
const quote = (x) => `"${x.t}"${x.off ? " (off screen)" : ""}${x.sr ? " (screen reader only)" : ""}`;
function observed(s) {
  // Problems first, so they are not lost at the end of a long cell.
  const out = [];
  for (const e of s.errors) out.push(`PAGE ERROR: ${e}`);
  for (const f of s.failedRequests) out.push(`REQUEST FAILED: ${f.url} (${f.kind}${f.late ? ", after the step" : ""})`);
  if (!s.settled) out.push(`DID NOT SETTLE: still changing after ${sec(s.settledMs)}`);
  if (s.settled) out.push(`settled after ${sec(s.settledMs)}`);
  out.push(`width: ${s.width}px`, `focus: ${s.focus}`);
  for (const d of s.dialogs.opened) out.push(`${d} opened${s.dialogs.closed.includes(d) ? " and closed" : ""}`);
  for (const d of s.dialogs.closed) if (!s.dialogs.opened.includes(d)) out.push(`${d} closed`);
  if (s.live.length) out.push(`live region: ${s.live.map(quote).join(", ")}${s.moreLive ? ` and ${s.moreLive} more` : ""}`);
  if (s.newText.length) out.push(`new text: ${s.newText.map(quote).join(", ")}${s.moreNewText ? ` and ${s.moreNewText} more` : ""}`);
  if (s.goneText.length) out.push(`text gone: ${s.goneText.map(quote).join(", ")}${s.moreGoneText ? ` and ${s.moreGoneText} more` : ""}`);
  if (!s.changed) out.push("no change to the page's content or fields");
  if (s.newDocument) out.push("a new page loaded");
  for (const n of s.nativeDialogs) out.push(`native ${n.type} ${n.reply}${n.message ? `: "${n.message}"` : ""}`);
  if (s.url.changed) out.push(s.url.to ? `URL now ${s.url.to}${s.url.query ? " (with a query or fragment)" : ""}` : s.url.query ? "URL: query or fragment changed" : "URL changed");
  return out;
}
const didText = (s) => (s.actions.length ? s.actions.map((a, i) => `${s.actions.length > 1 ? `${i + 1}. ` : ""}${a.afterUnsettled ? "(the page was still changing) " : ""}${a.did}${a.on ? ` (${a.on})` : ""}${a.ok ? (a.note ? `: ${a.note}` : "") : `: FAILED, ${a.reason}`}`).join("; ") : "nothing (observed only)");
const expectText = (s) => (!s.expect.length ? "none" : s.expect.map((x) => `${x.check}: ${x.pass === null ? (x.error || "not checked") : x.pass ? "held" : `DID NOT HOLD${x.found !== undefined ? ` (found ${x.found})` : ""}`}`).join("; "));
const cell = (t) => String(t ?? "").replace(/\|/g, "\\|").replace(/\s*\n\s*/g, " ");
// What the walk established, and nothing more: actions performed, expectations held, and the problems seen.
function summaryLine(r) {
  const s = r.summary, e = s.expectations;
  const exp = e.total ? `expectations: ${e.held} of ${e.total} held${e.failed ? `, ${e.failed} did not` : ""}` : "expectations: none given, so no outcome was checked";
  const probs = [s.pageErrorsAt.length ? `page errors in step ${s.pageErrorsAt.join(", ")}` : "", s.failedRequestsAt.length ? `failed requests in step ${s.failedRequestsAt.join(", ")}` : "", s.notSettledAt.length ? `step ${s.notSettledAt.join(", ")} did not settle` : ""].filter(Boolean);
  return `Steps: ${s.performed} of ${s.steps} performed${s.failed ? `, ${s.failed} failed` : ""}${s.notRun ? `, ${s.notRun} not run` : ""} · ${exp} · ${probs.length ? probs.join("; ") : "no page error, failed request or unsettled step"}${s.inspectorError ? ` · INSPECTOR ERROR at ${s.inspectorError}` : ""}`;
}
function markdown(r) {
  const lines = [`# Walk: ${r.target}${r.label ? ` (${r.label})` : ""}`, "",
    `Mode: walk · initial width ${r.width} · ${r.keyboard ? "keyboard only" : r.input === "touch" ? "pointer (touch)" : "pointer (mouse)"}${r.setup ? " · setup ran" : ""}`, summaryLine(r),
    r.task ? `Task: ${r.task}` : "Task: (not given)", ""];
  const load = [...r.atLoad.errors.map((e) => `page error: ${e}`), ...r.atLoad.failedRequests.map((f) => `request failed: ${f.url} (${f.kind})`), ...r.atLoad.nativeDialogs.map((n) => `native ${n.type} ${n.reply}${n.message ? `: "${n.message}"` : ""}`)];
  if (load.length) lines.push(`While the page loaded (and --setup ran): ${load.join("; ")}`, "");
  lines.push("| # | The person wants to | Did | Observed | Expectation | Screenshot |", "|---|---|---|---|---|---|");
  for (const s of r.steps) {
    if (s.status === "not run") { lines.push(`| ${s.n} | ${cell(s.wants)} | not run (an earlier action failed) | | | |`); continue; }
    lines.push(`| ${s.n} | ${cell(s.wants)} | ${cell(didText(s))} | ${cell(observed(s).join("; "))} | ${cell(expectText(s))} | ${basename(s.screenshot)} |`);
  }
  return lines;
}
function stepLine(s) {
  if (s.status === "not run") return `${s.n} not run`;
  const exp = s.expect.length ? ` [expectations: ${expectText(s)}]` : "";
  return `${s.n} ${s.status === "performed" ? "performed" : `FAILED at action ${s.failed.action}`}${s.problems.length ? ` (${s.problems.join(", ")})` : ""}: ${didText(s)} => ${observed(s).join("; ")}${exp}`;
}
