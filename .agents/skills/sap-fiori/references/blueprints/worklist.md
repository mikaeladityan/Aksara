# Worklist blueprint

A worklist shows the collection of work items a user has to process (review, then complete or delegate) in one table, with optional tabs and KPI tags and no filter bar.

**Use when:** users have numerous work items and must decide which to process first; they need a direct entry point for acting on work items; they switch between views of the same items as tabs ("Open", "In Process", "Completed"). Typical requests: "approval queue", "antrian persetujuan", "inbox tugas", "daftar tugas saya", "my tasks", "pending requests", "to-do list".
**Do not use when:** the items are not work items, the list is large, or tables and charts must be combined → list report; users find items in a large set by searching, filtering, sorting, and grouping → list report; users analyze, drill down, and watch KPI impact → analytical list page; one item in detail → object page.

Sources: [Worklist](../docs/page-types/floorplans/work-list.md), [When to Use Which Floorplan](../docs/page-types/floorplans/when-to-use-which-floorplan.md), [Page Catalog](../page-catalog.md)

Sections: 1 Zones · 2 Hierarchy plan · 3 Components · 4 Actions · 5 States and messages · 6 Titles and text · 7 Responsive and density · 8 Accessibility · 9 Common mistakes · 10 Mockup checklist

## 1. Zones

