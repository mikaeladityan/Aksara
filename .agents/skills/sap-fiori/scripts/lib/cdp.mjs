// sap-fiori skill / cdp: drive an installed Chrome, Edge or Chromium over the DevTools protocol.
// Zero dependencies. Needs Node 22+ (global WebSocket) or Bun.
import { spawn, spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
// Reject when a promise does not settle in time (a hung page or a dead browser must not hang the run).
export function within(promise, ms, what) {
  let t;
  return Promise.race([promise, new Promise((_, reject) => { t = setTimeout(() => reject(new Error(`${what} timed out after ${Math.round(ms / 1000)}s`)), ms); })])
    .finally(() => clearTimeout(t));
}

// A browser that --login opened carries this file in its profile folder: the site the person logged in to and the
// process that owns the folder. Only such a browser is attached to, closed, or has its folder deleted.
const LOGIN_MARK = "fiori-inspect-login.json";
export function loginMark(dir) {
  try { const m = JSON.parse(readFileSync(join(dir, LOGIN_MARK), "utf8")); return m && typeof m.origin === "string" ? m : null; } catch { return null; }
}
// Deletes the profile folder of a --login browser, and only that. True when the folder is gone.
export function removeLogin(dir) {
  if (existsSync(dir) && !loginMark(dir)) return false;
  try { rmSync(dir, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 }); } catch { /* reported by the caller */ }
  return !existsSync(dir);
}

export function findChrome() {
  const env = process.env.CHROME_PATH || process.env.CHROME_BIN;
  if (env && existsSync(env)) return env;
  const mac = [
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "/Applications/Chromium.app/Contents/MacOS/Chromium",
    "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
    "/Applications/Google Chrome Canary.app/Contents/MacOS/Google Chrome Canary",
  ];
  const win = [
    "C:/Program Files/Google/Chrome/Application/chrome.exe",
    "C:/Program Files (x86)/Google/Chrome/Application/chrome.exe",
    "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
  ];
  for (const p of [...mac, ...win]) if (existsSync(p)) return p;
  for (const bin of ["google-chrome", "google-chrome-stable", "chromium", "chromium-browser", "microsoft-edge"]) {
    const r = spawnSync("which", [bin], { encoding: "utf8" });
    if (r.status === 0 && r.stdout.trim()) return r.stdout.trim();
  }
  return null;
}

