# Fiori Kit: tokens, components, icons, mockups

A ready-made Horizon foundation for stacks without SAP's own libraries: plain HTML, React, Vue,
Svelte, or Angular with their own CSS, Tailwind, shadcn/ui, and similar. Use it to build mockups
and pages instead of writing 20–30 KB of Fiori CSS from scratch each time. It keeps token names,
values, and component looks identical across screens.

**When not to use it.**
- **SAPUI5 or SAP Fiori elements:** the theme ships with the framework.
- **UI5 Web Components:** use their components and theming. The kit's token names are the same
  `--sap…` names, so custom parts can still read them.
- Reuse a project component that implements the selected Fiori pattern and theme.

## Contents

1. Files
2. Set up
3. Page skeleton
4. Class reference
5. Icons
6. Script API
7. Mockup marks and the inspector
8. Extending the kit

## 1. Files

| File | What it is |
|---|---|
| `assets/fiori-horizon.css` | Morning and Evening Horizon tokens only, generated from SAP Theming Base Content 11.36.5: 340 `--sap…` tokens, the 72 font faces (subset `72` plus full-coverage `72full`, fetched only for missing glyphs; jsDelivr, pinned), and kit variables (`--fk-…`) for density, touch, padding, and motion. **Required.** Generated: never edit token values by hand; override a token by redefining it after the kit's CSS (§8). |
| `assets/fiori-horizon-hc.css` | Horizon High Contrast Black and White. Load it **after** `fiori-horizon.css`. **Required** for `data-theme="hcb"` or `"hcw"`, and for `"auto"` to follow the OS Increase Contrast setting; without it those pages get standard colors. |
| `assets/fiori-components.css` | Building blocks (`fk-` classes). Needs `fiori-horizon.css`. |
| `assets/fiori-kit.js` | Sticky offsets per page (WCAG 2.4.11), header toggle, toolbar overflow, live announcements, toast, message box. ~20 KB, no dependencies; watches the DOM, so later-mounted pages work. |
| `assets/fiori-icons.svg` | 89 SAP Horizon icons (SAP-icons-v5, Apache-2.0) as an SVG sprite. |
| `assets/shadcn/` | The kit for React + Tailwind CSS 4 + shadcn/ui: `fiori-shadcn.css`, `horizon-theme.css`, and the `fiori-*.tsx`/`.ts` components. Described in `references/stack-mapping.md` §3, not here. |
| `assets/examples/list-report.html` | A runnable Horizon purchase-order list with search, filters, selection, create, detail, return, delete, export and share. Reloading restores the eight sample orders. See the [workflow and checks](../assets/examples/purchase-orders.md). |
| `scripts/inline-kit.mjs` | Inlines the kit files and only the icons in use into one HTML file (`scripts.md` §5). |
| `scripts/inspect.mjs` | Renders, measures, screenshots; `--mockup` draws the plan (`scripts.md` §1–§4). |

## 2. Set up

**One self-contained HTML file** (a prototype, a mockup, or a deliverable asked for as one file):

1. Write the page with these tags in `<head>`:

   ```html
   <link rel="stylesheet" href="fiori-horizon.css">
   <link rel="stylesheet" href="fiori-horizon-hc.css">   <!-- only for high contrast or data-theme="auto" -->
   <link rel="stylesheet" href="fiori-components.css">
   <script src="fiori-kit.js"></script>
   ```

   Reference icons as `<use href="fiori-icons.svg#fk-icon-add">`.
2. Run `node <skill>/scripts/inline-kit.mjs page.html`. It finds the kit files in the skill's
   `assets/`, replaces the tags with inline code, and embeds only the icons you use. Do not
   read or copy the kit files into your context yourself.
3. Icons chosen in script (for example a status icon picked per row) are not visible in the
   markup. List them once in a comment so they are embedded:
   `<!-- icons: fk-icon-status-positive fk-icon-status-negative -->`.

**React + Tailwind CSS 4 + shadcn/ui:** use the component and theme mappings in the [stack adapter](stack-mapping.md) with the matching files from `assets/shadcn/`.

