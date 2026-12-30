# Dynamic Page blueprint

The generic SAP Fiori page (header, content area, optional footer) for use cases no floorplan covers: settings pages, simple forms, and pages built from a few content blocks.

**Use when:** no floorplan fits the task; a settings or configuration page with room for several sections; a simple create or edit form; a page that combines a few blocks (form + table + chart) without filters; an object with only one section and no editable header; a freestyle app. Typical requests: "halaman pengaturan", "halaman profil pengguna", "form sederhana untuk ubah alamat gudang", "configuration page", "page with a form and a small table".
**Do not use when:** very little information → dialog (or letterboxing if a page is unavoidable); quick personal preferences without leaving the context → Settings dialog; one object with several sections → object page; find items in a large set with filters → list report; process a set of work items → worklist; a long or unfamiliar task in 3–8 steps → wizard; go to one known object → initial page; role dashboard of cards → overview page; list → detail → flexible column layout. Never use a plain dynamic page where a Fiori elements floorplan already provides it.

Sources: [Dynamic Page Layout](../docs/page-types/page-layouts/dynamic-page-layout.md), [Settings](../docs/ui-elements/settings.md), [When to Use Which Floorplan](../docs/page-types/floorplans/when-to-use-which-floorplan.md), [Floorplans and Layouts](../floorplans-and-layouts.md)

Sections: 1 Zones · 2 Hierarchy plan · 3 Components · 4 Actions · 5 States and messages · 6 Titles and text · 7 Responsive and density · 8 Accessibility · 9 Common mistakes · 10 Mockup checklist

## 1. Zones

