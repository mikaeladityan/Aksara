// sap-fiori skill / probe: runs inside the page and measures Fiori and WCAG rules.
// Evaluated by inspect.mjs as an expression: (PROBE)(options, (SHARED)()). Returns { findings, metrics }.
// Each finding: { rule, level: "FAIL"|"WARN", msg, source, el }.
// Open shadow roots are traversed. When inspect.mjs has put Chrome's accessibility tree into
// window.__fkAX (Map element → { role, name }), names come from there, closed shadow roots included.
(function probe(opts, lib) {
  "use strict";
  opts = opts || {};
  if (!lib) throw new Error("probe.js needs the shared helpers (scripts/lib/shared.js) as its second argument");
  // Emulated device width: a mobile layout viewport can widen to the content, which would hide reflow failures.
  const W = opts.width || window.innerWidth;
  const touch = !!opts.touch;
  const out = [];
  const add = (rule, level, msg, source, el) => out.push({ rule, level, msg, source, el: el ? hint(el) : "" });
  const AX = window.__fkAX instanceof Map ? window.__fkAX : null;

  // ---- Tree helpers (flat tree: slots, shadow hosts) and colour: shared with focus.js and overlay.js ----
  const { flatParent, closestFlat, containsFlat, deepHit, rgba, lum, ratio, blend, imageLayers, backdrop, axHidden } = lib;
  function deepAll(root) {
    const acc = [];
    const walk = (r) => { for (const el of r.querySelectorAll("*")) { acc.push(el); if (el.shadowRoot) walk(el.shadowRoot); } };
    walk(root);
    return acc;
  }
  // Entered data never goes into a report: a field's value, a textarea's text and editable content are
  // skipped, in the element's own label and inside any element that contains a field.
  const ENTRY = "input,textarea,select,[contenteditable]:not([contenteditable=false])";
  const isEntry = (n) => n.nodeType === 1 && ((n.matches ? n.matches(ENTRY) : false) || n.isContentEditable === true);
  function uiText(el) {
    let s = "";
    const walk = (n) => {
      if (s.length > 80) return;
      if (n.nodeType === 3) { s += n.nodeValue + " "; return; }
      if (n.nodeType !== 1 || isEntry(n) || /^(SCRIPT|STYLE)$/.test(n.tagName)) return;
      for (const c of n.childNodes) walk(c);
    };
    walk(el);
    return s;
  }
  // A short label for an element in a finding: tag, id, classes and its own name, never what a user typed.
  function label(el) {
    const own = el.getAttribute("aria-label") || (el.labels && el.labels[0] && uiText(el.labels[0]));
    if (isEntry(el)) {
      const button = el.tagName === "INPUT" && /^(button|submit|reset)$/.test(el.type) ? el.value : "";
      return (el.isContentEditable ? "" : own) || el.getAttribute("placeholder") || button || el.getAttribute("name") || "";
    }
    return own || uiText(el) || el.getAttribute("placeholder") || "";
  }
  function hint(el) {
    if (!el || !el.tagName) return "";
    let s = el.tagName.toLowerCase();
    if (el.id) s += "#" + el.id;
    const cls = typeof el.className === "string" ? el.className.trim().split(/\s+/).filter(Boolean).slice(0, 2) : [];
    if (cls.length) s += "." + cls.join(".");
    const host = el.getRootNode && el.getRootNode().host;
    if (host) s = hint(host).split(" ")[0] + " › " + s;
    const t = label(el).replace(/\s+/g, " ").trim().slice(0, 40);
    return t ? `${s} "${t}"` : s;
  }
  // Rendered at all (display, visibility, content-visibility); sr-only text is rendered.
  function rendered(el) {
    if (!el.getClientRects().length) return false;
    return !el.checkVisibility || el.checkVisibility({ checkVisibilityCSS: true, contentVisibilityAuto: true });
  }
  function visible(el) {
    if (!rendered(el)) return false;
    if (el.checkVisibility && !el.checkVisibility({ checkOpacity: true })) return false;
    const r = el.getBoundingClientRect();
    return r.width > 0 && r.height > 0;
  }
  // Visually hidden but rendered (the sr-only pattern). A display:none element is not sr-only.
  function srOnly(el) {
    if (!rendered(el)) return false;
    const r = el.getBoundingClientRect();
    if (r.width <= 1 && r.height <= 1) return true;
    const cs = getComputedStyle(el);
    return /rect\(\s*0(px)?[\s,]+0(px)?[\s,]+0(px)?[\s,]+0(px)?\s*\)/.test(cs.clip) || cs.clipPath === "inset(50%)";
  }

  // ---- Colour (rgba, ratio, blend and backdrop come from shared.js) ----
  // Contrast of a text colour over the possible backgrounds: { min, max } (min is 1 when the text
  // colour lies inside a gradient's range), or null when unknown.
  function contrastOver(fg, el, alpha) {
    const bgs = backdrop(el);
    if (!bgs) return null;
    const f = { ...fg, a: fg.a * alpha };
    const rs = bgs.map((bg) => ratio(blend(f, bg), bg));
    let min = Math.min(...rs);
    if (bgs.length > 1) {
      const ls = bgs.map(lum), fl = lum(blend(f, bgs[0]));
      if (fl > Math.min(...ls) && fl < Math.max(...ls)) min = 1;
    }
    return { min, max: Math.max(...rs), bg: bgs[0], gradient: bgs.length > 1 };
  }
  function opacityOf(el) { let o = 1; for (let n = el; n; n = flatParent(n)) if (n.nodeType === 1) o *= parseFloat(getComputedStyle(n).opacity || 1); return o; }
  function hsl(c) {
    const r = c.r / 255, g = c.g / 255, b = c.b / 255;
    const max = Math.max(r, g, b), min = Math.min(r, g, b), l = (max + min) / 2;
    if (max === min) return { h: 0, s: 0, l };
    const d = max - min, s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
    let h = max === r ? (g - b) / d + (g < b ? 6 : 0) : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
    return { h: h * 60, s, l };
  }

  // ---- Accessible names ----
  const SVGNS = "http://www.w3.org/2000/svg";
  // Text of a subtree as the name algorithm reads it: hidden parts skipped, img alt and aria-label used.
  function nameText(node, depth) {
    if (depth > 30) return "";
    let s = "";
    const kids = node.shadowRoot ? node.shadowRoot.childNodes : node.childNodes;
    for (const c of kids) {
      if (c.nodeType === 3) { s += c.textContent; continue; }
      if (c.nodeType !== 1) continue;
      if (c.getAttribute("aria-hidden") === "true" || c.hasAttribute("hidden")) continue;
      if (c.tagName === "SLOT") { const a = c.assignedNodes({ flatten: true }); s += " " + (a.length ? a.map((n) => (n.nodeType === 3 ? n.textContent : n.nodeType === 1 && n.getAttribute("aria-hidden") !== "true" ? nameText(n, depth + 1) : "")).join(" ") : nameText(c, depth + 1)) + " "; continue; }
      if (c.tagName === "STYLE" || c.tagName === "SCRIPT" || c.tagName === "TEMPLATE") continue;
      if (!c.getClientRects().length && getComputedStyle(c).display === "none") continue;
      const al = c.getAttribute("aria-label");
      if (al && al.trim()) { s += " " + al + " "; continue; }
      if (c.tagName === "IMG" || c.tagName === "AREA" || (c.tagName === "INPUT" && c.type === "image")) { s += " " + (c.getAttribute("alt") || "") + " "; continue; }
      if (c.namespaceURI === SVGNS) { const t = c.tagName.toLowerCase() === "svg" ? c.querySelector("title") : null; if (t) s += " " + t.textContent + " "; continue; }
      s += " " + nameText(c, depth + 1) + " ";
    }
    return s;
  }
  const clean = (s) => (s || "").replace(/\s+/g, " ").trim();
  function byIds(el, ids) {
    const root = el.getRootNode();
    return ids.split(/\s+/).map((id) => (root.getElementById ? root.getElementById(id) : document.getElementById(id))).filter(Boolean)
      .map((n) => clean(n.getAttribute("aria-label")) || clean(nameText(n, 0))).join(" ").trim();
  }
  // Our own approximation of the name algorithm, used when the accessibility tree is unavailable.
  function ownName(el, withPlaceholder) {
    const by = el.getAttribute("aria-labelledby");
    if (by) { const t = byIds(el, by); if (t) return t; }
    const al = clean(el.getAttribute("aria-label")); if (al) return al;
    if (el.labels && el.labels.length) { const t = clean([...el.labels].map((l) => nameText(l, 0)).join(" ")); if (t) return t; }
    const tag = el.tagName;
    if (tag === "INPUT" && el.type === "image") { const t = clean(el.getAttribute("alt")) || clean(el.value); if (t) return t; }
    if (tag === "INPUT" && /^(submit|button|reset)$/.test(el.type)) { if (clean(el.value)) return clean(el.value); if (el.type !== "button") return el.type === "submit" ? "Submit" : "Reset"; }
    if (tag === "IMG") return clean(el.getAttribute("alt"));
    if (tag === "BUTTON" || tag === "A" || tag === "SUMMARY" || /^(button|link|tab|menuitem|menuitemcheckbox|menuitemradio|switch|checkbox|radio|option|treeitem|heading)$/.test(el.getAttribute("role") || "")) {
      const t = clean(nameText(el, 0)); if (t) return t;
    }
    const title = clean(el.getAttribute("title")); if (title) return title;
    if (withPlaceholder) return clean(el.getAttribute("placeholder"));
    return "";
  }
  const accName = (el) => (AX && AX.has(el) ? AX.get(el).name : ownName(el, true));
  // The name as written into a report: the element's own UI text, never text from an editable source.
  const reportName = (el) => {
    const by = el.getAttribute && el.getAttribute("aria-labelledby");
    const fromEditable = by && by.split(/\s+/).some((id) => { const n = (el.getRootNode().getElementById ? el.getRootNode().getElementById(id) : document.getElementById(id)); return n && (isEntry(n) || n.querySelector(ENTRY) || n.isContentEditable); });
    return clean(fromEditable || isEntry(el) ? label(el) : label(el) || accName(el)).slice(0, 40) || el.tagName.toLowerCase();
  };
  // Visible text of a control (not its sr-only text, icons or aria-label).
  function visibleText(el) {
    let s = "";
    const walk = (n) => {
      for (const c of (n.shadowRoot ? n.shadowRoot.childNodes : n.childNodes)) {
        if (c.nodeType === 3) s += c.textContent;
        else if (c.nodeType === 1) {
          if (c.tagName === "SLOT") { c.assignedNodes({ flatten: true }).forEach((a) => { if (a.nodeType === 3) s += a.textContent; else if (a.nodeType === 1 && !srOnly(a)) walk(a); }); continue; }
          if (c.namespaceURI === SVGNS || c.getAttribute("aria-hidden") === "true" || srOnly(c) || !c.getClientRects().length) continue;
          walk(c);
        }
      }
    };
    walk(el);
    if (el.tagName === "INPUT" && /^(submit|button|reset)$/.test(el.type)) s += el.value || el.type;
    return s.trim();
  }

  // ---- Inventory (document, open shadow roots, and closed ones known from the accessibility tree) ----
  const all = deepAll(document.body);
  if (AX) { const seen = new Set(all); for (const el of AX.keys()) if (el.isConnected && !seen.has(el) && el !== document.body) all.push(el); }
  const vis = all.filter(visible);
  const sel = (el, s) => el.matches(s);
  // With a modal dialog open, everything outside its layer is inert (a state capture made with --setup): a native
  // modal <dialog>, or an ARIA modal (Radix, shadcn, Base UI: role=dialog|alertdialog with aria-modal=true, or with
  // the rest of the page marked aria-hidden/inert around it). The topmost one counts (an AlertDialog over a Dialog),
  // and a popover portaled after it (a message popover opened inside a dialog) belongs to its layer.
  const active = lib.activeModal(all);
  const modal = active && active.el;
  const outsideModal = lib.outsideOf(active);

  // ---- Document basics ----
  if (!document.documentElement.getAttribute("lang")) add("lang", "FAIL", "<html> has no lang attribute", "WCAG 3.1.1");
  if (!document.title.trim()) add("page-title", "FAIL", "The document has no <title>", "WCAG 2.4.2");
  const vp = document.querySelector('meta[name="viewport"]');
  const vpc = vp ? vp.getAttribute("content") || "" : "";
  if (!vp) add("viewport", "WARN", "No viewport meta tag; phones will render the desktop layout", "Apple HIG Layout");
  else {
    const ms = vpc.match(/maximum-scale\s*=\s*([\d.]+)/);
    if (/user-scalable\s*=\s*(no|0)/.test(vpc) || (ms && parseFloat(ms[1]) < 2)) add("viewport-zoom", "FAIL", `Zoom is blocked (${vpc})`, "WCAG 1.4.4");
  }
  if (!document.querySelector("main, [role=main]")) add("landmark-main", "WARN", "No main landmark (<main>)", "WCAG 1.3.1");

  // Custom elements that render from a closed shadow root: only their names were checked.
  const closed = vis.filter((el) => el.tagName.includes("-") && !el.shadowRoot && customElements.get(el.tagName.toLowerCase()) && !el.children.length && !el.textContent.trim());
  if (closed.length) add("shadow-closed", "WARN", `${closed.length} custom elements render content this check cannot read (closed shadow root); their names come from the accessibility tree, but contrast, sizes and focus styles inside them are unverified`, "Inspector limit (review manually)", closed[0]);

  // ---- Reflow (no horizontal page scroll) ----
  const sw = document.documentElement.scrollWidth;
  if (sw > W + 1) {
    const offenders = vis.filter((el) => {
      const r = el.getBoundingClientRect();
      if (r.right <= W + 1) return false;
      for (let p = flatParent(el); p && p !== document.body; p = flatParent(p)) {
        const ox = getComputedStyle(p).overflowX;
        if (ox === "auto" || ox === "scroll" || ox === "hidden" || ox === "clip") return false;
      }
      return true;
    }).filter((el, i, arr) => !arr.some((o) => o !== el && containsFlat(o, el))).slice(0, 3);
    add("reflow", W <= 400 ? "FAIL" : "WARN", `Page scrolls horizontally at ${W}px (content ${sw}px wide). Widest: ${offenders.map(hint).join("; ")}`, "WCAG 1.4.10");
  }

  // ---- Headings (rendered or sr-only; not in hidden routes, closed dialogs, inert or aria-hidden parts) ----
  const heads = all.filter((h) => sel(h, "h1,h2,h3,h4,h5,h6,[role=heading]") && (visible(h) || srOnly(h)) && !axHidden(h));
  const lvl = (h) => (h.getAttribute("role") === "heading" ? parseInt(h.getAttribute("aria-level") || "2", 10) : parseInt(h.tagName[1], 10));
  const h1s = heads.filter((h) => lvl(h) === 1);
  // An open modal hides the page from assistive tech (aria-hidden or inert on its siblings) while it is open; the
  // page's own h1 still counts, as long as only the modal hides it: every aria-hidden or inert part above the h1 is
  // one the modal's script marked (Radix's data-aria-hidden) or a sibling of the modal's layer. An h1 that is
  // aria-hidden itself, or inside some other hidden part, is hidden for good and does not count.
  const byModal = (n) => n.hasAttribute("data-aria-hidden") || (!!n.parentNode && containsFlat(n.parentNode, modal) && !containsFlat(n, modal));
  const onlyBehindModal = (h) => { for (let n = h; n; n = flatParent(n)) { if (n.nodeType !== 1) continue;
    if (n.hasAttribute("hidden") || (n.tagName === "DIALOG" && !n.open)) return false;
    if ((n.getAttribute("aria-hidden") === "true" || n.hasAttribute("inert")) && !byModal(n)) return false; } return true; };
  const pageH1s = modal ? all.filter((h) => sel(h, "h1,[role=heading]") && lvl(h) === 1 && (visible(h) || srOnly(h)) && (!axHidden(h) || onlyBehindModal(h))) : h1s;
  if (pageH1s.length !== 1) add("h1-count", "FAIL", `${pageH1s.length} h1 headings; a page has exactly one (its title)`, "Fiori Title Hierarchy; WCAG 1.3.1", pageH1s[1] || pageH1s[0]);
  let prev = 0;
  for (const h of heads) {
    const l = lvl(h);
    if (prev && l > prev + 1) { add("heading-skip", "FAIL", `Heading level jumps from h${prev} to h${l}`, "Fiori Title Hierarchy", h); }
    prev = l;
  }

  // ---- Names ----
  const FIELD = "input:not([type=hidden]):not([type=submit]):not([type=button]):not([type=reset]):not([type=image]), select, textarea, [role=combobox], [role=textbox], [role=searchbox]";
  const fields = vis.filter((el) => sel(el, FIELD) && !axHidden(el));
  for (const f of fields) {
    const name = accName(f), own = ownName(f, false), ph = clean(f.getAttribute("placeholder"));
    if (!name) add("input-name", "FAIL", ph ? "Field has only a placeholder, no label" : "Field has no label or accessible name", "WCAG 1.3.1, 3.3.2, 4.1.2", f);
    else if (ph && !own && name === ph) add("input-name", "FAIL", "Field has only a placeholder, no label", "WCAG 1.3.1, 3.3.2, 4.1.2", f);
  }
  const controls = vis.filter((el) => sel(el, "button, a[href], [role=button], [role=link], [role=tab], [role=menuitem], input[type=submit], input[type=button], input[type=reset], input[type=image]") && !axHidden(el));
  for (const c of controls) {
    const name = accName(c);
    const iconOnly = !visibleText(c);
    if (!name) add("button-name", "FAIL", "Control has no accessible name", "WCAG 4.1.2", c);
    // Checkbox, radio and switch buttons (Radix, shadcn) are not icon buttons; a shadcn Tooltip trigger has its tooltip.
    else if (iconOnly && !c.getAttribute("title") && c.tagName !== "A" && !sel(c, "[role=checkbox], [role=radio], [role=switch], [data-slot=tooltip-trigger]")) add("icon-tooltip", "WARN", "Icon-only button without a tooltip (title or a Tooltip component)", "Fiori Button / Tooltip", c);
  }
  for (const img of vis.filter((el) => el.tagName === "IMG")) if (!img.hasAttribute("alt") && !img.getAttribute("aria-label") && !img.getAttribute("aria-labelledby") && img.getAttribute("role") !== "presentation" && img.getAttribute("role") !== "none") add("img-alt", "FAIL", "Image without alt attribute", "WCAG 1.1.1", img);
  for (const ib of vis.filter((el) => el.tagName === "INPUT" && el.type === "image")) if (!clean(ib.getAttribute("alt")) && !clean(ib.getAttribute("aria-label")) && !ib.getAttribute("aria-labelledby")) add("img-alt", "FAIL", "Image button (input type=image) without alt text", "WCAG 1.1.1, 4.1.2", ib);

  // ---- Button types: declared (data-button, UI5 design, a shadcn Button's data-variant, fk-btn--* and sapMBtn*
  // classes; shared.js buttonKind, the same classifier as the --mockup overlay) before rendered colour ----
  // shadcn/ui Button: default = Emphasized, outline/secondary = Standard, ghost/link = Transparent, destructive = Reject.
  const declaredKind = lib.buttonKind;
  function looksEmphasized(b) {
    const cs = getComputedStyle(b), bg = rgba(cs.backgroundColor), fg = rgba(cs.color);
    if (!bg || bg.a < 0.5 || !fg) return false;
    const h = hsl(bg);
    return h.s > 0.5 && h.l > 0.25 && h.l < 0.62 && h.h >= 195 && h.h <= 235 && lum(fg) > 0.6;
  }
  const buttons = vis.filter((el) => sel(el, lib.BUTTONS) && !closestFlat(el, "dialog:not([open])") && !axHidden(el));
  const emphRaw = buttons.filter((b) => {
    if (closestFlat(b, "dialog, [role=dialog], [role=alertdialog]")) return false; // dialogs have their own primary action
    const k = declaredKind(b);
    return k ? k === "E" : looksEmphasized(b);
  });
  // One logical action: a custom-element host and the native button inside its shadow root count once.
  const emph = emphRaw.filter((b) => { const host = b.getRootNode && b.getRootNode().host; return !(host && emphRaw.includes(host)); });
  if (emph.length > 1) add("emphasized-count", "FAIL", `${emph.length} emphasized buttons: ${emph.map((b) => reportName(b)).join(", ")}. One primary action per page`, "Fiori Button, Action Placement", emph[1]);

  // ---- Target size (WCAG 2.5.8 with its spacing and inline exceptions; 44px touch is a design target) ----
  const interactive = vis.filter((el) => sel(el, "a[href], button, input:not([type=hidden]), select, textarea, [role=button], [role=checkbox], [role=radio], [role=switch], [role=tab], [role=link], [role=menuitem], [tabindex]:not([tabindex='-1'])") && !srOnly(el) && !axHidden(el) && !outsideModal(el) && opacityOf(el) > 0.05);
  // An invisible hit area drawn by an absolutely positioned ::before/::after (a common way to give a small checkbox a
  // 44px touch target) counts where it is drawn: its offsets, size and transforms relative to its containing block
  // (CSS over-constraint rules: in rtl the right offset wins). When that geometry cannot be read (a 3-D transform, a
  // calc() translate), it is assumed centred on the control; the hit test below then decides what is reachable.
  const establishesCB = (n) => { const cs = getComputedStyle(n);
    return cs.position !== "static" || cs.transform !== "none" || cs.translate !== "none" || cs.scale !== "none" || cs.rotate !== "none" ||
      cs.filter !== "none" || cs.perspective !== "none" || /paint|layout|strict|content/.test(cs.contain) || /transform|perspective|filter/.test(cs.willChange); };
  function containingBox(el) {
    for (let n = el; n && n.nodeType === 1 && n !== document.documentElement; n = flatParent(n)) {
      if (!establishesCB(n)) continue;
      if (!n.clientWidth && !n.clientHeight) return null; // an inline containing block: fragments, not one box
      const r = n.getBoundingClientRect();
      return { x: r.left + n.clientLeft, y: r.top + n.clientTop, w: n.clientWidth, dir: getComputedStyle(n).direction };
    }
    return { x: -scrollX, y: -scrollY, w: document.documentElement.clientWidth, dir: getComputedStyle(document.documentElement).direction };
  }
  function pseudoRect(el, ps) {
    const n = parseFloat, cb = containingBox(el);
    const content = ps.boxSizing === "border-box" ? [0, 0] : [n(ps.paddingLeft) + n(ps.paddingRight) + n(ps.borderLeftWidth) + n(ps.borderRightWidth), n(ps.paddingTop) + n(ps.paddingBottom) + n(ps.borderTopWidth) + n(ps.borderBottomWidth)];
    const w = n(ps.width) + content[0], h = n(ps.height) + content[1];
    const L = n(ps.left), R = n(ps.right), T = n(ps.top), mL = n(ps.marginLeft) || 0, mR = n(ps.marginRight) || 0, mT = n(ps.marginTop) || 0;
    if (!cb || ![w, h, L, R, T].every(Number.isFinite)) return null;
    const x = cb.dir === "rtl" && Math.abs(L + mL + w + mR + R - cb.w) > 0.5 ? cb.w - R - mR - w : L + mL, y = T + mT;
    // translate, rotate, scale, then transform, around transform-origin.
    const mul = (A, B) => [A[0] * B[0] + A[2] * B[1], A[1] * B[0] + A[3] * B[1], A[0] * B[2] + A[2] * B[3], A[1] * B[2] + A[3] * B[3], A[0] * B[4] + A[2] * B[5] + A[4], A[1] * B[4] + A[3] * B[5] + A[5]];
    const len = (v, of) => (/%$/.test(v) ? (n(v) / 100) * of : /px$|^0$/.test(v) ? n(v) : NaN);
    let M = [1, 0, 0, 1, 0, 0];
    if (ps.translate && ps.translate !== "none") { const t = ps.translate.split(/\s+/); M = mul(M, [1, 0, 0, 1, len(t[0], w), t[1] ? len(t[1], h) : 0]); }
    if (ps.rotate && ps.rotate !== "none") { if (!/^-?[\d.]+deg$/.test(ps.rotate)) return null; const a = (n(ps.rotate) * Math.PI) / 180; M = mul(M, [Math.cos(a), Math.sin(a), -Math.sin(a), Math.cos(a), 0, 0]); }
    if (ps.scale && ps.scale !== "none") { const s = ps.scale.split(/\s+/).map(n); M = mul(M, [s[0], 0, 0, s.length > 1 ? s[1] : s[0], 0, 0]); }
    if (ps.transform && ps.transform !== "none") { const m = ps.transform.match(/^matrix\(([^)]+)\)$/); if (!m) return null; M = mul(M, m[1].split(",").map(Number)); }
    const [ox, oy] = (ps.transformOrigin || "0 0").split(/\s+/).map(n);
    if (![...M, ox, oy].every(Number.isFinite)) return null;
    const pts = [[0, 0], [w, 0], [0, h], [w, h]].map(([px, py]) => [ox + M[0] * (px - ox) + M[2] * (py - oy) + M[4], oy + M[1] * (px - ox) + M[3] * (py - oy) + M[5]]);
    const xs = pts.map((p) => p[0]), ys = pts.map((p) => p[1]);
    return { x0: cb.x + x + Math.min(...xs), x1: cb.x + x + Math.max(...xs), y0: cb.y + y + Math.min(...ys), y1: cb.y + y + Math.max(...ys) };
  }
  // The usable target of a control with pseudo hit areas. The region (control box plus hit areas, clipped per axis by
  // every ancestor that clips overflow) is hit-tested through open shadow roots, after scrolling the control into view
  // when part of the region is outside the viewport; the scroll positions are restored at once, so all boxes stay in the
  // page's own scroll frame. A 5×5 sample that reaches everywhere accepts the whole region; otherwise a grid of up to
  // 32×32 points finds the largest square that reaches the control (covered, clipped, cross-shaped or off-centre areas).
  function hitArea(el, r, region) {
    const saved = [];
    let dx = 0, dy = 0;
    if (region.x0 < 0 || region.y0 < 0 || region.x1 > innerWidth || region.y1 > innerHeight) {
      for (let a = flatParent(el); a && a.nodeType === 1; a = flatParent(a)) saved.push([a, a.scrollLeft, a.scrollTop]);
      saved.push([null, scrollX, scrollY]);
      el.scrollIntoView({ block: "center", inline: "center", behavior: "instant" });
      const r2 = el.getBoundingClientRect();
      dx = r2.left - r.left; dy = r2.top - r.top;
    }
    try {
      const reaches = (x, y) => { x += dx; y += dy; if (x < 0 || y < 0 || x >= innerWidth || y >= innerHeight) return false; const t = deepHit(x, y); return !!t && (t === el || containsFlat(el, t)); };
      const W = region.x1 - region.x0, H = region.y1 - region.y0;
      let full = true;
      for (let i = 0; i < 5 && full; i++) for (let j = 0; j < 5 && full; j++) if (!reaches(region.x0 + 0.5 + ((W - 1) * i) / 4, region.y0 + 0.5 + ((H - 1) * j) / 4)) full = false;
      if (full) return { ...region, w: W, h: H };
      const step = Math.max(1, Math.max(W, H) / 32), nx = Math.max(1, Math.round(W / step)), ny = Math.max(1, Math.round(H / step)), sx = W / nx, sy = H / ny;
      let prev = new Array(nx).fill(0), best = 0, bi = 0, bj = 0;
      for (let j = 0; j < ny; j++) {
        const cur = new Array(nx).fill(0);
        for (let i = 0; i < nx; i++) {
          if (!reaches(region.x0 + (i + 0.5) * sx, region.y0 + (j + 0.5) * sy)) continue;
          cur[i] = i && j ? Math.min(prev[i], cur[i - 1], prev[i - 1]) + 1 : 1;
          if (cur[i] > best) { best = cur[i]; bi = i; bj = j; }
        }
        prev = cur;
      }
      const sq = { x0: region.x0 + (bi + 1 - best) * sx, x1: region.x0 + (bi + 1) * sx, y0: region.y0 + (bj + 1 - best) * sy, y1: region.y0 + (bj + 1) * sy };
      return best ? { x0: Math.min(r.left, sq.x0), x1: Math.max(r.right, sq.x1), y0: Math.min(r.top, sq.y0), y1: Math.max(r.bottom, sq.y1), w: Math.max(r.width, best * sx), h: Math.max(r.height, best * sy) }
        : { x0: r.left, x1: r.right, y0: r.top, y1: r.bottom, w: r.width, h: r.height };
    } finally {
      for (const [a, x, y] of saved.reverse()) {
        if (!a) { if (scrollX !== x || scrollY !== y) window.scrollTo({ left: x, top: y, behavior: "instant" }); }
        else if (a.scrollLeft !== x || a.scrollTop !== y) a.scrollTo({ left: x, top: y, behavior: "instant" });
      }
    }
  }
  const boxes = [];
  for (const el of interactive) {
    const r = el.getBoundingClientRect();
    let x0 = r.left, y0 = r.top, x1 = r.right, y1 = r.bottom, w = r.width, h = r.height;
    const region = { x0, y0, x1, y1 };
    for (const pseudo of ["::before", "::after"]) {
      const ps = getComputedStyle(el, pseudo);
      if (ps.content === "none" || ps.content === "normal" || ps.position !== "absolute" || ps.pointerEvents === "none" || ps.display === "none" || ps.visibility === "hidden") continue;
      const pw = parseFloat(ps.width), ph = parseFloat(ps.height);
      if (!(pw > 0 && ph > 0)) continue;
      const cx = (r.left + r.right) / 2, cy = (r.top + r.bottom) / 2;
      const p = pseudoRect(el, ps) || { x0: cx - pw / 2, x1: cx + pw / 2, y0: cy - ph / 2, y1: cy + ph / 2 };
      // Clipped by the control itself and every ancestor that clips overflow, per axis (overflow-x: clip keeps y visible).
      for (let a = el; a && a.nodeType === 1 && a !== document.documentElement && a !== document.body; a = flatParent(a)) {
        const acs = getComputedStyle(a), clipX = acs.overflowX !== "visible", clipY = acs.overflowY !== "visible";
        if (!clipX && !clipY) continue;
        const ar = a.getBoundingClientRect();
        if (clipX) { p.x0 = Math.max(p.x0, ar.left); p.x1 = Math.min(p.x1, ar.right); }
        if (clipY) { p.y0 = Math.max(p.y0, ar.top); p.y1 = Math.min(p.y1, ar.bottom); }
      }
      if (p.x1 > p.x0 && p.y1 > p.y0) { region.x0 = Math.min(region.x0, p.x0); region.x1 = Math.max(region.x1, p.x1); region.y0 = Math.min(region.y0, p.y0); region.y1 = Math.max(region.y1, p.y1); }
    }
    if (region.x0 < x0 - 0.5 || region.x1 > x1 + 0.5 || region.y0 < y0 - 0.5 || region.y1 > y1 + 0.5) ({ x0, x1, y0, y1, w, h } = hitArea(el, r, region));
    const lab = closestFlat(el, "label") || (el.labels && el.labels[0]);
    if (lab && sel(el, "input[type=checkbox], input[type=radio]")) { const lr = lab.getBoundingClientRect(); x0 = Math.min(x0, lr.left); y0 = Math.min(y0, lr.top); x1 = Math.max(x1, lr.right); y1 = Math.max(y1, lr.bottom); w = Math.max(w, x1 - x0); h = Math.max(h, y1 - y0); }
    if (el.tagName === "A" && closestFlat(el, "p, li, td, dd") && (flatParent(el).textContent.trim().length > el.textContent.trim().length + 3)) continue; // inline link in text
    boxes.push({ el, x0, y0, x1, y1, w, h, cx: (x0 + x1) / 2, cy: (y0 + y1) / 2 });
  }
  const distTo = (b, x, y) => Math.hypot(Math.max(b.x0 - x, 0, x - b.x1), Math.max(b.y0 - y, 0, y - b.y1));
  const undersized = boxes.filter((b) => b.w < 23.5 || b.h < 23.5);
  const small = [], smallTouch = [];
  for (const s of undersized) {
    // Spacing exception: a 24px circle centred on the target touches no other target and no other small target's circle.
    const crowded = boxes.some((o) => o !== s && !containsFlat(o.el, s.el) && !containsFlat(s.el, o.el) &&
      (distTo(o, s.cx, s.cy) < 12 || (undersized.includes(o) && Math.hypot(o.cx - s.cx, o.cy - s.cy) < 24)));
    if (crowded) small.push(s.el);
  }
  if (touch) for (const b of boxes) if (!undersized.includes(b) && (b.w < 43.5 || b.h < 43.5)) smallTouch.push(b.el);
  if (small.length) add("target-size", "FAIL", `${small.length} targets smaller than 24×24px without enough space around them, e.g. ${small.slice(0, 3).map(hint).join("; ")}`, "WCAG 2.5.8", small[0]);
  const spaced = undersized.length - small.length;
  if (touch && (smallTouch.length || spaced)) add("touch-target", "WARN", `${smallTouch.length + spaced} targets smaller than 44px on a touch layout, e.g. ${smallTouch.concat(undersized.filter((u) => !small.includes(u.el)).map((u) => u.el)).slice(0, 3).map(hint).join("; ")}`, "Apple HIG 44pt; Fiori cozy (design target, not a WCAG failure)", smallTouch[0]);

  // ---- Touch input text 16px (skill standard, not a WCAG criterion) ----
  const TEXTISH = "input:not([type=checkbox]):not([type=radio]):not([type=range]):not([type=color]):not([type=file]):not([type=hidden]):not([type=image]):not([type=submit]):not([type=button]):not([type=reset]), select, textarea";
  if (touch) {
    const tiny = fields.filter((f) => sel(f, TEXTISH) && parseFloat(getComputedStyle(f).fontSize) < 15.9);
    if (tiny.length) add("input-font", "FAIL", `${tiny.length} inputs use text below 16px on a touch layout; iOS Safari zooms the page on focus`, "Skill standard (16px touch input text; iOS Safari focus zoom), not a WCAG failure", tiny[0]);
  }

  // ---- Text: contrast, sizes ----
  const textEls = vis.filter((el) => [...el.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim()) && !srOnly(el) && !/^(STYLE|SCRIPT|TEMPLATE|TITLE|OPTION)$/.test(el.tagName));
  const pairs = new Map();
  const unknown = [];
  const sizes = new Map();
  const tinyText = [];
  const disabled = (el) => !!closestFlat(el, ":disabled, [aria-disabled='true'], [disabled]");
  function checkText(el, colour, fs, weight, alpha, what) {
    const fg = rgba(colour); if (!fg) return;
    const c = contrastOver(fg, el, alpha);
    if (!c) { unknown.push(el); return; }
    const large = fs >= 24 || (weight >= 700 && fs >= 18.66);
    const need = large ? 3 : 4.5;
    if (c.min >= need) return;
    if (c.max >= need) { unknown.push(el); return; } // part of a gradient passes, part fails
    const key = what + "|" + colour + "|" + JSON.stringify(c.bg);
    if (!pairs.has(key)) pairs.set(key, { el, r: c.max, need, color: colour, what, gradient: c.gradient });
  }
  for (const el of textEls) {
    const cs = getComputedStyle(el);
    const fs = parseFloat(cs.fontSize);
    sizes.set(Math.round(fs), (sizes.get(Math.round(fs)) || 0) + 1);
    if (fs < 11.5 && !closestFlat(el, "svg")) tinyText.push(el);
    if (disabled(el)) continue;
    checkText(el, cs.color, fs, parseInt(cs.fontWeight, 10), opacityOf(el), "Text");
  }
  // Values and placeholders of editable fields have no text node of their own.
  for (const f of fields.filter((x) => sel(x, TEXTISH) && !disabled(x))) {
    const cs = getComputedStyle(f), fs = parseFloat(cs.fontSize), wt = parseInt(cs.fontWeight, 10);
    const hasValue = f.tagName === "SELECT" ? !!(f.selectedOptions[0] && f.selectedOptions[0].text.trim()) : !!f.value || /^(date|time|datetime-local|month|week)$/.test(f.type);
    if (hasValue) checkText(f, cs.color, fs, wt, opacityOf(f), "Field value");
    else if (f.getAttribute("placeholder")) {
      const ps = getComputedStyle(f, "::placeholder");
      checkText(f, ps.color, parseFloat(ps.fontSize) || fs, parseInt(ps.fontWeight, 10) || wt, opacityOf(f) * parseFloat(ps.opacity || 1), "Placeholder");
    }
  }
  for (const p of [...pairs.values()].slice(0, 8)) add("contrast", "FAIL", `${p.what} contrast ${p.r.toFixed(2)}:1 (needs ${p.need}:1), color ${p.color}${p.gradient ? " over a gradient" : ""}`, "WCAG 1.4.3", p.el);
  if (unknown.length) add("contrast-unknown", "WARN", `${unknown.length} text elements sit on a background image or gradient, or under a filter or blend mode; their contrast was not measured, e.g. ${unknown.slice(0, 3).map(hint).join("; ")}. Check them in the screenshots`, "WCAG 1.4.3 (needs review)", unknown[0]);
  if (tinyText.length) add("small-text", "WARN", `${tinyText.length} text elements below 12px`, "Fiori Typography (small text 12px minimum)", tinyText[0]);
  if (sizes.size > 8) add("font-sizes", "WARN", `${sizes.size} different text sizes (${[...sizes.keys()].sort((a, b) => a - b).join(", ")}px); a calm hierarchy uses few`, "Fiori Typography; visual-hierarchy.md", null);

  // ---- Field boundaries (non-text contrast) ----
  // An editable field needs a border, underline, box-shadow edge or fill with 3:1 against what surrounds it.
  // Shadow layers that draw an edge (a ring or a hard offset line); the colour token is parsed in any syntax
  // (Tailwind 4 rings are oklch/oklab).
  const shadows = (str) => lib.shadows(str).filter((s) => s.c && s.c.a > 0 && s.blur <= 2 && (Math.abs(s.spread) >= 0.5 || Math.abs(s.x) >= 0.5 || Math.abs(s.y) >= 0.5));
  // Edge colours of an element or pseudo-element: { c, over: "inside" | "outside" } (what a translucent edge is painted on).
  function edgeColours(el, pseudo) {
    const cs = getComputedStyle(el, pseudo);
    if (pseudo && (cs.content === "none" || cs.content === "normal")) return [];
    const cols = [];
    for (const side of ["Top", "Right", "Bottom", "Left"]) if (parseFloat(cs[`border${side}Width`]) >= 0.5 && !/none|hidden/.test(cs[`border${side}Style`])) cols.push({ c: rgba(cs[`border${side}Color`]), over: "inside" });
    for (const s of shadows(cs.boxShadow)) cols.push({ c: s.c, over: s.inset ? "inside" : "outside" });
    // An outline is a visible edge too (outline-style auto is the browser's focus-ring style, which is not at rest).
    if (parseFloat(cs.outlineWidth) >= 0.5 && !/none|hidden|auto/.test(cs.outlineStyle)) cols.push({ c: rgba(cs.outlineColor), over: parseFloat(cs.outlineOffset) < 0 ? "inside" : "outside" });
    for (const l of imageLayers(cs)) if (l.line) for (const c of l.line) cols.push({ c, over: "inside" });
    if (pseudo) { const bg = rgba(cs.backgroundColor); if (bg && bg.a > 0 && (parseFloat(cs.height) <= 4 || parseFloat(cs.width) <= 4)) cols.push({ c: bg, over: "inside" }); }
    return cols.filter((x) => x.c);
  }
  const weakFields = [], unresolvedFields = [];
  const editable = vis.filter((el) => (sel(el, TEXTISH) || sel(el, "[contenteditable=''], [contenteditable=true], [role=textbox], [role=combobox], [role=searchbox]")) &&
    !disabled(el) && !el.readOnly && el.getAttribute("aria-readonly") !== "true" && !axHidden(el) && !srOnly(el) && opacityOf(el) > 0.05);
  for (const f of editable) {
    const fr = f.getBoundingClientRect();
    const parts = [f];
    // The parts that draw this field: tight wrappers, and a box that holds the field with its addons (an input group).
    for (let p = flatParent(f), i = 0; p && i < 3 && p !== document.body; p = flatParent(p), i++) {
      const pr = p.getBoundingClientRect();
      const tight = !(pr.left < fr.left - 8 || pr.right > fr.right + 8 || pr.top < fr.top - 8 || pr.bottom > fr.bottom + 8);
      if (!tight && !lib.fieldWrapper(p, f)) break;
      parts.push(p);
    }
    const outer = flatParent(parts[parts.length - 1]);
    const outside = outer ? backdrop(outer) : [{ r: 255, g: 255, b: 255, a: 1 }];
    const inside = backdrop(f);
    if (!outside || !inside) { unresolvedFields.push(f); continue; }
    const o = outside[0];
    let best = ratio(inside[0], o);
    for (const p of parts) for (const pseudo of [null, "::before", "::after"]) {
      if (pseudo && p === f && /^(INPUT|SELECT|TEXTAREA)$/.test(f.tagName)) continue;
      for (const e of edgeColours(p, pseudo)) best = Math.max(best, ratio(blend(e.c, e.over === "inside" ? inside[0] : o), o));
    }
    if (best < 3) weakFields.push({ f, best });
  }
  if (weakFields.length) add("field-boundary", "FAIL", `${weakFields.length} editable fields have no border, underline or fill with 3:1 contrast against their surroundings (best ${weakFields[0].best.toFixed(2)}:1), e.g. ${weakFields.slice(0, 3).map((w) => hint(w.f)).join("; ")}`, "WCAG 1.4.11", weakFields[0].f);

  if (unresolvedFields.length) add("field-boundary-unknown", "WARN", `${unresolvedFields.length} editable fields sit on a background image or gradient, or under a filter or blend mode; their boundary contrast was not measured, e.g. ${unresolvedFields.slice(0, 3).map(hint).join("; ")}. Check them in the screenshots`, "WCAG 1.4.11 (needs review)", unresolvedFields[0]);

  // ---- Fonts ----
  const fam = getComputedStyle(document.body).fontFamily.split(",")[0].trim().replace(/^["']|["']$/g, "");
  const faces = document.fonts ? [...document.fonts].filter((f) => f.family.replace(/^["']|["']$/g, "") === fam) : [];
  const generic = /^(serif|sans-serif|monospace|system-ui|-apple-system|cursive|fantasy|ui-sans-serif|ui-serif)$/i.test(fam);
  let available = true;
  if (faces.length) available = faces.some((f) => f.status === "loaded");
  else if (!generic) {
    const c = document.createElement("canvas").getContext("2d");
    const probeText = "mmmmmmmmmmlli1WQ@#";
    const m = (f) => { c.font = "32px " + f; return c.measureText(probeText).width; };
    available = m(`"${fam}", monospace`) !== m("monospace") || m(`"${fam}", serif`) !== m("serif");
  }
  if (!available) {
    const fallback = getComputedStyle(document.body).fontFamily;
    if (fam === "72" && /arial/i.test(fallback)) add("font-loaded", "WARN", 'Font "72" did not load (offline or blocked); text renders in the Fiori fallback Arial', "Fiori Typography");
    else add("font-loaded", "FAIL", `Font "${fam}" is declared but not available; the page renders in a fallback font`, "Project font rule / Fiori Typography");
  }

  // ---- Density (tabs are 44px in every Fiori density, so they do not count) ----
  // A control whose content wraps to more lines (a two-line list item) is tall because of its text, not its density.
  const oneLine = (el) => {
    const tops = [], walker = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
    for (let n = walker.nextNode(); n; n = walker.nextNode()) {
      if (!n.textContent.trim()) continue;
      const rg = document.createRange(); rg.selectNodeContents(n);
      for (const r of rg.getClientRects()) if (r.width > 0 && r.height > 0) tops.push({ top: r.top, h: r.height });
    }
    tops.sort((a, b) => a.top - b.top);
    let lines = tops.length ? 1 : 0;
    for (let i = 1; i < tops.length; i++) if (tops[i].top - tops[i - 1].top > tops[i - 1].h * 0.6) lines++;
    return lines <= 1;
  };
  const ctrlH = vis.filter((el) => sel(el, "button, input:not([type=checkbox]):not([type=radio]), select") && !sel(el, "[role=tab], [role=checkbox], [role=radio], [role=switch]") && !closestFlat(el, "dialog, .fk-page__toggle, [data-fiori=header-toggle], [role=tablist]") && oneLine(el)).map((el) => Math.round(el.getBoundingClientRect().height));
  const smallC = ctrlH.filter((h) => h <= 34).length, bigC = ctrlH.filter((h) => h >= 42).length;
  if (smallC >= 2 && bigC >= 2) add("mixed-density", "WARN", `Controls in both compact (≤34px: ${smallC}) and cozy (≥42px: ${bigC}) heights on one page`, "Fiori Content Density");

  // ---- Labels bold ----
  const boldLabels = vis.filter((el) => sel(el, "label, .fk-label, dt, .fk-facet__title") && parseInt(getComputedStyle(el).fontWeight, 10) >= 600 && !el.querySelector("input"));
  if (boldLabels.length) add("label-bold", "WARN", `${boldLabels.length} labels are bold; Fiori labels use the default style and the label color`, "Fiori Form; visual-hierarchy.md", boldLabels[0]);

  // ---- Table column alignment ----
  const num = /^[\s(+\-−]*(?:[A-Z]{3}|Rp|[$€£¥₹])?\s?\d[\d.,\s]*(?:\s?(?:[A-Z]{3}|%|[a-zA-Z]{1,4}))?\)?$/;
  const date = /^(\d{1,2}[\s./-](?:\d{1,2}|[A-Za-zÀ-ÿ]{3,9})[\s./-]\d{2,4}|\d{4}-\d{2}-\d{2}|\d{1,2}:\d{2}(?::\d{2})?(?:\s?[AP]M)?)$/i;
  const idHead = /\b(id|no\.?|nomor|number|nr|kode|code|phone|telp|telepon)\b|#/i;
  const qtyHead = /\b(qty|quantity|quantities|jumlah|kuantitas|amount|total|sum|price|harga|nilai|value|stock|stok|count|weight|berat|balance|saldo|subtotal)\b/i;
  const idCell = /^[A-Z]{1,6}[-/]?\d{2,}$|^#\d+$|^0\d{3,}$/;
  for (const table of [...document.querySelectorAll("table")].filter(visible)) {
    const rows = [...table.querySelectorAll("tbody tr")].filter(visible).slice(0, 30);
    if (rows.length < 2) continue;
    const ths = [...table.querySelectorAll("thead th")];
    const cols = Math.max(...rows.map((r) => r.cells.length));
    for (let c = 0; c < cols; c++) {
      const cells = rows.map((r) => r.cells[c]).filter((td) => td && td.textContent.trim());
      if (cells.length < 2) continue;
      const head = (ths[c] && clean(uiText(ths[c]))) || `column ${c + 1}`; // a heading's own text, never an editor inside it
      const texts = cells.map((td) => td.textContent.replace(/\s+/g, " ").trim());
      if (!qtyHead.test(head)) {
        if (idHead.test(head)) continue;
        // An ID column: mostly prefixed, #-numbered or zero-padded codes, or same-length bare document numbers.
        const ids = texts.filter((t) => idCell.test(t)).length / texts.length;
        const docNos = texts.every((t) => /^\d{5,}$/.test(t)) && new Set(texts.map((t) => t.length)).size === 1;
        if (ids > 0.5 || docNos) continue;
      }
      const share = texts.filter((t) => num.test(t) || date.test(t)).length / texts.length;
      if (share < 0.6) continue;
      if (getComputedStyle(cells[0]).display !== "table-cell") continue; // popped-in layout
      const left = cells.filter((td) => !/^(right|end)$/.test(getComputedStyle(td).textAlign)).length;
      if (left / cells.length > 0.5) add("align-end", "WARN", `Column "${head}" holds numbers, dates or times but is not right-aligned`, "Fiori Responsive Table – Content Formatting Cheat Sheet", cells[0]);
    }
  }

  // ---- Bars fixed to the bottom and the iPhone safe area ----
  // Only with viewport-fit=cover: without it Safari keeps the page inside the safe area itself.
  const fitCover = /viewport-fit\s*=\s*cover/.test(vpc);
  if (touch && fitCover) {
    const vh = window.innerHeight;
    const probeEl = document.createElement("div");
    probeEl.style.cssText = "position:fixed;padding-bottom:env(safe-area-inset-bottom,0px);visibility:hidden";
    document.body.appendChild(probeEl);
    const inset = parseFloat(getComputedStyle(probeEl).paddingBottom) || 0;
    probeEl.remove();
    const bottomBars = vis.filter((el) => { const cs = getComputedStyle(el); if (!/fixed|sticky/.test(cs.position)) return false; const r = el.getBoundingClientRect(); return r.bottom > vh - 120 && r.bottom <= vh + 1 && r.height < vh / 3 && r.width > W / 2; })
      .filter((el, i, arr) => !arr.some((o) => o !== el && containsFlat(o, el)));
    for (const bar of bottomBars) {
      // A bar may extend under the home indicator (iOS toolbars do); its controls may not.
      const ctrls = all.filter((c) => containsFlat(bar, c) && sel(c, "button, a[href], input, select, textarea, [role=button]") && visible(c));
      const lowest = ctrls.length ? Math.max(...ctrls.map((c) => c.getBoundingClientRect().bottom)) : bar.getBoundingClientRect().bottom;
      if (inset > 0 && lowest > vh - inset + 0.5) add("safe-area", "FAIL", `The page uses viewport-fit=cover, and controls in a bar fixed to the bottom end ${Math.round(vh - lowest)}px above the screen edge, inside the ${inset}px home-indicator area; pad the bar with env(safe-area-inset-bottom)`, "Apple HIG Layout (safe areas)", bar);
    }
  }

  return {
    findings: out,
    metrics: { width: W, height: window.innerHeight, scrollWidth: sw, h1: h1s.length, headings: heads.length,
      emphasized: emph.map((b) => accName(b)), fields: fields.length, controls: controls.length, font: fam, fontLoaded: available,
      pointerCoarse: matchMedia("(pointer: coarse)").matches, axNames: AX ? AX.size : -1, shadowHosts: all.filter((e) => e.shadowRoot).length,
      // opts.debug (tests only): the measured target boxes.
      targets: opts.debug ? boxes.map((b) => ({ el: hint(b.el), w: Math.round(b.w * 10) / 10, h: Math.round(b.h * 10) / 10 })) : undefined },
  };
})
