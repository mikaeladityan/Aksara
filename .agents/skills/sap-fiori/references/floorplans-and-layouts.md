# Floorplans and Page Layouts

Use this file to fill a floorplan's header, content, and footer, and make the page work at every screen size. To pick a floorplan, use `page-catalog.md`.

## Contents

- Layout vs. floorplan
- Choose a floorplan
- List report
- Worklist
- Analytical list page
- Object page
- Initial page
- Overview page
- Wizard
- Dynamic page and page header
- Flexible column layout
- Other layouts
- Responsive vs. adaptive

## Layout vs. floorplan

- Layout = page skeleton. Standard: the dynamic page (header with title and collapsible content, content area, optional footer toolbar).
- Floorplan = fixed set of UI elements in that skeleton for one use case. Build it into the whole dynamic page; never put a floorplan inside the content area only.
- Full screen shows one page at a time. Flexible column layout shows up to three pages side by side for list-detail.
- Initial page and object page use only the dynamic page header; list report, worklist, analytical list page, overview page, and wizard use the full dynamic page.

Source: [Floorplan Overview](docs/page-types/floorplan-overview.md), [Dynamic Page Layout](docs/page-types/page-layouts/dynamic-page-layout.md)

## Choose a floorplan

The goal → page type table is in `page-catalog.md` §1, with casual phrasings in §2. Each blueprint
(`blueprints/<type>.md`) opens with its "Use when" and "Do not use when" lines, which name the page
type to use instead.

## List report

- Header title: page title or page variant (mandatory), filter summary when collapsed, header toolbar with non-finalizing global actions. Header content: filter bar (mandatory). Expand/collapse (mandatory), pin (optional).
- Content: optional title, text-only tab bar, or select; one table/chart toolbar per tab; tables and/or charts. Footer only for the message button when messages exist.
- Filter summary: `No filters active`, `1 filter active: X`, `n filters active: A, B, …` (up to five, then ellipsis).
- Prefer live update. Use a Go button only for load performance problems; then show busy tables and gray out stale content. Filter bar must always match the shown content. Mandatory filters get defaults.
- Header on start (sources differ; this file follows the per-size table, the more specific rule): no query has run → expanded at every size; data already loaded → collapsed on S and M, expanded on L and XL. The floorplan page alone says "otherwise collapse" at every size ([List Report](docs/page-types/floorplans/list-report-floorplan-sap-fiori-element.md)); the per-size table is in [List Report Header](docs/discover/frameworks/sap-fiori-elements/list-report/list-report-header-sap-fiori-elements.md). When the content has its own scrollbar (a grid, analytical, or tree table, or any other content that scrolls by itself): no snap on scroll or pin, show "Show Filters / Hide Filters" instead.
- Views: segmented button up to 3 views, select for more or a dynamic count (shared sort, group, actions). Tabs when views keep own state or actions, or for different object types.
- Tab bar, table toolbar, column headers are sticky. Table toolbar: title with count, settings button; no extra filters.
- Keep Add/Create enabled; disable selection-dependent actions without selection; hide unusable actions. Line item actions: frequent tasks only, hide instead of disable. A create dialog is recommended for fewer than 8 required fields (object handling: a dialog is an option for about 8 fields or fewer).
- Empty table text says why and what to do ("To start, set the relevant filters.").
- Mistakes: loading with no data; table-level variants instead of one page variant; finalizing actions in the header toolbar; icons in tabs.

Source: [List Report](docs/page-types/floorplans/list-report-floorplan-sap-fiori-element.md), [List Report Header (Fiori elements)](docs/discover/frameworks/sap-fiori-elements/list-report/list-report-header-sap-fiori-elements.md)

## Worklist

- Header title only (no header content, no expand/collapse or pin): title or page variant, optional KPIs, header toolbar. Content: optional tab bar (filter with counts), one table. Optional footer for finalizing actions and messages.
- Variants: simple, with tabs, with KPI tags. One footer for all tabs; each tab has its own table toolbar. Sticky tab bar, toolbar, column headers.
- After completing a task entered from the worklist, restore that list and confirm the outcome. Remove the item or move it to Completed as the lifecycle requires. For entry from a notification, provide a route based on the recipient’s next task.

Source: [Worklist](docs/page-types/floorplans/work-list.md)

## Analytical list page

- Header (expanded on launch): page variant, up to 3 KPI tags (independent of filters, open a KPI card), "Adapt Filters (x)" (in the collapsed header only in live mode), filter area. Filter type switch (visual vs. compact) is mandatory, shown only when expanded.
- Content: hybrid (chart + table), chart-only, table-only. Always all three; no tabs.
- Every visual filter has a compact twin; one measure per dimension; visual filters react to each other; same update mode in both bars, live by default. Line chart for time, bar for categories, donut for part-of-whole.
- KPIs need size L or more (FCL column at least M). Size S: chart-only and table-only with a responsive table.