export class Browser {
  // Headless for the checks. With { headed: true, url } it opens a window on that URL, for a person to log in.
  static async launch({ timeout = 15000, headed = false, url = "about:blank", login = null, onStart = null } = {}) {
    if (typeof WebSocket === "undefined") throw new Error("Node 22 or newer is needed (global WebSocket).");
    const exe = findChrome();
    if (!exe) throw new Error("No Chrome, Edge or Chromium found. Install one or set CHROME_PATH.");
    const dir = mkdtempSync(join(tmpdir(), "fiori-inspect-"));
    if (login) writeFileSync(join(dir, LOGIN_MARK), JSON.stringify({ ...login, pid: process.pid }));
    const proc = spawn(exe, [
      ...(headed ? ["--window-size=1280,900"] : ["--headless=new", "--disable-gpu"]),
      "--remote-debugging-port=0", `--user-data-dir=${dir}`, "--no-first-run",
      "--no-default-browser-check", "--hide-scrollbars", "--mute-audio",
      "--disable-background-timer-throttling", "--disable-renderer-backgrounding", url,
    ], { stdio: "ignore" });
    const b = new Browser(proc, dir);
    b.exited = new Promise((r) => proc.once("exit", r));
    if (onStart) onStart(b); // the caller can clean up from here on, also while the browser is still starting
    let exited = null;
    proc.once("error", (e) => { exited = e.message; });
    proc.once("exit", (code, signal) => { exited = exited || `exit ${code ?? signal}`; b.gone(new Error(`Chrome stopped (${exited}).`)); });
    try {
      const portFile = join(dir, "DevToolsActivePort");
      for (let i = 0; i < timeout / 100 && !existsSync(portFile) && !exited; i++) await sleep(100);
      if (exited) throw new Error(`Chrome did not start (${exited}).`);
      if (!existsSync(portFile)) throw new Error("Chrome did not start (no DevToolsActivePort).");
      let lines = [];
      for (let i = 0; i < 20; i++) { lines = readFileSync(portFile, "utf8").trim().split("\n"); if (lines.length >= 2) break; await sleep(50); }
      await within(b.connect(`ws://127.0.0.1:${lines[0]}${lines[1]}`), timeout, "Connecting to Chrome");
      return b;
    } catch (e) { b.kill(); throw e; }
  }
  // Connects to a browser that is already running with this profile folder (the one --login opened, in which the
  // person is logged in). It is theirs: close() and kill() end only this connection and the tabs it opened.
  // With { origin }, the browser must be the one the person logged in to for that site.
  static async attach(dir, { timeout = 15000, origin = null } = {}) {
    if (typeof WebSocket === "undefined") throw new Error("Node 22 or newer is needed (global WebSocket).");
    const none = `no browser is open for ${dir}; start one with --login`;
    const portFile = join(dir, "DevToolsActivePort");
    const mark = loginMark(dir);
    if (!mark) throw new Error(existsSync(portFile) ? `${dir} is not a browser that --login opened; it was left alone` : none);
    if (origin && mark.origin !== origin) throw new Error(`the browser in ${dir} was opened to log in to ${mark.origin}; this page is on ${origin}. Run --login for this page`);
    if (!existsSync(portFile)) throw new Error(none);
    const lines = readFileSync(portFile, "utf8").trim().split("\n");
    if (!/^\d{1,5}$/.test(lines[0] || "") || !/^\/devtools\/browser\/[\w-]+$/.test(lines[1] || "")) throw new Error(none);
    const b = new Browser(null, dir);
    b.attached = true;
    try { await within(b.connect(`ws://127.0.0.1:${lines[0]}${lines[1]}`), timeout, "Connecting to Chrome"); }
    catch { try { b.ws && b.ws.close(); } catch { /* ignore */ } throw new Error(none); }
    return b;
  }
  constructor(proc, dir) { this.proc = proc; this.dir = dir; this.id = 0; this.pending = new Map(); this.listeners = new Set(); this.dead = null; this.attached = false; this.targets = []; }
  // The connection or the process is gone: fail every waiting command instead of hanging.
  gone(err) {
    if (this.dead) return;
    this.dead = err;
    for (const { reject } of this.pending.values()) reject(err);
    this.pending.clear();
    for (const l of [...this.listeners]) l({ method: "__gone__", error: err });
  }
  connect(url) {
    return new Promise((resolve, reject) => {
      this.ws = new WebSocket(url);
      let open = false;
      this.ws.onopen = () => { open = true; resolve(); };
      this.ws.onerror = (e) => { const err = new Error(open ? "The connection to Chrome was lost (Chrome stopped or crashed)." : "CDP connection failed: " + (e.message || e.type)); reject(err); this.gone(err); };
      this.ws.onclose = () => this.gone(new Error("The connection to Chrome was lost (Chrome stopped or crashed)."));
      this.ws.onmessage = (ev) => {
        let msg;
        try { msg = JSON.parse(typeof ev.data === "string" ? ev.data : ev.data.toString()); } catch { return; }
        if (msg.id && this.pending.has(msg.id)) {
          const { resolve, reject } = this.pending.get(msg.id);
          this.pending.delete(msg.id);
          msg.error ? reject(new Error(`${msg.error.message} (${msg.error.code})`)) : resolve(msg.result);
        } else if (msg.method) for (const l of [...this.listeners]) l(msg);
      };
    });
  }
  send(method, params = {}, sessionId, timeout = 60000) {
    if (this.dead) return Promise.reject(this.dead);
    const id = ++this.id;
    const payload = { id, method, params };
    if (sessionId) payload.sessionId = sessionId;
    const p = new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject });
      try { this.ws.send(JSON.stringify(payload)); } catch (e) { this.pending.delete(id); reject(e); }
    });
    return within(p, timeout, method).finally(() => this.pending.delete(id));
  }
  // Resolves with the event params; rejects on timeout or when the browser goes away. cancel() drops the listener.
  waitFor(method, sessionId, timeout = 30000) {
    let fn, t;
    const p = new Promise((resolve, reject) => {
      t = setTimeout(() => { this.listeners.delete(fn); reject(new Error(`no ${method} within ${Math.round(timeout / 1000)}s`)); }, timeout);
      fn = (msg) => {
        if (msg.method === "__gone__") { clearTimeout(t); this.listeners.delete(fn); reject(msg.error); }
        else if (msg.method === method && (!sessionId || msg.sessionId === sessionId)) { clearTimeout(t); this.listeners.delete(fn); resolve(msg.params); }
      };
      this.listeners.add(fn);
    });
    p.cancel = () => { clearTimeout(t); this.listeners.delete(fn); };
    p.catch(() => {}); // a cancelled or unawaited wait must not become an unhandled rejection
    return p;
  }
  async newPage() {
    const { targetId } = await this.send("Target.createTarget", { url: "about:blank" });
    this.targets.push(targetId); // from creation, so the tab is closed even when attaching to it fails
    const { sessionId } = await this.send("Target.attachToTarget", { targetId, flatten: true });
    const page = new Page(this, sessionId);
    await page.send("Page.enable");
    await page.send("Runtime.enable");
    // A tab in a window that is not in front must still show focus styles, as a headless page does.
    await page.send("Emulation.setFocusEmulationEnabled", { enabled: true }).catch(() => {});
    return page;
  }
  // Synchronous last resort (signal handlers, crashes): kill Chrome and remove its profile.
  kill() {
    if (this.attached) { try { this.ws && this.ws.close(); } catch { /* ignore */ } return; }
    try { this.proc.kill("SIGKILL"); } catch { /* ignore */ }
    try { this.ws && this.ws.close(); } catch { /* ignore */ }
    try { rmSync(this.dir, { recursive: true, force: true, maxRetries: 3 }); } catch { /* ignore */ }
  }
  // Ends the browser itself, also one this process only attached to (--close-browser).
  // True only when the browser was seen to go away.
  async end() {
    try { await this.send("Browser.close", {}, undefined, 3000); } catch { /* judged by what follows */ }
    for (let i = 0; i < 50 && !this.dead; i++) await sleep(100);
    const closed = !!this.dead;
    try { this.ws && this.ws.close(); } catch { /* ignore */ }
    return closed;
  }
  async close() {
    if (this.attached) {
      if (!this.dead) for (const targetId of this.targets) { try { await this.send("Target.closeTarget", { targetId }, undefined, 3000); } catch { /* tab already gone */ } }
      try { this.ws && this.ws.close(); } catch { /* ignore */ }
      return;
    }
    if (!this.dead) { try { await this.send("Browser.close", {}, undefined, 3000); } catch { /* already gone or hung */ } }
    try { this.ws && this.ws.close(); } catch { /* ignore */ }
    if (this.proc.exitCode === null && this.proc.signalCode === null) {
      const exited = new Promise((r) => this.proc.once("exit", r));
      try { this.proc.kill(); } catch { /* ignore */ }
      await Promise.race([exited, sleep(2000)]);
      if (this.proc.exitCode === null && this.proc.signalCode === null) try { this.proc.kill("SIGKILL"); } catch { /* ignore */ }
    }
    await sleep(100);
    try { rmSync(this.dir, { recursive: true, force: true, maxRetries: 3, retryDelay: 100 }); } catch { /* ignore */ }
  }
}

