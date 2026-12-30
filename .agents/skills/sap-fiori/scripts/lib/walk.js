// sap-fiori skill / walk: in-page helpers for `inspect.mjs --walk`. Evaluated by walk.mjs as
// (WALK)((SHARED)(), { secrets }); installs window.__fkWalk once per document.
// - Targets: a CSS selector, text=… (a control whose accessible name or visible text equals the string) or label=…
//   (the form field with that label); with several matches, the first visible one, one in an open modal dialog first.
// - locate(): whether a pointer reaches the target (not found, hidden, disabled, covered by …), at its centre or at
//   another visible point. arm(): reports, through the binding window.__fkWalkReport, which element the next click
//   and key press reached, so an action is confirmed by its recipient and not by its dispatch.
// - begin() and end(): what changed during a step: focus, dialogs that opened or closed, live-region messages, text
//   that appeared or went, and whether the DOM or a field changed. quiet(): time since the last DOM change, and the
//   short timers the page started that have not run yet.
// Nothing a user typed leaves the page: field values, textarea text and editable content are never returned
// (descriptions use roles, accessible names, labels and UI text only), and a value expectation returns pass or fail.
// Every returned string is redacted before it is shortened: the walk's typed texts and `value` expectations, and
// (as whole words of 4 characters or more) the current values of the page's fields and its URL's query and fragment.
(function walkKit(lib, opts) {
  "use strict";
  if (!lib) throw new Error("walk.js needs the shared helpers (scripts/lib/shared.js) as its argument");
  if (window.__fkWalk) return true;
  const { flatParent, closestFlat, containsFlat, deepHit, deepActive, axHidden } = lib;
  const ENTRY = "input,textarea,select,[contenteditable]:not([contenteditable=false])";
  const isEntry = (n) => !!n && n.nodeType === 1 && (n.matches(ENTRY) || n.isContentEditable === true);
  const clean = (s) => String(s == null ? "" : s).replace(/\s+/g, " ").trim();
  const norm = (s) => clean(s).toLowerCase();
  const cutRaw = (s, n) => (s.length > n ? s.slice(0, n - 1) + "…" : s);
  const LIVE = "[aria-live]:not([aria-live=off]), [role=status], [role=alert], [role=log]";
  const DIALOGS = "[role=dialog], [role=alertdialog], dialog[open]";
  const CONTROLS = "a[href], button, input:not([type=hidden]), select, textarea, summary, [contenteditable]:not([contenteditable=false]), [tabindex], [role=button], [role=link], [role=checkbox], [role=radio], [role=switch], [role=tab], [role=menuitem], [role=menuitemcheckbox], [role=menuitemradio], [role=option], [role=treeitem], [role=combobox], [role=textbox], [role=searchbox], [role=slider], [role=spinbutton], [role=gridcell]";
  const FIELDS = "input:not([type=hidden]):not([type=button]):not([type=submit]):not([type=reset]):not([type=image]), select, textarea, [contenteditable]:not([contenteditable=false]), [role=textbox], [role=combobox], [role=searchbox], [role=spinbutton], [role=slider], [role=checkbox], [role=radio], [role=switch], [role=listbox]";
  // A control of its own: a click that lands on one inside the target (a link in a checkbox's label) is not the target's.
  const INTERACTIVE = "a[href], button, input, select, textarea, summary, [contenteditable]:not([contenteditable=false]), [role=button], [role=link], [role=checkbox], [role=radio], [role=switch], [role=tab], [role=menuitem], [role=menuitemcheckbox], [role=menuitemradio], [role=option], [role=treeitem]";
  const VALUE_FIELDS = "input:not([type=checkbox]):not([type=radio]):not([type=button]):not([type=submit]):not([type=reset]):not([type=image]):not([type=file]):not([type=range]):not([type=color]), textarea, [contenteditable]:not([contenteditable=false])";
  // The inspector's own waits use the page's original timer functions, so they never count as the page's.
  const st = window.setTimeout, ct = window.clearTimeout, ci = window.clearInterval;
  const frames = () => new Promise((r) => { const t = Reflect.apply(st, window, [r, 120]); requestAnimationFrame(() => requestAnimationFrame(() => { Reflect.apply(ct, window, [t]); r(); })); });

  // ---- The document and its open shadow roots ----
  let roots = [document];
  function findRoots() { const out = [document]; const walk = (r) => { for (const el of r.querySelectorAll("*")) if (el.shadowRoot) { out.push(el.shadowRoot); walk(el.shadowRoot); } }; walk(document); roots = out; return out; }
  const within = (sel, fresh) => { const acc = []; for (const r of fresh ? findRoots() : roots) for (const el of r.querySelectorAll(sel)) acc.push(el); return acc; };
  const shown = (e) => { const r = e.getBoundingClientRect(); return r.width > 0 && r.height > 0 && (!e.checkVisibility || e.checkVisibility({ checkOpacity: true, checkVisibilityCSS: true })); };
  // Visually hidden but rendered (sr-only: clipped or 1px), on the element or an ancestor.
  function srOnly(e, cache) {
    if (!e || e.nodeType !== 1 || e === document.body || e === document.documentElement) return false;
    if (cache && cache.has(e)) return cache.get(e);
    const s = getComputedStyle(e), r = e.getBoundingClientRect();
    const v = /rect\(\s*0(px)?[\s,]+0(px)?[\s,]+0(px)?[\s,]+0(px)?\s*\)/.test(s.clip) || s.clipPath === "inset(50%)" || ((r.width <= 1 || r.height <= 1) && s.overflow !== "visible") || srOnly(flatParent(e), cache);
    if (cache) cache.set(e, v);
    return v;
  }

  // ---- Redaction, before any string is shortened ----
  const esc = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const variants = (t, min, out) => { t = String(t); for (const v of [t, t.replace(/\s+/g, " ").trim(), ...t.split(/\r?\n/).map((l) => l.trim())]) if (v.length >= min) out.add(v); };
  const HARD = new Set();
  for (const s of (opts && opts.secrets) || []) if (typeof s === "string") variants(s, 3, HARD);
  const hardRe = HARD.size ? new RegExp([...HARD].sort((a, b) => b.length - a.length).map(esc).join("|"), "gi") : null;
  let softRe = null, soft = [];
  const decode = (s) => { try { return decodeURIComponent(s.replace(/\+/g, " ")); } catch { return s; } };
  function refresh() {
    const set = new Set();
    for (const e of within(VALUE_FIELDS, true)) { let v = ""; try { v = e.isContentEditable ? e.innerText : e.value; } catch { /* a value getter that throws */ } if (v) variants(v, 4, set); }
    for (const part of [location.search.slice(1), location.hash.slice(1)]) {
      if (!part) continue;
      variants(decode(part), 4, set);
      try { for (const [, v] of new URLSearchParams(part)) variants(v, 4, set); } catch { /* not a query */ }
    }
    soft = [...set];
    softRe = soft.length ? new RegExp(`(?<![\\p{L}\\p{N}])(?:${soft.sort((a, b) => b.length - a.length).map(esc).join("|")})(?![\\p{L}\\p{N}])`, "giu") : null;
  }
  const red = (s) => { s = String(s == null ? "" : s); if (hardRe) s = s.replace(hardRe, "[entered text]"); if (softRe) s = s.replace(softRe, "[entered text]"); return s; };
  const cut = (s, n) => cutRaw(red(clean(s)), n);

  // ---- Roles and names (never a field's value or an editor's content) ----
  function nameText(node, depth = 0) {
    if (depth > 25) return "";
    let s = "";
    for (const c of node.shadowRoot ? node.shadowRoot.childNodes : node.childNodes) {
      if (c.nodeType === 3) { s += c.nodeValue; continue; }
      if (c.nodeType !== 1 || isEntry(c) || /^(SCRIPT|STYLE|TEMPLATE|NOSCRIPT)$/.test(c.tagName)) continue;
      if (c.getAttribute("aria-hidden") === "true" || c.hasAttribute("hidden")) continue;
      if (c.tagName === "SLOT") { for (const a of c.assignedNodes({ flatten: true })) s += " " + (a.nodeType === 3 ? a.nodeValue : a.nodeType === 1 && !isEntry(a) ? nameText(a, depth + 1) : "") + " "; continue; }
      if (!c.getClientRects().length && getComputedStyle(c).display === "none") continue;
      const al = c.getAttribute("aria-label");
      if (al && al.trim()) { s += " " + al + " "; continue; }
      if (c.tagName === "IMG") { s += " " + (c.getAttribute("alt") || "") + " "; continue; }
      if (c.namespaceURI === "http://www.w3.org/2000/svg") { const t = c.tagName.toLowerCase() === "svg" ? c.querySelector("title") : null; if (t) s += " " + t.textContent + " "; continue; }
      s += " " + nameText(c, depth + 1) + " ";
    }
    return s;
  }
  function byIds(el, ids) { const root = el.getRootNode(); return ids.trim().split(/\s+/).map((id) => (root.getElementById ? root.getElementById(id) : document.getElementById(id))).filter(Boolean); }
  // What labels an element: aria-labelledby (unless it points at an editor), aria-label, its <label>s.
  function labelTexts(el) {
    const out = [];
    const by = el.getAttribute("aria-labelledby");
    if (by) { const refs = byIds(el, by); if (refs.length && !refs.some((n) => isEntry(n) || n.querySelector(ENTRY))) out.push(clean(refs.map((n) => clean(n.getAttribute("aria-label")) || clean(nameText(n))).join(" "))); }
    const al = clean(el.getAttribute("aria-label"));
    if (al) out.push(al);
    if (el.labels) for (const l of el.labels) { const t = clean(nameText(l)); if (t) out.push(t); }
    return out.filter(Boolean);
  }
  function roleOf(el) {
    const r = (el.getAttribute("role") || "").trim().split(/\s+/)[0];
    if (r) return r;
    const t = el.tagName;
    if (t === "A" || t === "AREA") return el.hasAttribute("href") ? "link" : "";
    if (t === "BUTTON" || t === "SUMMARY") return "button";
    if (t === "INPUT") return { checkbox: "checkbox", radio: "radio", range: "slider", number: "spinbutton", search: "searchbox", button: "button", submit: "button", reset: "button", image: "button", email: "textbox", tel: "textbox", text: "textbox", url: "textbox", password: "password field" }[el.type] || `${el.type} field`;
    if (t === "SELECT") return el.multiple || el.size > 1 ? "listbox" : "combobox";
    if (t === "TEXTAREA" || el.isContentEditable) return "textbox";
    if (/^H[1-6]$/.test(t)) return "heading";
    return { DIALOG: "dialog", IMG: "img", NAV: "navigation", MAIN: "main", TABLE: "table", TR: "row", TD: "cell", TH: "columnheader", UL: "list", OL: "list", LI: "listitem", FORM: "form", IFRAME: "iframe" }[t] || "";
  }
  function nameOf(el) {
    const l = labelTexts(el);
    if (l.length) return l[0];
    const t = el.tagName;
    if (t === "INPUT" && /^(button|submit|reset)$/.test(el.type)) return clean(el.value) || (el.type === "submit" ? "Submit" : el.type === "reset" ? "Reset" : "");
    if (t === "IMG" || (t === "INPUT" && el.type === "image")) return clean(el.getAttribute("alt"));
    if (!isEntry(el) && !/^(dialog|alertdialog)$/.test(roleOf(el))) { const s = clean(nameText(el)); if (s) return s; }
    return clean(el.getAttribute("title")) || (isEntry(el) && !el.isContentEditable ? clean(el.getAttribute("placeholder")) : "");
  }
  function hint(el) {
    let s = el.tagName.toLowerCase();
    if (el.id) s += "#" + el.id;
    const cls = typeof el.className === "string" ? el.className.trim().split(/\s+/).filter(Boolean)[0] : "";
    return cls ? `${s}.${cls}` : s;
  }
  // An element by role and name, as a person would refer to it: button "Save", checkbox "Select order 4711".
  function describe(el) {
    if (!el || el === document.body || el === document.documentElement) return "the page itself (no element has focus)";
    const role = roleOf(el), name = cut(nameOf(el), 60);
    if (name) return `${role || red(hint(el))} "${name}"`;
    return red(role ? `${role} (${hint(el)})` : hint(el));
  }
  // The layer a covering element belongs to: a dialog, or a fixed or sticky bar.
  function layer(n) {
    for (let p = n; p && p !== document.body && p !== document.documentElement; p = flatParent(p)) {
      if (p.nodeType !== 1) continue;
      if (p.matches(DIALOGS)) return p;
      const pos = getComputedStyle(p).position;
      if (pos === "fixed" || pos === "sticky") return p;
    }
    return n;
  }
  // Does a pointer or key event at t reach the target el? t is el, inside el, or inside one of its labels, and no
  // other control sits between t and el (or the label). A label target counts its control.
  function owns(el, t) {
    if (!el || !t) return false;
    if (t.nodeType !== 1) t = t.parentElement || t.host;
    if (!t) return false;
    let root = null;
    if (containsFlat(el, t)) root = el;
    else if (el.labels) root = [...el.labels].find((l) => containsFlat(l, t)) || null;
    if (!root && el.tagName === "LABEL" && el.control && (t === el.control || containsFlat(el.control, t))) return true;
    if (!root) return false;
    for (let n = t; n && n !== root; n = flatParent(n)) if (n.nodeType === 1 && n.matches(INTERACTIVE)) return n === el;
    return true;
  }
  const recipient = (t) => { if (t && t.nodeType !== 1) t = t.parentElement || t.host; return (t && closestFlat(t, INTERACTIVE)) || t; };

  // ---- Targets ----
  function byText(s) {
    const want = norm(s);
    if (!want) return [];
    const els = within("*", true);
    const vis = (el) => (isEntry(el) ? "" : norm(el.innerText));
    const ctl = els.filter((el) => el.matches(CONTROLS) && (norm(nameOf(el)) === want || vis(el) === want));
    if (ctl.some(shown)) return ctl;
    // No visible control by that name: any element whose visible text it is (a clickable div), the innermost one.
    const cand = els.filter((el) => !isEntry(el) && !/^(HTML|HEAD|BODY|SCRIPT|STYLE|TITLE|OPTION|TEMPLATE|NOSCRIPT)$/.test(el.tagName) && el.textContent.length <= want.length + 400 && norm(el.textContent).includes(want) && vis(el) === want);
    const outer = new Set();
    for (const el of cand) for (let p = flatParent(el); p; p = flatParent(p)) { if (outer.has(p)) break; outer.add(p); }
    return ctl.concat(cand.filter((el) => !outer.has(el)));
  }
  function byLabel(s) {
    const strip = (t) => norm(t).replace(/[\s*:]+$/, "");
    const want = strip(s);
    if (!want) return [];
    const fields = within(FIELDS, true);
    const hit = fields.filter((el) => labelTexts(el).some((t) => strip(t) === want));
    if (hit.length) return hit;
    return fields.filter((el) => [el.getAttribute("placeholder"), el.getAttribute("title")].some((t) => t && strip(t) === want));
  }
  function queryAll(spec) {
    if (spec.startsWith("text=")) return byText(spec.slice(5));
    if (spec.startsWith("label=")) return byLabel(spec.slice(6));
    return within(spec, true);
  }
  // With several matches: one in an open modal dialog (the page behind it is not operable), then one on screen.
  function query(spec) {
    const l = queryAll(spec);
    if (l.length < 2) return l[0] || null;
    const m = lib.activeModal(within("*", true));
    const front = m ? l.filter((el) => !lib.outsideOf(m)(el)) : [];
    const onScreen = (el) => { const r = el.getBoundingClientRect(); return r.bottom > 0 && r.right > 0 && r.top < innerHeight && r.left < innerWidth; };
    return front.find(shown) || l.find((el) => shown(el) && onScreen(el)) || l.find(shown) || l[0];
  }
  const disabled = (el) => el.matches(":disabled") || !!closestFlat(el, "[aria-disabled=true]");

  let cur = null, curSpec = null, field = null, typing = null;
  // Can a person operate the target? With pointer: scroll it into view and hit-test its centre, then other visible
  // points, then a visible label (checkbox, radio). Returns { ok, reason, desc, x, y } (viewport CSS pixels).
  async function locate(spec, pointer) {
    refresh();
    curSpec = spec;
    cur = query(spec);
    const el = cur;
    if (!el) return { ok: false, reason: "not found" };
    const desc = describe(el);
    const labels = el.matches("input[type=checkbox], input[type=radio]") && el.labels ? [...el.labels].filter(shown) : [];
    if (!shown(el) && !labels.length) return { ok: false, reason: "hidden", desc };
    if (disabled(el)) return { ok: false, reason: "disabled", desc };
    if (!pointer) return { ok: true, desc };
    const aims = (shown(el) ? [el] : []).concat(labels);
    aims[0].scrollIntoView({ block: "center", inline: "center", behavior: "instant" });
    await frames();
    const vw = document.documentElement.clientWidth || innerWidth, vh = document.documentElement.clientHeight || innerHeight;
    let first = null;
    for (const aim of aims) {
      const r = [...aim.getClientRects()].sort((a, b) => b.width * b.height - a.width * a.height)[0];
      const x0 = Math.max(r ? r.left : 0, 0), x1 = Math.min(r ? r.right : 0, vw), y0 = Math.max(r ? r.top : 0, 0), y1 = Math.min(r ? r.bottom : 0, vh);
      if (x1 - x0 < 1 || y1 - y0 < 1) { first = first || "hidden (outside the visible area)"; continue; }
      for (const [fx, fy] of [[0.5, 0.5], [0.25, 0.5], [0.75, 0.5], [0.5, 0.25], [0.5, 0.75]]) {
        const x = x0 + (x1 - x0) * fx, y = y0 + (y1 - y0) * fy;
        const h = deepHit(x, y);
        if (h && owns(el, h)) {
          if (closestFlat(el, "[inert]")) { const m = lib.activeModal(within("*", true)); return { ok: false, reason: m ? `covered by ${describe(m.el)}` : "inert (not operable)", desc }; }
          const vv = window.visualViewport;
          return { ok: true, desc, x: vv ? (x - vv.offsetLeft) * vv.scale : x, y: vv ? (y - vv.offsetTop) * vv.scale : y };
        }
        if (!first) first = h ? `covered by ${describe(layer(h))}` : "hidden (outside the visible area)";
      }
    }
    return { ok: false, reason: first || "hidden", desc };
  }
  // The recipient of the next click and key press after arm(): reported to the walk through a CDP binding, so the
  // report survives a navigation that the click starts.
  let armed = null, armBase = null;
  function arm(kinds) { refresh(); armed = { el: cur, kinds, seen: {} }; armBase = { t: T, m: T ? T.mutations : 0, f: formHash(), h: location.href }; return true; }
  function disarm() { armed = null; return true; }
  const changedSinceArm = () => !armBase || T !== armBase.t || T.mutations > armBase.m || formHash() !== armBase.f || location.href !== armBase.h;
  const onInput = (kind) => (e) => {
    if (!armed || !armed.kinds.includes(kind) || armed.seen[kind]) return;
    armed.seen[kind] = true;
    const t = e.composedPath ? e.composedPath()[0] : e.target;
    const ok = owns(armed.el, t);
    const report = window.__fkWalkReport;
    if (typeof report === "function") try { report(JSON.stringify({ kind, ok, desc: ok ? "" : describe(recipient(t)), pointer: e.pointerType || "" })); } catch { /* binding gone */ }
  };
  window.addEventListener("click", onInput("click"), true);
  window.addEventListener("keydown", onInput("key"), true);
  // Where keyboard focus is relative to the located target: { on, body, id, found } (id tells elements apart). A
  // target that takes focus itself must have it; focus inside a target that cannot be focused (a row) counts.
  const ids = new WeakMap();
  let nextId = 1;
  const focusable = (el) => el.matches("a[href], button, input, select, textarea, summary, [contenteditable]:not([contenteditable=false])") || el.tabIndex >= 0;
  function focusInfo() {
    if ((!cur || !cur.isConnected) && curSpec) cur = query(curSpec);
    const a = deepActive();
    const body = !a || a === document.body || a === document.documentElement;
    if (!body && !ids.has(a)) ids.set(a, nextId++);
    const on = !!cur && !body && (a === cur || (cur.tagName === "LABEL" && cur.control === a) || (!focusable(cur) && containsFlat(cur, a)));
    return { on, body, id: body ? "body" : ids.get(a), found: !!cur };
  }
  // Space activates a checkbox, a radio or a button element; Enter everything else (links, ARIA buttons, tabs).
  function activationKey() {
    const a = deepActive();
    return a && a.matches("button, input[type=checkbox], input[type=radio], input[type=button], input[type=submit], input[type=reset], [role=checkbox], [role=radio], [role=switch]") ? "Space" : "Enter";
  }
  // Before text is inserted: the click or Tab put focus in the located field (the walk never focuses it by script),
  // the field takes text, and its caret is at the end (or everything is selected when it is to be cleared).
  function prepType(clear) {
    const el = cur;
    if (!el || !el.isConnected) return { ok: false, reason: "not found" };
    const f = deepActive();
    if (!f || !(f === el || containsFlat(el, f) || (el.tagName === "LABEL" && el.control === f))) return { ok: false, reason: "the field did not get focus" };
    const kind = f.tagName === "TEXTAREA" ? "text" : f.isContentEditable ? "editable" : f.tagName === "INPUT" ? (/^(text|search|email|url|tel|password|number)$/.test(f.type) ? "text" : /^(date|time|datetime-local|month|week|color|range)$/.test(f.type) ? "set" : "") : "";
    if (!kind) return { ok: false, reason: "not a text field" };
    if (f.readOnly || f.disabled) return { ok: false, reason: "read-only" };
    field = f;
    const old = kind === "editable" ? f.innerText.replace(/\n$/, "") : f.value;
    typing = { clear, old, kind };
    if (kind === "set") return { ok: true, set: true };
    let endKey = false;
    if (old && kind === "editable") { const sel = getSelection(); sel.selectAllChildren(f); if (!clear) sel.collapseToEnd(); }
    else if (old && clear) f.select();
    else if (old) { try { f.setSelectionRange(old.length, old.length); } catch { endKey = true; /* email, number: the End key moves the caret */ } }
    return { ok: true, backspace: clear && !!old, endKey };
  }
  const focusOk = () => !!field && field.isConnected && deepActive() === field;
  // A date, time, colour or range input takes its value as a picker would set it (input and change events).
  function setValue(v) {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(field, v);
    field.dispatchEvent(new Event("input", { bubbles: true, composed: true }));
    field.dispatchEvent(new Event("change", { bubbles: true }));
    return true;
  }
  // Does the field now hold exactly what typing should have produced? (true or false, never the value)
  function typedOk(text) {
    const f = field;
    if (!f || !f.isConnected) return { ok: false, reason: "the field was replaced while typing" };
    if (typing.kind === "editable") { const now = clean(f.innerText); return { ok: now === clean(typing.clear ? text : typing.old + text) } ; }
    if (typing.kind === "set") return { ok: f.type === "color" ? f.value.toLowerCase() === String(text).toLowerCase() : f.value === text };
    return { ok: f.value === (typing.clear ? text : typing.old + text) };
  }
  function choose(label) {
    const el = cur;
    if (!el || el.tagName !== "SELECT") return { ok: false, reason: "not a native select" };
    const opts = [...el.options];
    const i = opts.findIndex((o) => norm(o.label || o.text) === norm(label));
    if (i < 0) return { ok: false, reason: "no option with that label" };
    if (opts[i].matches(":disabled")) return { ok: false, reason: "that option is disabled" };
    if (deepActive() !== el) el.focus({ preventScroll: true });
    if (!el.multiple && el.selectedIndex === i) return { ok: true, unchanged: true }; // a person choosing the same option changes nothing
    if (el.multiple) opts.forEach((o, j) => { o.selected = j === i; }); else el.selectedIndex = i;
    el.dispatchEvent(new Event("input", { bubbles: true, composed: true }));
    el.dispatchEvent(new Event("change", { bubbles: true }));
    return { ok: true };
  }

  // ---- What is on the page ----
  // Visible text, one block per block box (inline parts joined), outside fields and editors: t is all its text, nt the
  // part outside live regions (reported separately), off whether the block is outside the viewport.
  function textBlocks() {
    const styles = new Map(), hid = new Map(), out = new Map();
    const cs = (e) => { let s = styles.get(e); if (!s) { s = getComputedStyle(e); styles.set(e, s); } return s; };
    const block = (e) => { for (let n = e; n && n !== document.documentElement; n = flatParent(n)) if (n.nodeType === 1 && !/^(inline|contents)$/.test(cs(n).display)) return n; return e; };
    const visit = (node) => {
      const slotted = node.tagName === "SLOT" ? node.assignedNodes({ flatten: true }) : null;
      const kids = slotted && slotted.length ? slotted : node.shadowRoot ? node.shadowRoot.childNodes : node.childNodes;
      for (const c of kids) {
        if (c.nodeType === 3) {
          let p = node.tagName === "SLOT" ? flatParent(node) : node;
          while (p && p.nodeType === 1 && cs(p).display === "contents") p = flatParent(p);
          if (!p || p.nodeType !== 1) continue;
          if (!c.nodeValue.trim()) { const rec = out.get(block(p)); if (rec) { rec.t += " "; rec.nt += " "; } continue; } // keeps "Status" and "Showing all" apart
          if (!p.getClientRects().length || (p.checkVisibility && !p.checkVisibility({ checkOpacity: true, checkVisibilityCSS: true })) || srOnly(p, hid)) continue;
          const b = block(p);
          const rec = out.get(b) || { t: "", nt: "", b };
          rec.t += c.nodeValue;
          if (!closestFlat(p, LIVE)) rec.nt += c.nodeValue;
          out.set(b, rec);
        } else if (c.nodeType === 1) {
          if (/^(SCRIPT|STYLE|TEMPLATE|NOSCRIPT|HEAD|OPTION|DATALIST)$/.test(c.tagName) || isEntry(c) || cs(c).display === "none") continue;
          visit(c);
        }
      }
    };
    visit(document.body);
    const vw = innerWidth, vh = innerHeight;
    return [...out.values()].map(({ t, nt, b }) => { const r = b.getBoundingClientRect(); return { t, nt, off: r.bottom <= 0 || r.top >= vh || r.right <= 0 || r.left >= vw }; });
  }
  // Snapshot chunks, redacted, as compared between begin() and end(): t the text outside live regions, a all of it
  // (after a navigation or reload, content present when the page loaded is not an announcement but new text).
  const chunks = () => textBlocks().map((c) => ({ t: cut(c.nt, 500), a: cut(c.t, 500), off: c.off })).filter((c) => c.a);
  // The expected text as whole words (case and spacing ignored) in the page's visible text.
  function hasText(s) {
    const want = norm(s);
    if (!want) return false;
    return new RegExp(`(?<![\\p{L}\\p{N}])${esc(want)}(?![\\p{L}\\p{N}])`, "u").test(norm(textBlocks().map((c) => c.t).join(" ")));
  }
  function textUnder(n, acc = { s: "" }) {
    for (const c of n.shadowRoot ? n.shadowRoot.childNodes : n.childNodes) {
      if (acc.s.length > 2000) break;
      if (c.nodeType === 3) acc.s += c.nodeValue;
      else if (c.nodeType === 1 && !isEntry(c) && !/^(SCRIPT|STYLE|TEMPLATE)$/.test(c.tagName) && getComputedStyle(c).display !== "none") { acc.s += " "; textUnder(c, acc); acc.s += " "; }
    }
    return acc.s;
  }
  const liveText = (r) => cut(textUnder(r), 300);
  // Live regions a screen reader would read: rendered, not hidden from assistive technology, not an editor.
  const liveRegions = () => within(LIVE).filter((r) => r.getClientRects().length && !isEntry(r) && !axHidden(r) && !closestFlat(flatParent(r), LIVE));
  function openDialogs() {
    const open = within(DIALOGS).filter((d) => { const r = d.getBoundingClientRect(); return r.width > 0 && r.height > 0 && (!d.checkVisibility || d.checkVisibility({ checkVisibilityCSS: true })) && !axHidden(d); });
    // A role=dialog inside a native <dialog> (or the reverse) is one dialog: keep the named one.
    return open.filter((d) => !open.some((o) => o !== d && containsFlat(o, d) && (dialogName(o) === dialogName(d) || / with no accessible name/.test(dialogName(d)))));
  }
  function dialogName(d) {
    const role = d.getAttribute("role") === "alertdialog" ? "alertdialog" : "dialog";
    const n = cut(labelTexts(d)[0] || d.getAttribute("title") || "", 60);
    if (n) return `${role} "${n}"`;
    const h = d.querySelector("h1, h2, h3, h4, h5, h6, [role=heading]");
    const ht = h ? cut(nameText(h), 60) : "";
    return `${role} with no accessible name${ht ? ` (heading "${ht}")` : ""}`;
  }
  // A hash of every field's state, to tell whether a step changed one (the values themselves never leave the page).
  function formHash() {
    let h = 0;
    for (const e of within("input, select, textarea, [contenteditable]:not([contenteditable=false])", true)) {
      let s;
      try { s = String(e.isContentEditable ? e.textContent : e.value) + "|" + (e.checked ? 1 : 0) + "|" + (e.selectedIndex == null ? "" : e.selectedIndex); } catch { s = "?"; }
      for (let i = 0; i < s.length; i++) h = (h * 31 + s.charCodeAt(i)) | 0;
      h = (h * 31 + 7) | 0;
    }
    return h;
  }

  // ---- Change tracking ----
  // Short timers (2 s or less) the page starts are counted until they run, so a step waits for a debounced search, a
  // delayed announcement or a simulated save. The hooks pass the page's own arguments, receiver and return value
  // through unchanged (a string callback is not tracked, the delay is never converted a second time), and a timer
  // cancelled in a way they do not see stops counting at its due time. A timer started by a timer started by a timer
  // is not counted (polling).
  const pending = new Map(); // id → due time
  let depth = 0;
  const idKey = (id) => (typeof id === "number" ? id : typeof id === "string" && id.trim() !== "" ? Number(id) : NaN);
  try {
    const hooks = {
      setTimeout(handler) {
        if (typeof handler !== "function") return Reflect.apply(st, this, arguments);
        const d = depth, ms = arguments[1];
        const delay = ms === undefined ? 0 : typeof ms === "number" ? ms : typeof ms === "string" ? Number(ms) : NaN;
        let id;
        const args = [...arguments];
        args[0] = function () { pending.delete(id); const was = depth; depth = d + 1; try { return Reflect.apply(handler, this, arguments); } finally { depth = was; } };
        id = Reflect.apply(st, this, args);
        if (delay <= 2000 && d < 3) pending.set(id, performance.now() + Math.max(delay || 0, 0) + 50);
        return id;
      },
      clearTimeout() { pending.delete(idKey(arguments[0])); return Reflect.apply(ct, this, arguments); },
      clearInterval() { pending.delete(idKey(arguments[0])); return Reflect.apply(ci, this, arguments); },
    };
    window.setTimeout = hooks.setTimeout;
    window.clearTimeout = hooks.clearTimeout;
    window.clearInterval = hooks.clearInterval;
  } catch { /* a page that freezes its globals: timers are not counted */ }
  const timersDue = () => { const now = performance.now(); let n = 0; for (const [id, due] of pending) { if (due < now) pending.delete(id); else n++; } return n; };
  // T: the current tracker. begun = started by begin() in this document (false after a navigation or reload).
  let T = null;
  function track(begun) {
    if (T && T.mo) T.mo.disconnect();
    findRoots();
    T = { begun, last: performance.now(), mutations: 0, open: new Map(), opened: [], closed: [], live: new Map(), heard: [], moreHeard: 0 };
    for (const d of openDialogs()) T.open.set(d, dialogName(d));
    for (const r of liveRegions()) T.live.set(r, liveText(r));
    const t = T;
    t.mo = new MutationObserver((recs) => { t.mutations += recs.length; t.last = performance.now(); scan(t); });
    for (const r of roots) t.mo.observe(r === document ? document.documentElement : r, { subtree: true, childList: true, attributes: true, characterData: true });
  }
  // Dialogs and live regions are followed as they change, so a dialog that opens and closes within a step and a
  // message that comes and goes are still recorded (unless both happen within one script task).
  function scan(t) {
    const now = openDialogs();
    for (const d of now) if (!t.open.has(d)) { const n = dialogName(d); t.open.set(d, n); t.opened.push(n); }
    for (const [d, n] of [...t.open]) if (!now.includes(d)) { t.open.delete(d); t.closed.push(n); }
    for (const r of liveRegions()) {
      const text = liveText(r), prev = t.live.has(r) ? t.live.get(r) : "";
      if (text === prev) continue;
      t.live.set(r, text);
      if (!text || (t.heard.length && t.heard[t.heard.length - 1].t === text)) continue;
      if (t.heard.length < 5) t.heard.push({ t: text, sr: srOnly(r) }); else t.moreHeard++;
    }
  }
  const snapshot = () => ({ chunks: chunks(), live: liveRegions().map(liveText).filter(Boolean), dialogs: openDialogs().map(dialogName) });
  function begin() { refresh(); pending.clear(); track(true); const s = snapshot(); s.form = formHash(); return s; }
  function quiet() { return { quiet: Math.round(performance.now() - T.last), timers: timersDue() }; }
  // What changed since begin(): `before` is begin()'s snapshot, kept by the caller in case the document was replaced.
  // It is redacted again with the current secrets, so a text that became secret during the step compares equal.
  function end(before) {
    refresh();
    const begun = !!(T && T.begun);
    if (T) scan(T);
    const now = snapshot();
    const key = begun ? "t" : "a";
    const pick = (l, f) => l.map((c) => ({ t: f(c[key]), off: c.off })).filter((c) => c.t);
    const was = { chunks: pick(before.chunks, red), live: before.live.map(red), dialogs: before.dialogs.map(red) };
    const nowChunks = pick(now.chunks, (x) => x);
    let opened, closed, heard = [], moreHeard = 0;
    if (begun) ({ opened, closed, heard, moreHeard } = T);
    else {
      opened = now.dialogs.filter((n) => !was.dialogs.includes(n));
      closed = was.dialogs.filter((n) => !now.dialogs.includes(n));
    }
    const changed = !begun || T.mutations > 0 || formHash() !== before.form;
    track(false); // keep measuring quiet time until the next step begins
    const diff = (a, b) => { const m = new Map(); for (const c of b) m.set(c.t, (m.get(c.t) || 0) + 1); const out = []; for (const c of a) { const k = m.get(c.t) || 0; if (k) m.set(c.t, k - 1); else out.push(c); } return out; };
    const added = diff(nowChunks, was.chunks), gone = diff(was.chunks, nowChunks);
    const snip = (c) => ({ t: cutRaw(c.t, 80), off: c.off });
    return { width: window.innerWidth, focus: describe(deepActive()), opened: opened.map(red), closed: closed.map(red), live: heard.slice(0, 5).map((x) => ({ t: cutRaw(red(x.t), 200), sr: x.sr })), moreLive: moreHeard + Math.max(0, heard.length - 5),
      newText: added.slice(0, 5).map(snip), moreNew: Math.max(0, added.length - 5), goneText: gone.slice(0, 5).map(snip), moreGone: Math.max(0, gone.length - 5),
      changed, newDocument: !begun };
  }
  // The page's current field values and URL parts, for the walk's own redaction of what the browser reports outside
  // the page (native dialog messages, errors). Held in memory only.
  const softSecrets = () => { refresh(); return soft; };

  // ---- Expectations: pass or fail (and a count), never a value ----
  function valueIs(el, is) {
    const state = /^(true|checked|on|yes)$/i.test(is) ? "true" : /^(false|unchecked|off|no)$/i.test(is) ? "false" : /^mixed$/i.test(is) ? "mixed" : null;
    if (el.matches("input[type=checkbox], input[type=radio]")) return state !== null && (el.indeterminate ? "mixed" : String(el.checked)) === state;
    if (el.hasAttribute("aria-checked")) return state !== null && el.getAttribute("aria-checked") === state;
    if (el.tagName === "SELECT") { const o = el.selectedOptions[0]; return el.value === is || (!!o && clean(o.label || o.text) === clean(is)); }
    if (el.tagName === "INPUT" || el.tagName === "TEXTAREA") return el.value === is;
    if (el.isContentEditable) return clean(el.innerText) === clean(is);
    const v = el.getAttribute("aria-valuetext") ?? el.getAttribute("aria-valuenow");
    return v !== null && v === is; // an element without a value never passes
  }
  function expect(list) {
    return list.map((x) => {
      const [k, v] = Object.entries(x)[0];
      if (k === "text") return { pass: hasText(v) };
      if (k === "gone") return { pass: !hasText(v) };
      if (k === "visible") { const el = query(v); return { pass: !!el && shown(el) }; }
      if (k === "hidden") { const el = query(v); return { pass: !el || !shown(el) }; }
      if (k === "focus") { const a = deepActive(); return { pass: !!a && a !== document.body && queryAll(v).some((el) => el === a || containsFlat(el, a)) }; }
      if (k === "url") return { pass: location.pathname.includes(v) };
      if (k === "value") { const el = query(v.of); return { pass: !!el && valueIs(el, v.is) }; }
      if (k === "count") { const n = queryAll(v.of).filter(shown).length; return { pass: n === v.is, found: n }; }
      return { pass: false };
    });
  }
  const badSelectors = (list) => list.map((s) => { try { document.querySelector(s); return false; } catch { return true; } });

  track(false);
  window.__fkWalk = { begin, end, quiet, locate, arm, disarm, changedSinceArm, focusInfo, activationKey, prepType, focusOk, setValue, typedOk, choose, hasText, expect, badSelectors, softSecrets };
  return true;
})
