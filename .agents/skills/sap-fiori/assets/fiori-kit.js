/*
 * fiori-kit.js: small behaviors the Fiori kit needs on any stack (sap-fiori skill kit). No dependencies.
 * Load it once. It watches the DOM, so pages, headers and toolbars mounted later (React, Vue, routers) work too.
 * - Sticky offsets per page: --fk-sticky-top / --fk-sticky-bottom on each .fk-page (and :root for the page that
 *   scrolls with the document), --fk-toolbar-h on each .fk-block, --fk-thead-h on each .fk-table, and scroll
 *   padding on each page's own scroll container, so focus is never hidden behind sticky parts (WCAG 2.4.11).
 * - Header expand/collapse: a button with data-fk-header-toggle inside .fk-page toggles data-header.
 * - Toolbar overflow: actions of .fk-toolbar[data-fk-overflow] that do not fit move into a "More" list.
 * - FioriKit.announce(text): polite announcement through one persistent live region (Invisible Message).
 * - FioriKit.toast(text, ms): success toast, announced; Ctrl+Shift+M moves focus to it, Escape closes it.
 * - FioriKit.confirm({...}): message box on a native <dialog>; resolves true/false; focus returns.
 * - FioriKit.icon(name) / FioriKit.iconHref(name): SVG icon element / sprite reference for a kit icon.
 * - FioriKit.busy(container, on): lock a form or dialog while a save or decision runs without losing focus:
 *   aria-busy, fields read-only, buttons aria-disabled and inert to presses; restores the earlier states.
 * Icons this script uses (listed so inline-kit embeds them): fk-icon-message-error fk-icon-message-warning
 * fk-icon-message-success fk-icon-message-information fk-icon-slim-arrow-up fk-icon-slim-arrow-down fk-icon-overflow
 */
