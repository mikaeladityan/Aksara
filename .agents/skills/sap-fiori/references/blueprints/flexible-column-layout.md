# Flexible Column Layout blueprint

A layout that shows up to three pages side by side (list → detail → detail-detail), so users drill down without leaving the list.

**Use when:** users pick an item from a list and work on its details, possibly one level deeper (order → item). Typical requests: "daftar di kiri detail di kanan", "master-detail pesanan", "pilih pesanan lalu lihat item dan sub-item", "inbox-style list with a detail pane", "split view for purchase orders".
**Do not use when:** a main page with extra side content (workbench, tools) → dynamic side content; a dashboard of context-independent pages → overview page; several instances of one object type open at once → multi-instance handling; one object split into columns, or only a little information → object page or dynamic page. Never embed an overview page or the launchpad in a column.

Sources: [Flexible Column Layout](../docs/page-types/page-layouts/flexible-column-layout.md), [Flexible Column Layout (Web Component)](../docs/page-types/page-layouts/flexible-column-layout-web-component.md)

Sections: 1 Zones · 2 Hierarchy plan · 3 Components · 4 Actions · 5 States and messages · 6 Titles and text · 7 Responsive and density · 8 Accessibility · 9 Common mistakes · 10 Mockup checklist

## 1. Zones

