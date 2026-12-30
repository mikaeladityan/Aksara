# Analytical List Page blueprint

An analytical list page lets users analyze transactional data step by step (visual filters, KPIs, chart drilldown), find the root cause or significant items, and act on them, all on one page.

**Use when:** users must extract key information to understand a situation or find a root cause; analyze from different perspectives and drill down within the page; see the impact of their filter settings in a chart (visual filter); switch between an integrated chart and table (hybrid view); see the impact of their actions on a KPI; find and act on items by slicing and dicing. Typical requests: "analisis penjualan", "laporan dengan grafik dan drill down", "kenapa pengiriman terlambat", "spend analysis", "overdue invoices by customer and region".
**Do not use when:** drilldown is rare or only happens after navigating away, or table and chart are not needed on the same page (reporting) → list report; search, filter, sort, and group without slice and dice → list report; views switched by tabs, segmented button, or select → list report; a trivial chart with no analysis → list report with a table/chart switch; one item → object page; a known ID → initial page; a small set one by one → worklist; one dimension with several measures, or a role dashboard → overview page.

Sources: [Analytical List Page](../docs/page-types/floorplans/analytical-list-page.md), [When to Use Which Floorplan](../docs/page-types/floorplans/when-to-use-which-floorplan.md), [Page Catalog](../page-catalog.md)

Sections: 1 Zones · 2 Hierarchy plan · 3 Components · 4 Actions · 5 States and messages · 6 Titles and text · 7 Responsive and density · 8 Accessibility · 9 Common mistakes · 10 Mockup checklist

## 1. Zones