**A project with a build:** copy the CSS, JS, and SVG files into the project's static assets.
Import the CSS files once at the app root, before the app's own styles, and load
`fiori-kit.js` once. It watches the DOM, so pages, headers, and toolbars that a router or
framework mounts later get the same behavior with no extra calls. In React and Vue, keep the `fk-`
classes in your components. Tailwind can use the tokens directly, for example
`bg-[var(--sapBaseColor)]`, or map them in `theme.extend.colors`.

**Icon sprite location:** `fiori-kit.js` builds icons for the message box, header toggle, and
toolbar overflow. It uses a symbol inlined in the page when there is one; otherwise the sprite
named by `window.FioriKit = { iconSprite: "/static/fiori-icons.svg" }` (set before the script) or
`<script src="…/fiori-kit.js" data-fk-icons="/static/fiori-icons.svg">`, else the sprite the
page already references, else `fiori-icons.svg` next to `fiori-kit.js`.

**Theme and density** are attributes on `<html>`:

| Attribute | Values |
|---|---|
| `data-theme` | `morning` (default, Morning Horizon), `evening` (Evening Horizon), `auto` (follows the OS dark mode and, with `fiori-horizon-hc.css`, Increase Contrast), `hcb` and `hcw` (both need `fiori-horizon-hc.css`) |
| `data-density` | omit it to follow the pointer (fine → compact, coarse → cozy), or force `compact` or `cozy` |

For stronger surface boundaries in the HTML kit, set `<html data-theme="morning" data-surface="enhanced">`. This optional Morning Horizon adaptation gives the page canvas more tonal separation, outlines outer Object Page and List Report blocks, and defines the edges and elevation of Overview cards. Place a block or card grid directly in `fk-page__content`, or a block inside its `fk-section`. A table shares its enclosing block’s edge. Omit `data-surface` for standard Horizon.

On touch devices the kit sets 44px targets and 16px input text automatically (the skill's
standard; see `accessibility-and-devices.md`).

## 3. Page skeleton

```html
<html lang="id" data-theme="morning">
<body>
<header class="fk-shellbar" role="banner"> <p class="fk-shellbar__title">App</p> <div class="fk-shellbar__actions">…</div> </header>
<div class="fk-page" data-header="expanded">            <!-- add fk-page--letterbox for sparse pages -->
  <section class="fk-page__header" aria-label="Page header">
    <div class="fk-page__title-bar">
      <div class="fk-page__heading">
        <nav class="fk-breadcrumbs fk-page__breadcrumbs" aria-label="Breadcrumb"><ol>…</ol></nav>   <!-- optional -->
        <h1 class="fk-page__title" data-level="1">Title</h1>
        <p class="fk-page__subtitle">Subtitle</p>                                                 <!-- optional -->
      </div>
      <div class="fk-page__key-info">…KPI tags or status…</div>                                  <!-- optional -->
      <div class="fk-page__actions">…global actions (Ghost; one Emphasized at most)…</div>
      <p class="fk-page__filter-summary">No filters active</p>                                  <!-- list report -->
    </div>
    <div class="fk-page__header-content" id="hc">…filter bar or facets…</div>                   <!-- optional -->
    <div class="fk-page__toggle"><button type="button" class="fk-btn fk-btn--icon" data-fk-header-toggle aria-controls="hc">
      <svg class="fk-icon" aria-hidden="true"><use href="fiori-icons.svg#fk-icon-slim-arrow-up"></use></svg></button></div>
  </section>
  <main class="fk-page__content">
    <section class="fk-block" aria-labelledby="t1">
      <div class="fk-toolbar" data-fk-overflow><h2 class="fk-toolbar__title fk-title-5" id="t1">Items (8)</h2> …actions… </div>
      …one layout: table, form, or chart…
    </section>
  </main>
  <footer class="fk-page__footer"><div class="fk-toolbar fk-toolbar--end">…Save / Cancel…</div></footer>  <!-- edit/create only -->
</div>
</body>
```

