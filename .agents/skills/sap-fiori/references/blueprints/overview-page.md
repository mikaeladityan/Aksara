# Overview Page blueprint

A role-based entry page that shows the key tasks and information of one role as cards, so the user can view, filter, and react without switching apps.

**Use when:** one role needs content from at least two apps on one page, in different formats (chart, list, table), with at least three cards that are not all the same type. Typical requests: "bikin dashboard untuk manajer gudang", "halaman ringkasan untuk tim procurement", "role dashboard with KPIs and open tasks", "landing page for sales managers".
**Do not use when:** one object only → object page; one app with fewer than three cards → object page; users only launch apps, or a birds-eye view is enough → launchpad home page (tiles); find and act on items of one large data set → list report; analyze, drill down, and act on one page → analytical list page; list → detail drilldown → flexible column layout.

Sources: [Overview Page](../docs/page-types/floorplans/overview-page.md), [When to Use Which Floorplan](../docs/page-types/floorplans/when-to-use-which-floorplan.md), [Flexible Column Layout](../docs/page-types/page-layouts/flexible-column-layout.md)

Sections: 1 Zones · 2 Hierarchy plan · 3 Components · 4 Actions · 5 States and messages · 6 Titles and text · 7 Responsive and density · 8 Accessibility · 9 Common mistakes · 10 Mockup checklist

## 1. Zones

