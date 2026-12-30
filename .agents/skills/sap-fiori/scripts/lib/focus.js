// sap-fiori skill / focus: in-page helpers for the keyboard tab walk. Evaluated by inspect.mjs as
// (FOCUS)((SHARED)()); installs window.__fkFocus with prime(), step() and done().
// - Focus visible (WCAG 2.4.7) and focus indicator contrast (WCAG 1.4.11): compares each element's focused look
//   with its unfocused look, recorded before the walk (the element, its pseudo-elements, a label or tight wrapper,
//   the next sibling), and measures what the change paints against its surroundings.
// - Focus not obscured (WCAG 2.4.11): hit-tests a grid of points over the whole focused element.
// - The observed Tab order is kept in window.__fkTabOrder for the mockup overlay.
(function focusKit(lib) {
  "use strict";
  if (!lib) throw new Error("focus.js needs the shared helpers (scripts/lib/shared.js) as its argument");
  const { flatParent, containsFlat, deepActive, deepHit, rgba, ratio, blend } = lib;
  function deepAll(root) { const acc = []; const walk = (r) => { for (const el of r.querySelectorAll("*")) { acc.push(el); if (el.shadowRoot) walk(el.shadowRoot); } }; walk(root); return acc; }
  function opacityOf(el) { let o = 1; for (let n = el; n; n = flatParent(n)) if (n.nodeType === 1) o *= parseFloat(getComputedStyle(n).opacity || 1); return o; }

  const SIDES = ["Top", "Right", "Bottom", "Left"];
  const SHAPE = ["outlineStyle", "outlineWidth", "outlineOffset", "boxShadow", ...SIDES.map((s) => `border${s}Width`), ...SIDES.map((s) => `border${s}Style`),
    "backgroundImage", "textDecorationLine", "content", "transform", "translate", "scale", "rotate", "filter", "opacity", "visibility", "clipPath"];
  const COLOUR = ["outlineColor", ...SIDES.map((s) => `border${s}Color`), "backgroundColor", "color", "textDecorationColor"];
  // Changes this check cannot turn into a painted colour (it accepts them as a visible cue, unmeasured).
  const UNMEASURED = ["backgroundImage", "content", "transform", "translate", "scale", "rotate", "filter", "opacity", "visibility", "clipPath"];
  function look(el, pseudo) {
    const cs = getComputedStyle(el, pseudo);
    if (pseudo && (cs.content === "none" || cs.content === "normal")) return null;
    const o = {};
    for (const p of SHAPE.concat(COLOUR)) o[p] = cs[p];
    if (o.outlineStyle === "none" || parseFloat(o.outlineWidth) === 0) { o.outlineStyle = "none"; o.outlineWidth = "0px"; o.outlineColor = ""; o.outlineOffset = ""; }
    return o;
  }
  // The element and the parts that commonly carry its focus style: tight wrappers, a wrapping label, and for a field
  // the box that holds it with its addons (an input group shows the ring on the wrapper, with :has or :focus-within).
  function partsOf(el) {
    const parts = [el];
    const r = el.getBoundingClientRect();
    const field = el.matches(lib.FIELDS);
    for (let p = flatParent(el), i = 0; p && i < 3 && p !== document.body && p !== document.documentElement; p = flatParent(p), i++) {
      const pr = p.getBoundingClientRect();
      const tight = pr.left >= r.left - 12 && pr.right <= r.right + 12 && pr.top >= r.top - 12 && pr.bottom <= r.bottom + 12;
      if (tight || (p.tagName === "LABEL" && i < 2) || (field && lib.fieldWrapper(p, el))) parts.push(p); else break;
    }
    if (el.nextElementSibling) parts.push(el.nextElementSibling);
    if (el.labels) for (const l of el.labels) if (!parts.includes(l)) parts.push(l);
    return parts;
  }
  const snap = (parts) => parts.map((p) => [look(p, null), look(p, "::before"), look(p, "::after")]);
  const before = new Map();
  // Looks are compared at rest. A focus style that fades in (shadcn's Button has transition-all, 150ms) reads as a
  // faint ring while it runs, and a ring fading out on the element just left reads as a change on its neighbour. So a
  // running transition or animation that has an end is taken to its end state before a look is read, but only on the
  // parts that are compared (the controls of the tab order with their wrappers, labels and next siblings). Nothing
  // else on the page is touched: a paused animation stays paused, an endless one (a busy indicator) keeps running,
  // and a timed notice, a carousel, or logic that waits for an animation elsewhere keeps its own time.
  let compared = new Set();
  function settle() {
    const lists = [document.getAnimations ? document.getAnimations() : []];
    for (const el of deepAll(document.body)) if (el.shadowRoot && el.shadowRoot.getAnimations) lists.push(el.shadowRoot.getAnimations());
    for (const a of new Set(lists.flat())) {
      if (a.playState !== "running" || !a.effect || !compared.has(a.effect.target)) continue;
      const t = a.effect.getComputedTiming ? a.effect.getComputedTiming() : null;
      if (!t || !Number.isFinite(t.endTime)) continue;
      try { a.finish(); } catch { /* cannot be finished: measured as it is */ }
    }
  }

  // A neighbour or wrapper that animates without end (a busy indicator beside a button) looks different at every
  // reading; that is no focus cue, so such a part is left out of the comparison. The focused element itself is not.
  const endless = (p) => !!p.getAnimations && p.getAnimations({ subtree: true }).some((a) => {
    if (a.playState !== "running" || !a.effect || a.effect.target !== p) return false;
    const t = a.effect.getComputedTiming ? a.effect.getComputedTiming() : null;
    return !!t && !Number.isFinite(t.endTime);
  });

  function prime() {
    before.clear();
    window.__fkTabOrder = [];
    const list = [];
    for (const el of deepAll(document.body)) {
      if (el.tabIndex < 0 && !el.matches("a[href], button, input, select, textarea, summary, [contenteditable]")) continue;
      list.push([el, partsOf(el)]);
    }
    compared = new Set(list.flatMap(([, parts]) => parts));
    settle();
    for (const [el, parts] of list) before.set(el, { parts, look: snap(parts) });
    return before.size;
  }
  // What the focus change paints, part by part, measured where it is painted: an outline, a ring shadow, a border,
  // an underline or a pseudo-element against its adjacent surface (outside the part, or its own background for an
  // inset ring) and against the unfocused look at the same place; a background or text colour change as the contrast
  // between its two colours. Surfaces are the real painted backgrounds (not white), so a transparent added shadow or a
  // black border on a black surface changes nothing. Returns { cue, best }:
  // "none" nothing visible changes; "weak" an indicator was measured, best below 3:1; "subtle" only colours change,
  // best below 3:1; "strong" 3:1 or more, or a change this check cannot measure (transform, image, filter, a surface
  // that is an image or gradient).
  const visibleLine = (w, st) => parseFloat(w) >= 0.5 && !/none|hidden/.test(st || "");
  const paint = (c, over) => (c ? blend(c, over) : over);
  function measure(a, b, surf, skip) {
    let ring = 0, colour = 0, any = false, unknown = false;
    const seen = (r, kind) => { if (!(r >= 1.05)) return; any = true; if (kind === "ring") ring = Math.max(ring, r); else colour = Math.max(colour, r); };
    const col = (v) => { const c = rgba(v); if (!c) unknown = true; return c; };
    for (let i = 0; i < a.length; i++) for (let j = 0; j < 3; j++) {
      if (skip && skip[i]) continue;
      const x = a[i][j], y = b[i][j];
      if (!x && !y) continue;
      if (!y) { unknown = true; continue; } // a pseudo-element disappears
      if (x && !SHAPE.concat(COLOUR).some((p) => x[p] !== y[p])) continue;
      const s = surf[i];
      if (!s || !s.inner) { unknown = true; continue; }
      const outer = s.outer, inner = s.inner;
      if (!x) { // a pseudo-element appears: its colours against both sides
        if (y.backgroundImage !== "none" || !/^(""|'')$/.test(y.content)) { unknown = true; continue; }
        const cs = [];
        if (visibleLine(y.outlineWidth, y.outlineStyle)) cs.push(col(y.outlineColor));
        for (const side of SIDES) if (visibleLine(y[`border${side}Width`], y[`border${side}Style`])) cs.push(col(y[`border${side}Color`]));
        for (const sh of lib.shadows(y.boxShadow)) if (sh.blur <= 2) cs.push(sh.c); else unknown = true;
        cs.push(col(y.backgroundColor));
        for (const c of cs) if (c && c.a > 0) seen(Math.max(ratio(paint(c, outer), outer), ratio(paint(c, inner), inner)), "ring");
        continue;
      }
      if (UNMEASURED.some((p) => x[p] !== y[p])) { unknown = true; continue; }
      // Outline (style auto is the browser's own two-colour focus ring).
      const ox = visibleLine(x.outlineWidth, x.outlineStyle), oy = visibleLine(y.outlineWidth, y.outlineStyle);
      if (oy && y.outlineStyle === "auto") { any = true; ring = Math.max(ring, 21); }
      else if (oy && ["outlineColor", "outlineWidth", "outlineStyle", "outlineOffset"].some((p) => x[p] !== y[p])) {
        const adj = parseFloat(y.outlineOffset) < 0 ? inner : outer, c = col(y.outlineColor);
        if (c) { const now = paint(c, adj), was = ox && x.outlineOffset === y.outlineOffset && rgba(x.outlineColor) ? paint(rgba(x.outlineColor), adj) : adj; seen(Math.max(ratio(now, adj), ratio(now, was)), "ring"); }
      } else if (ox && !oy) { const c = col(x.outlineColor); if (c) seen(ratio(paint(c, outer), outer), "colour"); }
      // Box shadows: a new ring layer against its side; a soft glow is not measured; a removed one is a colour change.
      if (x.boxShadow !== y.boxShadow) {
        const sx = lib.shadows(x.boxShadow), sy = lib.shadows(y.boxShadow), draws = (sh) => Math.abs(sh.spread) >= 0.5 || Math.abs(sh.x) >= 0.5 || Math.abs(sh.y) >= 0.5 || sh.blur > 0;
        for (const sh of sy) {
          if (sx.some((o) => o.raw === sh.raw) || !draws(sh)) continue;
          if (!sh.c) { unknown = true; continue; }
          if (sh.blur > 2) { if (sh.c.a > 0) unknown = true; continue; }
          const adj = sh.inset ? inner : outer;
          seen(ratio(paint(sh.c, adj), adj), "ring");
        }
        for (const sh of sx) if (!sy.some((o) => o.raw === sh.raw) && draws(sh) && sh.c && sh.c.a > 0) { const adj = sh.inset ? inner : outer; seen(ratio(paint(sh.c, adj), adj), "colour"); }
      }
      // Borders, side by side: the new border against the surface outside and against the old border.
      for (const side of SIDES) {
        const w = `border${side}Width`, st = `border${side}Style`, c = `border${side}Color`;
        if (x[w] === y[w] && x[st] === y[st] && x[c] === y[c]) continue;
        const vx = visibleLine(x[w], x[st]), vy = visibleLine(y[w], y[st]);
        if (!vx && !vy) continue;
        if (!vy) { const cx = col(x[c]); if (cx) seen(ratio(paint(cx, outer), outer), "colour"); continue; }
        const cy = col(y[c]); if (!cy) continue;
        const now = paint(cy, outer), cx = vx ? col(x[c]) : null, was = vx ? (cx ? paint(cx, outer) : null) : outer;
        seen(Math.max(ratio(now, outer), was ? ratio(now, was) : 0), "ring");
      }
      // An underline (or other text line) that appears or changes colour, against the part's own background.
      const lx = /underline|overline|line-through/.test(x.textDecorationLine), ly = /underline|overline|line-through/.test(y.textDecorationLine);
      if ((lx || ly) && (x.textDecorationLine !== y.textDecorationLine || x.textDecorationColor !== y.textDecorationColor)) {
        const c = col(ly ? y.textDecorationColor : x.textDecorationColor);
        if (c) seen(Math.max(ratio(paint(c, inner), inner), ly && lx && rgba(x.textDecorationColor) ? ratio(paint(c, inner), paint(rgba(x.textDecorationColor), inner)) : 0), ly ? "ring" : "colour");
      }
      if (x.backgroundColor !== y.backgroundColor) { const c1 = col(x.backgroundColor), c2 = col(y.backgroundColor); if (c1 && c2) seen(ratio(paint(c1, outer), paint(c2, outer)), "colour"); }
      if (x.color !== y.color) { const c1 = col(x.color), c2 = col(y.color); if (c1 && c2) seen(ratio(paint(c1, inner), paint(c2, inner)), "colour"); }
    }
    if (unknown) return { cue: "strong" };
    if (!any) return { cue: "none" };
    const best = Math.max(ring, colour);
    return { cue: best >= 3 ? "strong" : ring ? "weak" : "subtle", best };
  }
  // The painted surfaces around each part in the focused state: outside it (its parent's backdrop) and its own.
  const surfacesOf = (parts) => parts.map((p) => { const outer = lib.surface(flatParent(p)); return outer ? { outer, inner: lib.surface(p) } : null; });
  function own(h, el) {
    if (h === el || containsFlat(el, h) || containsFlat(h, el)) return true;
    if (el.labels && [...el.labels].some((l) => containsFlat(l, h))) return true;
    // Part of the same small control (a styled box drawn over a native input, for example).
    let a = flatParent(el);
    for (let i = 0; a && i < 4; a = flatParent(a), i++) {
      if (!containsFlat(a, h)) continue;
      const ar = a.getBoundingClientRect(), er = el.getBoundingClientRect();
      return ar.width * ar.height <= 3 * Math.max(er.width * er.height, 24 * 24);
    }
    return false;
  }
  function describe(n) {
    for (let p = n; p && p !== document.body; p = flatParent(p)) {
      if (p.nodeType !== 1) continue;
      const pos = getComputedStyle(p).position;
      if (pos === "fixed" || pos === "sticky") { n = p; break; }
    }
    const cls = typeof n.className === "string" && n.className.trim() ? "." + n.className.trim().split(/\s+/)[0] : "";
    return (n.tagName || "?").toLowerCase() + cls;
  }
  // Does this element paint anything (background, image, border, shadow, text, media)? A transparent
  // hit-testable layer covers nothing the user can see.
  function paints(n) {
    if (!n || n.nodeType !== 1) return true;
    const cs = getComputedStyle(n), bg = rgba(cs.backgroundColor);
    if ((bg && bg.a > 0.05) || cs.backgroundImage !== "none" || cs.boxShadow !== "none" || cs.backdropFilter !== "none") return true;
    for (const side of SIDES) if (parseFloat(cs["border" + side + "Width"]) > 0 && !/none|hidden/.test(cs["border" + side + "Style"])) return true;
    if (/^(IMG|SVG|CANVAS|VIDEO|IFRAME|PICTURE)$/i.test(n.tagName)) return true;
    if (ownText(n)) return true;
    return !!n.querySelector && !!n.querySelector("img,svg,canvas,video,iframe,button,input,a");
  }
  const ownText = (n) => [...n.childNodes].some((c) => c.nodeType === 3 && c.nodeValue.trim());
  // A hit outside an element's own box lands on one of its pseudo-elements (a transparent ::after touch hit area,
  // for example) or on its overflowing text: that point is covered only if one of those paints.
  function pseudoPaints(n) {
    for (const p of ["::before", "::after"]) {
      const cs = getComputedStyle(n, p);
      if (cs.content === "none" || cs.content === "normal") continue;
      const bg = rgba(cs.backgroundColor);
      if ((bg && bg.a > 0.05) || cs.backgroundImage !== "none" || cs.boxShadow !== "none" || cs.backdropFilter !== "none" || !/^(""|'')$/.test(cs.content)) return true;
      for (const side of SIDES) if (parseFloat(cs["border" + side + "Width"]) > 0 && !/none|hidden/.test(cs["border" + side + "Style"])) return true;
    }
    return false;
  }
  function paintsAt(n, x, y) {
    if (!n || n.nodeType !== 1) return true;
    const r = n.getBoundingClientRect();
    if (x >= r.left && x < r.right && y >= r.top && y < r.bottom) return paints(n);
    return pseudoPaints(n) || ownText(n);
  }
  function obscured(el) {
    const r = el.getBoundingClientRect();
    if (opacityOf(el) < 0.05 || (r.width <= 2 && r.height <= 2)) return { state: "skip" };
    const x0 = Math.max(r.left, 0), x1 = Math.min(r.right, innerWidth), y0 = Math.max(r.top, 0), y1 = Math.min(r.bottom, innerHeight);
    if (x1 - x0 < 1 || y1 - y0 < 1) return { state: "offscreen" };
    // A round or pill-shaped control: sample only inside its shape, not the empty corners of its box.
    const rad = parseFloat(getComputedStyle(el).borderTopLeftRadius) || 0;
    const oval = rad >= Math.min(r.width, r.height) / 4;
    const cx = r.left + r.width / 2, cy = r.top + r.height / 2;
    let covered = 0, painted = 0, total = 0, by = null, byPaint = null;
    for (let i = 0; i < 5; i++) for (let j = 0; j < 3; j++) {
      const x = x0 + ((x1 - x0) * (i + 0.5)) / 5, y = y0 + ((y1 - y0) * (j + 0.5)) / 3;
      if (oval && ((x - cx) / (r.width / 2)) ** 2 + ((y - cy) / (r.height / 2)) ** 2 > 0.85) continue;
      total++;
      const h = deepHit(x, y);
      if (!h || own(h, el)) continue;
      covered++; by = by || h;
      if (paintsAt(h, x, y)) { painted++; byPaint = byPaint || h; }
    }
    if (!total || !covered) return { state: "visible" };
    // Only a covering layer that paints something is a verified occlusion; a transparent one is left for review.
    const state = painted === total ? "hidden" : painted ? "partial" : "unpainted";
    return { state, coverer: describe(byPaint || by) };
  }
  function step() {
    lib.reset();
    const el = deepActive();
    if (!el || el === document.body || el === document.documentElement) return { body: true };
    window.__fkTabOrder.push(el);
    const r = el.getBoundingClientRect();
    // Entered data never goes into a report: skip field values, textarea text and editable content.
    const ENTRY = "input,textarea,select,[contenteditable]:not([contenteditable=false])";
    const uiText = (root) => { let t = ""; const walk = (n) => { if (t.length > 80) return; if (n.nodeType === 3) { t += n.nodeValue + " "; return; } if (n.nodeType !== 1 || n.matches(ENTRY) || n.isContentEditable || /^(SCRIPT|STYLE)$/.test(n.tagName)) return; for (const c of n.childNodes) walk(c); }; walk(root); return t; };
    const entry = el.matches(ENTRY) || el.isContentEditable;
    const own = el.getAttribute("aria-label") || (el.labels && el.labels[0] && uiText(el.labels[0]));
    const name = (own || (entry ? "" : uiText(el)) || el.getAttribute("placeholder") || el.getAttribute("title") || el.getAttribute("name") || "").replace(/\s+/g, " ").trim().slice(0, 40);
    const rec = before.get(el);
    settle();
    let cue, best;
    if (rec) ({ cue, best } = measure(rec.look, snap(rec.parts), surfacesOf(rec.parts), rec.parts.map((p, i) => i > 0 && endless(p))));
    else if (el.tagName.includes("-") && !el.shadowRoot && customElements.get(el.tagName.toLowerCase())) cue = "closed"; // focus is inside a closed shadow root
    else { const cs = getComputedStyle(el); cue = (cs.outlineStyle !== "none" && parseFloat(cs.outlineWidth) > 0) ? "strong" : "unverified"; }
    const ob = obscured(el);
    return { key: el.tagName + "|" + name + "|" + Math.round(r.left + scrollX) + "|" + Math.round(r.top + scrollY), tag: el.tagName.toLowerCase(), name, cue, best: best || null, obscured: ob.state, coverer: ob.coverer };
  }
  function done() { const a = deepActive(); if (a && a.blur) a.blur(); if (document.activeElement && document.activeElement.blur) document.activeElement.blur(); window.scrollTo(0, 0); return true; }
  // prime() runs after done(): an element focused on load (autofocus, an opened dialog) must be recorded unfocused.
  window.__fkFocus = { prime, step, done };
  return true;
})