(function () {
  "use strict";
  if (window.FioriKit && window.FioriKit.refresh) return; // loaded twice
  var api = window.FioriKit || {}; // settings may be given before loading, e.g. window.FioriKit = { iconSprite: "/static/fiori-icons.svg" }
  var root = document.documentElement;
  var script = document.currentScript;
  var SVGNS = "http://www.w3.org/2000/svg";
  var ICON_NAME = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;

  // ---------- Icons ----------
  // Where the external sprite lives: FioriKit.iconSprite, else data-fk-icons on this script tag, else the sprite the
  // page already uses, else fiori-icons.svg next to this script. A symbol inlined in the page always wins.
  function spriteUrl() {
    if (api.iconSprite) return String(api.iconSprite);
    if (script && script.getAttribute("data-fk-icons")) return script.getAttribute("data-fk-icons");
    var u = document.querySelector('use[href*="fiori-icons.svg#"]');
    if (u) return u.getAttribute("href").replace(/#.*$/, "");
    if (script && script.src) return script.src.replace(/[^/]*$/, "fiori-icons.svg");
    return "";
  }
  function iconHref(name) {
    name = String(name);
    if (!ICON_NAME.test(name)) return ""; // names come from app data at times: never let them into markup
    if (document.getElementById("fk-icon-" + name)) return "#fk-icon-" + name;
    return spriteUrl() + "#fk-icon-" + name;
  }
  function icon(name, extraClass) {
    var href = iconHref(name);
    if (!href) return null;
    var svg = document.createElementNS(SVGNS, "svg");
    svg.setAttribute("class", "fk-icon" + (extraClass ? " " + extraClass : ""));
    svg.setAttribute("aria-hidden", "true");
    var use = document.createElementNS(SVGNS, "use");
    use.setAttribute("href", href);
    svg.appendChild(use);
    return svg;
  }
  function el(tag, className, text) {
    var n = document.createElement(tag);
    if (className) n.className = className;
    if (text != null) n.textContent = text;
    return n;
  }

  // ---------- Sticky offsets ----------
  function scrollerOf(node) {
    for (var n = node; n && n !== document.body && n !== root; n = n.parentElement) {
      var o = getComputedStyle(n).overflowY;
      if (o === "auto" || o === "scroll" || o === "overlay") return n;
    }
    return null; // the document scrolls it
  }
  function own(page, selector) { // first match that belongs to this page, not to a page nested in it
    var all = page.querySelectorAll(selector);
    for (var i = 0; i < all.length; i++) if (all[i].closest(".fk-page") === page) return all[i];
    return null;
  }
  function shown(node) { return !!node && node.getClientRects().length > 0; }
  function px(v) { return Math.round(v) + "px"; }

  function syncSticky() {
    var docTop = null, docBottom = 0;
    var shell = document.querySelector(".fk-shellbar");
    var shellBottom = shown(shell) && getComputedStyle(shell).position === "sticky" ? shell.getBoundingClientRect().height : 0;
    document.querySelectorAll(".fk-page").forEach(function (page) {
      var sc = scrollerOf(page);
      // The camera-cutout inset only applies where the page scrolls with the document.
      if (sc) page.style.setProperty("--fk-safe-top", "0px"); else page.style.removeProperty("--fk-safe-top");
      var header = own(page, ".fk-page__header"), footer = own(page, ".fk-page__footer");
      var top = 0, bottom = 0;
      if (shown(header)) {
        // A header taller than 60% of the visible height scrolls with the page instead of sticking (Fiori Dynamic
        // Page: no pinning above 60% of the screen; WCAG 1.4.10 and 2.4.11 at 400% zoom and on small phones).
        var room = sc ? sc.clientHeight : window.innerHeight;
        var hb = header.getBoundingClientRect();
        header.toggleAttribute("data-fk-scrolls", hb.height > 0.6 * room);
        var hs = getComputedStyle(header);
        if (hs.position === "sticky" || hs.position === "fixed") {
          top = hb.height + (parseFloat(hs.top) || 0);
          // The collapse button sits on the header edge; sticky parts below start under it, never beneath it.
          var tog = own(page, ".fk-page__toggle > .fk-btn");
          if (shown(tog)) top = Math.max(top, tog.getBoundingClientRect().bottom - hb.top + (parseFloat(hs.top) || 0));
        } else if (!sc) top = shellBottom;
      } else if (!sc) top = shellBottom;
      if (shown(footer)) bottom = footer.getBoundingClientRect().height + (parseFloat(getComputedStyle(footer).bottom) || 0) + 8;
      page.style.setProperty("--fk-sticky-top", px(top));
      page.style.setProperty("--fk-sticky-bottom", px(bottom));
      if (sc) { sc.style.scrollPaddingTop = px(top + 8); sc.style.scrollPaddingBottom = px(bottom + 8); }
      else if (docTop === null) { docTop = top; docBottom = bottom; }
    });
    root.style.setProperty("--fk-sticky-top", px(docTop || 0));
    root.style.setProperty("--fk-sticky-bottom", px(docBottom));
    document.querySelectorAll(".fk-block").forEach(function (b) {
      var tb = b.firstElementChild;
      if (tb && tb.classList.contains("fk-toolbar") && shown(tb)) b.style.setProperty("--fk-toolbar-h", px(tb.getBoundingClientRect().height));
    });
    // A flush block clips for its rounded corners; a table wider than the block (zoom, many columns) scrolls instead
    // of being cut off (WCAG 1.4.4, 1.4.10). Its column headers then stop sticking to the page.
    document.querySelectorAll(".fk-block--flush").forEach(function (b) {
      var t = b.querySelector(".fk-table"), wide = !!t && !t.closest(".fk-table-scroll") && t.scrollWidth > b.clientWidth + 1;
      if (wide !== b.hasAttribute("data-fk-wide")) {
        b.toggleAttribute("data-fk-wide", wide);
        if (wide && !b.querySelector("a[href], button, input, select, textarea, [tabindex]")) b.tabIndex = 0;
      }
    });
    document.querySelectorAll(".fk-table > thead").forEach(function (h) {
      if (shown(h)) h.parentElement.style.setProperty("--fk-thead-h", px(h.getBoundingClientRect().height));
    });
  }

  // ---------- Header toggle (delegated, so later headers work too) ----------
  function renderToggle(btn) {
    var page = btn.closest(".fk-page");
    if (!page) return;
    var collapsed = page.getAttribute("data-header") === "collapsed";
    btn.setAttribute("aria-expanded", String(!collapsed));
    var label = collapsed ? (btn.getAttribute("data-expand-label") || "Expand Header") : (btn.getAttribute("data-collapse-label") || "Collapse Header");
    if (btn.getAttribute("aria-label") !== label) { btn.setAttribute("aria-label", label); btn.title = label; }
    var use = btn.querySelector("use"), href = iconHref(collapsed ? "slim-arrow-down" : "slim-arrow-up");
    if (use && use.getAttribute("href") !== href) use.setAttribute("href", href);
  }
  document.addEventListener("click", function (e) {
    var btn = e.target.closest && e.target.closest("[data-fk-header-toggle]");
    var page = btn && btn.closest(".fk-page");
    if (!page) return;
    page.setAttribute("data-header", page.getAttribute("data-header") === "collapsed" ? "expanded" : "collapsed");
    renderToggle(btn);
    syncSticky();
  });

  // ---------- Toolbar overflow ----------
  // Buttons and links that do not fit move, by priority, into a list behind a "More" button. data-fk-priority on an
  // action: "never" (always visible), "high" (default for emphasized), "low" (goes first), "always" (always in the list).
  var OVER = "fk-toolbar__item--overflow", RANK = { always: 0, low: 1, normal: 2, high: 3 }, menus = 0, openTb = null;
  function prio(item) {
    var p = item.getAttribute("data-fk-priority");
    return p || (item.classList.contains("fk-btn--emphasized") ? "high" : "normal");
  }
  function actions(tb) {
    return [].filter.call(tb.children, function (c) {
      return c.matches("button, a[href]") && !c.classList.contains("fk-toolbar__more") && !c.hidden;
    });
  }
  function setupToolbar(tb) {
    if (tb._fk) return;
    var label = tb.getAttribute("data-fk-more-label") || "More";
    var more = el("button", "fk-btn fk-btn--transparent fk-btn--icon fk-toolbar__more");
    more.type = "button";
    more.setAttribute("aria-label", label);
    more.title = label;
    more.setAttribute("aria-expanded", "false");
    more.hidden = true;
    var ic = icon("overflow");
    if (ic) more.appendChild(ic);
    var menu = el("div", "fk-toolbar__menu");
    menu.id = "fk-toolbar-menu-" + (++menus);
    menu.hidden = true;
    more.setAttribute("aria-controls", menu.id);
    tb.appendChild(more);
    tb.appendChild(menu);
    tb._fk = { more: more, menu: menu };
    tb.classList.add("fk-toolbar--fitted");
    more.addEventListener("click", function () { if (openTb === tb) closeMenu(true); else openMenu(tb); });
    tb.addEventListener("keydown", function (e) { if (e.key === "Escape" && openTb === tb) { e.stopPropagation(); closeMenu(true); } });
    tb.addEventListener("focusout", function (e) { if (openTb === tb && e.relatedTarget && !tb.contains(e.relatedTarget)) closeMenu(false); });
  }
  function fit(tb) {
    var st = tb._fk;
    if (!st || openTb === tb) return;
    // Measuring hides and shows actions; whatever had focus in the toolbar keeps it (WCAG 2.4.3).
    var had = document.activeElement && tb.contains(document.activeElement) ? document.activeElement : null;
    var items = actions(tb), seps = tb.querySelectorAll(":scope > .fk-toolbar__separator");
    items.forEach(function (i) { i.classList.remove(OVER); });
    [].forEach.call(seps, function (sep) { sep.style.display = ""; });
    var order = items.filter(function (i) { return prio(i) !== "never"; })
      .map(function (i, n) { return { i: i, r: RANK[prio(i)] === undefined ? 2 : RANK[prio(i)], n: n }; })
      .sort(function (a, b) { return a.r - b.r || b.n - a.n; }); // lowest priority first, from the end
    var moved = 0;
    order.forEach(function (o) { if (o.r === 0) { o.i.classList.add(OVER); moved++; } });
    st.more.hidden = !moved;
    tb.classList.add("fk-toolbar--measuring");
    if (tb.scrollWidth > tb.clientWidth + 1) {
      st.more.hidden = false;
      for (var k = 0; k < order.length && tb.scrollWidth > tb.clientWidth + 1; k++) {
        if (order[k].r === 0) continue;
        if (order[k].r === 3 && !tb.classList.contains("fk-toolbar--measuring-wrap")) {
          tb.classList.add("fk-toolbar--measuring-wrap"); // before a high-priority action goes, let the title wrap
          if (tb.scrollWidth <= tb.clientWidth + 1) break;
        }
        order[k].i.classList.add(OVER);
        moved++;
      }
    }
    tb.classList.remove("fk-toolbar--measuring", "fk-toolbar--measuring-wrap");
    st.more.hidden = !moved;
    // A separator shows only between two visible actions.
    [].forEach.call(seps, function (sep) {
      var before = false, after = false;
      for (var p = sep.previousElementSibling; p; p = p.previousElementSibling) if (shown(p) && !p.classList.contains("fk-toolbar__separator")) { before = true; break; }
      for (var q = sep.nextElementSibling; q; q = q.nextElementSibling) if (shown(q) && !q.classList.contains("fk-toolbar__more") && !q.classList.contains("fk-toolbar__separator")) { after = true; break; }
      sep.style.display = before && after ? "" : "none";
    });
    if (had && document.activeElement !== had) {
      var target = shown(had) && !had.classList.contains(OVER) ? had : (!st.more.hidden ? st.more : null);
      if (target) target.focus({ preventScroll: true });
    }
  }
  function placeMenu() {
    if (!openTb) return;
    var st = openTb._fk, m = st.menu, r = st.more.getBoundingClientRect();
    var w = m.offsetWidth, h = m.offsetHeight, vw = root.clientWidth, vh = window.innerHeight;
    var left = getComputedStyle(st.more).direction === "rtl" ? r.left : r.right - w;
    var top = r.bottom + 4;
    if (top + h > vh - 8 && r.top - h - 4 >= 8) top = r.top - h - 4;
    m.style.left = px(Math.max(8, Math.min(left, vw - w - 8)));
    m.style.top = px(Math.max(8, top));
  }
  function openMenu(tb) {
    closeMenu(false);
    var st = tb._fk;
    st.menu.textContent = "";
    tb.querySelectorAll(":scope > ." + OVER).forEach(function (item) {
      var p = el("button", "fk-btn fk-btn--transparent");
      p.type = "button";
      var svg = item.querySelector("svg");
      if (svg) p.appendChild(svg.cloneNode(true));
      p.appendChild(document.createTextNode(item.getAttribute("aria-label") || item.textContent.replace(/\s+/g, " ").trim()));
      p.disabled = !!item.disabled || item.getAttribute("aria-disabled") === "true";
      if (item.hasAttribute("aria-pressed")) p.setAttribute("aria-pressed", item.getAttribute("aria-pressed"));
      p.addEventListener("click", function () { closeMenu(true); item.click(); }); // the original keeps its own handlers
      st.menu.appendChild(p);
    });
    openTb = tb;
    st.menu.hidden = false;
    st.more.setAttribute("aria-expanded", "true");
    placeMenu();
  }
  function closeMenu(restoreFocus) {
    if (!openTb) return;
    var st = openTb._fk;
    openTb = null;
    st.menu.hidden = true;
    st.more.setAttribute("aria-expanded", "false");
    if (restoreFocus) st.more.focus();
    schedule();
  }
  document.addEventListener("pointerdown", function (e) { if (openTb && !openTb.contains(e.target)) closeMenu(false); }, true);
  window.addEventListener("scroll", placeMenu, true);

  // ---------- Live region, toast ----------
  var live;
  function liveRegion() { // mounted at start-up, so it exists before the first message (announced reliably)
    if (!live) {
      live = el("div", "fk-sr-only");
      live.setAttribute("role", "status");
      live.setAttribute("aria-live", "polite");
      live.setAttribute("aria-atomic", "true");
    }
    if (!live.parentNode) document.body.appendChild(live);
    return live;
  }
  function announce(text) {
    liveRegion();
    var host = document.body, modal = null; // content outside a modal dialog is inert, so announce inside it
    try { modal = document.querySelector("dialog:modal"); } catch (err) { /* :modal unsupported */ }
    if (modal) host = modal;
    if (live.parentNode !== host) host.appendChild(live);
    live.textContent = "";
    setTimeout(function () { live.textContent = text; }, 100);
  }

  var current = null;
  function toast(text, ms) {
    if (current) current.close(false);
    announce(text); // the visual toast is not a live region itself: one announcement path
    var t = el("div", "fk-toast", text);
    t.tabIndex = -1;
    document.body.appendChild(t);
    var hover = false, focus = false, timer = 0, opener = null, closed = false;
    function later(delay) { clearTimeout(timer); timer = setTimeout(function () { if (!hover && !focus) close(false); }, delay); }
    function close(restoreFocus) {
      if (closed) return;
      closed = true;
      clearTimeout(timer);
      if (current && current.el === t) current = null;
      if ((restoreFocus || t.contains(document.activeElement)) && opener && opener.isConnected && opener.focus) opener.focus();
      t.dataset.visible = "false";
      setTimeout(function () { t.remove(); }, 400);
    }
    t.addEventListener("mouseenter", function () { hover = true; clearTimeout(timer); });
    t.addEventListener("mouseleave", function () { hover = false; later(1500); });
    t.addEventListener("focus", function (e) { focus = true; clearTimeout(timer); if (!opener) opener = e.relatedTarget; });
    t.addEventListener("blur", function () { focus = false; later(1500); });
    t.addEventListener("keydown", function (e) { if (e.key === "Escape") { e.preventDefault(); close(true); } });
    requestAnimationFrame(function () { t.dataset.visible = "true"; });
    later(ms || 3000);
    current = { el: t, close: close, focus: function () { opener = document.activeElement; t.focus(); } };
    return t;
  }
  document.addEventListener("keydown", function (e) {
    if (!current || !e.ctrlKey || !e.shiftKey || (e.key !== "M" && e.key !== "m" && e.code !== "KeyM")) return;
    e.preventDefault();
    if (document.activeElement === current.el) current.close(true); else current.focus();
  });

  // ---------- Message box ----------
  // confirm({ title, text, confirmText, cancelText, state: "warning"|"error"|"information"|"success", icon, focusConfirm })
  // cancelText: false gives a one-button message box (information).
  var boxes = 0;
  function confirm(opts) {
    opts = opts || {};
    return new Promise(function (resolve) {
      var opener = document.activeElement, n = ++boxes;
      var state = ({ error: 1, warning: 1, success: 1, information: 1 })[opts.state] ? opts.state : "warning";
      var d = el("dialog", "fk-dialog fk-dialog--message fk-dialog--" + state);
      if (state === "warning" || state === "error") d.setAttribute("role", "alertdialog");
      d.setAttribute("aria-labelledby", "fk-mb-title-" + n);
      d.setAttribute("aria-describedby", "fk-mb-text-" + n);
      var header = el("header", "fk-dialog__header");
      var ic = icon(opts.icon || "message-" + state);
      if (ic) header.appendChild(ic);
      var h = el("h2", "fk-title-5", opts.title || "");
      h.id = "fk-mb-title-" + n;
      header.appendChild(h);
      var content = el("div", "fk-dialog__content");
      var p = el("p", "fk-text", opts.text || "");
      p.id = "fk-mb-text-" + n;
      content.appendChild(p);
      var footer = el("footer", "fk-dialog__footer");
      var ok = el("button", "fk-btn fk-btn--emphasized", opts.confirmText || "OK");
      ok.type = "button";
      footer.appendChild(ok);
      var cancel = null;
      if (opts.cancelText !== false && opts.cancelText !== null) {
        cancel = el("button", "fk-btn fk-btn--transparent", opts.cancelText || "Cancel");
        cancel.type = "button";
        footer.appendChild(cancel);
      }
      d.appendChild(header);
      d.appendChild(content);
      d.appendChild(footer);
      document.body.appendChild(d);
      function done(v) { d.close(); d.remove(); if (opener && opener.isConnected && opener.focus) opener.focus(); resolve(v); }
      ok.addEventListener("click", function () { done(true); });
      if (cancel) cancel.addEventListener("click", function () { done(false); });
      d.addEventListener("cancel", function (e) { e.preventDefault(); done(false); });
      d.showModal();
      (opts.focusConfirm || !cancel ? ok : cancel).focus();
    });
  }

  // ---------- Watching the page ----------
  var ro = null, observed = [], pending = 0;
  function watch(node) {
    if (ro && observed.indexOf(node) < 0) { observed.push(node); ro.observe(node); }
  }
  function refresh() {
    pending = 0;
    observed = observed.filter(function (node) { if (node.isConnected) return true; ro.unobserve(node); return false; });
    document.querySelectorAll(".fk-page__header, .fk-page__footer, .fk-shellbar, .fk-toolbar, .fk-table > thead").forEach(watch);
    document.querySelectorAll(".fk-toolbar[data-fk-overflow]").forEach(function (tb) { setupToolbar(tb); fit(tb); });
    document.querySelectorAll("[data-fk-header-toggle]").forEach(renderToggle);
    syncSticky();
  }
  function schedule() { if (!pending) pending = requestAnimationFrame(refresh); }
  function init() {
    liveRegion();
    if ("ResizeObserver" in window) ro = new ResizeObserver(schedule);
    new MutationObserver(function (records) {
      for (var i = 0; i < records.length; i++) {
        var r = records[i];
        if (r.type === "attributes") return schedule();
        for (var j = 0; j < r.addedNodes.length; j++) if (r.addedNodes[j].nodeType === 1) return schedule();
        for (var k = 0; k < r.removedNodes.length; k++) if (r.removedNodes[k].nodeType === 1) return schedule();
      }
    }).observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ["data-header"] });
    window.addEventListener("resize", function () { closeMenu(false); schedule(); });
    refresh();
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", init); else init();

  // ---------- Busy lock that keeps focus (WCAG 2.4.3) ----------
  // `disabled` on the focused Save button drops focus to <body>; this lock keeps every control focusable.
  var locked = new WeakMap();
  function swallow(e) {
    var c = e.currentTarget, t = e.target && e.target.closest ? e.target.closest("button, a[href], [role=button], input[type=submit], input[type=button]") : null;
    if (locked.has(c) && t && c.contains(t)) { e.preventDefault(); e.stopImmediatePropagation(); }
  }
  function busy(container, on) {
    if (!container) return;
    if (on && !locked.has(container)) {
      var saved = [];
      container.querySelectorAll("input, textarea, select, button, [role=button]").forEach(function (n) {
        if (n.matches("button, [role=button], input[type=submit], input[type=button], input[type=reset]")) {
          saved.push([n, "aria-disabled", n.getAttribute("aria-disabled")]); n.setAttribute("aria-disabled", "true");
        } else if (n.matches("select, input[type=checkbox], input[type=radio], input[type=file], input[type=color], input[type=range]")) {
          saved.push([n, "aria-disabled", n.getAttribute("aria-disabled")]); n.setAttribute("aria-disabled", "true");
          saved.push([n, "data-fk-locked", n.getAttribute("data-fk-locked")]); n.setAttribute("data-fk-locked", ""); // CSS blocks pointer changes
        } else { saved.push([n, "readonly", n.getAttribute("readonly")]); n.setAttribute("readonly", ""); }
      });
      saved.push([container, "aria-busy", container.getAttribute("aria-busy")]); container.setAttribute("aria-busy", "true");
      locked.set(container, saved);
      ["click", "keydown", "submit", "change"].forEach(function (t) { container.addEventListener(t, t === "keydown" ? keyGuard : swallowAny, true); });
    } else if (!on && locked.has(container)) {
      locked.get(container).forEach(function (s) { if (s[2] === null) s[0].removeAttribute(s[1]); else s[0].setAttribute(s[1], s[2]); });
      locked.delete(container);
      ["click", "keydown", "submit", "change"].forEach(function (t) { container.removeEventListener(t, t === "keydown" ? keyGuard : swallowAny, true); });
    }
  }
  function swallowAny(e) {
    var c = e.currentTarget;
    if (!locked.has(c)) return;
    if (e.type === "submit" || e.type === "change") { e.preventDefault(); e.stopImmediatePropagation(); return; }
    swallow(e);
  }
  function keyGuard(e) { // Enter/Space on a locked button, or a change through a locked select or checkbox
    var c = e.currentTarget, t = e.target;
    if (!locked.has(c) || !t || !t.matches) return;
    if ((e.key === "Enter" || e.key === " ") && t.matches("button, [role=button], input[type=submit], input[type=button], input[type=checkbox], input[type=radio], input:not([type=textarea])")) { e.preventDefault(); e.stopImmediatePropagation(); }
    if (t.matches("select") && /^(Arrow|Home|End|Page| )/.test(e.key)) { e.preventDefault(); e.stopImmediatePropagation(); }
  }
  api.busy = busy;
  api.announce = announce;
  api.toast = toast;
  api.confirm = confirm;
  api.icon = icon;
  api.iconHref = iconHref;
  api.refresh = refresh;       // re-measure and re-scan now (the kit also does this on its own)
  api.syncSticky = refresh;    // older name
  window.FioriKit = api;
})();
