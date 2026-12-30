# List Report blueprint

A list report lets users find the relevant items in a large set with a filter bar, then act on them or open one in detail.

**Use when:** users search, filter, sort, and group a large set of items to find and act on them, often as the entry point to an object page; they need several views of the same data ("Open", "In Process", "Closed"); or they report on the whole dataset as a table or a chart, with no interaction between the two. Typical requests: "halaman daftar pesanan", "daftar produk dengan filter", "manage purchase orders", "orders list", "data table with filters", "admin list of customers".
**Do not use when:** the user needs one item with all details → object page; the item or its ID is known (code, scan) → initial page; the user works through a small set one by one (queue, approvals) → worklist; the user needs root-cause analysis, a hybrid chart and table, filter impact in a chart, or KPI impact → analytical list page.

Sources: [List Report](../docs/page-types/floorplans/list-report-floorplan-sap-fiori-element.md), [When to Use Which Floorplan](../docs/page-types/floorplans/when-to-use-which-floorplan.md), [Page Catalog](../page-catalog.md)

Sections: 1 Zones · 2 Hierarchy plan · 3 Components · 4 Actions · 5 States and messages · 6 Titles and text · 7 Responsive and density · 8 Accessibility · 9 Common mistakes · 10 Mockup checklist · [11 List interaction checks](#11-list-interaction-checks)

## 1. Zones

See the [desktop example](../web/visuals.md#list-report).

```text
+------------------------------------------------------------------------------+
| Purchase Orders                                                  [Share]     |  header title bar
|   (collapsed: "2 filters active: Status, Supplier")                          |
+------------------------------------------------------------------------------+
| [Search      ]  Supplier [    v]  Status [    v]  Created On [      ]        |  header content
|                                                   Adapt Filters (2)          |  (filter bar)
|                              [^] [pin]                                       |  header features
+------------------------------------------------------------------------------+
| Purchase Orders (1,284)   [Create] [Delete] [Release]  [Settings] [Export]   |  sticky table toolbar
| [ ] Order            Supplier       Status      Created On     Net Amount    |  sticky column headers
| [ ] Office Chairs    Nordwind GmbH  Approved   Nov 3, 2026  12,400.00 EUR >  |  content (table)
|     4500012                                                                  |
+------------------------------------------------------------------------------+
| [! 2]                                               (only with messages)     |  footer toolbar
+------------------------------------------------------------------------------+
```

- **Header title bar (mandatory):** a title or a page variant (views) for the whole page, the filter summary while the header is collapsed, and the header toolbar with non-finalizing global actions (*Share*; *Show Filters* / *Hide Filters* only when the content has its own scrollbar: a grid, analytical, or tree table, or other self-scrolling content). No KPI tags: the dynamic page reserves them for the analytical list page and the worklist (the Page Header page lists them as optional; this blueprint follows the dynamic page).
- **Header content (mandatory):** the filter bar.
- **Header features:** expand/collapse (mandatory), pin (optional).
- **Content (mandatory):** optional table title, text-only icon tab bar, or select; one table toolbar per tab; one or more tables and/or charts. Three layouts: simple content (default), multiple views, multiple content (different object types, one tab each).
- **Footer toolbar (optional):** only the message button, only while messages exist. No finalizing actions.

Sources: [List Report](../docs/page-types/floorplans/list-report-floorplan-sap-fiori-element.md), [Dynamic Page Layout](../docs/page-types/page-layouts/dynamic-page-layout.md), [Page Header](../docs/page-types/page-layouts/page-header.md)

## 2. Hierarchy plan

| Level | Element | Fiori means (position, title style/heading level, object display, color token, action type) |
|---|---|---|
| L1 | Page title "Purchase Orders" (or the default view name, "Open Orders") | Header title bar, top left; static `h1` (visually hidden `h1` when a variant selector is the visible title); page title style `sapObjectHeader_Title_FontSize` (1.5rem, 72 Black; 1.25rem collapsed), not Header 1/2 sizes; `sapObjectHeader_Title_TextColor`. No L1 fact on a list report |
| L2 | The table and its primary action *Create* | Content area, first block; table title `h2` in the sticky table toolbar with count; object identifier in column 1, emphasized object number for the key amount; *Create* = Emphasized (the page has no other primary) |
| L3 | Filter bar, view switch or tabs, status column, secondary table actions, settings | Header content; table toolbar (Transparent buttons, icon-only for generic ones); object status: descriptive text in `sap*TextColor`, icon only if its meaning is clear; tab counts |
| L4 | IDs under names, units, dates, labels, filter summary | Object identifier secondary text; `sapContent_LabelColor` for labels; small text only for units and timestamps; filter summary as subtitle |

- **Multiple views, shared actions:** a segmented button (up to 3 views) or a select (more, or a changing number) replaces the table title, or follows it on the left of the toolbar. Remove the matching filter from the filter bar.
- **Views with their own state or actions, or different object types:** a text-only icon tab bar with counts, placed beneath the filters; each tab owns its table toolbar.
- **Table plus chart:** a table/chart view switch at the right end of the toolbar; the chart reacts to the content switch.
- **Content with its own scrollbar** (grid, analytical, or tree table, or any other self-scrolling content): no snap on scroll and no pin; *Show Filters* / *Hide Filters* in the header toolbar. Desktop-centric tables also need a separate reduced app for phones.

Sources: [Visual Hierarchy](../visual-hierarchy.md), [List Report](../docs/page-types/floorplans/list-report-floorplan-sap-fiori-element.md), [Page Header](../docs/page-types/page-layouts/page-header.md), [Table Toolbar](../docs/ui-elements/table-bar.md), [Responsive Table – Cheat Sheet](../docs/ui-elements/responsive-table/responsive-table-content-formatting-cheat-sheet.md)

## 3. Components

| Need | Component | Notes / do not use when |
|---|---|---|
| Page title and saved settings | Title, or page-level variant management | One variant for filters, tabs, tables, and charts. Avoid table-level variants; a layout variant only for a strong use case |
| Limit the data | Filter bar | Basic search first (placeholder, no label) only if it searches several columns; filter fields with labels above; asterisk on mandatory fields, each with a default value; *Adapt Filters (n)*; *Go* only in manual mode. Never a sidebar or a card |
| Filter inputs | Select or combo box; date picker or date range; multi-input with suggestions | Value help dialog only as a last resort; pick the simplest control that works |
| Main data | Responsive table (default) | Fiori uses scroll to load, with about 200 items loaded at a time. See §11 for project paging decisions. Grid, analytical, tree table only on desktop and tablet when the data needs them; never mix responsive and non-responsive tables in one page |
| Row identity | Object identifier, first column | One key identifier per table; name bold, ID below or in brackets; never pops in |
| Key amount / status | Object number (emphasized) / object status | Emphasize one key attribute only; status = descriptive text in the semantic text color, left-aligned; an icon only when its meaning is clear (no generic neutral icon) |
| Open details / references / aggregates | Navigation chevron (row click) / link → quick view / link → drilldown list report | Chevrons only for targets the user may open |
| Sort, group, columns | *Settings* → P13n dialog | Keep list report filters in the filter bar. See §11 for the separate view settings pattern |
| Create with few fields | Dialog (fewer than 8 required fields) | Otherwise an object page in create mode; multiple content layout always uses the object page |
| Rows with errors or warnings | Message strip above the table + row highlight | Update it when issues change; one strip per area |
| Page messages | Message button in the footer → message popover | Hidden without messages |

Sources: [List Report](../docs/page-types/floorplans/list-report-floorplan-sap-fiori-element.md), [List Report – Content Area](../docs/discover/frameworks/sap-fiori-elements/list-report/list-report-content-area-fiori-elements.md), [Filter Bar](../docs/ui-elements/filter-bar.md), [Responsive Table](../docs/ui-elements/responsive-table.md), [Object Display Components](../docs/ui-elements/object-display-elements.md), [Table Overview](../docs/foundations/best-practices/ui-elements/tables/table-overview.md)

## 4. Actions

| Toolbar | Action | Button type | Enabled / visible rule | Order |
|---|---|---|---|---|
| Header toolbar | Global non-finalizing business action (rare) | Ghost, text | Hidden without authorization; group similar ones in a menu button | 1 business |
| Header toolbar | *Show Filters* / *Hide Filters* | Ghost, text | Only when the content scrolls by itself (grid, analytical, tree table, or other content with its own scrollbar) | 2 manage content |
| Header toolbar | *Share* | Ghost, icon-only + tooltip | Only if sharing makes sense | 4 generic (last) |
| Filter bar | *Go* | The guidelines set no style; if it renders Emphasized, *Create* becomes Ghost | Manual update mode only | After the filter fields |
| Table toolbar | *Create* / *Add* | Emphasized when no other emphasized button is on the page, else Ghost | Always enabled (disabled only when an insert position is needed and not exactly one row is selected); never overflows | Business group, first |
| Table toolbar | *Delete*, *Edit* (selected), custom actions (*Release*) | Transparent, text | Disabled with no selection or when no selected item supports it; hidden without authorization; *Delete* never overflows | Business group, after *Create* |
| Table toolbar | *Copy*, *Paste* | Transparent, text | Selection rules as above | Modification group |
| Table toolbar | *Settings* | Transparent, icon-only + tooltip | Opens P13n by default | Personalization group |
| Table toolbar | *Sort* | Transparent, icon-only + tooltip | Optional shortcut when the project specifies direct sorting (§11) | Personalization group |
| Table toolbar | *Export to Spreadsheet* | Transparent (menu button) | Offered only when users need the data outside the app ("apps can provide" it); once offered, enabled whenever the table has rows | Export group, last |
| Table toolbar | Table/chart view switch | Segmented button with icons + tooltips | Only with a chart | View group, last |
| Footer | Message button | Icon + count of the most critical type | Only while messages exist | Left |

- **Row actions:** navigation chevron at the row end. Custom line item actions only for specific, frequent tasks (*Start*/*Stop*, *Approve*, *Assign*), at most one per row; hide them when unusable, never disable.
- **Selection:** multi-select checkboxes with *Select All*; never disable a row checkbox. Keep items selected after an action; a filter or search update clears the selection.
- **Partial processing:** if an action cannot apply to every selected item, warn **before** running it (count, reason, choice to continue). If that is unknown beforehand, report after.
- **Table edit mode:** *Edit* (table-wide) is enabled; while editing it is replaced by *Save* and *Cancel*.
- **Never:** finalizing actions in the header toolbar, *Maximize*/*Minimize* on a list report table, a search field in the table toolbar when the filter bar has one.

Sources: [List Report – Actions](../docs/page-types/floorplans/list-report-floorplan-sap-fiori-element.md), [Table Toolbar](../docs/ui-elements/table-bar.md), [Toolbar Overview](../docs/ui-elements/toolbar-overview.md), [Action Placement](../docs/foundations/best-practices/global-patterns/action-placement.md), [Header Toolbar](../docs/ui-elements/header-toolbar.md), [Responsive Table – Actions](../docs/ui-elements/responsive-table.md)

## 5. States and messages

| Situation | What to show | Text pattern |
|---|---|---|
| App launch | Placeholder loading (skeleton) of the page layout | — |
| Table loads after a filter change | Busy state on the table after about 1 s, no rows or text | — |
| Manual mode, filters changed, *Go* not pressed | Content grayed out (overlay) so it never contradicts the filter bar | — |
| No query run yet | Header expanded; table no-data text | "To start, set the relevant filters." |
| Filters or search return nothing | Table no-data text or illustrated message (size L); remove the count | "No purchase orders found. Try adjusting your search and filter settings." |
| Nothing exists yet | Specific text naming the object; *Create* stays in the toolbar | "There are no purchase orders yet." |
| Rows with errors or warnings | Message strip above the table; highlight the rows; object status in the row | Say what is wrong and how to fix it |
| Load fails and blocks work (connection) | Message box | Problem, then what to do |
| Delete | Warning message box titled *Delete* [*Delete*, *Cancel*] → toast; *Cancel* keeps the selection | "Delete purchase order 4500012?" / "Delete the 3 selected purchase orders?" → "Purchase order 4500012 was deleted." |
| Bulk action, all succeed | Message toast | "3 purchase orders were released." |
| Bulk action, some ineligible (known before) | Warning message box [*Release*, *Cancel*] | "2 of 5 purchase orders can't be released. Do you still want to release the remaining 3 purchase orders?" |
| Bulk action, partial backend failure | Message view in a dialog with per-item results [*Close*] | "3 of 5 purchase orders were released." |
| Edited item no longer matches the filters | Worklist mode (default, ~80%): it disappears. Continuous mode: it stays, is marked, and a message explains the mismatch | — |
| Table edit mode with unsaved changes | Data loss warning on *Cancel* or in-app navigation | — |
| Create dialog: *Cancel* or Escape with entries | Ask before discarding (quick confirmation popover or data loss warning), or keep the entries for the next opening; focus the keep-editing choice first | "Discard this purchase order?" [*Discard*, *Cancel*] |
| Malformed number or amount in a field (`1.2` for a whole quantity, `12..50`) | Keep the entry; Error value state with how to fix it; never convert it silently ([Input and Saving](../input-and-saving.md) §1) | "Enter a whole number, such as 1,200" |
| Create or save rejected (permission, business rule, storage error); field errors go to the fields instead | Error message box with the reason; the dialog stays open with every entry; no toast, no new row | "The purchase order couldn't be created: <reason>." |
| Create or save outcome unknown (timeout, connection lost after sending) | Create with a client-generated ID (or an operation ID); look that ID up directly, not in the filtered list; found → success (and say if the current filters hide it); confirmed absent → offer to create again with the same ID; still unknown → *Check Again*; keep entries; no toast | "We couldn't confirm that the purchase order was created. Checking again…" |

Sources: [List Report](../docs/page-types/floorplans/list-report-floorplan-sap-fiori-element.md), [Responsive Table – Loading, Errors, Empty Tables](../docs/ui-elements/responsive-table.md), [Busy Handling](../docs/foundations/best-practices/ui-elements/busy-handling.md), [Placeholder Loading](../docs/ui-elements/placeholder-loading.md), [Illustrated Message](../docs/ui-elements/illustrated-message.md), [Delete Objects](../docs/foundations/best-practices/global-patterns/object-handling/delete-objects.md), [Message Box](../docs/ui-elements/message-box.md), [Processing Multiple Items](../docs/foundations/best-practices/global-patterns/messaging/processing-multiple-items.md), [Message Handling – Data Loss Warning](../docs/foundations/best-practices/global-patterns/messaging/messaging.md), [Numeric Input](../docs/ui-elements/numeric-input.md), [Patterns and States](../patterns-and-states.md), [UI Text Guidelines](../docs/foundations/writing-and-wording/ux-writing/ui-text-guidelines-for-sap-fiori.md)

## 6. Titles and text

- **App name** matches the tile: verb + plural object, "Manage Purchase Orders". **Page title:** the plural object type, "Purchase Orders". With variant management, give the default view a descriptive name ("Open Orders").
- **Headings:** `h1` = page title (static, never the variant selector); `h2` = table title (one per tab). Title in the dynamic page header wraps when expanded and truncates when collapsed (max 2 lines); a toolbar title truncates.
- **Table title with count:** "Purchase Orders (1,284)", or a generic "Items (1,284)" when the title would repeat nearby text. The count covers every item reachable by scrolling (the backend total), formatted by locale; remove it at zero. Sources differ: the Responsive Table page says no count with growing mode, the List Report page asks for a count and scroll to load; this blueprint follows the List Report page.
- **Filter summary** (collapsed header only): "No filters active", "1 filter active: Status", "3 filters active: Status, Supplier, Created On"; after five filters, end with "…".
- **Filter bar:** *Adapt Filters (2)* counts active filters, visible or not. Search placeholder "Search".
- **Tabs:** text only, Title Case, count inline: "Open (12)". For projects with only one available total, see §11.
- **Column headers:** singular for one value ("Supplier"), umbrella terms for combined fields ("Address"); unit in the header only when it is the same for all rows. Leave empty cells blank, never "N/A".
- **Buttons:** verb first (*Create*, *Release*, *Export to Spreadsheet*); success messages never say "successfully".
- **Capitalization:** English uses Title Case for titles, labels, buttons, tabs, and column headers, and sentence case for messages and placeholders. Other languages (such as Indonesian) follow their own convention.

Sources: [Page Header](../docs/page-types/page-layouts/page-header.md), [Title](../docs/ui-elements/title.md), [Responsive Table – Table Title](../docs/ui-elements/responsive-table.md), [Filter Bar](../docs/ui-elements/filter-bar.md), [Icon Tab Bar](../docs/ui-elements/icontabbar.md), [UX Writing](../ux-writing.md)

## 7. Responsive and density

For phones and tablets follow the [responsive guide](../web/responsive.md#android-patterns-on-the-web) first. The small and medium Web rules below apply only where compatible with the selected Android pattern. Use [object cells](../mobile/layouts.md#list-to-detail) for lookup and a table for aligned comparison. For filters use a full-screen dialog on phones and a modal on tablets when space permits.

| Size | Behavior |
|---|---|
| S ≤599 | Header expanded only if no query has run, else collapsed; filter fields reached through a filter dialog, opened by a visible button with the active-filter count; no pin; summary line instead of the collapsed header; table keeps the identifier (and the key attribute if it fits), everything else pops in with labels above values; *Select All* stays visible and operable when the column headers are hidden; toolbars overflow into "…" |
| M 600–1023 | Header expanded while no query has run, collapsed once data has loaded (this list report rule wins over the filter bar's generic "collapsed on tablets"); columns pop in; cozy on touch |
| L 1024–1439 | Header expanded with or without data (the per-size default of [List Report Header](../docs/discover/frameworks/sap-fiori-elements/list-report/list-report-header-sap-fiori-elements.md); the floorplan page alone says collapse once data has loaded, see [Floorplans and Layouts](../floorplans-and-layouts.md)); about 8 columns at full width (3–5 inside a flexible column layout); compact with a mouse |
| XL ≥1440 | As L, at full width; letterboxing (max 1280 px) only when there is too little content to fill the screen |

- Mark the 2–3 key columns high priority (identifier, key attribute); auto pop-in moves the rightmost low-priority column first (min width 8 rem).
- Grid, analytical, and tree tables run on desktop and tablet only; for phones build a reduced app with a responsive table or list.
- Density: compact with mouse and keyboard, cozy (44px targets) on touch; one density per page.

Sources: [List Report Header](../docs/discover/frameworks/sap-fiori-elements/list-report/list-report-header-sap-fiori-elements.md), [Filter Bar – Responsiveness](../docs/ui-elements/filter-bar.md), [Dynamic Page Layout](../docs/page-types/page-layouts/dynamic-page-layout.md), [Responsive Table](../docs/ui-elements/responsive-table.md), [Responsive vs. Adaptive](../docs/discover/sap-design-system/vision-and-mission/responsiveness-adaptiveness.md), [Content Density](../docs/foundations/visual/cozy-compact.md), [Letterboxing](../docs/page-types/page-layouts/letter-boxing.md)

## 8. Accessibility

- **Initial focus:** header expanded → first filter field (live mode) or *Go* (manual mode); an empty mandatory filter → that field; header collapsed → first table row.
- **Structure:** one `h1` (page title), `h2` table title, no skipped levels. Landmarks: banner (shell bar), main (the page), a labelled search region for the filter bar, and the footer toolbar.
- **Table semantics:** real header cells, `aria-sort` on sorted columns, named row checkboxes ("Select purchase order 4500012"). The table title labels the table; without a title, label it by another visible text.
- **Keyboard:** Tab or F6 into the header expands it, leaving collapses it. In the table: Space selects, Enter opens the row, Ctrl+A selects all, Shift extends a range, Ctrl+Enter triggers *Create*.
- **Announce** through a live region: the result count after each filter or search ("1,284 purchase orders"), deletions, bulk results, and toasts.
- **Sticky parts** (title bar, tab bar, table toolbar, column headers, footer): set `scroll-padding-top` and `scroll-padding-bottom` to their height so focus is never hidden (WCAG 2.4.11).
- **Names:** tooltip + accessible name on *Share*, *Settings*, sort and export icons, *Expand Header* / *Collapse Header*, and *Pin Header*.
- **Targets** at least 24×24 px in compact (checkboxes, row icons) and 44px in cozy. At 320 px, no horizontal page scroll: columns pop in, toolbars overflow (WCAG 1.4.10).
- **Dragging** (row reorder, column resize) always has a single-pointer alternative, a tap or click path such as select a row, then *Move Up* / *Move Down* (WCAG 2.5.7); keyboard operation is a separate requirement (2.1.1). Filter and search inputs use 16px text on touch; never disable zoom.
- **Never color alone:** status as text (an icon is optional); highlights repeated as text in the row.

Sources: [List Report – Initial Focus](../docs/page-types/floorplans/list-report-floorplan-sap-fiori-element.md), [Dynamic Page – Keyboard Interaction](../docs/page-types/page-layouts/dynamic-page-layout.md), [Responsive Table](../docs/ui-elements/responsive-table.md), [Invisible Message](../docs/ui-elements/invisible-message.md), [Title Hierarchy Guidance](../docs/foundations/best-practices/ui-elements/title-hierarchy-guidance.md), [Accessibility and Devices](../accessibility-and-devices.md)

## 9. Common mistakes

- Loading the page with no data, or mandatory filters without default values.
- More than one key identifier per table; columns aligned wrongly (numbers, amounts, dates, and times right-aligned; text, IDs, and status left).
- Icons in the tab bar, or the tab bar above the filters.
- Table-level variants instead of one page variant.
- *Create*, *Add*, or *Edit* disabled; finalizing actions in the header toolbar; line item actions disabled instead of hidden.
- Filters on the table toolbar, or a table search next to the filter bar; a filter bar that no longer describes the shown rows.
- Replacing scroll to load without a project paging decision (see §11). Offering *Maximize* on the table. Showing a table title count at zero.
- AI defaults: a row of KPI tiles above the table; the filter bar as a sidebar, a card, or a "Filters" side panel; several emphasized buttons; strongly filled status pills; the ID bold while a name exists; "No data" as the empty text; the table in a shadowed card.

Sources: [List Report – Top Tips](../docs/page-types/floorplans/list-report-floorplan-sap-fiori-element.md), [Table Toolbar](../docs/ui-elements/table-bar.md), [Responsive Table](../docs/ui-elements/responsive-table.md), [AI Defaults](../ai-defaults.md), [Visual Hierarchy – Mistakes](../visual-hierarchy.md)

## 10. Mockup checklist

- **[Phone and tablet](../web/responsive.md).** Show the same filtered records and how to open the second result. Compare the tablet filter modal with the full-screen phone dialog.
- **Zones at L width.** Use the host shell when present. Include the page title, the filter controls
  the task calls for, the sticky table toolbar and the table. Add *Share* only when the task supports sharing (§4).
  For an existing list, follow the [reference for this revision](../revising.md#1-find-the-reference).
- **Sample data.** Reuse the reference rows, totals and page size when available. With new sample data,
  use one realistic object type and consistent IDs, statuses, dates and amounts. Provide enough rows to exercise the loading mode.
- **`data-level`:** `1` on the page title; `2` on the table block and *Create*; `3` on the filter bar, table toolbar actions, status column, and tabs; `4` on labels, IDs, units, dates, and the filter summary.
- **Actions.** If the task includes *Create*, place it in the table toolbar per §4. Show the list's actual
  selection-dependent action and check its disabled and selected states.
- **List in the plan instead of drawing:** collapsed header with its filter summary, busy, no query yet, no results, first use, load error, delete confirmation, bulk results, toast, message popover, initial focus, and focus order.

Sources: [Visual Hierarchy – Plan](../visual-hierarchy.md), [Accessibility and Devices – Page Plan](../accessibility-and-devices.md), [AI Defaults](../ai-defaults.md)

## 11. List interaction checks

Exercise the controls the screen offers at phone, tablet and desktop widths with representative fixtures.
Use sample pages to verify paging controls and how selections behave across pages.
Verify actual data loading and persistence in the implementation when they require the real app.
Record the results for the tested revision in the [interaction check record](../human-centred-workflow.md#plan-and-verify-interactions). After the checks pass, follow [Workflow step 5](../../SKILL.md#workflow) for the requested deliverable.

**Tabs and counts.** Use tabs when views have different actions or selection states. Add an *All* tab when users need a combined view.
Fiori list reports show each tab's own total. Equal widths are the default for segmented buttons.
For text tabs, switch between views with different totals and check that neighboring targets stay in place.
Matching tab widths is one design option. With only one available total, omit tab counters and use the current table title count (§6).
[List Report](../docs/page-types/floorplans/list-report-floorplan-sap-fiori-element.md) · [Icon Tab Bar](../docs/ui-elements/icontabbar.md) · [Segmented Button](../docs/ui-elements/segmented-button.md)

**Filters and sorting.** The standard list report exposes sort and column settings through *Settings* (P13n). Its filters stay in the filter bar.
A project can specify a direct *Sort* shortcut. Keep each filter criterion in a single location.
Adding table-level filters to the standard filter bar would duplicate those controls.
If a documented project decision replaces the filter bar with table view settings, record the floorplan difference.
In that variant, SAP's View Settings Dialog recommends separate *Sort* and *Filter* entry points.
Each opens its own options. A combined settings dialog uses separate tabs, and its *Reset* clears them all.
Use column personalization for column order and visibility.
Change only the sort on a fixed dataset with distinct values. Verify the new order, unchanged result set, and unchanged filter badge.
Check reset behavior against the screen's documented scope.
[View Settings Dialog](../docs/ui-elements/view-settings-dialog.md) · [Table Personalization](../docs/foundations/best-practices/ui-elements/tables/overview-table-personalization.md)

**Selection.** Start with an authorized user and zero selected rows. Expose row checkboxes on the leading edge when the list supports bulk actions.
Show the named bulk action on the trailing side of the table toolbar, disabled until an eligible selection exists.
Where *Select All* is offered, align one visible master checkbox with the row checkboxes in each layout.
Fiori selects all items reachable by scrolling. For project-defined page selection, label the master checkbox with its page scope.
Fiori's infobar can show the selected count. In a custom selection header, the team can place that count after the checkbox.
Select one, select all, then clear the selection. Verify the partial state, affected rows, announced count, and action availability. Verify the documented selection scope after changing pages.
[Responsive Table](../docs/ui-elements/responsive-table.md) · [Toolbar Overview](../docs/ui-elements/toolbar-overview.md)

**Column settings.** Hide a populated field. Verify that its label and value disappear from the table and any mobile view governed by the same setting.
Restore the field in both layouts. If ordering is supported, verify the new field position in both.
When the screen promises saved preferences, verify the setting survives a reload.
[Responsive Table](../docs/ui-elements/responsive-table.md) · [Table Personalization](../docs/foundations/best-practices/ui-elements/tables/overview-table-personalization.md)

**Paged lists.** Fiori responsive list reports use scroll to load. Follow the screen's documented loading mode.
Look in the feature requirements and the screen's referenced design for an existing loading decision.
Ask the owner only if the project requires a per-screen decision and it is still open.
For a paged list with four arrows, one layout is `« ‹ 3 / 5 › »`. Centering the counter is a design choice.
Give each icon an accessible name and use the project tooltip component. From page 3 of 5, first, previous, next, and last should reach pages 1, 2, 4, and 5 respectively.
Check the displayed rows and counter after each move. Check disabled directions at both ends.
[List Report](../docs/page-types/floorplans/list-report-floorplan-sap-fiori-element.md) · [Icon button tooltips](../docs/ui-elements/button.md) · [Table Toolbar](../docs/ui-elements/table-bar.md)