See the [desktop example](../web/visuals.md#worklist).

```text
+------------------------------------------------------------------------------+
| Purchase Requisitions  [Overdue Items 5]  [Due This Week 12]      [Share]    |  header title bar
+------------------------------------------------------------------------------+  (no header content)
| All (42)   Overdue (5)   Due This Week (12)   Completed (25)                 |  sticky tab bar
| Purchase Requisitions (5)   [Search      ] [Approve] [Reject] [Sort] [Set]   |  sticky table toolbar
| [ ] Requisition        Requester      Status          Due On         Amount  |  sticky column headers
| [ ] Laptops for Sales  Ana Wijaya     Overdue   Nov 20, 2026  8,450.00 EUR > |  content (table)
|     10004711                                                                 |
| [ ] Office Desks       Budi Santoso   Overdue   Nov 21, 2026  3,120.00 EUR > |
+------------------------------------------------------------------------------+
| [! 1]                                               [Save]  [Cancel]         |  footer (edit mode only)
+------------------------------------------------------------------------------+
```

- **Header title bar (mandatory):** a title or a page variant for the whole page (mandatory), one or more KPI tags next to the title (optional), and the header toolbar with global actions (mandatory). There is no header content, so no expand/collapse and no pin.
- **Content (mandatory):** an optional tab bar that works as a filter on the items below, and one table (mandatory). Each tab has its own table toolbar.
- **Footer toolbar (optional):** only for finalizing actions on the whole page and/or the message popover; visible only in edit mode; one footer for all tabs.
- **Variants:** simple worklist (title + table), worklist with tabs, worklist with KPI tags. Choose one by the user's need.

Sources: [Worklist](../docs/page-types/floorplans/work-list.md), [Dynamic Page Layout](../docs/page-types/page-layouts/dynamic-page-layout.md)

## 2. Hierarchy plan

| Level | Element | Fiori means (position, title style/heading level, object display, color token, action type) |
|---|---|---|
| L1 | Page title "Purchase Requisitions" + at most one KPI tag as the key fact ("Overdue Items 5") | Header title bar: title top left, static `h1`, page title style; KPI tag (generic tag) right after the title, value and status indicator in one semantic color |
| L2 | The table, the amount or quantity each item asks the user to authorize, and the processing action: a decision pair (*Approve* / *Reject* on selected items) or one key action (*Assign to Me*) | Content area; table title `h2` with count in the sticky table toolbar; object identifier in column 1; the authorized amount as the row's one emphasized object number. A decision pair gets equal weight (§4); a single key action is Emphasized when no other emphasized button is on the page |
| L3 | Tab bar with counts, more KPI tags, other actions (*Assign*, *Forward*), search, sort and settings, status column | Sticky tab bar; table toolbar Transparent buttons (icon-only for sort, group, settings); object status: descriptive text in `sap*TextColor`, icon only if its meaning is clear |
| L4 | Requester, IDs, due dates, units, labels | Object identifier secondary text; `sapContent_LabelColor`; small text only for units and timestamps |

- **Processing needs context:** most items need review first. Rows navigate to the object page, which holds *Approve* / *Reject* (Accept/Reject style in its header or footer). The worklist's own L2 action is then the table toolbar action for items that need no review, or none.
- **With an edit mode:** the most important global action (*Edit*) is Emphasized and leftmost in the header toolbar; the footer then shows *Save* (Emphasized) and *Cancel*, and table toolbar actions drop to Ghost or Transparent.
- **With tabs:** tabs are L3 navigation; their counts let users see where the work is.
- **Simple worklist:** title + table only; L1 has no fact.

Sources: [Worklist](../docs/page-types/floorplans/work-list.md), [Generic Tag](../docs/ui-elements/generic-tag.md), [Visual Hierarchy](../visual-hierarchy.md), [Toolbar Overview – Button Styles](../docs/ui-elements/toolbar-overview.md)

## 3. Components

| Need | Component | Notes / do not use when |
|---|---|---|
| Page title / saved views | Title, or page-level variant management | Variants save tabs, tables, and personalization. Without variants, a title that describes the view |
| Track the impact of the user's work | KPI tag (generic tag) | Status indicator mandatory, semantic colors only; title of up to 3 words; value + unit in the indicator's color; press opens only a popover or analytical card. Never decoration or navigation |
| Split work into categories | Icon tab bar as filter | Optional "All" tab first with the total; count on every tab; text-only, unless semantic colors are needed (then semantic icons on all semantic tabs, and text that says the meaning) |
| The work items | Responsive table (default); any table or list fits | Grid, analytical, and tree tables only on desktop and tablet |
| Find an item | Search field in the table toolbar | There is no filter bar on a worklist; never add one (use a list report) |
| Row identity / key number / status | Object identifier / object number / object status | Name bold with ID; one emphasized number, the amount or quantity being authorized; status as text, icon optional |
| Sort, filter, group | Icon-only buttons → view settings dialog with only the needed features | More than 20 columns or multi-level sorting → P13n dialog |
| Column settings | Table personalization dialog | Offer only if more columns than fit a tablet (usually five) are needed |
| Review an item | Row navigation (chevron) → object page | Show all the item's actions on the detail page |
| Cross references | Link → quick view | — |
| Rows with errors or warnings | Message strip above the table + row highlight | One strip per area |

Sources: [Worklist](../docs/page-types/floorplans/work-list.md), [Worklist (SAP Fiori elements)](../docs/discover/frameworks/sap-fiori-elements/list-report/worklist-sap-fiori-elements.md), [Generic Tag](../docs/ui-elements/generic-tag.md), [Icon Tab Bar](../docs/ui-elements/icontabbar.md), [Table Toolbar](../docs/ui-elements/table-bar.md), [Responsive Table](../docs/ui-elements/responsive-table.md)

## 4. Actions

| Toolbar | Action | Button type | Enabled / visible rule | Order |
|---|---|---|---|---|
| Header toolbar | Most important global action (*Edit* the table) | Emphasized if it is the page's primary, else Ghost | Hidden without authorization | Leftmost |
| Header toolbar | Other global actions (*Delete*) | Ghost, text | Hidden without authorization | Business → manage content → layout |
| Header toolbar | *Share* | Ghost, icon-only + tooltip | Only if sharing makes sense | Last |
| Table toolbar | Search | Search field | No filter bar on the page | After the title |
| Table toolbar | Decision pair on selected items (*Approve*, *Reject*) | Equal weight: both Transparent text buttons (a content toolbar only has Emphasized, Ghost, and Transparent). Accept / Reject styles belong to the header or footer toolbar, so use them there when deciding is the page's main task; either way no Emphasized button on the page | Disabled when no items or only unsuitable items are selected | Business group, first; positive before negative |
| Table toolbar | A single key processing action on selected items (*Assign to Me*), when there is no decision pair | Emphasized when the page has no other primary; Ghost when it has one | Same selection rule | Business group, first |
| Table toolbar | *Assign*, *Forward* | Transparent, text; similar actions in a menu button | Same selection rule; hidden without authorization | After the key actions |
| Table toolbar | *Create* / *Add* (if items can be added) | Transparent, text | Always enabled; never overflows | Business group |
| Table toolbar | *Sort*, *Group*, *Settings* | Transparent, icon-only + tooltip | Not for tables with up to about 20 entries | Sort, Group, Personalization |
| Table toolbar | *Export to Spreadsheet* | Transparent (menu button) | Offered only when users need the data outside the app; once offered, enabled whenever the table has rows | Export group, last |
| Footer (edit mode) | *Save* / *Submit* | Emphasized | Always enabled; validates on press | Leftmost |
| Footer (edit mode) | *Cancel* | Transparent | Always | Last |
| Footer | Message button | Icon + count of the most critical type | Only while messages exist | Left |

- **Decision pairs:** the decision's meaning (approve / reject) and the button style a placement allows are separate things. Fiori defines the Accept/Reject styles for header and footer toolbars (the item's object page) and only Emphasized, Ghost, and Transparent for content toolbars, so a pair on the table toolbar is two equal Transparent text buttons, and a pair in a header or footer is Accept + Reject. A primary and a semantic action never appear together. An Emphasized *Approve* beside a Transparent *Reject* picks the outcome before the user has reviewed the items: give both the same weight, and never put an Emphasized button next to an Accept/Reject pair.
- **Show what is being authorized:** the selection count and, when items carry amounts or quantities, a total next to the decision (table toolbar or infobar) and again in the confirmation. Rules for the total:
  - Add up only the rows the action will really apply to. If some selected rows are ineligible and the user continues with the rest, the confirmation names that smaller set ("Approve the 3 eligible of 5 selected: 126 bottles?"), and the figure next to the buttons agrees with it.
  - Never add different currencies or units. Group by currency or unit ("EUR 1,200.00 + USD 300.00", "40 bottles + 12 kg"), or use a conversion the business process defines and say so. When no total is meaningful, show the count and the itemized values in the confirmation.
  - Recompute when the selection changes. Items without an amount contribute to the count only.