// URLs in errors carry no credentials, query or fragment (they can hold tokens).
const safeUrl = (u) => { try { const x = new URL(u); x.username = ""; x.password = ""; x.search = x.search ? "?…" : ""; x.hash = ""; return x.href; } catch { return String(u).split(/[?#]/)[0].replace(/^([a-z][\w+.-]*:\/\/)[^/@]*@/i, "$1"); } };

// Keys by name: [Windows virtual key code, text the key types]. Enter and Space carry their text, so a focused
// button or link is activated as by a real key press.
const KEYS = { Enter: [13, "\r"], Tab: [9], Escape: [27], Space: [32, " "], Backspace: [8], Delete: [46], Insert: [45],
  ArrowUp: [38], ArrowDown: [40], ArrowLeft: [37], ArrowRight: [39], Home: [36], End: [35], PageUp: [33], PageDown: [34],
  ...Object.fromEntries(Array.from({ length: 12 }, (_, i) => [`F${i + 1}`, [112 + i]])) };
const ALIAS = { esc: "Escape", return: "Enter", " ": "Space", spacebar: "Space", del: "Delete", up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight" };
const MODIFIERS = { alt: 1, option: 1, control: 2, ctrl: 2, meta: 4, cmd: 4, command: 4, shift: 8 };
// "Enter", "Shift+Tab", "Control+a", "Space": { key, code, keyCode, text, modifiers }, or null for an unknown key.
export function parseKey(chord) {
  const m = String(chord || "").match(/^((?:(?:shift|control|ctrl|alt|option|meta|cmd|command)\+)*)(.+)$/i);
  if (!m) return null;
  const modifiers = m[1].split("+").filter(Boolean).reduce((n, k) => n | MODIFIERS[k.toLowerCase()], 0);
  let name = m[2];
  const named = Object.keys(KEYS).find((k) => k.toLowerCase() === name.toLowerCase()) || (Object.hasOwn(ALIAS, name.toLowerCase()) ? ALIAS[name.toLowerCase()] : undefined);
  const typing = !(modifiers & 7); // Alt, Control or Meta: a shortcut, no character is typed
  if (named) {
    const [keyCode, text] = KEYS[named];
    return { key: named === "Space" ? " " : named, code: named, keyCode, text: typing ? text : undefined, modifiers };
  }
  if ([...name].length !== 1) return null;
  if (modifiers & 8 && /[a-z]/.test(name)) name = name.toUpperCase();
  const up = name.toUpperCase();
  return { key: name, code: /[A-Z]/.test(up) ? `Key${up}` : /\d/.test(name) ? `Digit${name}` : "", keyCode: /[A-Z\d]/.test(up) ? up.charCodeAt(0) : 0, text: typing ? name : undefined, modifiers };
}
export class Page {
  constructor(browser, sessionId) { this.b = browser; this.s = sessionId; }
  send(method, params, timeout) { return this.b.send(method, params, this.s, timeout); }
  async viewport({ width, height, mobile = false, touch = false, scale = 1 }) {
    await this.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: scale, mobile });
    await this.send("Emulation.setTouchEmulationEnabled", touch ? { enabled: true, maxTouchPoints: 5 } : { enabled: false });
  }
  media(features) { return this.send("Emulation.setEmulatedMedia", { media: "", features }); }
  // Load a URL and wait for its load event. Throws when the navigation fails, the server answers
  // with an error status, or the page does not finish loading in time (never audits an error page).
  async goto(url, timeout = 30000) {
    let loaded = this.b.waitFor("Page.loadEventFired", this.s, timeout);
    let nav;
    try { nav = await this.send("Page.navigate", { url }); } catch (e) { loaded.cancel(); throw e; }
    if (nav.errorText) { loaded.cancel(); throw new Error(`could not open ${safeUrl(url)}: ${nav.errorText}`); }
    if (!nav.loaderId) { // same-document navigation (only the #fragment differs): reload to get a fresh page
      loaded.cancel();
      loaded = this.b.waitFor("Page.loadEventFired", this.s, timeout);
      await this.send("Page.reload", { ignoreCache: true });
    }
    try { await loaded; } catch (e) { throw new Error(`${safeUrl(url)} did not finish loading: ${e.message}`); }
    const status = await this.eval("(performance.getEntriesByType('navigation')[0] || {}).responseStatus || 0");
    if (status >= 400) throw new Error(`${safeUrl(url)} answered HTTP ${status}`);
    await within(this.eval("document.fonts ? document.fonts.ready.then(() => true) : true"), 10000, "Waiting for fonts").catch(() => {});
    await sleep(350);
  }
  // Reload the current page (navigation type "reload", as the browser's reload button) and wait as goto() does.
  async reload(timeout = 30000) {
    const loaded = this.b.waitFor("Page.loadEventFired", this.s, timeout);
    try { await this.send("Page.reload", {}); } catch (e) { loaded.cancel(); throw e; }
    try { await loaded; } catch (e) { throw new Error(`the page did not finish loading again: ${e.message}`); }
    if ((await this.eval("location.protocol")) === "chrome-error:") throw new Error("the page could not be loaded again (the browser shows its error page)");
    const status = await this.eval("(performance.getEntriesByType('navigation')[0] || {}).responseStatus || 0");
    if (status >= 400) throw new Error(`the page answered HTTP ${status} when loaded again`);
    await within(this.eval("document.fonts ? document.fonts.ready.then(() => true) : true"), 10000, "Waiting for fonts").catch(() => {});
    await sleep(350);
  }
  async eval(expression, timeout = 60000) {
    const r = await this.send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true }, timeout);
    if (r.exceptionDetails) throw new Error("page script failed: " + String(r.exceptionDetails.exception?.description || r.exceptionDetails.text).split("\n")[0]);
    return r.result.value;
  }
  // The whole page (up to 12000px tall), or with { viewport: true } only what is on screen.
  async screenshot({ viewport = false } = {}) {
    if (viewport) return Buffer.from((await this.send("Page.captureScreenshot", { format: "png" })).data, "base64");
    const m = await this.send("Page.getLayoutMetrics");
    const w = Math.ceil(m.cssContentSize?.width || m.contentSize.width);
    const h = Math.min(Math.ceil(m.cssContentSize?.height || m.contentSize.height), 12000);
    const r = await this.send("Page.captureScreenshot", { format: "png", captureBeyondViewport: true, clip: { x: 0, y: 0, width: w, height: h, scale: 1 } });
    return Buffer.from(r.data, "base64");
  }
  // A key or chord as real key events: key("Tab"), key("Tab", true) for Shift+Tab, key("Enter"), key("Control+a").
  async key(key, shift = false) {
    const k = parseKey(shift ? `Shift+${key}` : key);
    if (!k) throw new Error(`unknown key: ${key}`);
    const base = { modifiers: k.modifiers, key: k.key, code: k.code, windowsVirtualKeyCode: k.keyCode };
    await this.send("Input.dispatchKeyEvent", { type: "keyDown", ...base, ...(k.text ? { text: k.text, unmodifiedText: k.text } : {}) });
    await this.send("Input.dispatchKeyEvent", { type: "keyUp", ...base });
  }
  // A left click with real mouse events at a point in the viewport (CSS pixels).
  async click(x, y) {
    await this.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y, button: "none", buttons: 0 });
    await this.send("Input.dispatchMouseEvent", { type: "mousePressed", x, y, button: "left", buttons: 1, clickCount: 1 });
    await this.send("Input.dispatchMouseEvent", { type: "mouseReleased", x, y, button: "left", buttons: 0, clickCount: 1 });
  }
  // A tap with real touch events at a point in the viewport (touch emulation on): the browser derives the click.
  async tap(x, y) {
    await this.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y }] });
    await this.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
  }
  // Text typed into the focused field as real input (beforeinput and input events, as an IME or a paste would).
  insertText(text) { return this.send("Input.insertText", { text }); }
  // Chrome's computed accessible names and roles for interactive elements and headings, made available
  // to the probe as window.__fkAX (Map element → { role, name }). Covers open and closed shadow roots.
  async axIndex() {
    const ROLES = new Set(["button", "link", "textbox", "searchbox", "combobox", "checkbox", "radio", "switch", "tab", "menuitem",
      "menuitemcheckbox", "menuitemradio", "option", "slider", "spinbutton", "listbox", "heading", "image", "img", "treeitem", "gridcell", "columnheader"]);
    try {
      const { nodes } = await this.send("Accessibility.getFullAXTree", {}, 20000);
      const want = nodes.filter((n) => !n.ignored && n.backendDOMNodeId && ROLES.has(n.role?.value)).slice(0, 3000);
      this.axLimit = 3000; this.axCapped = nodes.filter((n) => !n.ignored && n.backendDOMNodeId && ROLES.has(n.role?.value)).length > 3000;
      await this.eval("window.__fkAX = new Map(); true");
      await Promise.all(want.map(async (n) => {
        try {
          const { object } = await this.send("DOM.resolveNode", { backendNodeId: n.backendDOMNodeId, objectGroup: "fkax" });
          if (!object?.objectId) return;
          await this.send("Runtime.callFunctionOn", { objectId: object.objectId, functionDeclaration: "function (role, name) { if (this.nodeType === 1) window.__fkAX.set(this, { role: role, name: name }); }",
            arguments: [{ value: n.role.value }, { value: String(n.name?.value ?? "").trim() }] });
        } catch { /* node went away */ }
      }));
      await this.send("Runtime.releaseObjectGroup", { objectGroup: "fkax" }).catch(() => {});
      return want.length;
    } catch { return -1; /* the probe falls back to its own name rules */ }
  }
}