**List report filters on S (phone).** SAP shows no filter bar on phones; the filters are reached
through a filter dialog. Add `fk-hide-s` to `fk-page__header-content` and to `fk-page__toggle`,
put a Ghost button with the active-filter count into `fk-page__actions` with `fk-only-s`
("Filters (2)"), and open a `<dialog class="fk-dialog">` with the same fields. The filter summary
line then stays visible on S. `assets/examples/list-report.html` shows the full pattern.

**Edge-to-edge (`viewport-fit=cover`).** The shell bar reserves the top camera inset; the sticky
page header sticks below it and covers the strip above itself; without a shell bar, a page that is
the first child of its parent starts below the inset. Side insets are physical (left/right) in
LTR and RTL. The footer keeps clear of the side insets in landscape. Full-screen dialogs on S keep
their header and footer clear of the insets.

**Form facet markup.** Every value in `dl.fk-facet__list` has its label as a `<dt>` (WCAG 1.3.1):
`<dl class="fk-facet__list"><dt>Supplier</dt><dd>PT Sumber Wangi</dd><dt>Created By</dt><dd>Dewi Lestari</dd></dl>`.
A single value with a visible title uses `fk-facet__title` + a `<p>`, never a `<dl>` of `<dd>` only.

## 4. Class reference

| Fiori component | Classes and markup |
|---|---|
| Title styles (separate from the tag) | `fk-title-1`…`fk-title-6` (Horizon H1–H6 sizes). The page title uses `fk-page__title`, which is 1.5rem and 1.25rem when collapsed. |
| Text | `fk-text` (line-height 1.5), `fk-text--secondary` (label color), `fk-small` (timestamps and units only), `fk-empty` (shows "–"; add a `fk-sr-only` "Empty" for screen readers) |
| Shell bar | `fk-shellbar`, `__title`, `__subtitle`, `__actions` |
| Dynamic page | `fk-page` (`data-header="expanded\|collapsed"`), `__header`, `__title-bar`, `__heading`, `__breadcrumbs`, `__title`, `__subtitle`, `__key-info`, `__actions`, `__filter-summary`, `__header-content`, `__toggle`, `__content`, `__footer` |
| Content block, section | `fk-block` (white container; its first `fk-toolbar` is sticky), `fk-block--flush` (no padding, for tables), `fk-section`, `fk-section__title` |
| Toolbar | `fk-toolbar`, `fk-toolbar--end`, `__title`, `__spacer`, `__separator`. Overflow: add `data-fk-overflow` and actions that do not fit move into a "More" list (`overflow` icon; label via `data-fk-more-label`, for example `"Lainnya"`). Per action, `data-fk-priority="never\|high\|low\|always"`; Emphasized defaults to `high`. Only buttons and links overflow; fields stay. |
| Button | `fk-btn` (Standard), `fk-btn--emphasized`, `fk-btn--ghost`, `fk-btn--transparent`, `fk-btn--accept`, `fk-btn--reject`, `fk-btn--icon` (icon-only: add `aria-label` and `title`), `aria-pressed="true"` for toggles, `disabled`. Footer message button: `fk-btn fk-btn--transparent fk-message-button--error`. Which type where: see below the table |
| Label, fields | `fk-label` (+ `fk-label--required`), `fk-input`, `fk-textarea`, `fk-select` inside `<span class="fk-select-wrap">`, search `<span class="fk-search"><svg class="fk-icon">…</svg><input class="fk-input" type="search"></span>`, value help `fk-input-group` (input + icon button) |
| Value states | Wrap the field: `<div class="fk-field--error">` (or `--warning`, `--success`, `--information`) with label, input `aria-invalid="true" aria-describedby="m1"`, and `<div class="fk-value-state-message" id="m1"><svg class="fk-icon">…message-error…</svg>Text</div>` |
| Checkbox, radio | `<label class="fk-check"><input type="checkbox"> Text</label>`; groups in `<fieldset class="fk-fieldset"><legend class="fk-label">…</legend>` |
| Form | `fk-form` > `fk-form__title` (H5 style), `fk-form__groups` (1/2/3/4 columns by the form's width) > groups with `fk-form__group-title` (H6) > `fk-form__field` (label above) > input or `fk-form__value` (display mode) |
| Filter bar | `fk-filterbar` (in `fk-page__header-content`, `role="search"`), `fk-filterbar__field`, `fk-filterbar__field--search`, `fk-filterbar__actions` |
| Responsive table | `fk-table-wrap` > `table.fk-table.fk-table--popin` (pops in below 600px of its own width; give every cell after the identifier a `data-label`). In pop-in the header row keeps the Select All checkbox and the identifier column visible; the other column names stay for screen readers; each label sits above its value (SAP Block layout). Cells: `fk-cell--end` (numbers, dates, times), `fk-table__select` (first column, holds the Select All checkbox in `<thead>`), `fk-table__nav` (put an `<a>` with an `aria-label` and the chevron icon with `fk-icon--mirror` in it: the keyboard path for row navigation). Rows: `aria-selected="true"`, `fk-row--nav`, group header `fk-table__group-header`. Wide grid-like tables: `fk-table-scroll` (`tabindex="0" role="region" aria-label`) |
| Object display | `fk-object-identifier` > `__title` (bold name or link) + `__text` (ID); `fk-object-number` (+ `__unit`, `--plain` for non-key numbers, `--large` for header facets, `--negative/--critical/--positive/--information`); `fk-object-status--negative/--critical/--positive/--information` (+ icon; `--large` in facets); `fk-object-marker` |
| Header facets, KPI tags | `fk-facets` > `fk-facet` > `fk-facet__title` + value; form facet `dl.fk-facet__list`; KPI tags `fk-kpi-tag` (+ semantic modifiers; worklist and analytical list page only) |
| Tabs, anchor bar | `fk-tabs` > `fk-tab` (`role="tab" aria-selected` for tabs; links with `aria-current="location"` for an anchor bar) |
| Breadcrumbs | `nav.fk-breadcrumbs` > `ol` > `li` > `a` (last item `aria-current="page"`) |
| Message strip | `div.fk-message-strip(--error\|--warning\|--success)` with icon, `__text`, optional close `fk-btn--transparent fk-btn--icon` |
| Illustrated message (empty state) | `fk-illustrated-message` > `__icon` (an SVG icon stands in for SAP illustrations), `__title`, `__text`, `__actions` |
| Dialog, message box | `<dialog class="fk-dialog">` > `__header`, `__content`, `__footer` (a `<form method="dialog">` between the dialog and these parts is fine); message box: `fk-dialog--message fk-dialog--warning` (or `FioriKit.confirm`). Dialogs go full screen on S except message boxes; the footer stays at the bottom |
| Popover | `fk-popover` (works with the `popover` attribute) |
| Toast | `FioriKit.toast(text)` (success confirmations only) |
| Busy, skeleton | `<span class="fk-busy" role="progressbar" aria-label="Loading"><span></span><span></span><span></span></span>`, `fk-skeleton` blocks |
| Overview page cards | `fk-cards` > `fk-card` > `fk-card__header` (a link or button when it navigates) > `__title`, `__subtitle`, `__kpi`; `fk-card__content` |
| Avatar | `fk-avatar` (`--square`) |
| Utilities | `fk-sr-only`, `fk-tabular`, `fk-text-end`, `fk-icon`, `fk-icon--mirror` (mirror in RTL: arrows that point in the reading direction), `fk-hide-s` / `fk-only-s` (hide on, or show only on, phones below 600px) |

**Button types by place** (SAP toolbar guidelines):

| Place | Primary action | Secondary actions | Negative path (*Cancel*) | Semantic |
|---|---|---|---|---|
| Header and footer toolbars | `fk-btn--emphasized` | `fk-btn--ghost` | `fk-btn--transparent` | `fk-btn--accept` / `--reject` (text only) |
| Content toolbars (table, form, chart) | `fk-btn--emphasized`, or `fk-btn--ghost` when the page already has its primary action | `fk-btn--transparent` | `fk-btn--transparent` | – |

Ghost has no tokens of its own in the Theming Base Content package. The kit follows SAPUI5's
Horizon `ButtonType.Ghost` in bars: `--sapButton_BorderColor` border, `--sapButton_TextColor`
text, `--sapButton_Lite_Background` (transparent) background, and the Standard hover and down
tokens (`--sapButton_Hover_*`, `--sapButton_Active_*`).

## 5. Icons

`<svg class="fk-icon" aria-hidden="true"><use href="fiori-icons.svg#fk-icon-NAME"></use></svg>`.
Decorative icons are `aria-hidden`; the button or text around them carries the name. Available
names:

add, delete, edit, copy, search, filter, sort, sort-ascending, sort-descending, action-settings,
settings, excel-attachment (export to spreadsheet), download, upload, print, share,
navigation-right-arrow, navigation-left-arrow, slim-arrow-down/up/left/right, decline (close),
accept, error, message-error, message-warning, message-success, message-information, alert,
sys-cancel, sys-enter-2, status-positive, status-critical, status-negative, status-inactive,
information, warning, overflow, calendar, value-help, refresh, full-screen, exit-full-screen,
menu2, home, person-placeholder, employee, bell, pushpin-off, pushpin-on, locked, unlocked,
favorite, unfavorite, flag, save, undo, redo, hint, question-mark, nav-back, show, hide, arrow-top,
arrow-bottom (Move Up/Down instead of dragging), expand, collapse, add-filter, clear-filter,
table-view, bar-chart, line-chart, pie-chart, trend-up, trend-down, attachment, document, cart,
shipping-status, customer, product, money-bills, group-2, log, drop-down-list, multi-select, less,
zoom-in.

Object status icons: positive `status-positive`, critical `status-critical`, negative
`status-negative`, information `information`. Message strips and value states use
`message-success`, `message-warning`, `message-error`, `message-information`.

**Right-to-left.** Add `fk-icon--mirror` to icons that point in the reading direction:
`nav-back`, `navigation-left-arrow`/`-right-arrow`, `slim-arrow-left`/`-right`, `undo`, `redo`.
Symbols marked `data-ltr="true"` in the sprite (SAP's `ltr` flag: `search`, `accept`,
`question-mark`, `calendar`, …) keep their drawing in RTL; never mirror them.

## 6. Script API (`fiori-kit.js`)

- **Sticky offsets:** automatic, per page. Each `.fk-page` gets `--fk-sticky-top` and
  `--fk-sticky-bottom` from its own sticky header and footer (`:root` gets the values of the page
  that scrolls with the document). A page inside its own scroll container (for example a flexible
  column layout column) also gets `scroll-padding` on that container. Each `.fk-block` gets the
  real height of its sticky toolbar (`--fk-toolbar-h`, which grows when the toolbar wraps), each
  `.fk-table` the height of its sticky column headers (`--fk-thead-h`), and controls under them
  keep a matching `scroll-margin`. So keyboard focus is never hidden (WCAG 2.4.11).
- **Tall headers scroll away:** a page header taller than 60% of the visible height (a phone, a
  short window, 400% zoom) gets `data-fk-scrolls` and scrolls with the content instead of sticking,
  as Fiori stops pinning a header above 60% of the screen (WCAG 1.4.10, 2.4.11). The collapse
  button sits inside the header, on its bottom edge, so it never covers the anchor bar or a
  toolbar below it (WCAG 2.5.8).
- **Wide tables in a flush block:** when a table is wider than its `fk-block--flush` (zoom, many
  columns, inputs in cells), the block gets `data-fk-wide` and scrolls sideways instead of
  clipping; its column headers then stop sticking (WCAG 1.4.4, 1.4.10). For a table that is
  always wider than the screen, use `fk-table-scroll` instead.
- **Status colors on hovered and selected rows:** inside `.fk-table` rows the kit moves the
  semantic text colors toward the row text color (`--fk-status-push`: 25%, 100% in the
  high-contrast themes), so status text keeps 4.5:1 on hover and selection fills (WCAG 1.4.3).
  Status classes and your own rules that use `var(--sap*TextColor)` get this automatically;
  never hard-code a status color inside a row.
- **`FioriKit.busy(container, on)`:** locks a form, dialog, or page section while a save or
  decision runs, without losing focus (WCAG 2.4.3): `aria-busy="true"` on the container, text
  fields read-only, buttons and selection controls `aria-disabled="true"`, and presses, Enter,
  submits, and changes inside it ignored. `FioriKit.busy(container, false)` restores every
  earlier state (a field that was read-only before stays read-only). Use it instead of
  `disabled`, which drops focus from the pressed Save button to the page. Pair it with a busy
  indicator after about 1 s and unlock only when the outcome is known.
- **Focus in toolbars:** re-measuring the overflow never drops focus; a focused action that moves
  into the "More" list hands focus to the "More" button (WCAG 2.4.3).
- **Header toggle:** a button with `data-fk-header-toggle` inside `.fk-page` toggles
  `data-header` (do not also toggle it in your own handler). It updates `aria-expanded`, its label
  ("Expand Header" / "Collapse Header"; override with `data-expand-label` and
  `data-collapse-label` in the UI language), and its icon, also when the app sets `data-header`.
  The header collapses only through this toggle or `data-header`: there is no snap on scroll and no
  pin. Build those yourself when the page needs them, or say in the report that they are missing.
- **Toolbar overflow:** `.fk-toolbar[data-fk-overflow]` (see the class reference). The "More"
  list repeats each hidden action and clicks the original, so the original's handlers run.
- **`FioriKit.refresh()`:** re-measure and re-scan now. Rarely needed: the kit already reacts to
  resizes and DOM changes. (`FioriKit.syncSticky()` is the older name.)
- **`FioriKit.announce(text)`:** a polite announcement through one live region that exists from
  start-up, for result counts, saves, and deletions.
- **`FioriKit.toast(text, ms)`:** call this in the success handler when SAP calls for a toast. Its shipped style uses `--sapBaseColor` text on an opaque `--sapTextColor` surface. The toast is announced through the same live region. It
  stays while hovered or focused. Ctrl+Shift+M moves focus to it (again: closes it); Escape
  closes it; focus returns to where it was.
- **`FioriKit.confirm({ title, text, confirmText, cancelText, state, icon, focusConfirm })`:**
  returns a Promise of true or false.
  - Use verbs in the UI language, for example `confirmText: "Hapus"`, never "OK".
  - Focus starts on Cancel unless `focusConfirm` is set, and returns to the opener afterwards.
  - `cancelText: false` gives a one-button message box (for example `state: "information"`).
  - `icon` is a kit icon name; other values are ignored. All text is set as text, never as HTML.
- **`FioriKit.icon(name)`** returns an `<svg class="fk-icon" aria-hidden="true">` element for a
  kit icon; **`FioriKit.iconHref(name)`** returns its `href` (see "Icon sprite location").

## 7. Mockup marks and the inspector

- Mark the planned hierarchy with `data-level="1"`…`"4"` on the elements named in the page plan,
  at least the L1 title and the L2 main block and primary action.
- The kit's `fk-btn--*` classes tell the inspector the button types. On a non-kit button, declare
  the type with `data-button="emphasized|standard|ghost|transparent|accept|reject|attention"`.
- The commands (`inspect.mjs --mockup`, `inspect.mjs`, `inline-kit.mjs`), their flags, outputs,
  exit codes, and how to read a report: `scripts.md`.

## 8. Extending the kit

- Build a missing component from tokens (`var(--sap…)`), never from raw hex values, and follow
  the kit's patterns:
  - the density variables `--fk-control-height`, `--fk-row-height`, and `--fk-target-min`;
  - hover styles inside `@media (hover: hover)`;
  - logical properties (`inline-start`/`inline-end`) for right-to-left layouts (safe-area
    insets are the exception: they are physical, so use `padding-left`/`padding-right` with them);
  - a visible boundary in Windows forced colors: anything drawn only with a background or a
    shadow gets a system-color border inside `@media (forced-colors: active)`;
  - focus rings that stay visible: inside a clipping or scrolling container, use an inset ring
    (`outline-offset: -0.125rem`).
- Status text uses `--sap*TextColor`. `--sap*ElementColor` is for icons and borders only.
- Scope token overrides for an explicitly approved deviation to the affected surface and document the decision.