See the [desktop example](../web/visuals.md#flexible-column-layout).

```text
+------------------------------------------------------------------------------+
| Shell bar: < Back   Manage Purchase Orders (app title while 2+ columns)      |
+-------------------+--------------------------------------+-------------------+
| Purchase Orders   | PO 4500012           [Edit] [Share]  | Item 10   [⤢] [×] |
| [Search]  (124)   | In Approval · Supplier: Acme Corp    | Steel Bolts M8    |
|-------------------| General Information | Items          |-------------------|
|▌PO 4500012  12.4K | General Information (form)           | Item details      |
| PO 4500013   980  | Items (4)  (table, 3–5 columns)  >   | (form)            |
| PO 4500014  2.1K  |                                      |                   |
|                   |                     own footer (edit) |  own footer      |
+-------------------+--------------------------------------+-------------------+
   column 1: 25 %  ||  column 2: 50 %                      ||  column 3: 25 %
```

- **Shell bar:** Back and the app title while more than one column is visible; the page title in full screen or on S.
- **Column 1 (begin, mandatory):** the list page, usually a list report (also a worklist or a dynamic page with a list).
- **Column 2 (mid, on selection):** the object page of the selected item.
- **Column 3 (end, on drilldown):** the object page of a subobject or item. A fourth level opens full screen, without layout actions.
- **Per column:** its own dynamic page header, its own scrolling, its own footer toolbar. No header, footer, or scrollbar spans columns.
- **Layout actions (last column only):** Enter/Exit Full Screen and Close, rightmost in the column header.
- **Between columns:** layout splitter (drag) in SAPUI5, layout arrows in Web Components.

Sources: [Flexible Column Layout](../docs/page-types/page-layouts/flexible-column-layout.md), [Flexible Column Layout (Web Component)](../docs/page-types/page-layouts/flexible-column-layout-web-component.md), [List Report](../docs/page-types/floorplans/list-report-floorplan-sap-fiori-element.md), [Best Practices for Designing SAP Fiori Apps](../docs/discover/sap-products/sap-s4hana-only/best-practices-for-designing-sap-fiori-apps.md), [Dynamic Page Layout](../docs/page-types/page-layouts/dynamic-page-layout.md)

## 2. Hierarchy plan

| Level | Element | Fiori means (position, title style/heading level, object display, color token, action type) |
|---|---|---|
| L1 | Title of the rightmost open column (the object in work) and its one status | Title bar of that column, top left; `h2` under the app-title `h1`; object status with text (semantic text color) |
| L2 | Content of that column (first section) and its primary action | Its first anchor section; Edit Emphasized in its header (display) or Save Emphasized in its footer (edit) |
| L3 | List column, anchor bar or tabs, secondary actions, layout actions | List title with count; selected row highlighted; object identifier (name bold, ID below) and one emphasized object number per row; Ghost secondary actions |
| L4 | IDs, dates, labels, units, secondary list text | `sapContent_LabelColor`; short list texts; small text only for timestamps and units |

- **Start (one column):** the list is the whole page: L1 = list title ("Purchase Orders"), L2 = the list and its Create action.
- **Three columns:** L1 moves to the column 3 item; column 2 becomes L3 context.
- **Full screen:** the column shown alone carries L1–L4 like a full-screen floorplan.
- **Edit in a column:** that column's footer holds the primary action; other columns stay as they are.

Sources: [Visual Hierarchy](../visual-hierarchy.md), [Object Display Components](../docs/ui-elements/object-display-elements.md), [Toolbar Overview](../docs/ui-elements/toolbar-overview.md), [Flexible Column Layout](../docs/page-types/page-layouts/flexible-column-layout.md)

## 3. Components

| Need | Component | Notes / do not use when |
|---|---|---|
| The layout | Flexible column layout | Provides no content; each page must be responsive down to phone size; dynamic page recommended |
| List in column 1 | List report (usually) with a responsive table, or a list | 3–5 table columns inside the layout (about 8 only at full width); list texts as short as possible |
| Mark the open item | Single select master selection | Single selection: no extra "navigated" indicator. Multi-select tables: "navigated" indicator, never two on one page |
| Detail in column 2 | Object page | Its tabs and anchors affect only its column |
| Detail-detail in column 3 | Object page of the subobject | Draft apps: Apply saves the draft and closes this column |
| Analytics in a column | Analytical list page | Only without KPIs, or the column must be at least M |
| Extra content beside a page | Dynamic side content | Not a further column |
| Several objects open | Multi-instance handling | Not columns |
| Dialog from a column | Dialog centered on the whole screen | Never centered inside a column |
| Draft handling | Fiori elements implementation | Strongly recommended when drafts are used |

Sources: [Flexible Column Layout](../docs/page-types/page-layouts/flexible-column-layout.md), [Responsive Table](../docs/ui-elements/responsive-table.md), [List](../docs/ui-elements/list-overview.md), [Object Page Footer Bar](../docs/discover/frameworks/sap-fiori-elements/object-page/object-page-footer-bar-sap-fiori-elements.md), [Analytical List Page](../docs/page-types/floorplans/analytical-list-page.md), [Dynamic Side Content](../docs/ui-elements/dynamic-side-content.md), [Multi-Instance](../docs/page-types/page-layouts/multi-instance-handling-floorplan.md)

## 4. Actions

| Toolbar / place | Action | Button type | Enabled / visible rule | Order |
|---|---|---|---|---|
| Last column, layout actions | Enter Full Screen / Exit Full Screen | Transparent, icon-only, tooltip | More than one column (Exit only in full screen); not on S | Left of Close, after all other actions; never overflow |
| Last column, layout actions | Close | Transparent, icon-only, tooltip | Last column (column 2 when column 3 is minimized); also in full screen | Rightmost; never overflow |
| Column header | Edit, Delete, Share, paging | Edit Emphasized when it is the page's primary; others Ghost; generic icons with tooltips | Paging (up/down) hidden while several columns are visible | Business → generic; paging right of Share |
| Column footer | Save / Create / Apply; Cancel or Discard Draft | Emphasized; Transparent | Edit or create mode of that column only | Forward path first, negative last |
| Column 1 table toolbar | Create, Delete (selected), settings | Transparent; one Ghost if the page has a primary | Create enabled; selection actions need a selection | Right-aligned |

- Layout actions always sit at the very right, separated from global actions; on columns under 1280 px wide they move to a row above the global actions. Close is a negative path (Transparent); Full Screen uses the same style as its pair.
- **Navigation:** row press opens the next column; Back closes the rightmost column or exits full screen, by the last action. Back never reopens a column closed with Close or restores an earlier ratio.
- **Full screen:** forward navigation stays full screen; Back steps back in full screen to where it began, then returns to columns.
- **Selection:** a new item in column 1 replaces column 2 and closes column 3. Filtering in a column changes no other column.
- **History:** selecting in the list column on desktop/tablet replaces the URL; on phones each column is a page (push). Every layout is bookmarkable; deep links restore layout and widths and scroll the list to the selected item.
- **Minimized column 3:** expanding column 1 minimizes column 3; Close, Full Screen, and splitter then sit on column 2's right border.

Sources: [Flexible Column Layout](../docs/page-types/page-layouts/flexible-column-layout.md), [Dynamic Page Layout](../docs/page-types/page-layouts/dynamic-page-layout.md), [Header Toolbar](../docs/ui-elements/header-toolbar.md), [Toolbar Overview](../docs/ui-elements/toolbar-overview.md), [Navigation](../docs/foundations/best-practices/global-patterns/navigation/navigation.md), [Action Placement](../docs/foundations/best-practices/global-patterns/action-placement.md)

## 5. States and messages

| Situation | What to show | Text pattern |
|---|---|---|
| App start | One column (two only if the use case needs it); never an empty detail column | — |
| Column loading | Placeholders only in the newly loaded column; later loads: busy state in that column after ~1 s | — |
| List empty | Illustrated message in column 1 that says why and what to do | "No purchase orders found. Try adjusting your search and filter settings." |
| Item deleted | Select the next item (previous if it was the last) or close the detail columns; all deleted → close all columns; toast | "Purchase order deleted" |
| Close with unsaved changes (column 3 minimized) | Data-loss warning dialog | "Discard all changes?" [Discard, Cancel] |
| Deep link to a missing object | Empty page in the column where the object was | "The <object> is no longer available." |
| Saved in a column | Message toast; that column returns to display | "Purchase order saved" |
| Field errors on save | Message popover from that column's footer message button | — |
| Column opened or closed | Announce it in a live region | "<Page title> opened" |

Sources: [Flexible Column Layout](../docs/page-types/page-layouts/flexible-column-layout.md), [Placeholder Loading](../docs/ui-elements/placeholder-loading.md), [Busy Handling](../docs/foundations/best-practices/ui-elements/busy-handling.md), [Navigation – Deep Linking](../docs/foundations/best-practices/global-patterns/navigation/navigation.md), [Draft Handling](../docs/foundations/best-practices/global-patterns/object-handling/draft-handling.md), [Empty States](../docs/foundations/best-practices/global-patterns/designing-for-empty-states.md), [Message Handling](../docs/foundations/best-practices/global-patterns/messaging/messaging.md), [Invisible Message](../docs/ui-elements/invisible-message.md)

## 6. Titles and text

- **Shell bar:** app title while more than one column is visible ("Manage Purchase Orders"); page title in full screen and on S.
- **Column titles:** each column keeps its floorplan's title: list → plural object type ("Purchase Orders"); object → name or ID, typed if unclear ("Purchase Order: 4500012"); item → "Item 10" or the item name.
- **Heading levels:** one `h1` for the whole layout (the app title, visually hidden where the shell does not render it); every column page title `h2`; sections in a column `h3`, subsections `h4`. The same structure in every column.
- **Breadcrumbs:** only in full screen with one column visible.
- **List text:** short; format large numbers (short format) instead of long strings.
- **Tooltips:** "Enter Full Screen", "Exit Full Screen", "Close"; paging "Previous <Object>" / "Next <Object>", never bare Next/Previous.
- **Capitalization:** English Title Case for titles, tooltips, and buttons; other languages follow their own convention.

Sources: [Flexible Column Layout](../docs/page-types/page-layouts/flexible-column-layout.md), [Page Header](../docs/page-types/page-layouts/page-header.md), [Title Hierarchy Guidance](../docs/foundations/best-practices/ui-elements/title-hierarchy-guidance.md), [Header Toolbar – Paging](../docs/ui-elements/header-toolbar.md), [List](../docs/ui-elements/list-overview.md), [UX Writing](../ux-writing.md)

## 7. Responsive and density

For phones and tablets follow the [responsive guide](../web/responsive.md#android-patterns-on-the-web) first. The small and medium Web rules below apply only where compatible with the selected Android pattern.

| Size | Behavior |
|---|---|
| S ≤599 | One column: the rightmost page full screen (when starting with two columns, show the first). No Full Screen; each column is its own page in history; page title in the shell bar |
| M 600–1023 | Full screen or two columns (default 67:33). With three pages, show columns 1+2 or 2+3 and switch via splitter or layout arrows (M only) |
| L 1024–1439 | Full screen, two columns (67:33 default, 33:67 if needed), three columns (25:50:25 default; 25:25:50, 50:25:25) |
| XL ≥1440 | As L |

- The layout switches in real time on resize and loads the size's default layout when no state is saved.
- No letterboxing. The layout adds no padding around content: align controls inside each column.
- Layout actions follow the column's width: below 1280 px in a row above global actions, from 1280 px on the same row.
- Density: compact on desktop with mouse, cozy on touch; never mixed. Touch input text 16px (skill standard). One column on S keeps the page free of horizontal scroll at 320 px.

Sources: [Flexible Column Layout](../docs/page-types/page-layouts/flexible-column-layout.md), [Flexible Column Layout (Web Component)](../docs/page-types/page-layouts/flexible-column-layout-web-component.md), [Dynamic Page Layout](../docs/page-types/page-layouts/dynamic-page-layout.md), [Content Density](../docs/foundations/visual/cozy-compact.md), [SKILL.md](../../SKILL.md)

## 8. Accessibility

- One `h1` for the layout; column titles `h2`; consistent levels below (see section 6).
- Landmarks: `main` around the layout; each column a region named by its page title.
- Layout actions are icon-only: tooltip and accessible name on each; targets ≥24×24 px compact, 44 px cozy.
- Column resizing by drag needs a single-pointer and keyboard alternative (WCAG 2.5.7): layout arrows or buttons, plus a focusable splitter that responds to arrow keys.
- Focus (skill rule; the layout page sets none): when a column opens, move focus to its page title; when it closes, return focus to the list item that opened it. Announce both in a live region.
- Expose the selected list item to assistive tech (selected state), not by highlight color alone.
- Each column scrolls on its own: sticky column headers and footers must not hide the focused element (WCAG 2.4.11).
- No horizontal page scroll at 320 px; never disable zoom.

Sources: [Flexible Column Layout](../docs/page-types/page-layouts/flexible-column-layout.md), [Flexible Column Layout (Web Component)](../docs/page-types/page-layouts/flexible-column-layout-web-component.md), [Title Hierarchy Guidance](../docs/foundations/best-practices/ui-elements/title-hierarchy-guidance.md), [Drag and Drop](../docs/foundations/interaction/drag-and-drop-overview.md), [UI Element States](../docs/foundations/best-practices/ui-elements/ui-element-states.md), [Invisible Message](../docs/ui-elements/invisible-message.md), [SKILL.md](../../SKILL.md)

## 9. Common mistakes

- An empty detail column ("Select an item to see details") at start, or starting with three columns.
- Two or three columns on a phone; the 1+2 / 2+3 switching used on L or XL.
- The layout used for dashboards, side panels, a single split object, little content, or several open instances.
- An overview page or the launchpad inside a column; letterboxing around the layout.
- One header, footer, or scrollbar spanning all columns.
- Full Screen or Close in the overflow, not rightmost, or in a column that is not the last; Full Screen on S.
- Back reopening a column closed with Close.
- Breadcrumbs or paging arrows while several columns are visible; two "navigated" indicators.
- Dialogs centered inside a column; an 8-column table squeezed into column 1.
- Columns styled as floating cards with heavy shadows, gradients, or colored dividers.

Sources: [Flexible Column Layout](../docs/page-types/page-layouts/flexible-column-layout.md), [Responsive Table](../docs/ui-elements/responsive-table.md), [Shadow Concept](../docs/foundations/visual/shadow-concept.md), [Visual Hierarchy](../visual-hierarchy.md)

## 10. Mockup checklist

- **[Phone and tablet](../web/responsive.md).** Show list to detail and Back on a phone. On tablet, show the selected object in the available panes and retain it when collapsing to one pane.
- At L width: two columns after selecting an item (list + object page) with the selected row marked, Full Screen and Close at the right of column 2; add a three-column frame (25:50:25) if the plan has a drilldown level.
- Realistic data: 8–12 list rows with names, IDs, amounts with currency, one status; an object header with one status; one form section and one item table.
- `data-level="1"` rightmost column title and status; `"2"` its first section and primary action; `"3"` list column, anchor bar, secondary and layout actions; `"4"` IDs, dates, labels, units.
- Primary action: name it per column (Edit, Emphasized, column 2 header; or Save in its footer in edit).
- List in the plan, do not draw: one-column start, full screen, minimized column 3, loading, empty list, deleted item, missing deep link, unsaved-changes dialog.

Sources: [Visual Hierarchy](../visual-hierarchy.md), [Flexible Column Layout](../docs/page-types/page-layouts/flexible-column-layout.md)