See the [desktop example](../web/visuals.md#analytical-list-page).

```text
+------------------------------------------------------------------------------+
| Overdue Invoices v  [OA 42M] [DSO 47] [CR 82.9%]                 [Share]     |  header title bar
+------------------------------------------------------------------------------+
|                                    Adapt Filters (2)   [visual|compact]      |  header content
| Overdue Amount by Customer | K EUR   Overdue Amount by Month | K EUR  ...    |  visual filter bar
| [bar: top 3]                        [line: last 6 months]  [donut: 2+Other]  |  (3+ charts)
|                               [^] [pin]                                      |  header features
+------------------------------------------------------------------------------+
| Overdue Amount by Region       [Legend] [Settings]  [hybrid|chart|table]     |  chart toolbar
| [ main chart: the most important aspect of the whole dataset .......... ]    |  content (hybrid)
| Invoices (318)            [Send Reminder]  [Show/Hide] [Settings] [Export]   |  table toolbar
| [ ] Invoice       Customer              Due On   Days Overdue          Amount|  table
| [ ] 90012345      Nordwind GmbH    Oct 2, 2026             52   18,300.00 EUR|
+------------------------------------------------------------------------------+
```

- **Header title bar (mandatory):** page variant (mandatory), up to three KPI tags (optional), the header toolbar with global actions (optional), and, when collapsed, the filter summary plus *Adapt Filters (x)* (live mode only).
- **Header content (mandatory, expanded on launch):** *Adapt Filters (x)*, the filter type switch (mandatory, only while expanded, upper right), and the filter area: the visual filter bar and the compact filter bar, one shown at a time.
- **Header features:** expand/collapse and pin, as on the dynamic page.
- **Content (mandatory):** a view switch with hybrid view (chart + chart toolbar + table + table toolbar), chart-only view, and table-only view. All three exist on L; no tabs, no extra views. On S and M only chart-only and table-only exist, and on S without a responsive table only the chart-only view, with no view switch (§7).
- **Footer:** not part of the floorplan; actions on items live in the table toolbar.

Sources: [Analytical List Page – Structure, Components](../docs/page-types/floorplans/analytical-list-page.md), [Page Header](../docs/page-types/page-layouts/page-header.md), [Dynamic Page Layout](../docs/page-types/page-layouts/dynamic-page-layout.md)

## 2. Hierarchy plan

| Level | Element | Fiori means (position, title style/heading level, object display, color token, action type) |
|---|---|---|
| L1 | Page title (variant "Overdue Invoices") + the one KPI tag that matters most | Header title bar, top left; static `h1` next to the variant selector (visually hidden if needed); KPI tag value and criticality line in the same semantic color |
| L2 | Main chart and table (hybrid view) + the main action on selected items (*Send Reminder*) | Content area; chart title and table title `h2` in their toolbars; chart shows the most important aspect of the whole dataset; *Send Reminder* = Emphasized when no other emphasized button is on the page |
| L3 | Visual or compact filters, other KPI tags, filter type switch, view switch, chart toolbar actions, show/hide toggle, status column | Header content; Transparent icon-only buttons with tooltips; interactive charts in semantic colors only for criticality |
| L4 | Filter titles' scale and unit, axis labels, legend, IDs, dates, filter summary | `sapContent_LabelColor`; scale factor in the chart header, not inside the chart; small text only for units and timestamps |

- **Compact filters as the default:** when parameters are required, date ranges are the main filter, or users combine many filters. Then L3 is the filter bar, and the visual filter bar sits behind the switch.
- **Chart-only view:** analysis without transactional access; L2 is the chart only. **Table-only view:** L2 is the table.
- **Without KPI tags** (required below size L, and in a flexible column layout narrower than M): L1 is the title alone.

Sources: [Analytical List Page](../docs/page-types/floorplans/analytical-list-page.md), [Visual Filter Bar](../docs/ui-elements/visual-filter-bar.md), [Visual Hierarchy](../visual-hierarchy.md), [Toolbar Overview](../docs/ui-elements/toolbar-overview.md)

## 3. Components

| Need | Component | Notes / do not use when |
|---|---|---|
| Page title and saved state | Page variant management + static `h1` | The variant stores the filter switch state, filter sets and values, content view, chart and table settings, drilldown state, and the show/hide state |
| KPI that reacts to the user's actions | KPI tag → KPI card (analytical card) | Max 3; independent of the filters; value changes only after actions on the items. Card shows current value, target, deviation, trend |
| Filter with visualizations | Visual filter bar: interactive bar, line, donut charts | At least 3 visual filters, different chart types; all connected and reacting to each other (mandatory); one measure per dimension |
| Categories, many values | Interactive bar chart | Shows the top or bottom 3 values |
| Time series | Interactive line chart | Time only, never categories; max 6 data points (first or last six) |
| Parts of a whole, few values | Interactive donut chart | Top or bottom 2 values, the rest in "Other" |
| More filter values | Value help (200 values or more) or select popover (fewer) | Opened from the chart title area with the "(x)" count |
| Classic filters | Compact filter bar | Every visual filter has a compact twin; same update mode as the visual filter bar, live by default |
| Main visualization | Chart (smart chart) with chart toolbar | Toolbar mandatory; drilldown with breadcrumb path and detail popover; SAP chart palette tokens only |
| Transactional items | Analytical table or responsive table | On S, only a responsive table; lazy loading; table-level filters via *Settings* |
| Show only chart-selected rows | *Show* / *Hide* table entries toggle | Hybrid and table views; chart selections highlight rows, they do not select them |

Sources: [Analytical List Page](../docs/page-types/floorplans/analytical-list-page.md), [Visual Filter Bar](../docs/ui-elements/visual-filter-bar.md), [Analytical Card](../docs/ui-elements/analytical-card.md), [Interactive Chart](../docs/ui-elements/interactive-chart.md), [Smart Chart](../docs/ui-elements/smart-chart.md), [Chart Toolbar](../docs/ui-elements/chart-toolbar.md), [Visual Foundations – Chart Colors](../visual-foundations.md)

## 4. Actions

| Toolbar | Action | Button type | Enabled / visible rule | Order |
|---|---|---|---|---|
| Header toolbar | Global business actions (optional) | Ghost, text | Hidden without authorization; never finalizing | Business → manage content → layout |
| Header toolbar | *Share* | Ghost, icon-only + tooltip | Only if sharing makes sense | Last |
| Header | *Adapt Filters (x)* | Link | Expanded header always; collapsed header only in live mode | Header content, left of the switch |
| Header | Filter type switch (compact / visual) | Icon toggle + tooltips | Only while the header is expanded | Upper right |
| Header | *Go* | Filter bar's own button | Manual update mode only (both filter types) | After the filters |
| Chart toolbar | App-specific chart actions | Transparent, text; the most important may be Ghost | Only actions users really need | Title → variant or perspective → business → legend, zoom, settings → view switch |
| Chart toolbar | *Show Legend*, *Zoom In*, *Zoom Out*, *Settings* | Transparent, icon-only + tooltips | *Legend* only in chart view | Content management group |
| Content | View switch: hybrid / chart-only / table-only | Segmented button with icons + tooltips | Only while at least two views are available: all three on L/XL, chart-only and table-only on S/M; none on S without a responsive table (chart-only, §7) | Right end of the toolbar |
| Table toolbar | Main action on selected items (*Send Reminder*) | Emphasized when the page has no other primary, else Ghost | Disabled with no selection or when no selected item supports it | Business group, first |
| Table toolbar | Other item actions (*Block Dunning*) | Transparent, text | Same selection rule; hidden without authorization | After the main action |
| Table toolbar | *Show* / *Hide* table entries | Icon toggle + tooltip | Hybrid and table views | Before *Settings* |
| Table toolbar | *Settings* | Transparent, icon-only + tooltip | Always | Personalization |
| Table toolbar | *Export to Spreadsheet* | Transparent (menu button) | Offered only when users need the data outside the app; once offered, enabled whenever the table has rows | Export, last |

- **Row actions:** navigate to the object details or another app; cross references as links that open a quick view.
- **Selection:** chart and table selections survive view switches (hybrid ↔ table keeps the table selection; hybrid ↔ chart keeps the chart selection).
- **Partial processing:** warn **before** acting when some selected items cannot be processed; report after if that is unknown beforehand.
- **Never:** tabs or extra views; *Maximize* on the table toolbar; finalizing actions in the header toolbar.

Sources: [Analytical List Page – Behavior](../docs/page-types/floorplans/analytical-list-page.md), [Header Toolbar](../docs/ui-elements/header-toolbar.md), [Chart Toolbar](../docs/ui-elements/chart-toolbar.md), [Table Toolbar](../docs/ui-elements/table-bar.md), [Toolbar Overview](../docs/ui-elements/toolbar-overview.md), [Action Placement](../docs/foundations/best-practices/global-patterns/action-placement.md), [Processing Multiple Items](../docs/foundations/best-practices/global-patterns/messaging/processing-multiple-items.md)

## 5. States and messages

For KPI values, counts, and charts the role monitors or decides from, [Dashboards](../dashboard.md) §4, a skill
standard, adds what this table leaves open (old data, a failed refresh, late answers). This table wins where they differ.

| Situation | What to show | Text pattern |
|---|---|---|
| App launch | Placeholder loading of the layout; header expanded | — |
| Filters change | Busy state on the chart and table (smallest containers) after about 1 s; visual filters refresh | — |
| Selection in the main (content) chart | Matching table rows highlighted, not selected; *Show* / *Hide* table entries then shows all rows or only the highlighted ones | — |
| Selection in a visual filter chart | The selected data points stay selected when the measure, chart type, or sort order changes; values selected outside the shown top/bottom three appear as a count in parentheses at that filter chart's top right | "(3)" |
| No data for the filters | No-data text in chart and table naming the object | "No invoices found. Try adjusting your search and filter settings." |
| Action on items succeeds | Toast; KPI tag values update | "Reminders were sent for 5 invoices." |
| Some selected items ineligible (known before) | Warning message box [action, *Cancel*] | "2 of 5 invoices can't be blocked for dunning. Do you still want to block the remaining 3 invoices?" |
| Partial backend failure | Message view in a dialog [*Close*] | "3 of 5 invoices were blocked for dunning." |
| Rows with errors or warnings | Message strip above the table; row highlight | What is wrong, then what to do |
| Load error that blocks work | Message box | Problem, then what to do |

Sources: [Analytical List Page](../docs/page-types/floorplans/analytical-list-page.md), [Busy Handling](../docs/foundations/best-practices/ui-elements/busy-handling.md), [Placeholder Loading](../docs/ui-elements/placeholder-loading.md), [Responsive Table – Empty Tables, Errors](../docs/ui-elements/responsive-table.md), [Processing Multiple Items](../docs/foundations/best-practices/global-patterns/messaging/processing-multiple-items.md), [UI Text Guidelines](../docs/foundations/writing-and-wording/ux-writing/ui-text-guidelines-for-sap-fiori.md)

## 6. Titles and text

- **App name:** analytical apps use a noun, never "Analysis" ("Overdue Invoices", not "Invoice Analysis"); it matches the tile.
- **Page title:** plural object type; a page variant used as the title gets a descriptive default view name ("Overdue Invoices", "Active Suppliers"). Keep a static `h1` beside it.
- **Headings:** `h1` page title; `h2` chart title and table title, in reading order; no skipped levels.
- **KPI label:** an abbreviation of the KPI title, as in the source examples: three words → first letters ("AMR" for Actual Monthly Revenue), two words → first letters ("AC"), one word → first three letters ("CON"). This specific rule overrides the general "avoid abbreviations".
- **KPI value:** scaling factor, no currency or unit for absolute values ("2K", "30M"); relative values with one decimal and "%" ("82.9%").
- **Visual filter titles** (Title Case): "<Measure> by <Dimension> | <Scale Factor> <Unit>" ("Project Costs by Project | K EUR"); item counts: "Number of <Dimension> | <Unit>" ("Number of Contracts by Month"). Use a scaling factor above 1,000; max 3 digits before the decimal point; never repeat the factor inside the chart.
- **Filter summary** (collapsed): "No filters active", "1 filter active: Customer", "n filters active: A, B, …" (ellipsis after five).
- **Table title with count:** "Invoices (318)"; remove the count at zero.
- **Capitalization:** English uses Title Case for titles, labels, buttons, and filter titles, and sentence case for messages. Other languages follow their own convention.

Sources: [Analytical List Page – KPI, Interactive Charts](../docs/page-types/floorplans/analytical-list-page.md), [Visual Filter Bar](../docs/ui-elements/visual-filter-bar.md), [Page Header](../docs/page-types/page-layouts/page-header.md), [UX Writing](../ux-writing.md), [Responsive Table – Table Title](../docs/ui-elements/responsive-table.md)

## 7. Responsive and density

For phones and tablets follow the [responsive guide](../web/responsive.md#android-patterns-on-the-web) first. The small and medium Web rules below apply only where compatible with the selected Android pattern.

| Size | Behavior |
|---|---|
| S ≤599 | No KPI tags; chart-only and table-only views (no hybrid); table-only needs a responsive table, otherwise chart-only without a view switch; no pin |
| M 600–1023 | No KPI tags; chart-only and table-only views; responsive or analytical table |
| L 1024–1439 | Full page: KPI tags, hybrid view, visual filter bar; compact with a mouse |
| XL ≥1440 | As L |

- Apps with KPI tags are not supported below size L; in a flexible column layout with KPIs, the column needs at least size M.
- Header: snap on scroll and pin work only with a responsive table. With an analytical table or a chart container that fills the screen there is no page scrolling: the user expands and collapses the header with the button. Sources differ on the pin here (the ALP page says it is on by default; the Dynamic Page page says no pin without page scrolling); this blueprint follows the Dynamic Page page.
- Density: compact with mouse and keyboard, cozy (44px targets) on touch; one density per page.

Sources: [Analytical List Page – Responsiveness](../docs/page-types/floorplans/analytical-list-page.md), [Dynamic Page – No Page Scrolling](../docs/page-types/page-layouts/dynamic-page-layout.md), [Page Header](../docs/page-types/page-layouts/page-header.md), [Content Density](../docs/foundations/visual/cozy-compact.md)

## 8. Accessibility

- **Initial focus:** compact filters shown → first filter field (live) or *Go* (manual); an empty mandatory filter → that field; visual filter bar shown → first chart container; header collapsed → first chart data point or first table row, by view.
- **Structure:** one `h1`; landmarks: banner (shell bar), main, a labelled search region for the filter area.
- **KPI tags** are buttons: the accessible name includes the visible abbreviation, the full KPI title, value, and criticality ("AMR, Actual Monthly Revenue, 30M, critical") (WCAG 2.5.3, 4.1.2).
- **Charts:** every interactive data point is keyboard-reachable and named with dimension, value, and selection state; selection is never shown by color alone (the "(x)" count and a selected style). Offer the table view: the chart toolbar must provide it when a chart relies on subtle color differences.
- **Dragging:** box (lasso) selection in charts needs a single-pointer alternative, such as clicking data points one by one or picking values in the filter's value help (WCAG 2.5.7); keyboard selection is a separate requirement (2.1.1).
- **Keyboard:** Tab or F6 into the header expands it; leaving collapses it.
- **Announce** through a live region: result counts after filtering, visual filter selections, view switches, and toasts.
- **Sticky parts** (title bar, toolbars, column headers): set `scroll-padding-top` to their height (WCAG 2.4.11).
- **Names and targets:** tooltip + accessible name on the filter type switch, view switch, legend, zoom, settings, and show/hide toggle; targets at least 24×24 px in compact and 44px in cozy; no horizontal page scroll at 320 px (WCAG 1.4.10); filter inputs use 16px text on touch; never disable zoom.

Sources: [Analytical List Page – Initial Focus](../docs/page-types/floorplans/analytical-list-page.md), [Dynamic Page – Keyboard Interaction](../docs/page-types/page-layouts/dynamic-page-layout.md), [Chart Toolbar – View Switch](../docs/ui-elements/chart-toolbar.md), [Invisible Message](../docs/ui-elements/invisible-message.md), [Accessibility and Devices](../accessibility-and-devices.md)

## 9. Common mistakes

- Using the ALP for a trivial chart, plain reporting, or tab-like views (list report fits).
- Tabs, extra views, or restricting the page to some of the three views where the size supports all three; only visual filters without compact twins.
- The same dimension shown twice with different measures; a line chart for categories; fewer than 3 visual filters; visual filters that do not react to each other.
- KPI tags that react to filters, more than 3 KPI tags, or KPI tags on S and M.
- Different update modes in the visual and compact filter bars.
- A chart that does not show the most important aspect of the whole dataset; repeating the scale factor inside the chart.
- AI defaults: a dashboard grid of KPI tiles and decorative charts; filters in a sidebar; several emphasized buttons; charts in non-palette or decorative colors; a chart with no table view.

Sources: [Analytical List Page – Guidelines, Tips for Design Gates](../docs/page-types/floorplans/analytical-list-page.md), [Visual Filter Bar](../docs/ui-elements/visual-filter-bar.md), [AI Defaults](../ai-defaults.md)

## 10. Mockup checklist

- **[Phone and tablet](../web/responsive.md).** Keep the comparison, units and filters clear. Use a focused view on phone and show related evidence alongside the comparison when tablet space permits.
- **Zones at L width:** shell bar placeholder; header title bar with the variant title, static `h1`, 1–3 KPI tags with criticality lines, and *Share*; expanded header with *Adapt Filters (x)*, the filter type switch, and 3 visual filters (bar with top 3, line with 6 time points, donut with top 2 + "Other"); hybrid view with chart toolbar, chart, table toolbar, and table.
- **Sample data:** one consistent dataset: the chart, the visual filters, the table (8–10 rows), and the KPI values agree (sums match, the selected bar matches the highlighted rows). Locale-formatted dates, ISO currency in the table, scaling factors in filter titles.
- **`data-level`:** `1` on the page title and the key KPI tag; `2` on the main chart, the table, and the main item action; `3` on visual filters, other KPI tags, switches, and toolbar actions; `4` on axis labels, legends, units, IDs, and dates.
- **Primary action:** one Emphasized button (the main table action). Show it disabled with no row selected.
- **List in the plan instead of drawing:** collapsed header with filter summary, compact filter bar view, chart-only and table-only views, KPI card, busy, no data, partial results, initial focus, and focus order.

Sources: [Visual Hierarchy – Plan](../visual-hierarchy.md), [Accessibility and Devices – Page Plan](../accessibility-and-devices.md), [AI Defaults](../ai-defaults.md)
