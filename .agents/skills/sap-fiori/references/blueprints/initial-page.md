# Initial Page blueprint

Take the user straight to one known object through a single input field (typed ID, value help, or scan), then show that object on the same page.

**Use when:** users work on one object at a time and know its ID or can scan its code, so a result list would be a redundant step. Typical requests: "scan barcode lalu buka item", "cari nomor PO lalu tampilkan detailnya", "lookup by material number", "cek stok per material", "scan a pallet and post goods receipt".
**Do not use when:** the search must return a list of objects, or users must browse or filter → list report; users arrive from a list or link with the object already chosen → object page.

Sources: [Initial Page – When to Use](../docs/page-types/floorplans/initial-page-floorplan.md), [When to Use Which Floorplan](../docs/page-types/floorplans/when-to-use-which-floorplan.md), [Page Catalog](../page-catalog.md)

Sections: 1 Zones · 2 Hierarchy plan · 3 Components · 4 Actions · 5 States and messages · 6 Titles and text · 7 Responsive and density · 8 Accessibility · 9 Common mistakes · 10 Mockup checklist

## 1. Zones

See the [desktop example](../web/visuals.md#initial-page).

```text
+------------------------------------------------------------------------------+
| Shell bar                                                                    |
| Check Material Stock  (static h1, visible or visually hidden)                |
| Material [MAT-100245                 ][⧉]                       [▦]  [Share] |
| -- before a search: header collapsed and not expandable ---------------------|
|            (illustration)  Scan the code or enter the ID manually            |
| -- after an object is found: header expands, input stays visible ------------|
| Description: Office Chair | Stock: 240 Pieces | Plant: 1010 Hamburg  (v)(pin)|
| General | Stock | Movements                                     (anchor bar) |
|   object page sections, forms, tables                                        |
|                                                         [Submit]  (footer)   |
+------------------------------------------------------------------------------+
```

- **Shell bar** (mandatory).
- **Header title bar** (mandatory): one input field replaces the title (mandatory) and is always visible; a static `h1` sits beside it or is visually hidden; global actions on the right (scan button; object actions once an object is shown).
- **Header content** (optional): the same facets as an object page. Collapsed and not expandable until an object is found; then it expands, and collapses on scroll or by user action while the input stays visible. Header features (expand/collapse, pin) optional.
- **Content** (mandatory): before a search, a hint; after a hit, the object as on an object page (navigation bar, sections, subsections, forms, tables); with no hit, the initial view plus a message.
- **Footer toolbar** (optional): finalizing actions for the displayed object, such as *Submit* in a scanning app.
- **Dialogs:** select dialog, table select dialog, or value help dialog when one term can match several objects.

Sources: [Initial Page – Components, Behavior](../docs/page-types/floorplans/initial-page-floorplan.md), [Dynamic Page Layout – Header Title](../docs/page-types/page-layouts/dynamic-page-layout.md), [Page Header – Accessibility](../docs/page-types/page-layouts/page-header.md)

## 2. Hierarchy plan

| Level | Element | Fiori means (position, title style/heading level, object display, color token, action type) |
|---|---|---|
| L1 Orientation | The input field (holds the object ID) · once found, the object's one key status | Header title bar, top left, in place of the title; static `h1` beside it; key status in a key value facet (large object status in `sap*TextColor`; an icon only as a cue for that text) |
| L2 Main work | Before: the input and its hint · after: first section content and the primary action | Content area; *Submit*/*Save* Emphasized leftmost in the footer, or the scan button Emphasized when scanning is the main interaction and nothing else is Emphasized |
| L3 Support | Other header facets, anchor bar, section titles, secondary actions, value help | Header content; sections `h2`, subsections `h3`; secondary header actions Ghost |
| L4 Quiet | Labels, units, hint text, admin data, *Share* | `sapContent_LabelColor`, default weight; *Share* icon-only Ghost |

- **Before vs after a hit:** before, only the title bar and the hint; header, anchor bar, and footer appear with the object.
- **No result:** back to the initial view (collapsed header) with a message in the content area.
- **Scanning flow:** after *Submit*, the object turns read-only and the cursor returns to the input for the next scan.
- **Editing the found object:** follow the object page blueprint (edit mode, draft or non-draft footer).

Sources: [Visual Hierarchy](../visual-hierarchy.md), [Initial Page](../docs/page-types/floorplans/initial-page-floorplan.md), [Barcode Scanning](../docs/ui-elements/barcode-scanning-mobile-integration.md), [Action Placement](../docs/foundations/best-practices/global-patterns/action-placement.md), [Object Page blueprint](object-page.md)

## 3. Components

| Need | Component | Notes / do not use when |
|---|---|---|
| Find the object by ID or code | Input with suggestions (live search) and value help | Pick the selection control that fits the data set; live search starts after a 400 ms default delay |
| One term matches several objects | Select dialog, table select dialog, or value help dialog | Never a result list in the content (that is a list report) |
| Scan a barcode | Scan button: icon-only, standalone, in the header toolbar | Never inside or bundled with the input; no text; not for OCR or RFID |
| Scanner unavailable, scanning is the main action | Manual input default: placeholder "Enter barcode", text below "Scanner not available", *OK* (plus *Cancel* in a dialog) | — |
| Scanner unavailable, scanning is secondary | Hide the scan button | No warning needed |
| Hint before the first search | Illustrated message in the content area | Not below medium-card size |
| Show the object | Object page header facets, anchor bar or tabs, sections | See the object page blueprint |
| Enter data on the object | Form, labels above, value states, message popover | — |

Sources: [Initial Page – Live Search, Dialog](../docs/page-types/floorplans/initial-page-floorplan.md), [Search](../docs/ui-elements/search.md), [Input Field](../docs/ui-elements/input-field.md), [Barcode Scanning](../docs/ui-elements/barcode-scanning-mobile-integration.md), [Value Help Dialog](../docs/ui-elements/value-help-dialog.md), [Select Dialog](../docs/ui-elements/select-dialog.md), [Empty States](../docs/foundations/best-practices/global-patterns/designing-for-empty-states.md)

## 4. Actions

| Toolbar | Action | Button type | Enabled / visible rule | Order |
|---|---|---|---|---|
| Header | Scan (icon-only + tooltip) | Emphasized if scanning is the main interaction and no other Emphasized button is visible; else Ghost | Hidden when the scanner is unavailable and scanning is secondary | most important leftmost |
| Input | Value help icon | Icon in the field | Always | — |
| Header | Object actions (*Edit*, *Delete*, *Share*) | As on the object page (*Share* Ghost icon-only) | Only while an object is shown | business → generic |
| Footer | *Submit* / *Save* / *Post* | Emphasized | Only when the object has entries to finalize | 1 |
| Footer | *Cancel* (non-draft edit) | Transparent | With unsaved entries → data loss warning | last |

- One Emphasized button per page; when the footer appears, it holds the primary action, so the scan button drops to Ghost.

Sources: [Barcode Scanning – Guidelines](../docs/ui-elements/barcode-scanning-mobile-integration.md), [Action Placement](../docs/foundations/best-practices/global-patterns/action-placement.md), [Toolbar Overview – Styles](../docs/ui-elements/toolbar-overview.md), [Header Toolbar](../docs/ui-elements/header-toolbar.md)

## 5. States and messages

| Situation | What to show | Text pattern |
|---|---|---|
| First load | Header collapsed, not expandable; focus in the input; hint in the content | "Scan the code" / "Enter the ID manually" |
| Typing | Live search suggestions under the input | — |
| Several matches | Dialog to narrow down; picking an item closes it and shows the object | — |
| Loading the object (>1 s) | Busy indicator on the content area | — |
| No result | Initial view again: collapsed header + message in the content area | What happened + what to do: "No material found for "MAT-1002". Check the ID or scan the code again." |
| Object found | Header expands with the object's facets; the input keeps the ID | — |
| Field errors on *Submit* | Value states + message popover opens | "<Label> is a required field (*)." |
| Submitted | Message toast; object read-only; focus back in the input | "Goods receipt posted" (no "successfully") |
| New search with unsaved entries | Data loss warning (message box) | Warning + action button and *Cancel* |
| Scanner unavailable | Manual input default or hidden scan button (see §3) | "Scanner not available" |

Sources: [Initial Page – Behavior of the Search Field](../docs/page-types/floorplans/initial-page-floorplan.md), [Busy Handling](../docs/foundations/best-practices/ui-elements/busy-handling.md), [Form Field Validation](../docs/ui-elements/form-field-validation.md), [Form – Data Loss Message](../docs/ui-elements/form.md), [Message Toast](../docs/ui-elements/message-toast.md), [UX Writing](../ux-writing.md)

## 6. Titles and text

- **`h1`:** a static page heading naming the task ("Check Material Stock", "Post Goods Receipt"); visible or visually hidden. The input never counts as the page heading.
- **Input:** labelled with the object type ("Material", "Purchase Order"). A placeholder only adds a hint ("Enter barcode"), never repeats the label.
- **Object name:** the input holds the ID, so show the readable name in a header facet (prefer display text over IDs).
- **Hints and messages:** illustrated message headline without a period; no-result text names the object and the next step; quote user-entered values.
- **Buttons:** verb first (*Submit*, *Post*, *Save*); scan tooltip verb first ("Scan Barcode"). English Title Case for titles, labels, buttons, tooltips; sentence case for hints and messages; other languages follow their own convention.

Sources: [Page Header – Title, Accessibility](../docs/page-types/page-layouts/page-header.md), [Form – Placeholder](../docs/ui-elements/form.md), [Object Display Components](../docs/ui-elements/object-display-elements.md), [UI Text Guidelines](../docs/foundations/writing-and-wording/ux-writing/ui-text-guidelines-for-sap-fiori.md), [UX Writing](../ux-writing.md)

## 7. Responsive and density

For phones and tablets follow the [responsive guide](../web/responsive.md#android-patterns-on-the-web) first. The small and medium Web rules below apply only where compatible with the selected Android pattern.

| Size | Behavior |
|---|---|
| S ≤599 | Input may span the full width (phones only); facets wrap; summary line instead of the collapsed header; anchor bar becomes a dropdown; forms 1 column; autofocus the input only if the on-screen keyboard blocks nothing else |
| M 600–1023 | Input width fits the longest expected value plus room for translation, never much wider; forms 2 columns |
| L 1024–1439 | Same input width rule; forms 3 columns |
| XL ≥1440 | Same input width rule; forms 4 columns (extended 6) |

- Object content follows the object page blueprint per size. Compact density on desktop with mouse, cozy on touch (most scanning devices); never mix on one page.

Sources: [Initial Page – Responsiveness](../docs/page-types/floorplans/initial-page-floorplan.md), [Object Page – Responsiveness](../docs/page-types/floorplans/object-page.md), [Dynamic Page Layout – Summary Line](../docs/page-types/page-layouts/dynamic-page-layout.md), [Content Density](../docs/foundations/visual/cozy-compact.md)

## 8. Accessibility

- One static `h1` in the DOM (visually hidden if needed); the input is not a heading. Landmarks: shell bar `banner`, page `main`.
- The input has a visible label (or the object type as accessible name). With suggestions, use combobox semantics (`aria-expanded`, `aria-controls`, `aria-activedescendant`); the value help icon and the scan button get a tooltip and an accessible name.
- Initial focus: the input, unless other actions are offered or the on-screen keyboard would block other elements.
- Announce in a live region: number of suggestions or hits, "no result", the object loaded, submission done.
- After *Submit* in a scanning flow, return focus to the input.
- Errors: `aria-invalid` + `aria-describedby` to the value state text.
- Sticky title bar (with the input) and footer must not hide focus: `scroll-padding` (WCAG 2.4.11).
- Targets ≥24×24 px compact (WCAG 2.5.8), 44 px cozy on touch; input text 16px on touch so iOS does not zoom; footer padded with `env(safe-area-inset-bottom)`; no horizontal page scroll at 320 px (WCAG 1.4.10); never disable zoom.

Sources: [Initial Page – Initial Focus, Behavior of the Search Field](../docs/page-types/floorplans/initial-page-floorplan.md), [Page Header – Accessibility](../docs/page-types/page-layouts/page-header.md), [Invisible Message – Search](../docs/ui-elements/invisible-message.md), [Button](../docs/ui-elements/button.md), [Accessibility and Devices](../accessibility-and-devices.md)

## 9. Common mistakes

- Using it when the search should return a list, or showing a result list in the content instead of a dialog.
- Several search fields, or view switches and detail views before an object is found.
- An input as wide as the screen on desktop, or too narrow for real IDs.
- An expandable header or empty facets before an object is found; the input scrolling away with the header.
- No static `h1`, because the input "is the title".
- Scan button inside the input, with text, or shown when scanning is secondary and unavailable; scan and *Submit* both Emphasized.
- Autofocusing the input on touch when the keyboard covers other elements; not returning focus after *Submit*.
- A generic "No data" instead of a specific no-result message; losing entries on a new search without a warning.

Sources: [Initial Page](../docs/page-types/floorplans/initial-page-floorplan.md), [Barcode Scanning](../docs/ui-elements/barcode-scanning-mobile-integration.md), [Page Header](../docs/page-types/page-layouts/page-header.md), [Empty States](../docs/foundations/best-practices/global-patterns/designing-for-empty-states.md)

## 10. Mockup checklist

- **[Phone and tablet](../web/responsive.md).** Show input and the result with the same identity. Check the virtual keyboard and any scanner action.
- Draw two frames at L width (or S if the request is about scanning on a phone): (1) initial state with collapsed header, focused input, scan button, hint; (2) object found with expanded header facets, anchor bar, first section, and footer if there are entries to submit.
- Realistic sample data in the UI language: real-looking IDs, names, quantities with full unit names, medium dates.
- `data-level="1"`: the input and the key status facet. `"2"`: first section content and the primary action (*Submit*, or scan when it is the main interaction). `"3"`: other facets, anchor bar, section titles, secondary actions. `"4"`: labels, units, hint text, *Share*.
- List in the plan instead of drawing: suggestions, several-matches dialog, loading, no result, field errors, submit toast and focus return, scanner unavailable, data loss warning.

Sources: [Visual Hierarchy – Plan](../visual-hierarchy.md), [Initial Page](../docs/page-types/floorplans/initial-page-floorplan.md)