Source: [Analytical List Page](docs/page-types/floorplans/analytical-list-page.md)

## Object page

- Header: breadcrumbs (drilldown within the object), title (mandatory), subtitle below, object marker, facets (form, plain text 320 px default, image via avatar, key value, micro chart, progress, rating), global actions. Expanded on load in display mode. Keep it small.
- Navigation: anchor bar (default; scrolls; overflow menu; dropdown on small screens) or tabs (one section at a time; for complex sections and long tables). Title case, text only.
- Sections hold only subsections. Subsections hold content (form, table, or chart), optional mixable related content, optional toolbar, Show More / Show Less. One subsection is promoted to section title. Single table: same title as subsection, with count.
- Forms: one subsection per form (recommended), top-aligned labels. Object page form columns S/M/L/XL: default 1/2/3/4, extended 1/3/4/6 (short label-value pairs). Forms outside the object page follow [Form](docs/ui-elements/form.md) (column layout max 1/2/3/6, driven by the form's width).
- Tables: up to 20 items direct; up to 100 a More button (show 10, max 20), but only up to 50 when the page has more than one table; more than 50–100 but under 200: tab navigation, with the scroll-to-load table as the only or last element in its tab; over 200 a 10-item preview plus a link to a full page. Max 4 grid tables with anchors. Analytical and tree tables only one per tab. No panels.
- Footer (sticky): edit/create always Create or Save plus Discard Draft or Cancel ("Save and Submit" for combined). Display: finalizing actions in footer only when the whole page must be reviewed (Approve/Reject); else header toolbar.
- Same layout in display and edit. Editable header content goes to a temporary "Header" section (global edit) or dialog/subpage (partial edit). Objects or subobjects with about 8 fields or fewer: you can use a dialog (or inline). Create mode title "New <Object>" (a create page is an object page in create mode).
- Header actions: text for business, icons only for generic (Share); most important left.
- Mistakes: overloaded header; object data in side content; display-mode edits with critical impact; stacked message strips.

Source: [Object Page](docs/page-types/floorplans/object-page.md), [Object Page Content Area](docs/discover/frameworks/sap-fiori-elements/object-page/object-page-content-area-sap-fiori-elements.md), [Object Page Footer Bar](docs/discover/frameworks/sap-fiori-elements/object-page/object-page-footer-bar-sap-fiori-elements.md), [Page Header](docs/page-types/page-layouts/page-header.md)

## Initial page

- Object page whose title is one input field with value help and live search. Header starts collapsed, expands when an object is found; input stays visible. Focus the input on load if the page offers no other actions. Multiple hits: value help dialog. Input width fits the longest value plus translation room; never full width except on phones.

Source: [Initial Page](docs/page-types/floorplans/initial-page-floorplan.md)

## Overview page

- Header: page variant + filter bar, text + filter bar, or text only. Live update; starts collapsed.
- Cards only, never tiles. 1:1 with its app, never combined with other floorplans. Sits between launchpad home and target apps.
- Card: header (title max 3 lines, subtitle 1 line, counter "5 of 40") navigates to the parent app; content; no editable fields. Types: analytical, list, bar chart list, link list, table, stack/quick view, custom (only if no standard card fits).
- Fixed layout: 1 rem gap, min 20 rem width, columns 20 or 25 rem, Z-flow. Columns: phone 1, tablet portrait 2, laptop 3, large desktop 4, extended monitor 5 (max). Max 5 standard or 3 extended list items; table card max 3 x 3.
- Resizable layout: 1 rem rows, 20 rem column steps, no resizing on mobile. Columns: <656 px 1; 656–975 px 2; 976–1359 px 3; 1360–1679 px 4; 1680–1999 px 5; >2000 px 6+.

Source: [Overview Page](docs/page-types/floorplans/overview-page.md), [Cards](docs/page-types/floorplans/overview-page-ovp/overview-page-card.md), [Fixed Card Layout](docs/page-types/floorplans/overview-page-ovp/overview-page-fixed-card-layout.md), [Resizable Card Layout](docs/page-types/floorplans/overview-page-ovp/resizable-card-layout-overview-page.md)

## Wizard

- 3 to 8 steps; walkthrough plus summary; progress bar under the header; fixed title ("New Customer"). Anchor mode: Next Step below content. Tab mode: Next/Previous Step in the footer. Last Next Step becomes "Review"; Create or Save sits on the summary.

Source: [Wizard](docs/ui-elements/wizard.md)

## Dynamic page and page header

- Title bar (always visible): title (text, link, page variant, or input), subtitle below, breadcrumbs above, key information middle-left, global actions right, layout actions.
- Header content collapses by snap on scroll, snap on click, and pin (all on by default). No header content: no expand/collapse.
- Generic default: start expanded; always expanded when no query has run. Floorplan exceptions: list report collapses on S and M once data has loaded (stays expanded on L and XL); overview page and initial page start collapsed.
- No pin on size S, when the header would exceed 60% of the screen, or without page scrolling.
- Never remove or disable global actions when collapsed. Overflow goes right to left. Close and Full Screen never overflow, stay rightmost.
- Layout actions: page width below 1280 px, own row above global actions; 1280 px or more, same row.
- Title/subtitle truncate when collapsed (max 2 lines), wrap when expanded. Phones: summary line instead of collapsed header.
- Every page needs one static heading (visually hidden if needed); a variant selector does not count. List titles: plural type ("Purchase Orders"). Object titles: name or ID, typed if unclear ("Order: A100201").
- Semantic page (sap.f.SemanticPage): dynamic page with predefined slots; recommended for freestyle pages. Footer: message button left, draft indicator and finalizing actions right. For little content, use a dialog.

Source: [Dynamic Page Layout](docs/page-types/page-layouts/dynamic-page-layout.md), [Page Header](docs/page-types/page-layouts/page-header.md), [Semantic Page](docs/page-types/page-layouts/semantic-page.md)

## Flexible column layout

- For list-detail(-detail) drilldown only. Not for side panels (use side content), dashboards, multiple instances, one split object, or hosting an overview page.
- Ratios: 33:67 or 67:33; 25:25:50, 25:50:25, 50:25:25. Users drag the splitter.
- L/XL up to 3 columns; M max 2 visible (switch 1-2 / 2-3); S one column (the rightmost).
- Start with 1 column (2 if needed; then S shows the first). Never start with 3 or show an empty detail column.
- Full Screen and Close sit in the last column, never overflow; no Full Screen on S. Back never reopens closed columns. Pages beyond 3 open full screen.
- Each column scrolls alone and has its own footer; no shared header; dialogs center on the screen; no letterboxing; breadcrumbs only with one visible column. One "navigated" marker per page.

Source: [Flexible Column Layout](docs/page-types/page-layouts/flexible-column-layout.md), [Flexible Column Layout (Web Component)](docs/page-types/page-layouts/flexible-column-layout-web-component.md)

## Other layouts

- Multi-instance: selected objects open as tabs ("Open in Tabs (3)"), each an object page. Titles truncate after 25 characters; asterisk = unsaved; warn on close or leave.
- Letterboxing: max 1280 px. On for little or non-stretchable content; off for dense data. Do not toggle between pages users switch often.
- Flexible grid: CSS grid for card-like content, not editable or large lists. Z-flow default. Avoid fixed column counts and deep nesting.
- Responsive spacing: padding and margins scale by size class.

Source: [Multi-Instance](docs/page-types/page-layouts/multi-instance-handling-floorplan.md), [Letterboxing](docs/page-types/page-layouts/letter-boxing.md), [Flexible Grid](docs/page-types/page-layouts/flexible-grid.md), [Spacing](docs/page-types/page-layouts/spacing.md)

## Responsive vs. adaptive

- Run on desktop, tablet, and phone. Responsive when features fit all devices; adaptive (reduced design per device) when not. Mix both. Design mobile first.
- Grid, analytical, tree tables: desktop and tablet only; give phones a reduced app.
- Desktop: compact density; filter bar expanded or collapsed by default (list report: see the start rule in its section). Tablet: cozy, filter bar collapsed. Phone: filter bar behind a filter dialog; columns move to pop-ins.

| Size | Width | Changes |
|---|---|---|
| S | ≤599 px | 1 FCL column, no pin, summary line, anchor dropdown, object page forms 1 column, no ALP KPIs, list header collapsed if data loads |
| M | 600–1023 px | FCL 2 visible, object page forms 2 (3), no ALP KPIs, list header collapsed if data loads |
| L | 1024–1439 px | FCL 3 columns, object page forms 3 (4), list header expanded (with or without data) |
| XL | ≥1440 px | Object page forms 4 (6), list header expanded |

Source: [Responsive vs. Adaptive](docs/discover/sap-design-system/vision-and-mission/responsiveness-adaptiveness.md), [Spacing](docs/page-types/page-layouts/spacing.md), [List Report Header](docs/discover/frameworks/sap-fiori-elements/list-report/list-report-header-sap-fiori-elements.md)