See the [desktop example](../web/visuals.md#overview-page).

```text
+------------------------------------------------------------------------------+
| Shell bar (app title, user menu → Manage Cards)                              |
+------------------------------------------------------------------------------+
| Warehouse Overview [Standard v]                                   [Share]    |  header title (sticky)
| Plant [   v]  Storage Type [   v]  Period [   v]    Adapt Filters (2)        |  header content (starts collapsed)
|                                                             [^] [pin]        |  header features
+------------------------------------------------------------------------------+
| +-Open Deliveries--+ +-Stock Value------+ +-Overdue Picks----+ +-Links-----+ |
| | 5 of 40          | | 1.2M EUR ↑ T:1.1M| | 3 of 12          | | Apps      | |
| | list (≤5 items)  | | column chart     | | table 3 x 3      | | ≤6 links  | |
| +------------------+ +------------------+ +------------------+ +-----------+ |
| +-Approvals (stack)+ +-Returns by Reason+   Z-flow: left → right, next row   |
+------------------------------------------------------------------------------+
```

- **Header title (mandatory):** page title as text or variant management (default variant 1). Header toolbar: Share menu (Send Email, Save as Tile).
- **Header content (optional):** smart filter bar in live update mode, no Go button. Starts **collapsed**, because the cards already show content. Variant 3 (text title only) has no header content and no expand/collapse.
- **Header features:** expand/collapse and pin, only when header content exists.
- **Content (mandatory):** cards only, in a fixed or resizable card layout. Never tiles, never integration cards, never another floorplan.
- **Footer:** none defined by the floorplan; only quick view cards (in the object stream) have a card footer with actions.
- **Manage Cards:** in the user actions menu; a dialog with one switch per card and Restore.

Sources: [Overview Page](../docs/page-types/floorplans/overview-page.md), [Dynamic Page Layout](../docs/page-types/page-layouts/dynamic-page-layout.md), [Header Toolbar](../docs/ui-elements/header-toolbar.md)

## 2. Hierarchy plan

| Level | Element | Fiori means (position, title style/heading level, object display, color token, action type) |
|---|---|---|
| L1 | Page title, noun-based ("Warehouse Overview") | Header title bar, top left; static `h1` (add a visually hidden `h1` when the visible title is variant management). No KPI tags or number row in the header: KPI tags belong to the analytical list page and worklist only |
| L2 | The 1–2 cards the role needs first, often an analytical card with a KPI header | First positions of the Z-flow (top left); larger initial size in the resizable layout; KPI value in a semantic color with trend arrow and target/deviation; card title `h2`. No emphasized button: the floorplan has no page-level primary action |
| L3 | Other cards, filter bar, counters, view switches, quick view actions | Deliberate card order, related cards side by side; filter bar in the collapsed header; counter right-aligned in the card header; card actions only on quick view cards |
| L4 | Card subtitles, units and currency, relative dates, axis labels, secondary list text | `sapContent_LabelColor`; small text only for timestamps and units; short number format (1K); no axis titles (the chart title describes the axes) |

- **Variant 3 (text title, no filters):** L3 loses the filter bar; L1 is the title alone.
- **Resizable layout:** size signals importance. Give L2 cards the larger initial size; never start with mini headers only.
- **Approval-heavy role:** a stack card can be L2; its quick view cards carry the Approve/Reject pair.
- **Several main tasks:** one overview app per task instead of one crowded page.
- **Project overview with a focus switch:** plan the first task and data scope in each focus before ordering
  cards. See the [worked example in Dashboards](../dashboard.md#worked-example-an-overview-with-several-focuses).

Sources: [Overview Page – Top Tips](../docs/page-types/floorplans/overview-page.md), [Visual Hierarchy](../visual-hierarchy.md), [Analytical Card](../docs/ui-elements/analytical-card.md), [Dynamic Page Layout](../docs/page-types/page-layouts/dynamic-page-layout.md), [Page Header](../docs/page-types/page-layouts/page-header.md), [Resizable Card Layout](../docs/page-types/floorplans/overview-page-ovp/resizable-card-layout-overview-page.md)

## 3. Components

| Need | Component | Notes / do not use when |
|---|---|---|
| Card header (all cards) | Standard header: title (mandatory), subtitle (optional), counter "5 of 40" | Whole header navigates to the parent app when the card has a navigation target (never on a link list card, and not on an analytical card in "no navigation" mode). Counter hidden when all items fit, on load issues, or with no items. Overflow menu: Refresh (this card only), Add Card to My Home |
| A KPI with target and trend | Analytical card with **KPI header** | Title; subtitle mandatory, unit at its end; KPI value (mandatory, semantic color); trend arrow, %, value selection info (optional); sorting info (mandatory); filters (optional); target and deviation (mandatory) |
| Trend over time / values by category | Analytical card: line, column, stacked column, vertical bullet, combined, waterfall | Fixed layout: up to 4 data points or 2 series. Time series → time axis. Line: ≤4 lines, one unit |
| Part of a whole | Analytical card: donut | Max 4 sections (merge the rest into *Other*); not for negative/zero values or over time |
| Correlation of 2 or 3 measures | Analytical card: scatter (2) or bubble (3) | 1–2 series |
| Items to open or watch | List card | Standard item (3 data, ≤5 items) or extended item (≤6 data, ≤3 items); one item type per card; rows open the item in the same parent app |
| Ranked values per item | Bar chart list card (comparison micro chart) | ≤5 standard/condensed or ≤3 extended items; negative values and semantic colors allowed |
| Compact comparison grid | Table card | Max 3 columns × 3 rows, ≤3 text lines per row; smart links only if they add value |
| Links to apps, people, resources | Link list card (list or image variant) | List: ≤6 links in the fixed layout, icons on every link or none; image variant uses a carousel |
| Act on items without leaving | Stack card → object stream → quick view cards | Max 20 cards, then a placeholder card; quick view cards only inside the object stream |
| Several perspectives on one topic | View switch (select at the top of the card content) | Analytical, list, bar chart list, table cards; only views with a common denominator |
| Nothing standard fits | Custom card | Only if no standard card covers the need **in any way** |
| Filter all cards | Smart filter bar, live update | Preset mandatory filters; no Go button |
| Never | Tiles, integration cards, editable fields on cards | Tiles belong to the launchpad home page |

Sources: [Cards](../docs/page-types/floorplans/overview-page-ovp/overview-page-card.md), [Analytical Card](../docs/ui-elements/analytical-card.md), [List Card](../docs/page-types/floorplans/overview-page-ovp/cards/overview-page-list-cards.md), [Table Card](../docs/page-types/floorplans/overview-page-ovp/cards/overview-page-table-card.md), [Stack Card | Quick View Card](../docs/page-types/floorplans/overview-page-ovp/cards/overview-page-stack-card-quick-view-card.md), [Fixed Card Layout](../docs/page-types/floorplans/overview-page-ovp/overview-page-fixed-card-layout.md), [Filter Bar](../docs/ui-elements/filter-bar.md)

## 4. Actions

| Toolbar / place | Action | Button type | Enabled / visible rule | Order |
|---|---|---|---|---|
| Header toolbar | Share (menu: Send Email, Save as Tile) | Ghost, icon-only, tooltip "Share" | Always; never in the overflow | Rightmost global action |
| Header features | Expand Header / Collapse Header, Pin Header | Built-in icon buttons with tooltips | Only with header content; no pin on S or when the header exceeds 60% of the screen | Below the header content |
| Card header | Open parent app | Whole header is the navigation area (link), not a button | Only when the card has a navigation target; none on link list cards and analytical cards in "no navigation" mode (then the header is a plain heading, not a link) | — |
| Card header overflow | Refresh, Add Card to My Home | Transparent, icon-only, tooltip and accessible name | Always | In the card header |
| Card content | Open item, data point, link | Row / data point / link navigation | Analytical: header and data points (default), header only, or none | — |
| Quick view card footer | Business actions (Approve, Reject, Forward) | Accept/Reject for a decision pair, otherwise Transparent; text only, verb first | Max 6, right-aligned, rest in overflow; only actions needed in context | Most used first |
| Object stream | Close | Transparent | Always | Top right |
| Manage Cards dialog | Show/hide per card; Restore (default setup) | Switch per card; Restore Standard; a lone closing action Transparent (dialog rule) | Always | — |

- No emphasized button on this page. Function import actions without input run at once and remove the card from the object stream; with input, open a dialog over the card (full screen dialog on phones).

Sources: [Overview Page](../docs/page-types/floorplans/overview-page.md), [Header Toolbar](../docs/ui-elements/header-toolbar.md), [Toolbar Overview](../docs/ui-elements/toolbar-overview.md), [Action Placement](../docs/foundations/best-practices/global-patterns/action-placement.md), [Cards](../docs/page-types/floorplans/overview-page-ovp/overview-page-card.md), [Analytical Card – Navigation](../docs/ui-elements/analytical-card.md), [Stack Card | Quick View Card](../docs/page-types/floorplans/overview-page-ovp/cards/overview-page-stack-card-quick-view-card.md), [Dialog](../docs/ui-elements/dialog.md), [Dynamic Page Layout](../docs/page-types/page-layouts/dynamic-page-layout.md)

## 5. States and messages

For KPI values, counts, and charts the role monitors or decides from, [Dashboards](../dashboard.md) §4, a skill
standard, adds what this table leaves open (old data, a failed refresh, late answers). This table wins where they differ.

| Situation | What to show | Text pattern |
|---|---|---|
| App launch | Overview page skeleton (placeholder loading); remove it when the first card has loaded | — |
| Cards still loading | Per card: card frame with header, content placeholder; busy indicator only after ~1 s, on the card, never the page | — |
| Filter changed (live) | Cards refresh in place; announce the update in a live region | "Cards updated." |
| Card has no items for the filter | No counter; short text in the card content; illustration only on medium-size cards or larger (illustrated message XS/S) | "No open deliveries. Try changing the filter settings." |
| Card failed to load | No counter; message in the card content with a fix; Refresh in the card overflow | "Deliveries couldn't be loaded. Refresh the card or try again later." |
| Empty object stream | Stack count shows 0; stack link inactive | — |
| Quick view action succeeded | Card leaves the object stream; message toast | "Leave request approved" |
| Quick view action failed | Message box with plain-language text and a fix (overwrite the default text) | "The leave request couldn't be approved. <Reason>. <Fix>." |
| Auto refresh | Refresh all cards at once; prefer long intervals (short ones disrupt) | — |

Sources: [Placeholder Loading](../docs/ui-elements/placeholder-loading.md), [Busy Handling](../docs/foundations/best-practices/ui-elements/busy-handling.md), [Cards](../docs/page-types/floorplans/overview-page-ovp/overview-page-card.md), [Empty States](../docs/foundations/best-practices/global-patterns/designing-for-empty-states.md), [Illustrated Message](../docs/ui-elements/illustrated-message.md), [Stack Card | Quick View Card](../docs/page-types/floorplans/overview-page-ovp/cards/overview-page-stack-card-quick-view-card.md), [Invisible Message](../docs/ui-elements/invisible-message.md), [UX Writing](../ux-writing.md)

## 6. Titles and text

- **Page title:** noun-based, same text as the launchpad tile ("Procurement Center"); "Overview" is fine, "Overview Page" is not. `h1`.
- **Card title:** required; the card's point of view in one or two words; aim for one line, max two (truncates after three). Same pattern on every card. `h2` on every card, no skipped level.
- **Card subtitle:** optional qualifier, explanation, or status; truncates after one line (the analytical card allows two). Several qualifiers → commas. Amounts → "(<Unit> <Currency>)", currency last after "|", never "in EUR".
- **Counter:** "[Items on Card] of [Total Items]", "5 of 40"; scaling factor above 1000; never truncated.
- **Chart title:** always visible, built from measure and dimension ("Revenue by Quarter"); axis labels abbreviated (Jan, Q1), never at 45°.
- **Formats on cards:** dates relative ("Today") or medium; times short; numbers and currencies short ("1K").
- **Actions and texts:** verb first ("Reorder Soon"), active voice; placeholder card: "See all 42 purchase orders awaiting approval in the "Approve Purchase Orders" app."
- **Capitalization:** English Title Case for page, card titles, subtitles, and actions; sentence case for longer subtitles, time periods, or numbers (then for all subtitles). Other languages follow their own convention.

Sources: [Overview Page UI Text Guidelines](../docs/foundations/writing-and-wording/ux-writing/overview-page-ui-text-guidelines.md), [Cards](../docs/page-types/floorplans/overview-page-ovp/overview-page-card.md), [Analytical Card](../docs/ui-elements/analytical-card.md), [Stack Card | Quick View Card](../docs/page-types/floorplans/overview-page-ovp/cards/overview-page-stack-card-quick-view-card.md), [Title Hierarchy Guidance](../docs/foundations/best-practices/ui-elements/title-hierarchy-guidance.md), [UX Writing](../ux-writing.md)

## 7. Responsive and density

For phones and tablets follow the [responsive guide](../web/responsive.md#android-patterns-on-the-web) first. The small and medium Web rules below apply only where compatible with the selected Android pattern.

| Size | Behavior |
|---|---|
| S ≤599 | Fixed: 1 column (phone). Resizable: 1 column below 656 px; no resizing or rearranging on mobile. Header: summary line, no pin. Object stream opens full screen; quick view input dialogs full screen |
| M 600–1023 | Fixed: 2 columns (tablet portrait). Resizable: 1 column below 656 px, 2 from 656, 3 from 976 |
| L 1024–1439 | Fixed: 3 columns (laptop, tablet landscape). Resizable: 3 columns, 4 from 1360 |
| XL ≥1440 | Fixed: 4 columns (large desktop), 5 max (extended monitor). Resizable: 4, then 5 from 1680, 6+ from 2000 |

- **Fixed card layout:** the source names devices, not widths, so the S–XL mapping above is approximate. Columns 20 or 25 rem wide by breakpoint, min 20 rem, 1 rem gap, height by card type; max 5 columns act as letterboxing. Cards swap places by drag and drop.
- **Resizable card layout:** grid of 1 rem rows and 20 rem column steps; content adapts (more items, more data points, more table columns); no fixed column limit, so no letterboxing.
- **320 px reflow (WCAG 1.4.10, skill rule):** 20 rem plus page padding overflows a 320 px viewport, so on S let the single column take the available width; no horizontal page scroll.
- **Density:** compact on desktop with mouse, cozy on touch; never mixed. Touch input text 16px (skill standard).

Sources: [Fixed Card Layout](../docs/page-types/floorplans/overview-page-ovp/overview-page-fixed-card-layout.md), [Resizable Card Layout](../docs/page-types/floorplans/overview-page-ovp/resizable-card-layout-overview-page.md), [Analytical Card](../docs/ui-elements/analytical-card.md), [Dynamic Page Layout](../docs/page-types/page-layouts/dynamic-page-layout.md), [Content Density](../docs/foundations/visual/cozy-compact.md), [SKILL.md](../../SKILL.md)

## 8. Accessibility

- One static `h1` (page title); every card title `h2`; inside a card, use `h3` only for real sub-blocks. Object stream heading `h2`, quick view card titles `h3`.
- Landmarks: `main` for the page; the filter bar in a labelled region; each card a group or region named by its title.
- A navigating card header is one link whose accessible name is the title; subtitle and counter via `aria-describedby`. A card without a navigation target gets a plain heading, no link and no extra tab stop. Keep the overflow button outside the link, not nested.
- Initial focus: all cards loaded → first card or its header; no cards and a manual filter bar → Go or the first (empty mandatory) filter field.
- Live region announces card refreshes after filter changes and quick view action results.
- KPI and chart semantics never by color alone: trend arrow, deviation text, value label; status text uses `sap*TextColor`, charts use chart tokens. Give each chart a text alternative (title plus key values; WCAG 1.1.1).
- Drag to reorder or resize needs a single-pointer alternative (WCAG 2.5.7): Move/Resize entries in the card menu or Manage Cards; keyboard path too.
- Sticky collapsed header must not hide the focused card (WCAG 2.4.11): add scroll padding.
- Targets ≥24×24 px compact, 44 px cozy (counter, overflow, chart points); never disable zoom.

Sources: [Overview Page – Initial Focus](../docs/page-types/floorplans/overview-page.md), [Page Header](../docs/page-types/page-layouts/page-header.md), [Title Hierarchy Guidance](../docs/foundations/best-practices/ui-elements/title-hierarchy-guidance.md), [Drag and Drop](../docs/foundations/interaction/drag-and-drop-overview.md), [Semantic Colors](../docs/foundations/best-practices/ui-elements/how-to-use-semantic-colors.md), [Invisible Message](../docs/ui-elements/invisible-message.md), [SKILL.md](../../SKILL.md)

## 9. Common mistakes

- A row of vanity KPI tiles with icons in tinted squares: use an analytical card with a KPI header (target, deviation, unit), never tiles; icons never decorate.
- Rainbow charts: colors come from one SAP chart palette, assigned automatically; semantic colors only for threshold-based good/critical/bad; no color for actual vs. forecast (use semantic patterns).
- Too many cards, or the same card type everywhere: show only cards the role needs, mix types, merge perspectives with a view switch.
- Cards that repeat each other's information, editable fields on cards, actions outside quick view cards.
- Gradients, heavy shadows, brand-colored borders, or individual branding to make a card pop: overview page content uses shadow level 0; order and size carry importance.
- Header expanded on start, a Go button, or KPI tags in the header.
- Donut with more than four sections, more than two series, crowded axes.
- Custom cards where a standard card fits; overview page combined with another floorplan or started from another app.
- Resizable layout with only mini headers initially, or random cards blocked from resizing.

Sources: [Overview Page](../docs/page-types/floorplans/overview-page.md), [Cards](../docs/page-types/floorplans/overview-page-ovp/overview-page-card.md), [Card](../docs/ui-elements/cards.md), [Analytical Card](../docs/ui-elements/analytical-card.md), [Chart Color Palettes](../docs/foundations/best-practices/ui-elements/charts-vizframe/color-palettes.md), [Shadow Concept](../docs/foundations/visual/shadow-concept.md), [Resizable Card Layout](../docs/page-types/floorplans/overview-page-ovp/resizable-card-layout-overview-page.md), [Iconography – Horizon](../docs/foundations/visual/iconography/iconography-horizon.md)

## 10. Mockup checklist

- **[Phone and tablet](../web/responsive.md).** Keep the most urgent summary first on a phone. On tablet, group independent summaries and preserve the same drill-down scope.
- Shell bar, header title with variant or text title and Share, collapsed header (show the filter summary), card grid at L width (3 columns, fixed layout unless the plan says resizable).
- The cards the brief's role needs, no padding: at least 3 (the floorplan's minimum), with different card types where the content differs. Example for a warehouse role: open deliveries, stock value with KPI header, overdue picks table, approvals stack card, links. Realistic role data, counters, units, relative dates.
- `data-level="1"` page title; `"2"` the first one or two cards; `"3"` other cards, filter bar, counters; `"4"` subtitles, units, axis labels.
- Primary action: state "none, cards navigate"; do not draw an emphasized button.
- List in the plan, do not draw: skeleton and per-card loading, empty and error card, object stream with quick view cards, Manage Cards dialog, drag alternatives.

Sources: [Visual Hierarchy](../visual-hierarchy.md), [Overview Page](../docs/page-types/floorplans/overview-page.md), [Fixed Card Layout](../docs/page-types/floorplans/overview-page-ovp/overview-page-fixed-card-layout.md)