- **Row actions:** navigation chevron at the row end. A line item action (*Approve*, *Assign*, *Start*/*Stop*) only for frequent tasks, at most one per row; hide it when unusable, never disable it.
- **Partial processing:** warn **before** acting when some selected items cannot be processed (count, reason, continue or cancel); report after if that is unknown beforehand.
- After completing a task entered from the worklist, restore that list and confirm the outcome. Remove the item or move it to Completed as the lifecycle requires. For entry from a notification, provide a route based on the recipient’s next task.
- **Never:** finalizing actions in the header toolbar; *Maximize* on the table; main actions in the overflow.

Sources: [Worklist – Actions](../docs/page-types/floorplans/work-list.md), [Action Placement](../docs/foundations/best-practices/global-patterns/action-placement.md), [Button](../docs/ui-elements/button.md), [Toolbar Overview](../docs/ui-elements/toolbar-overview.md), [Table Toolbar](../docs/ui-elements/table-bar.md), [Responsive Table – Actions](../docs/ui-elements/responsive-table.md), [UI Element States](../docs/foundations/best-practices/ui-elements/ui-element-states.md), [Form Field Validation](../docs/ui-elements/form-field-validation.md)

## 5. States and messages

For KPI values, counts, and charts the role monitors or decides from, [Dashboards](../dashboard.md) §4, a skill
standard, adds what this table leaves open (old data, a failed refresh, late answers). This table wins where they differ.

| Situation | What to show | Text pattern |
|---|---|---|
| App launch | Placeholder loading (skeleton) | — |
| Table or tab loads | Busy state on the table after about 1 s, no rows or text | — |
| All work done (empty queue) | Table no-data text or illustrated message (size L) naming the object; remove the count | "There are no purchase requisitions to approve." |
| Empty tab | Same, specific to the tab; tab shows "(0)" | "No overdue purchase requisitions" |
| Search finds nothing | No-data text adapted to search only | "No purchase requisitions found. Try adjusting your search." |
| Item processed on its object page | Back to the worklist; item removed or moved to "Completed"; tab counts and KPI tags update; toast | "Purchase requisition 10004711 was approved." |
| Bulk action, all succeed | Toast; items still in the list stay selected | "5 purchase requisitions were approved." |
| Bulk action, some ineligible (known before) | Warning message box [*Approve*, *Cancel*] | "2 of 5 purchase requisitions can't be approved. Do you still want to approve the remaining 3 purchase requisitions?" |
| Bulk action, partial backend failure | Message view in a dialog [*Close*] | "3 of 5 purchase requisitions were approved." |
| Rows with errors or warnings | Message strip above the table; row highlight; object status in the row | What is wrong, then what to do |
| Load error that blocks work | Message box | Problem, then what to do |
| Edit mode with unsaved changes | Data loss warning on *Cancel* or in-app navigation | — |
| Decision dialog with a typed reason: *Cancel* or Escape | Keep the text for the next opening, or ask before discarding it; focus the keep-editing choice first | — |
| Decision running | Busy state on the dialog or the selected rows; the reason field and selection are locked until it returns | — |
| Decision rejected (server answered no: a rule, a permission) | One item: error message box with the reason. Several: one result dialog with a message view, a summary line and one message per item. The items stay selected and unchanged, the typed reason is kept; no toast | "The transfer couldn't be approved: there is not enough stock of Oud Royale." |
| Decision outcome unknown (timeout, connection lost after sending) | Keep the items "pending" and the reason; look each one up by its ID (send every decision with an operation ID); report the result per item in one dialog: applied ones count as done, ones the server confirms as not applied can be retried with the same operation ID, ones still unknown get *Check Again*, never a second submit; no toast, never "unchanged" | "The result could not be confirmed. 2 transfers are approved; 1 is still being checked." |
| Item changed by someone else meanwhile | Part of the same result dialog (one message per affected item), list refreshed; keep the typed reason | "Transfer 4711 was already approved by another user." |

Sources: [Worklist](../docs/page-types/floorplans/work-list.md), [Responsive Table – Loading, Empty Tables](../docs/ui-elements/responsive-table.md), [Empty States](../docs/foundations/best-practices/global-patterns/designing-for-empty-states.md), [Busy Handling](../docs/foundations/best-practices/ui-elements/busy-handling.md), [Processing Multiple Items](../docs/foundations/best-practices/global-patterns/messaging/processing-multiple-items.md), [Message Toast](../docs/ui-elements/message-toast.md), [Patterns and States – Never Lose User Work](../patterns-and-states.md), [UI Text Guidelines](../docs/foundations/writing-and-wording/ux-writing/ui-text-guidelines-for-sap-fiori.md)

## 6. Titles and text

- **App name** matches the tile: verb + plural object ("Approve Purchase Requisitions"), or "My …" for the user's own items ("My Leave Requests").
- **Page title:** a title that describes the view, normally the plural object type ("Purchase Requisitions"); always a title or a page variant.
- **Headings:** `h1` = page title (static; visually hidden `h1` when a variant selector is the visible title); `h2` = table title. Tabs are a tab list, not headings.
- **Table title with count:** "Purchase Requisitions (42)"; use a generic "Items (42)" if it would repeat the tab label. Remove the count at zero.
- **Tabs:** Title Case, short (labels never truncate), count inline in parentheses: "Overdue (5)". An "All" tab names the object type.
- **KPI tag title:** meaningful, up to 3 words ("Overdue Items"); value with unit, formatted by locale.
- **Buttons:** verb first (*Approve*, *Reject*, *Assign*, *Forward*); toasts never say "successfully".
- **Empty texts:** headline = the reason, one line, no period; description up to 3 sentences with the next step.
- **Capitalization:** English uses Title Case for titles, tabs, buttons, and column headers, and sentence case for messages and placeholders. Other languages follow their own convention.

Sources: [UX Writing](../ux-writing.md), [Worklist](../docs/page-types/floorplans/work-list.md), [Page Header](../docs/page-types/page-layouts/page-header.md), [Responsive Table – Table Title](../docs/ui-elements/responsive-table.md), [Icon Tab Bar](../docs/ui-elements/icontabbar.md), [Generic Tag](../docs/ui-elements/generic-tag.md)

## 7. Responsive and density

For phones and tablets follow the [responsive guide](../web/responsive.md#android-patterns-on-the-web) first. The small and medium Web rules below apply only where compatible with the selected Android pattern. Use [object cells](../mobile/layouts.md#list-to-detail) for lookup and a table for aligned comparison. For filters use a full-screen dialog on phones and a modal on tablets when space permits.

| Size | Behavior |
|---|---|
| S ≤599 | The title keeps priority: KPI tags and global actions move into the overflow before the title wraps or truncates; tabs scroll or overflow; table keeps the identifier (and key attribute if it fits), the rest pops in with labels above values |
| M 600–1023 | Columns pop in as space runs out; cozy on touch |
| L 1024–1439 | About 8 columns at full width (3–5 in a flexible column layout); compact with a mouse |
| XL ≥1440 | As L; a worklist with little content may use letterboxing (max 1280 px) |

- The header never collapses: there is no header content, expand/collapse, or pin.
- Grid, analytical, and tree tables run on desktop and tablet only; phones need a reduced app with a responsive table or list.
- Density: compact with mouse and keyboard, cozy (44px targets) on touch; one density per page.

Sources: [Worklist – Responsiveness](../docs/page-types/floorplans/work-list.md), [Dynamic Page – Responsiveness](../docs/page-types/page-layouts/dynamic-page-layout.md), [Page Header](../docs/page-types/page-layouts/page-header.md), [Responsive Table](../docs/ui-elements/responsive-table.md), [Icon Tab Bar](../docs/ui-elements/icontabbar.md), [Responsive vs. Adaptive](../docs/discover/sap-design-system/vision-and-mission/responsiveness-adaptiveness.md), [Content Density](../docs/foundations/visual/cozy-compact.md)

## 8. Accessibility

- **Initial focus:** a table only → first line item; with a tab bar → first tab.
- **Structure:** one `h1`, `h2` table title, no skipped levels. Landmarks: banner (shell bar), main (the page), and the footer toolbar.
- **KPI tags** are buttons when they open a popover or card: the accessible name holds title, value, and status ("Overdue Items, 5, critical"). Status is never color alone: indicator, text, and optional message icon.
- **Semantic tabs:** semantic icon on every semantic tab plus tab text that carries the meaning.
- **Keyboard:** in the table, Space selects the focused row, Enter opens it, Ctrl+A selects all, Shift extends a range; the context menu opens with Shift+F10.
- **Announce** through a live region: search result counts, items removed after processing, toasts, and changed tab counts (after an automatic update: one message for the update, `../dashboard.md` §4).
- **Sticky parts** (tab bar, table toolbar, column headers, footer): set `scroll-padding-top` and `scroll-padding-bottom` to their height so focus is never hidden (WCAG 2.4.11).
- **Names:** tooltip + accessible name on *Share*, *Sort*, *Group*, and *Settings*; row checkboxes named per item ("Select purchase requisition 10004711").
- **Targets** at least 24×24 px in compact and 44px in cozy; at 320 px no horizontal page scroll (WCAG 1.4.10). The search input uses 16px text on touch; never disable zoom.
- **Dragging** (reordering items) only in addition to visible buttons with keyboard support (WCAG 2.5.7).

Sources: [Worklist – Initial Focus](../docs/page-types/floorplans/work-list.md), [Generic Tag](../docs/ui-elements/generic-tag.md), [Icon Tab Bar – Semantic Tabs](../docs/ui-elements/icontabbar.md), [Responsive Table](../docs/ui-elements/responsive-table.md), [Invisible Message](../docs/ui-elements/invisible-message.md), [Accessibility and Devices](../accessibility-and-devices.md)

## 9. Common mistakes

- Using a worklist for items that are not work items, or for a large set users must search and filter (list report).
- Adding a filter bar, header content, expand/collapse, or pin.
- Finalizing actions in the header toolbar; a footer in display mode or one footer per tab.
- Tabs without counts; icons on tabs that carry no semantic meaning; semantic colors used for decoration.
- Line item actions disabled instead of hidden.
- After processing, the item stays unchanged in the list and no toast confirms the action.
- KPI tags that do not change with the user's actions, used as decoration, or used for navigation.
- AI defaults: a row of KPI tiles above the table instead of KPI tags in the title bar; Approve and Reject both Emphasized, an Emphasized *Approve* next to a quiet *Reject*, or an Emphasized button next to Accept/Reject; a filter row or sidebar; status as strongly filled pills; "No data" as the empty text.

Sources: [Worklist – Top Tips](../docs/page-types/floorplans/work-list.md), [Generic Tag](../docs/ui-elements/generic-tag.md), [Toolbar Overview](../docs/ui-elements/toolbar-overview.md), [AI Defaults](../ai-defaults.md)

## 10. Mockup checklist

- **[Phone and tablet](../web/responsive.md).** Show an actionable queue item and the return to the queue after processing it. Keep selection scope and item identity clear.
- **Zones at L width:** shell bar placeholder, header title bar with the `h1`, 1–2 KPI tags, and global actions; sticky tab bar (if the plan uses tabs); sticky table toolbar with title, count, search, and actions; the table. Draw the footer only for an edit-mode variant.
- **Sample data:** 8–12 rows of realistic work items: readable names with IDs, requesters, due dates (some overdue), amounts with ISO currency, 2–3 statuses. Tab counts add up ("All (42)" = the other open tabs + "Completed"); the table count matches the active tab; KPI values agree with the rows.
- **`data-level`:** `1` on the page title and the key KPI tag; `2` on the table block and the key processing action; `3` on tabs, other KPI tags, search, secondary actions, and the status column; `4` on IDs, requesters, dates, units, and labels.
- **Primary action:** at most one Emphasized button (a single key table action, or *Edit* in the header for the edit variant); a decision pair has none (equal weight).
- **Selected state:** depends on where the work happens.
  - *Actions on the worklist* (bulk decision, assignment): draw the queue with 1–3 rows selected, the selection count (and the total, grouped by currency or unit, if items carry one), and the decision or assignment actions enabled; that is what the user must judge before approving the layout. List the no-selection state (actions disabled) in the plan.
  - *Decisions on the object page* (the worklist only navigates): there is no selected state; draw the row that opens the item (chevron, hover or pressed state) and name the object page it leads to.
  - *A frequent action inside each row* (a line item *Assign* or *Approve*): no selection either; draw the row with its inline action and, if it asks for confirmation, that confirmation.
  - When the brief gives quantities or amounts (bottles, a value), the selected frame shows the total for the selected rows, by unit or currency.
- **List in the plan instead of drawing:** busy, empty queue, empty tab, no search results, item processed (removed + toast), bulk results, load error, edit mode with footer and data loss warning, initial focus, and focus order.

Sources: [Visual Hierarchy – Plan](../visual-hierarchy.md), [Accessibility and Devices – Page Plan](../accessibility-and-devices.md), [AI Defaults](../ai-defaults.md)
