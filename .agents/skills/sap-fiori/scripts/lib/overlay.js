// sap-fiori skill / overlay: draws the page plan onto a mockup for the screenshot.
// Hierarchy levels from data-level="1".."4", button types (E/S/G/T/A/R/W, ? = unknown), and the keyboard focus order.
// The focus order is the observed Tab sequence (window.__fkTabOrder, recorded by inspect.mjs); without
// it, an approximation: the open modal only, one stop per radio group, positive tabindex first.
// Evaluated by inspect.mjs as (OVERLAY)(options, (SHARED)()). Returns a summary.
(function overlay(opts, lib) {
  "use strict";
  opts = opts || {};
  if (!lib) throw new Error("overlay.js needs the shared helpers (scripts/lib/shared.js) as its second argument");
  const old = document.getElementById("fk-overlay");
  if (old) old.remove();
  const layer = document.createElement("div");
  layer.id = "fk-overlay";
  layer.setAttribute("aria-hidden", "true");
  layer.style.cssText = "position:absolute;left:0;top:0;width:0;height:0;z-index:2147483646;pointer-events:none;font:700 11px/1 Arial,sans-serif;";
  document.body.appendChild(layer);
  const sx = window.scrollX, sy = window.scrollY;
  const COLORS = { 1: "#c0399f", 2: "#0057d2", 3: "#046c7a", 4: "#5b738b" };
  const NAMES = { 1: "L1 Orientation", 2: "L2 Main work", 3: "L3 Support", 4: "L4 Quiet" };
  function box(r, css) { const d = document.createElement("div"); d.style.cssText = `position:absolute;left:${r.left + sx}px;top:${r.top + sy}px;width:${r.width}px;height:${r.height}px;${css}`; layer.appendChild(d); return d; }
  function tag(x, y, text, bg, fg) { const d = document.createElement("div"); d.textContent = text;
    d.style.cssText = `position:absolute;left:${x + sx}px;top:${y + sy}px;padding:2px 4px;border-radius:3px;background:${bg};color:${fg || "#fff"};white-space:nowrap;box-shadow:0 0 0 1px #fff;`; layer.appendChild(d); return d; }
  const visible = (el) => { if (!el.isConnected || !el.getClientRects().length) return false; const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0 && getComputedStyle(el).visibility !== "hidden"; };
  const flatParent = (n) => n.assignedSlot || n.parentElement || (n.parentNode && n.parentNode.host) || null;
  function deepAll(root) { const acc = []; const walk = (r) => { for (const el of r.querySelectorAll("*")) { acc.push(el); if (el.shadowRoot) walk(el.shadowRoot); } }; walk(root); return acc; }
  const all = deepAll(document.body).filter((el) => !el.closest("#fk-overlay"));

  // Hierarchy levels
  const levels = { 1: 0, 2: 0, 3: 0, 4: 0 };
  all.filter((el) => el.hasAttribute("data-level")).forEach((el) => {
    if (!visible(el)) return;
    const l = el.getAttribute("data-level").replace(/\D/g, "");
    if (!COLORS[l]) return;
    levels[l]++;
    const r = el.getBoundingClientRect();
    box(r, `outline:2px dashed ${COLORS[l]};outline-offset:2px;background:${COLORS[l]}0d;`);
    tag(r.left - 2, r.top - 14, "L" + l, COLORS[l]);
  });

  // Button types: declared first (shared.js buttonKind, the classifier the probe's emphasized-count rule uses:
  // data-button, UI5 design, a shadcn Button's data-variant, fk-btn--* and sapMBtn* classes), rendered colour as a fallback.
  const { rgba } = lib;
  const declared = lib.buttonKind;
  function rendered(b) {
    const cs = getComputedStyle(b), bg = rgba(cs.backgroundColor), bc = rgba(cs.borderTopColor);
    const filled = bg && bg.a > 0.5;
    const bordered = bc && bc.a > 0.3 && parseFloat(cs.borderTopWidth) > 0 && cs.borderTopStyle !== "none";
    if (filled) {
      const { r, g, b: bl } = bg;
      const spread = Math.max(r, g, bl) - Math.min(r, g, bl);
      if (bl > 180 && r < 60 && g < 150) return "E";
      if (g > r && g > bl && spread > 40) return "A";
      if (r > g && r > bl && spread > 40) return "R";
      if (Math.min(r, g, bl) > 200 && spread < 25) return bordered || Math.min(r, g, bl) < 245 ? "S" : "?"; // white or light grey: standard
      return "?"; // grey or dark fill (high contrast themes, custom styles): cannot tell from colour
    }
    return bordered ? "G" : "T";
  }
  const kind = (b) => declared(b) || rendered(b);
  const KIND_BG = { E: "#0070f2", S: "#556b82", G: "#3a6ea5", T: "#8396a8", A: "#256f3a", R: "#aa0808", W: "#a45d00", "?": "#131e29" };
  const buttons = all.filter((b) => b.matches(lib.BUTTONS) && visible(b));
  const counts = { E: 0, S: 0, G: 0, T: 0, A: 0, R: 0, W: 0, "?": 0 };
  for (const b of buttons) {
    const k = kind(b); counts[k]++;
    const r = b.getBoundingClientRect();
    tag(r.right - 10, r.top - 8, k, KIND_BG[k]);
  }

  // Focus order
  let ordered, observed = Array.isArray(window.__fkTabOrder) && window.__fkTabOrder.length > 0;
  if (observed) {
    ordered = [];
    for (const el of window.__fkTabOrder) if (!ordered.includes(el) && visible(el)) ordered.push(el);
  } else {
    // The active (topmost) modal layer, found as the probe finds it.
    const outside = lib.outsideOf(lib.activeModal(all));
    const inert = (el) => { for (let n = el; n; n = flatParent(n)) if (n.nodeType === 1 && (n.hasAttribute("inert") || (n.tagName === "DIALOG" && !n.open) || n.getAttribute("aria-hidden") === "true")) return true; return false; };
    const radios = new Set();
    const focusable = all.filter((el) => el.matches("a[href], button:not([disabled]), input:not([disabled]):not([type=hidden]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex='-1']), summary")
      && visible(el) && el.tabIndex >= 0 && !inert(el) && !outside(el))
      .filter((el) => {
        if (!(el.tagName === "INPUT" && el.type === "radio" && el.name)) return true;
        const key = (el.form ? "f" : "d") + "|" + el.name;
        if (radios.has(key)) return false;
        const group = all.filter((r) => r.tagName === "INPUT" && r.type === "radio" && r.name === el.name && r.form === el.form);
        const stop = group.find((r) => r.checked) || group[0];
        if (stop !== el) return false;
        radios.add(key);
        return true;
      });
    ordered = focusable.filter((e) => e.tabIndex > 0).sort((a, b) => a.tabIndex - b.tabIndex).concat(focusable.filter((e) => e.tabIndex === 0));
  }
  if (opts.focus !== false) ordered.forEach((el, i) => {
    const r = el.getBoundingClientRect();
    tag(r.left - 6, r.bottom - 8, String(i + 1), "#131e29", "#fff").style.borderRadius = "8px";
  });

  // Legend
  const lg = document.createElement("div");
  lg.style.cssText = "position:fixed;right:8px;bottom:8px;max-width:calc(100vw - 16px);padding:6px 8px;border-radius:6px;background:#fff;color:#131e29;box-shadow:0 1px 6px rgba(0,0,0,.35);font:600 11px/1.5 Arial,sans-serif;z-index:2147483647;";
  lg.innerHTML = Object.keys(NAMES).map((k) => `<span style="color:${COLORS[k]}">■ ${NAMES[k]}</span>`).join(" &nbsp;") +
    `<br>Buttons: E emphasized · S standard · G ghost · T transparent · A/R accept/reject · W attention · ? unknown` +
    `<br>● ${observed ? "focus order (observed Tab sequence)" : "focus order (approximate; tab walk not run)"}`;
  layer.appendChild(lg);
  return { levels, buttons: counts, focusables: ordered.length, focusObserved: observed };
})