See the [desktop example](../web/visuals.md#dynamic-page).

```text
+------------------------------------------------------------------------------+
| Shell bar                                                                    |
+------------------------------------------------------------------------------+
| Home / Warehouses                                          breadcrumbs (opt.)|
| Warehouse Settings      [key information]     [Edit] [Share]    title bar    |
| header content (optional, collapsible)                     [^] [pin]         |
+------------------------------------------------------------------------------+
| General Information                                         [block toolbar]  |
|   Label           Label           Label         (one layout: form)          |
| Storage Bins (12)                               [Add] [Delete] [settings]    |
|   table rows ...                                (one layout: table)         |
+------------------------------------------------------------------------------+
| [! 2]                                              [Save] [Cancel]   footer  |
+------------------------------------------------------------------------------+
```

- **Header title bar (mandatory, always visible):** title (text, link, or variant management) left; subtitle below; breadcrumbs above (optional); key information middle-left (text, mini facets, tag or status; KPI tags only on the analytical list page and worklist); global actions right; layout actions only inside a flexible column layout.
- **Header content (optional):** anything the use case needs; hidden when collapsed. Without header content, use a static header: no expand/collapse, no snap, no pin.
- **Header navigation (optional):** none → content blocks directly; anchor bar → sections holding content blocks; tabs → a tab container holding content blocks. Needing several sections usually means object page.
- **Content area (mandatory):** one or more **content blocks**. A content block is a container with a title, an optional toolbar on top, and one layout for its controls (form, table, chart, list).
- **Footer toolbar (optional, floating):** message button left, draft indicator, finalizing actions right. Shown only when it holds actions, messages, or a draft indicator.

Composing content blocks:

- One block per aspect of the page content (a business object, a workflow, a settings group); order blocks by the task, most used first.
- Forms: one group → form title, no group title; the form is the only element and has several groups → group titles; the form sits among tables or lists → form title as its caption; very distinct groups → several forms, each titled.
- Tables: a responsive table with its toolbar (title with count, actions, settings). Charts: chart title plus the chart.
- Card-like, non-editable content: a flexible grid of cards (Z-flow). Not for editable or long lists.
- Group only with blocks, form groups, and responsive spacing: no extra boxes, dividers, or colored bands.

Sources: [Dynamic Page Layout](../docs/page-types/page-layouts/dynamic-page-layout.md), [Page Header](../docs/page-types/page-layouts/page-header.md), [Best Practices for Designing SAP Fiori Apps](../docs/discover/sap-products/sap-s4hana-only/best-practices-for-designing-sap-fiori-apps.md), [Footer Toolbar](../docs/ui-elements/footer-toolbar.md), [Form](../docs/ui-elements/form.md), [Flexible Grid](../docs/page-types/page-layouts/flexible-grid.md), [Visual Hierarchy](../visual-hierarchy.md)

## 2. Hierarchy plan

| Level | Element | Fiori means (position, title style/heading level, object display, color token, action type) |
|---|---|---|
| L1 | Page title ("Warehouse Settings", "Address: WH-01"), at most one key fact | Header title bar, top left; static `h1`; key fact as key information (object status or tag with text), middle-left |
| L2 | First content block (the main form or table) and the one primary action | Top of the content area; block title `h2`; Emphasized button (Save or Create in the footer in edit/create; Edit in the header in display) |
| L3 | Other content blocks, block toolbars, header content, secondary global actions | Block titles `h2` (group titles `h3`); content toolbar actions Transparent (one Ghost if the page has a primary); header/footer secondary actions Ghost |
| L4 | Labels, descriptions, placeholders, units, timestamps | `sapContent_LabelColor`; labels never bold; small text only for timestamps and units |

- **Settings page, implicit save (recommended):** no primary button; L2 is the first settings group; changes apply at once.
- **Settings page, explicit save:** floating footer with Save (Emphasized) and Cancel (Transparent).
- **Single-section object in display mode:** L1 title plus one status; Edit is the header's primary action.
- **Little content:** turn on letterboxing (max 1280 px) or move the content into a dialog.

Sources: [Visual Hierarchy](../visual-hierarchy.md), [Page Header](../docs/page-types/page-layouts/page-header.md), [Toolbar Overview](../docs/ui-elements/toolbar-overview.md), [Header Toolbar](../docs/ui-elements/header-toolbar.md), [Settings](../docs/ui-elements/settings.md), [Letterboxing](../docs/page-types/page-layouts/letter-boxing.md)

## 3. Components

| Need | Component | Notes / do not use when |
|---|---|---|
| Page skeleton | Dynamic page (semantic page in freestyle SAPUI5) | Never put a floorplan inside its content area |
| Page title | Title (text), link, or variant management | Always add one static `h1`; variant management alone does not count |
| Label-value data, entry | Form, column layout | Labels above fields by default; asterisk and colon come from the form, never typed; no expand/collapse on form groups |
| On/off applied immediately | Switch | Not when an extra Apply step is needed |
| Pick one or several values | Selection control by option count | See [Components → Selection](../components.md) |
| Items of one type | Responsive table in a content block | Grid/analytical/tree tables only on desktop and tablet |
| Visual data | Chart in a content block | Chart colors from SAP palettes |
| Card-like overview items | Flexible grid with cards | Not for editable or large lists |
| Collapsible group | Panel | Never nested; not many stacked |
| Page or block status, info, warning | Message strip near the content | One per area, never stacked; not for field issues (value state) or decisions (dialog) |
| Collected field messages | Message button in the footer → message popover | Not in partial-edit areas or small dialogs |
| Supporting side information | Dynamic side content | Not for critical information |
| Personal preferences in context | Settings dialog | Large or structured configuration → in-page settings |

Sources: [Dynamic Page Layout](../docs/page-types/page-layouts/dynamic-page-layout.md), [Semantic Page](../docs/page-types/page-layouts/semantic-page.md), [Page Header](../docs/page-types/page-layouts/page-header.md), [Form](../docs/ui-elements/form.md), [Switch](../docs/ui-elements/switch.md), [Message Strip](../docs/ui-elements/message-strip.md), [Object Page – Message Strip](../docs/page-types/floorplans/object-page.md), [Message Popover](../docs/ui-elements/message-popover.md), [Panel](../docs/ui-elements/panel.md), [Settings](../docs/ui-elements/settings.md), [Components](../components.md)

## 4. Actions

| Toolbar / place | Action | Button type | Enabled / visible rule | Order |
|---|---|---|---|---|
| Header toolbar | Edit (display mode) | Emphasized if it is the page's primary, else Ghost | Hidden in edit mode; never removed or disabled when the header collapses | Business actions first |
| Header toolbar | Delete, Copy, other global business actions | Ghost, text | Hidden without authorization | Business → manage content → layout → generic |
| Header toolbar | Share, Favorite (generic) | Ghost, icon-only, tooltip | Share never overflows | Rightmost; overflow runs right to left |
| Content block toolbar | Add, Delete (selected), Settings | Transparent; one Ghost if the page has a primary; Emphasized only if the page has no other primary | Add stays enabled; selection actions disabled without a selection | Right-aligned |
| Form toolbar or group header | Edit (partial edit, one group) | Transparent | Only when that group alone is editable | Group header right |
| Footer toolbar | Save / Create / Submit | Emphasized, text only | Edit/create only | Forward path first |
| Footer toolbar | Cancel | Transparent | With Save/Create; data-loss warning if changed | Last |
| Footer toolbar | Message button | Built-in (most critical type + count) | Only when messages exist | Left |

- Implicit-save settings page: no Save button and no footer.

Sources: [Action Placement](../docs/foundations/best-practices/global-patterns/action-placement.md), [Header Toolbar](../docs/ui-elements/header-toolbar.md), [Footer Toolbar](../docs/ui-elements/footer-toolbar.md), [Toolbar Overview](../docs/ui-elements/toolbar-overview.md), [Form – Toolbar](../docs/ui-elements/form.md), [Dynamic Page Layout](../docs/page-types/page-layouts/dynamic-page-layout.md), [Settings](../docs/ui-elements/settings.md), [UI Element States](../docs/foundations/best-practices/ui-elements/ui-element-states.md)

## 5. States and messages

| Situation | What to show | Text pattern |
|---|---|---|
| App launch | Skeleton of the known layout (placeholder loading) | — |
| Block loading later | Busy state on that block only, after ~1 s | — |
| Block has no data | Illustrated message sized to the block (text only below medium card size); optional secondary CTA | "No storage bins yet. Add a bin to start." |
| Field invalid | Value state plus message on the field | "Enter a postal code with 5 digits" |
| Malformed number or amount (`1.2` for a whole quantity, `12..50`) | The entry stays visible with an Error value state and how to fix it; never converted silently ([Input and Saving](../input-and-saving.md) §1) | "Enter a whole number, such as 1,200" |
| Required field empty | Value state Error | "<Label> is a required field (*)." |
| Save with errors | Validate the whole form; message popover opens automatically | — |
| Saving | Busy state on the form; submitted fields locked until it returns | — |
| Saved | Message toast; display mode (default) | "Warehouse saved" |
| Save rejected (permission, business rule, storage error); field errors go to the fields instead | Error message box with the reason; stay in edit mode with every entry; no toast; offer to try again only if it can help | "The warehouse couldn't be saved: <reason>." |
| Save outcome unknown (timeout, connection lost after sending) | Keep entries and the operation pending; look it up by the warehouse ID; applied → success; confirmed not applied → offer to save again; still unknown → *Check Again*; no toast | "We couldn't confirm that the warehouse was saved. Checking again…" |
| Setting applied (implicit save) | Message strip near the setting; live region | "Email notifications turned off." |
| Cancel, Escape, or leave with changes | Data-loss warning (message box); changes count only if values differ from the saved ones; focus the keep-editing choice first | "Discard all changes?" [Discard, Cancel] |
| Page-level information or warning | One message strip at the top of the page or block | What happened, then what to do |
| Load failed, no authorization | Illustrated message or message strip with a fix; message box if it must interrupt | "Settings couldn't be loaded. Try again later." |

Sources: [Placeholder Loading](../docs/ui-elements/placeholder-loading.md), [Busy Handling](../docs/foundations/best-practices/ui-elements/busy-handling.md), [Empty States](../docs/foundations/best-practices/global-patterns/designing-for-empty-states.md), [Form Field Validation](../docs/ui-elements/form-field-validation.md), [Message Handling](../docs/foundations/best-practices/global-patterns/messaging/messaging.md), [Draft Handling](../docs/foundations/best-practices/global-patterns/object-handling/draft-handling.md), [Settings](../docs/ui-elements/settings.md), [Patterns and States](../patterns-and-states.md), [UX Writing](../ux-writing.md)

## 6. Titles and text

- **Page title:** concise, says the topic and purpose. Objects: name or ID, typed if unclear ("Warehouse: WH-01"); create: "New <Object>"; lists: plural object type.
- **Collapsed header:** title plus subtitle max two lines (truncate); expanded: wrap.
- **Heading levels:** `h1` page title; content block titles `h2`; form group titles `h3`. With anchor sections: section `h2`, block `h3`. No skipped levels.
- **Title styles:** the dynamic page sets none. For consistency reuse the object page styles: block with only a table or chart → H3 style; with other content → H4 style; form title → H5 style. Use H1/H2 styles sparingly.
- **Block titles:** table titles carry the count ("Storage Bins (12)"); never repeat the page title.
- **Settings texts:** feature labels as nouns ("Date Format"); toggle labels describe the ON state, sentence case; descriptions start with a verb and say what happens when on or off.
- **Capitalization:** English Title Case for titles, labels, and buttons; sentence case for messages and descriptions. Other languages follow their own convention.

Sources: [Page Header](../docs/page-types/page-layouts/page-header.md), [Dynamic Page Layout](../docs/page-types/page-layouts/dynamic-page-layout.md), [Title Hierarchy Guidance](../docs/foundations/best-practices/ui-elements/title-hierarchy-guidance.md), [Object Page – Content Area Titles](../docs/page-types/floorplans/object-page.md), [Settings](../docs/ui-elements/settings.md), [UX Writing](../ux-writing.md)

## 7. Responsive and density

For phones and tablets follow the [responsive guide](../web/responsive.md#android-patterns-on-the-web) first. The small and medium Web rules below apply only where compatible with the selected Android pattern.

| Size | Behavior |
|---|---|
| S ≤599 | Summary line instead of the collapsed header; no pin; layout actions in a row above global actions; forms 1 column; table columns pop in; footer actions overflow |
| M 600–1023 | Forms max 2 columns (by the form's own width); layout actions above global actions |
| L 1024–1439 | Forms max 3 columns; layout actions move onto the title row from 1280 px page width |
| XL ≥1440 | Forms max 6 columns; a single group stays one column with empty space instead of stretched fields; consider letterboxing |

- Responsive spacing: header and content padding and the space between blocks scale with S/M/L/XL.
- Letterboxing (max 1280 px): on for little or non-stretchable content; off for dense data; do not toggle it between pages users switch between often.
- Density: compact on desktop with mouse, cozy on touch; never mixed. Touch input text 16px (skill standard).

Sources: [Dynamic Page Layout](../docs/page-types/page-layouts/dynamic-page-layout.md), [Page Header](../docs/page-types/page-layouts/page-header.md), [Form](../docs/ui-elements/form.md), [Spacing](../docs/page-types/page-layouts/spacing.md), [Letterboxing](../docs/page-types/page-layouts/letter-boxing.md), [Content Density](../docs/foundations/visual/cozy-compact.md), [SKILL.md](../../SKILL.md)

## 8. Accessibility

- One static `h1`, visible or visually hidden, always in the DOM.
- Landmarks: breadcrumbs in `nav`; the page content in `main`; footer toolbar as a labelled toolbar.
- Initial focus: the dynamic page sets none; choose it from the task (the most likely first element). On a semantic page, Fiori sets it: display mode → first section; edit mode → first empty mandatory field, else the first editable element or first action. Reuse that rule elsewhere only when it fits the task.
- Keyboard: the header expands when Tab or F6 moves focus into it and collapses when focus leaves; F6 jumps between groups.
- Icon-only buttons (Expand Header, Pin Header, Share) have a tooltip and an accessible name; toggles use the positive action ("Pin Header").
- Sticky header title and floating footer must not hide the focused element (WCAG 2.4.11): scroll padding at top and bottom.
- Every field has a visible label; required state exposed to assistive tech; error text tied to its field. Announce saves and implicit setting changes in a live region.
- Targets ≥24×24 px compact, 44 px cozy; no horizontal page scroll at 320 px; never disable zoom.

Sources: [Page Header – Accessibility](../docs/page-types/page-layouts/page-header.md), [Dynamic Page – Initial Focus](../docs/page-types/page-layouts/dynamic-page-layout.md), [Semantic Page – Initial Focus](../docs/page-types/page-layouts/semantic-page.md), [Dynamic Page – Keyboard](../docs/page-types/page-layouts/dynamic-page-layout.md), [Using Tooltips](../docs/foundations/best-practices/ui-elements/using-tooltips.md), [Invisible Message](../docs/ui-elements/invisible-message.md), [SKILL.md](../../SKILL.md)

## 9. Common mistakes

- A floorplan (list report, object page) placed inside the content area.
- No static `h1` because the title is variant management.
- Global actions removed or disabled when the header collapses; pin on S; expand/collapse with no header content.
- KPI tags or a row of KPI tiles with icons in tinted squares above a form.
- Finalizing actions (Save) in the header; Edit or Delete in the footer; an empty footer bar always shown.
- Several Emphasized buttons, or Emphasized next to Accept/Reject.
- Blocks wrapped in extra cards with heavy shadows or gradients; dividers or colored bands; nested panels.
- A full page for three fields (use a dialog); a stretched form on XL (use letterboxing or empty form columns).
- Explicit Save on a settings page where changes could apply at once.
- Stacked message strips; bold labels; expand/collapse on form groups.

Sources: [Floorplan Overview](../docs/page-types/floorplan-overview.md), [Page Header](../docs/page-types/page-layouts/page-header.md), [Dynamic Page Layout](../docs/page-types/page-layouts/dynamic-page-layout.md), [Footer Toolbar](../docs/ui-elements/footer-toolbar.md), [Toolbar Overview](../docs/ui-elements/toolbar-overview.md), [Shadow Concept](../docs/foundations/visual/shadow-concept.md), [Form](../docs/ui-elements/form.md), [Settings](../docs/ui-elements/settings.md), [Visual Hierarchy](../visual-hierarchy.md)

## 10. Mockup checklist

- **[Phone and tablet](../web/responsive.md).** Show the principal action and the information needed to use it. Move secondary controls out of the way of the task.
- Header title bar with title, optional breadcrumbs and key fact, global actions; header content only if the plan has some; 2–3 content blocks with titles and toolbars; footer only in edit/create or explicit save.
- Realistic data (warehouse name and ID, address fields, a 5–8 row table with counts and units).
- `data-level="1"` page title and key fact; `"2"` first block and the primary action; `"3"` other blocks, toolbars, secondary actions; `"4"` labels, descriptions, units.
- Primary action: name it and its type (Save, Emphasized, footer) or state "none, implicit save".
- List in the plan, do not draw: loading, empty block, field errors and message popover, data-loss warning, toast.

Sources: [Visual Hierarchy](../visual-hierarchy.md), [Dynamic Page Layout](../docs/page-types/page-layouts/dynamic-page-layout.md)
