// sap-fiori skill / shared: helpers the probe, the focus walk and the mockup overlay all use, so measurement and
// overlay always agree: the flat tree, one colour converter, the painted surface behind an element, box-shadow
// parsing, the active modal layer, the box of a field and the declared button type.
// Evaluated by inspect.mjs as an expression and passed to the others: (PROBE)(options, (SHARED)()).
(function shared() {
  "use strict";
  // ---- Flat tree (slots, shadow hosts) ----
  const flatParent = (n) => n.assignedSlot || n.parentElement || (n.parentNode && n.parentNode.host) || null;
  function closestFlat(el, sel) { for (let n = el; n; n = flatParent(n)) if (n.nodeType === 1 && n.matches(sel)) return n; return null; }
  function containsFlat(a, b) { for (let n = b; n; n = flatParent(n)) if (n === a) return true; return false; }
  // Hit test through open shadow roots (document.elementFromPoint stops at the shadow host).
  function deepHit(x, y) { let h = document.elementFromPoint(x, y); while (h && h.shadowRoot) { const i = h.shadowRoot.elementFromPoint(x, y); if (!i || i === h) break; h = i; } return h; }
  function deepActive() { let el = document.activeElement; while (el && el.shadowRoot && el.shadowRoot.activeElement) el = el.shadowRoot.activeElement; return el; }

  // ---- Colour ----
  // rgb()/rgba() is parsed directly. Other syntaxes (oklch, oklab, lab, color(), color-mix: Tailwind 4 and shadcn) are
  // converted by painting them on a 1×1 canvas, which handles every syntax the browser knows. A colour the browser
  // rejects leaves the previous fill style in place; painting over two different sentinels tells a rejected colour
  // from a valid one that happens to equal the first sentinel.
  const cv = document.createElement("canvas"); cv.width = cv.height = 1;
  const cx = cv.getContext("2d", { willReadFrequently: true });
  const cache = new Map();
  function paintOver(sentinel, str) {
    cx.clearRect(0, 0, 1, 1);
    cx.fillStyle = sentinel;
    cx.fillStyle = str;
    cx.fillRect(0, 0, 1, 1);
    return cx.getImageData(0, 0, 1, 1).data;
  }
  const isPx = (d, r, g, b) => d[0] === r && d[1] === g && d[2] === b && d[3] === 255;
  function paintColour(str) {
    if (cache.has(str)) return cache.get(str);
    let out = null;
    if (cx && /^(oklch|oklab|lab|lch|color|color-mix|hsla?|hwb)\(/i.test(str)) {
      let d = paintOver("#010203", str);
      if (isPx(d, 1, 2, 3)) { d = paintOver("#fdfcfb", str); if (isPx(d, 253, 252, 251)) d = null; }
      if (d) out = { r: d[0], g: d[1], b: d[2], a: Math.round((d[3] / 255) * 1000) / 1000 };
    }
    cache.set(str, out);
    return out;
  }
  // One colour value (a computed colour, a gradient stop, a shadow's colour token): { r, g, b, a } or null when unknown.
  function rgba(str) {
    if (!str) return null;
    str = String(str).trim();
    if (/^transparent$/i.test(str)) return { r: 0, g: 0, b: 0, a: 0 };
    const m = str.match(/^rgba?\(([^()]*)\)$/i);
    if (!m) return paintColour(str);
    const p = m[1].split(/[\s,/]+/).filter(Boolean);
    if (p.length < 3) return paintColour(str);
    const ch = (v) => (v.endsWith("%") ? parseFloat(v) * 2.55 : Number(v));
    const a = p.length > 3 ? (p[3].endsWith("%") ? parseFloat(p[3]) / 100 : Number(p[3])) : 1;
    const c = { r: ch(p[0]), g: ch(p[1]), b: ch(p[2]), a };
    return [c.r, c.g, c.b, c.a].some((v) => Number.isNaN(v)) ? paintColour(str) : c;
  }
  function lum(c) {
    const f = (v) => { v /= 255; return v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4); };
    return 0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b);
  }
  const ratio = (a, b) => { const x = lum(a), y = lum(b); return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); };
  const blend = (fg, bg) => ({ r: fg.r * fg.a + bg.r * (1 - fg.a), g: fg.g * fg.a + bg.g * (1 - fg.a), b: fg.b * fg.a + bg.b * (1 - fg.a), a: 1 });
  const WHITE = { r: 255, g: 255, b: 255, a: 1 };
  // Split a computed list ("a(b, c), d") on top-level commas, or one value on top-level whitespace.
  function splitTop(s, ws) {
    const parts = []; let depth = 0, cur = "";
    for (const ch of s || "") {
      if (ch === "(") depth++; else if (ch === ")") depth--;
      if (!depth && (ws ? /\s/.test(ch) : ch === ",")) { if (cur.trim()) parts.push(cur.trim()); cur = ""; } else cur += ch;
    }
    if (cur.trim()) parts.push(cur.trim());
    return parts;
  }
  // Computed box-shadow layers: { c, x, y, blur, spread, inset, raw }. The colour is the one token that is neither a
  // length nor "inset" (Chrome writes it first: "oklch(0.45 0 0) 0px 0px 0px 1px inset"); c is null when unknown.
  function shadows(str) {
    if (!str || str === "none") return [];
    return splitTop(str).map((s) => {
      const t = splitTop(s, true), len = (v) => /^-?[\d.]+(px)?$/.test(v);
      const tok = t.find((v) => !len(v) && v !== "inset");
      const [x, y, blur, spread] = t.filter(len).map(parseFloat).concat([0, 0, 0, 0]);
      return { c: tok ? rgba(tok) : null, x, y, blur, spread, inset: t.includes("inset"), raw: s };
    });
  }
  // Background-image layers of one element: { line: [colours] } for thin edge lines (underlines) and
  // small icons, { stops: [colours] } for a gradient behind text, { opaque: true } for an image or anything unknown.
  function imageLayers(cs) {
    if (!cs.backgroundImage || cs.backgroundImage === "none") return [];
    const imgs = splitTop(cs.backgroundImage), sizes = splitTop(cs.backgroundSize), reps = splitTop(cs.backgroundRepeat);
    return imgs.map((img, i) => {
      if (img === "none") return null;
      const size = sizes[i % sizes.length] || "auto", rep = reps[i % reps.length] || "repeat";
      const px = size.split(/\s+/).map((v) => (/px$/.test(v) ? parseFloat(v) : null));
      const noRepeat = /no-repeat/.test(rep);
      const thin = noRepeat && px.some((v) => v !== null && v <= 4);
      const icon = noRepeat && px.length === 2 && px.every((v) => v !== null && v <= 48);
      const colours = /gradient\(/.test(img) ? [...img.matchAll(/(?:rgba?|oklch|oklab|lab|lch|hsla?|hwb|color)\([^()]*\)/g)].map((m) => rgba(m[0])) : null;
      if (thin) return { line: (colours || []).filter(Boolean) };
      if (icon) return { line: [] };
      // A stop this check cannot read makes the whole layer unknown (never a guess).
      if (colours && colours.length && colours.every(Boolean) && !/url\(/.test(img)) return { stops: colours };
      return { opaque: true };
    }).filter(Boolean);
  }
  // A filter that changes nothing (animation libraries such as tw-animate-css leave "blur(0px)" behind) is no filter.
  function identityFilter(f) {
    if (!f || f === "none") return true;
    return f.trim().split(/\)\s*/).filter(Boolean).every((fn) => /^(blur\(0(px)?|grayscale\(0%?|sepia\(0%?|invert\(0%?|hue-rotate\(0(deg)?|brightness\((1|100%)|contrast\((1|100%)|saturate\((1|100%)|opacity\((1|100%))$/.test(fn.trim()));
  }
  // A filter or blend mode on an element or any ancestor changes the painted colours of everything inside it,
  // also above an opaque background. Cached per element for one run.
  const fxCache = new Map();
  function effectFree(n) {
    if (!n) return true;
    if (n.nodeType !== 1) return effectFree(flatParent(n));
    if (fxCache.has(n)) return fxCache.get(n);
    const cs = getComputedStyle(n);
    const v = identityFilter(cs.filter) && (!cs.mixBlendMode || cs.mixBlendMode === "normal") && effectFree(flatParent(n));
    fxCache.set(n, v);
    return v;
  }
  // Possible painted backgrounds behind an element's content: an array of opaque colours (several for a gradient),
  // or null when an image, video, filter or blend mode makes it unknowable from styles.
  function backdrop(el) {
    const layers = [];
    for (let n = el; n; n = flatParent(n)) {
      if (n.nodeType !== 1) continue;
      const cs = getComputedStyle(n);
      if (!identityFilter(cs.filter) || (cs.mixBlendMode && cs.mixBlendMode !== "normal") || !identityFilter(cs.backdropFilter)) return null;
      let solid = false;
      for (const l of imageLayers(cs)) {
        if (l.opaque) return null;
        if (l.stops) { layers.push({ stops: l.stops }); if (l.stops.every((c) => c.a >= 1)) solid = true; }
      }
      const c = solid ? null : rgba(cs.backgroundColor);
      if (c && c.a > 0) { layers.push({ stops: [c] }); if (c.a >= 1) solid = true; }
      // Above the first opaque background only filters and blend modes still matter (backdrop-filter does not).
      if (solid) { if (!effectFree(flatParent(n))) return null; break; }
    }
    let cands = [WHITE];
    for (let i = layers.length - 1; i >= 0; i--) {
      const next = [];
      for (const s of layers[i].stops) for (const c of cands) next.push(blend(s, c));
      cands = next.slice(0, 24);
    }
    return cands;
  }
  // The one opaque colour behind an element's content, or null when unknown or a gradient.
  function surface(el) { if (!el) return WHITE; const b = backdrop(el); return b && b.length === 1 ? b[0] : null; }

  // ---- Hidden from assistive technology, and the active modal layer ----
  // Removed from the accessibility tree by markup: aria-hidden, inert, hidden, a closed dialog.
  function axHidden(el) {
    for (let n = el; n; n = flatParent(n)) {
      if (n.nodeType !== 1) continue;
      if (n.getAttribute("aria-hidden") === "true" || n.hasAttribute("inert") || n.hasAttribute("hidden")) return true;
      if (n.tagName === "DIALOG" && !n.open) return true;
    }
    return false;
  }
  const OPERABLE = "a[href], button, input:not([type=hidden]), select, textarea, summary, [tabindex], [contenteditable]:not([contenteditable=false]), [role=button], [role=link], [role=checkbox], [role=radio], [role=switch], [role=tab], [role=menuitem], [role=combobox], [role=textbox]";
  const shown = (e) => { const r = e.getBoundingClientRect(); return r.width > 0 && r.height > 0 && (!e.checkVisibility || e.checkVisibility({ checkOpacity: true, checkVisibilityCSS: true })); };
  const LIVE = "[aria-live], [role=status], [role=alert], [role=log]";
  // The rendered controls in a part of the page, except those of a live region (a toast and its close button stay
  // reachable beside a modal dialog).
  const controlsIn = (s) => [s, ...s.querySelectorAll(OPERABLE)].filter((e) => e.matches(OPERABLE) && shown(e) && !closestFlat(e, LIVE));
  // A dialog acts as modal when everything else a user could operate is hidden around it: every earlier sibling of the
  // dialog and of its ancestors that still holds an operable control is aria-hidden or inert (Radix's hideOthers and
  // inert-others mark what exists when the dialog opens; a later sibling is a layer opened from it, such as a popover).
  // The marker may sit deeper than the sibling: hideOthers keeps the ancestors of a live region (a toaster inside
  // #root) and hides their other children instead, so a sibling counts as hidden when no control in it is operable.
  // Live regions stay announced and are ignored; an unrelated inert or aria-hidden part (a collapsed off-canvas nav)
  // does not make a nonmodal popover modal while the page beside it stays operable.
  function hiddenAround(d) {
    let marked = 0;
    for (let n = d; n && n !== document.body && n !== document.documentElement; n = flatParent(n)) {
      const p = n.parentNode;
      if (!p || !p.children) continue;
      for (const s of p.children) {
        if (s === n || containsFlat(s, d)) continue;
        if (s.hasAttribute("inert") || s.hasAttribute("data-aria-hidden") || s.getAttribute("aria-hidden") === "true") { marked++; continue; }
        if (n.compareDocumentPosition(s) & Node.DOCUMENT_POSITION_FOLLOWING) continue;
        if (s.matches(LIVE)) continue;
        const controls = controlsIn(s);
        if (controls.some((e) => !axHidden(e))) return false; // still operable beside the dialog
        if (controls.length) marked++;                         // all of its controls are hidden deeper inside
      }
    }
    return marked > 0;
  }
  // The active (topmost) modal: a native modal <dialog> (when they nest, the one a hit test at its own centre reaches;
  // a later modal's backdrop covers the earlier one), else the last ARIA dialog in document order that is modal and
  // not itself hidden (an AlertDialog opened over a Dialog hides the Dialog). Returns { el, native } or null.
  function activeModal(all) {
    const natives = all.filter((el) => el.tagName === "DIALOG" && el.open && el.matches(":modal"));
    if (natives.length) {
      const top = natives.filter((d) => { const r = d.getBoundingClientRect(); const h = r.width && r.height ? deepHit(r.left + r.width / 2, r.top + r.height / 2) : null; return h && containsFlat(d, h); });
      return { el: (top.length ? top : natives)[(top.length ? top : natives).length - 1], native: true };
    }
    const aria = all.filter((el) => el.matches("[role=dialog], [role=alertdialog]") && shown(el) && !axHidden(el) && (el.getAttribute("aria-modal") === "true" || hiddenAround(el)));
    return aria.length ? { el: aria[aria.length - 1], native: false } : null;
  }
  // The body-level part of the page an element sits in (a portal, the app root), through shadow hosts.
  function layerOf(el) { let n = el; for (let p = flatParent(n); p && p !== document.body && p !== document.documentElement; p = flatParent(p)) n = p; return n; }
  // Outside the active modal: not operable while it is open. A native modal makes everything else inert except
  // a popover in the top layer; an ARIA modal everything except a later layer (a popover or menu portaled after it,
  // such as a message popover opened inside a dialog). Content hidden with aria-hidden or inert is excluded anyway.
  function outsideOf(m) {
    if (!m) return () => false;
    const ml = layerOf(m.el);
    return (el) => {
      if (containsFlat(m.el, el)) return false;
      if (m.native) return !closestFlat(el, ":popover-open");
      const l = layerOf(el);
      return !(l !== ml && (ml.compareDocumentPosition(l) & Node.DOCUMENT_POSITION_FOLLOWING));
    };
  }

  // ---- The box of a field ----
  // A field is often drawn by a wrapper that holds the input and its addons (an icon, a unit, a clear button) inside
  // one border: shadcn's InputGroup, Ant Design's affix wrapper, a plain "input with an icon" box. That wrapper's edge
  // is the field's boundary, and its focus ring is the field's focus indicator. fieldWrapper(p, f) says whether the
  // ancestor p is such a box of the field f: it is declared as one ([data-slot=input-group]); or it sits on the field's
  // row (top and bottom within 8px of the field's), is no label, gives the field at least half of its width, holds no
  // other field, and has no text of its own beyond a short prefix or suffix (text in buttons does not count).
  const FIELDS = "input:not([type=hidden]):not([type=checkbox]):not([type=radio]):not([type=button]):not([type=submit]):not([type=reset]):not([type=image]):not([type=range]):not([type=color]):not([type=file]), select, textarea, [contenteditable=''], [contenteditable=true], [role=textbox], [role=combobox], [role=searchbox]";
  function affixText(p, f) {
    let t = "";
    const walk = (n) => {
      for (const c of n.childNodes) {
        if (c.nodeType === 3) t += c.nodeValue;
        else if (c.nodeType === 1 && c !== f && !c.matches("button, [role=button], a[href], script, style") && shown(c)) walk(c);
      }
    };
    walk(p);
    return t.replace(/\s+/g, " ").trim();
  }
  function fieldWrapper(p, f) {
    if (!p || p.nodeType !== 1 || !containsFlat(p, f) || p === f) return false;
    if (p.matches("[data-slot=input-group]")) return true;
    if (p.tagName === "LABEL") return false;
    const fr = f.getBoundingClientRect(), pr = p.getBoundingClientRect();
    if (pr.top < fr.top - 8 || pr.bottom > fr.bottom + 8) return false;
    if (fr.width < pr.width / 2) return false;
    if ([...p.querySelectorAll(FIELDS)].some((e) => e !== f && shown(e))) return false;
    return affixText(p, f).length <= 12;
  }

  // ---- Declared button types ----
  // Order: an explicit data-button (or UI5 design) on the element or its custom-element host; then a shadcn/ui Button's
  // data-variant with data-size, on an element whose data-slot is "button" or a Radix trigger composed onto a Button
  // ("tooltip-trigger", "dropdown-menu-trigger"; Button asChild keeps data-slot="button" on the link it renders);
  // then the kit's fk-btn--* and UI5's sapMBtn* classes only (a utility class such as border-transparent or
  // cursor-default never declares a type). null = not declared (the caller falls back to the rendered colour).
  const TYPES = { emphasized: "E", ghost: "G", transparent: "T", accept: "A", positive: "A", reject: "R", negative: "R", attention: "W", default: "S", standard: "S" };
  const SHADCN = { default: "E", outline: "S", secondary: "S", ghost: "T", link: "T", destructive: "R" };
  function buttonKind(b) {
    const host = b.getRootNode && b.getRootNode().host;
    const attr = (b.getAttribute("data-button") || b.getAttribute("design") || (host && (host.getAttribute("data-button") || host.getAttribute("design"))) || "").trim().toLowerCase();
    if (TYPES[attr]) return TYPES[attr];
    const slot = b.getAttribute("data-slot") || "", v = b.getAttribute("data-variant");
    if (v && SHADCN[v] && b.hasAttribute("data-size") && (slot === "button" || /-trigger$/.test(slot))) return SHADCN[v];
    const inner = b.querySelector && b.querySelector("[class*='sapMBtn']");
    const cls = [b, host, inner].filter(Boolean).map((n) => (typeof n.className === "string" ? n.className : "")).join(" ");
    const m = cls.match(/(?:^|\s)(?:fk-btn--|sapMBtn)(emphasized|ghost|transparent|accept|reject|positive|negative|attention|default|standard)(?=$|\s)/i);
    if (m) return TYPES[m[1].toLowerCase()];
    if (/(^|\s)fk-btn(\s|$)/.test(cls)) return "S";
    return null;
  }
  // Elements that are buttons for the type rules: also links styled as buttons (the kit's a.fk-btn, a shadcn
  // Button asChild around a router link, a link declared with data-button).
  const BUTTONS = "button, [role=button], a.fk-btn, a[data-slot=button], a[data-button], input[type=submit], input[type=button]";

  // Styles can change between calls of one instance (the tab walk): forget what was cached about elements.
  const reset = () => fxCache.clear();

  return { flatParent, closestFlat, containsFlat, deepHit, deepActive, rgba, lum, ratio, blend, splitTop, shadows, imageLayers,
    identityFilter, backdrop, surface, axHidden, activeModal, outsideOf, fieldWrapper, FIELDS, buttonKind, BUTTONS, reset };
})
