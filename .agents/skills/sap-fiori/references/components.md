# SAP Fiori Components (v1.154)

Pick the Fiori component for a job, then use your stack's equivalent. Component names link their guideline.

## Contents

- Technology pages
- Actions
- Selection
- Text input
- Forms, filter bar, validation
- Date and time
- Display
- Containers and overlays
- Tables and lists
- Navigation and toolbars
- Feedback and loading
- Charts and micro charts
- AI elements
- Tooltips
- Title hierarchy
- Busy handling

## Technology pages

- **SAPUI5 (freestyle):** use the named controls; build floorplans from the dynamic page or semantic page.
- **SAP Fiori elements:** generates list report, worklist, object page, overview page, and analytical list page from annotations. Wizard and initial page are not available there; build them freestyle ([SAP Fiori elements](docs/discover/frameworks/smart-templates.md), [overview](docs/discover/frameworks/sap-fiori-elements/smart-templates.md); its pages are under `docs/discover/frameworks/sap-fiori-elements/`).
- **UI5 Web Components** (React, Vue, Angular, plain): use the matching `ui5-*` component, and check its "(Web Component)" page (`docs/ui-elements/*-web-component.md`) for what is supported.
- A "(Web Component)" (WC) page and its SAPUI5 page describe the same component, scoped to each implementation; they are merging into unified pages ([details](docs/discover/get-started/ui-elements-sap-design-system.md)).
- Renamed pairs: Responsive Table = [Table (WC)](docs/ui-elements/table-web-component.md); Icon Tab Bar = [Tab Bar (WC)](docs/ui-elements/tab-bar-web-component.md); Message Toast = [Toast (WC)](docs/ui-elements/toast-web-component.md); Date Range Selection = [Date Range Picker (WC)](docs/ui-elements/date-range-picker-web-component.md); Generic Tag ≈ [Tag (WC)](docs/ui-elements/tag-web-component.md). All pages, one line each: [INDEX.md](docs/INDEX.md) (search it, for example `grep -i "web component" docs/INDEX.md`).

## Actions

| Need | Component | Do not use when |
|---|---|---|
| One direct action (Save, Edit, Approve) | [Button](docs/ui-elements/button.md): Emphasized = primary, Standard = secondary, Transparent = tertiary; value states Negative, Critical, Positive | switching state; group of options |
| Turn a feature on/off (Bold) | [Toggle Button](docs/ui-elements/toggle-button.md) | starting a process; many options |
| Switch among a few modes/views (Day/Week/Month) | [Segmented Button](docs/ui-elements/segmented-button.md) (multi-select: WC only) | many options (split menu button, radio group) |
| Group equal related actions | [Menu Button](docs/ui-elements/menu-button.md) | single action; state switch |
| Group actions, one used most | Split menu button, text = default action ([Menu Button](docs/ui-elements/menu-button.md)) | same |
| Few actions in context | [Menu](docs/ui-elements/menu.md) | one option; default + secondary (split button) |

Button styles ([Buttons overview](docs/foundations/best-practices/ui-elements/buttons-overview.md), [Toolbar Overview](docs/ui-elements/toolbar-overview.md)):
- Header/footer toolbar: primary = emphasized, secondary = ghost, semantic = accept/reject (text only), negative path (Cancel) = transparent; menu buttons ghost.
- Content toolbar (table, form, chart): primary = emphasized, secondary = transparent; menu buttons transparent. If the page already has a primary action, highlight one content action with ghost.
- Max 1 emphasized per page (a dialog has its own); none is fine when the page has no primary action. Never mix emphasized and semantic. Source conflict: Toolbar Overview says "there can only be one primary action per page" and Action Placement "only one primary action for the entire page", while the Toolbar Overview's emphasized-button note says "ideally … There can be valid exceptions". This file follows the strict rule (the inspector FAILs a second emphasized button outside dialogs); an exception needs a reason in the report.
- A decision pair on selected items in a content toolbar (*Approve*/*Reject*) gets equal weight: two Transparent text buttons. The Accept/Reject styles belong to header and footer toolbars only. Never Emphasized *Approve* beside Transparent *Reject* ([Patterns and States](patterns-and-states.md) §1).
- Text buttons for primary, secondary, semantic, negative-path actions. Icon **or** text in a toolbar, not both; no icon buttons for app-specific actions.
- Icon-only buttons need a tooltip.

## Selection

| Need | Component | Do not use when |
|---|---|---|
| Independent options; one obvious yes; review before submit; parent with indeterminate state | [Checkbox](docs/ui-elements/checkbox.md) | large list; single choice; instant effect (switch) |
| One of ≤ 8 options, all visible | [Radio Button](docs/ui-elements/radio-button.md) group | multi-select; 2 options (checkbox/switch); a common default (select); a range (slider) |
| On/off setting, applied immediately | [Switch](docs/ui-elements/switch.md) | multi-select; extra apply step; text inside switch |
| One of 2–12, hidden until opened, default set | [Select](docs/ui-elements/select.md) | 2 options; very large set; multiple attributes; all must be visible |
| One of 13–200, type to filter | [Combo Box](docs/ui-elements/combo-box.md) | ≤ 12 (select); > 200 or multi-attribute (input + dialog) |
| Several of up to ~200, shown as tokens | [Multi-Combo Box](docs/ui-elements/multi-combobox.md) | custom values or > 1,000 (multi-input); all visible (checkboxes) |
| Several values, custom values, ranges, dataset > 200 | [Multi-Input](docs/ui-elements/multiinput.md) | one value; predefined set only |
| Quantity in defined increments | [Step Input](docs/ui-elements/step-input.md) | fixed numbers (ID, postal code); dates |
| Value on a continuous range / min-max interval | [Slider](docs/ui-elements/slider.md) / [Range Slider](docs/ui-elements/range-slider.md) | picking a category; tight space |
| Color: ≤ 15 predefined / + custom + 5 recent / full RGBA, HSLA | Color Palette / Palette Popover / Color Picker ([overview](docs/foundations/best-practices/ui-elements/color-pickers-overview.md)) | — |

Decision matrix ([Which selection control](docs/foundations/best-practices/ui-elements/which-selection-control-to-use.md)). Columns = list entries. Input = input field with suggestions; SD = select dialog, TSD = table select dialog, VHD = value help dialog.

| Identified by… | 2–12 | 13–200 | 200–1,000 | > 1,000 |
|---|---|---|---|---|
| 1 data point | Select or combo box | Combo box, validator blocks custom values | Input + SD | Input + VHD |
| 2 data points | Select or combo box, two-column | Combo box, validator | Input + SD | Input + VHD |
| 3–4 data points (± image) | Input + SD | Input + SD | Input + SD | Input + VHD |
| > 4 data points (± image) | Input + TSD | Input + TSD | Input + TSD | Input + VHD |
| Conditions / ranges | Input + VHD | Input + VHD | Input + VHD | Input + VHD |

Multiple values: multi-combo box (two-column for 2 data points) for 1–2 data points up to 200 entries; otherwise multi-input instead of input. Dialogs always open from an input or multi-input.

## Text input

| Need | Component | Do not use when |
|---|---|---|
| Short text, number, password, email, URL | [Input](docs/ui-elements/input-field.md) | dates; long text; multiple values |
| Multi-line text | [Text Area](docs/ui-elements/text-area.md) | one line suffices |
| Number with range, precision, separators | [Numeric Input](docs/ui-elements/numeric-input.md) | fixed numbers; increments (step input) |
| Fixed format (serial, product key) | [Mask Input](docs/ui-elements/generic-mask-input.md) | mask blocks valid or regional formats |
| One or more from a long list, few attributes | [Select Dialog](docs/ui-elements/select-dialog.md) | single-attribute options; ranges (VHD); tabs/filters/*Add New* (dialog) |
| Same, many attributes in a table | [Table Select Dialog](docs/ui-elements/table-select-dialog.md) | range queries (VHD); filter only (filter bar) |
| > 1,000 items, several search attributes, conditions/ranges/exclusions | [Value Help Dialog](docs/ui-elements/value-help-dialog.md) | a simpler control fits |

## Forms, filter bar, validation

| Need | Component | Do not use when |
|---|---|---|
| Show or enter data as label-value pairs in a structure | [Form](docs/ui-elements/form.md) (form containers = groups, form elements = label + field) | tabular data (table); a single field |
| Limit the data loaded into a list report, overview page, or analytical list page | [Filter Bar](docs/ui-elements/filter-bar.md) | table in an object page section (View Settings filter); wizard; simple list (search) |
| Decide when fields are validated and how errors surface | [Form Field Validation](docs/ui-elements/form-field-validation.md) | — |

Form ([Form](docs/ui-elements/form.md)):
- Order fields as the user thinks; group related fields under form and group titles; minimize fields.
- Labels above fields by default; beside the field only with room for longer translations. Inside multi-column object page forms, labels above only.
- Required = asterisk; label colon. In SAPUI5 the label's required property adds the asterisk and the form's style sheet adds the colon, so never type either into the label text. On other stacks, render both once in the shared label/form component (not in each label string) and expose the required state to assistive tech (`aria-required` or `required`).
- Prefer the column layout: max 1 (S), 2 (M), 3 (L), 6 (XL) columns. Breakpoints react to the **form's** width, not the page's (responsive grid layout likewise).
- Display mode: empty-state indicator for empty fields; amounts left-aligned. Edit mode: amounts right-aligned. Units stay on the same row as the field.
- Every error/warning value state has a meaningful message. Warn about data loss when leaving with unsaved changes.
- Numbers and amounts: parse in the UI locale (its own separators and grouping) before formatting; valid entries are accepted, a malformed entry (`1.2` for a whole quantity, `12..50`) stays visible with an Error value state and a fix, never a silent conversion ([Input and Saving](input-and-saving.md) §1, [Numeric Input](docs/ui-elements/numeric-input.md)).
- While Save runs, lock the submitted fields with `aria-busy` and read-only, and keep focus (no `disabled` on the focused button); the write must throw when it fails; a failed or unconfirmed save keeps every entry and never reports success ([Input and Saving](input-and-saving.md) §2).

Filter bar ([Filter Bar](docs/ui-elements/filter-bar.md)):
- Expanded: views (optional; else a page title), basic search first (placeholder, no label), filter fields with labels above (asterisk = mandatory), *Go* only in manual update mode, *Adapt Filters (n)* with the active-filter count.
- Collapsed: summary `No filters active` / `1 filter active: X` / `n filters active: A, B, …` (up to five, then ellipsis).
- Ship a default *Basic* group: mandatory, frequent, and data-reducing filters. Preset meaningful defaults; always preset mandatory filters on list reports and overview pages.
- Prefer live update. Generic filter bar: manual update only when unfiltered data is excessive or users must enter several values before results are useful. On a list report the floorplan is stricter: manual only for table load performance problems ([List Report](docs/page-types/floorplans/list-report-floorplan-sap-fiori-element.md)); follow that there.
- Responsiveness: desktop expanded or collapsed by default (list report: expanded until a query runs; with data, collapsed on S/M and expanded on L/XL — see [Floorplans and layouts](floorplans-and-layouts.md)), tablet collapsed, phone hidden behind a filter dialog.
- No search field in the table toolbar when the filter bar has one. Dates: date picker or date range selection.

Validation choreography ([Form Field Validation](docs/ui-elements/form-field-validation.md)):

| Trigger | What happens | Use when |
|---|---|---|
| Focus out | Validates the changed field and its dependent connected fields (e.g. postal code + city), not the whole form; message button appears | Drafts with few fields |
| Enter (L/XL) or *Validate* button combined with *Save* in a split button (S/M) | Validates the whole form or object; messages in the popover | Many fields; object stays a draft until Save; users control timing |
| *Save* / *Create* | Validates the whole form; popover shows errors | **Always**, in addition to any other trigger; never the only one |

- Message popover scope: the validation page says field-related messages only, while the [Message Popover](docs/ui-elements/message-popover.md) page also groups action messages not tied to a field under "Last Action: <Action>". Follow the popover page: field messages plus non-interrupting action messages; interrupting errors go to a message box.
- It does not open by itself during entry; after a failed page-level finalizing action it opens automatically.
- Never in a partial-edit area, a popover, or a small dialog: highlight fields with value states; show non-field messages after *Save* in a dialog.

## Date and time ([overview](docs/foundations/best-practices/ui-elements/date-and-time-pickers-overview.md))

| Need | Component | Do not use when |
|---|---|---|
| One date, typed or picked; day, month or year | [Date Picker](docs/ui-elements/date-picker.md) | date + time; visible calendar; range |
| A date range | [Date Range Selection](docs/ui-elements/date-range-selection.md) | absolute + relative mix; non-consecutive days |
| Absolute and relative dates/ranges | [Dynamic Date Range](docs/ui-elements/dynamic-date-range-2.md) | simple manual range is enough |
| A time; range = two time pickers | [Time Picker](docs/ui-elements/time-picker.md) | standard durations (use select) |
| Date and time in one field | [Date/Time Picker](docs/ui-elements/datetime-picker.md) | only date or only time |
| Always-visible calendar; multiple days, week, months | [Calendar](docs/ui-elements/calendar.md) | keyboard-first entry; little space; comparing people (planning calendar) |

## Display

| Need | Component | Do not use when |
|---|---|---|
| Text in form, table, content | [Text](docs/ui-elements/text.md) | labeling a control |
| Long or HTML-formatted text, lists, code | [Formatted Text](docs/ui-elements/formatted-text.md) | short text, status, number, headline |
| Label every form control | [Label](docs/ui-elements/label.md) | column headers; showing data |
| Title above table/form, page header | [Title](docs/ui-elements/title.md) | inside text blocks or form elements |
| Semantic status / key number / identifier / draft, locked, flagged | Object Status / Number / Identifier / Marker ([Object Display](docs/ui-elements/object-display-elements.md)) | system messages; decoration |
| Person or business image, initials (circle = people, square = products) | [Avatar](docs/ui-elements/avatar.md) | slideshow; interactive icon |
| Selected values in multi-combo, multi-input, VHD only | [Token](docs/ui-elements/token.md) | other places |
| Compact KPI, category, status after object title | [Generic Tag](docs/ui-elements/generic-tag.md) | decoration; navigation; button badges |
| Measurable progress/status value | [Progress Indicator](docs/ui-elements/progress-indicator.md) | unknown progress (busy indicator) |
| Single value as filled shape, live | [Status Indicator](docs/ui-elements/status-indicator.md) | value in a table; ratings |

## Containers and overlays

| Need | Component | Do not use when |
|---|---|---|
| App entry, KPI/preview, quick action | [Card](docs/ui-elements/cards.md) | individual branding |
| Group info, optionally collapsible | [Panel](docs/ui-elements/panel.md) | nesting; stacking many |
| Strongly visual items in sequence | [Carousel](docs/ui-elements/carousel.md) | uniform items |
| Object facets, visual list filter, process steps | [Icon Tab Bar](docs/ui-elements/icontabbar.md) | one tab; hierarchy; unrelated pages |
| Comments, attachments, change log beside content | [Side Panel](docs/ui-elements/side-panel.md) | object page; flexible column layout; navigation |
| Supporting side content, hideable on small screens | [Dynamic Side Content](docs/ui-elements/dynamic-side-content.md) | critical info; list-detail (flexible column layout) |
| Complex content or confirm step in place; create with few fields | [Dialog](docs/ui-elements/dialog.md) | simple message; success; many fields (object page); floorplans (exception: a [Wizard](docs/ui-elements/wizard.md) may run in a modal dialog) |
| Light contextual content by its trigger, non-modal (full screen on phones) | [Popover](docs/ui-elements/popover.md) | full focus or confirmation (dialog); > 1/3 phone screen (responsive popover) |
| Concise grouped object overview | [Quick View](docs/ui-elements/quickview.md) | complex or ungrouped info |
| Image at original size | [Lightbox](docs/ui-elements/lightbox.md) | image ≤ thumbnail; other click action |

## Tables and lists

| Need | Component |
|---|---|
| ~200 items of average complexity **loaded**, line-item focus, select with details, any controls per cell, all devices | [Responsive Table](docs/ui-elements/responsive-table.md) (default) |
| Large complex data, cell relations, item comparison, order matters; desktop + tablet | [Grid Table](docs/ui-elements/grid-table.md) |
| Multilevel grouping, totals/subtotals, > 1,000 rows (needs analytical binding) | [Analytical Table](docs/ui-elements/analytical-table-alv.md) |
| Large or deep hierarchy with data per item | [Tree Table](docs/ui-elements/tree-table.md) |
| Simple hierarchy, ≤ ~12 levels, ~200 items | [Tree](docs/ui-elements/tree.md) |
| Basic homogeneous data, few details, list-detail | [List](docs/ui-elements/list-overview.md) |
| Card-format items, ≤ 1,000 | [Grid List](docs/ui-elements/grid-list.md) |
| Large-data overview / field-value pairs / layout only | Chart / Form / layout container |

- Source: [Table Overview](docs/foundations/best-practices/ui-elements/tables/table-overview.md). Responsive: responsive table, list, tree. Desktop-centric (desktop + tablet): grid, analytical, tree table; for phones build a reduced app with responsive controls.
- Desktop-centric limits: one control per cell, single-row template, equal row heights, no micro charts, non-smooth scrolling.
- Responsive table pops columns into a pop-in area on narrow screens (auto mode: min column width 8 rem). Mark the 2–3 key columns high priority; labels above values. While loading: busy state, no items.
- List items: Object (most used), Standard (dialogs), Display (rare), Action (dialogs only), Feed, Input (rare; prefer forms).

Personalization ([overview](docs/foundations/best-practices/ui-elements/tables/overview-table-personalization.md)), opened from *Settings* at the right of the table toolbar:

| Case | Use |
|---|---|
| < ~20 columns: sort/filter/group | [View Settings Dialog](docs/ui-elements/view-settings-dialog.md) (Sort, Filter, Group icons in that order; never in footer) |
| < ~20 columns: show/hide, reorder | [Table Personalization Dialog](docs/ui-elements/table-personalization-dialog.md); both dialogs if show/hide + one more |
| > ~20 columns, complex queries, analytical table | [P13n Dialog](docs/ui-elements/p13n-dialog-popup.md) |
| Very few columns/rows; very complex filter | none; [filter bar](docs/ui-elements/filter-bar.md) |

## Navigation and toolbars

| Need | Component | Do not use when |
|---|---|---|
| Global header: branding, help, profile (mandatory); search, notifications, product switch | [Shell Bar](docs/ui-elements/shell-bar.md) | — |
| Main navigation to multiple targets; first item "Home" | [Side Navigation](docs/ui-elements/side-navigation.md) | layout; one target; mixing embedded + overlay |
| Drill-down through related object pages | [Breadcrumbs](docs/ui-elements/breadcrumb.md) | one level; other floorplans or apps |
| Go to page, anchor, URL | [Link](docs/ui-elements/link.md) | actions (button) |
| Whole-page actions | [Header Toolbar](docs/ui-elements/header-toolbar.md) | finalizing actions (exception: object page display mode, e.g. *Approve*/*Reject* when the page needs no full review) |
| Closing/finalizing actions (Save, Submit) | [Footer Toolbar](docs/ui-elements/footer-toolbar.md) | Edit, Delete; Settings, Logout |
| Table title, settings, actions on selected items | [Table Toolbar](docs/ui-elements/table-bar.md) | selection-only tables |
| Applied filters or selected count | [Infobar](docs/ui-elements/infobar.md) | no filter applied |

Overflow: buttons right-aligned, most used leftmost; they overflow right to left into a "…" popover with text labels. Priorities: Always overflow, Disappear, Low, High (default), Never overflow. Keep main actions out of overflow.

## Feedback and loading

| Need | Component | Do not use when |
|---|---|---|
| Page/section info or warning, object status | [Message Strip](docs/ui-elements/message-strip.md) | in cells/list items; decisions; field issues (value state) |
| Short success, auto-dismiss | [Message Toast](docs/ui-elements/message-toast.md) | errors, warnings; must read or copy (success message dialog) |
| Interrupt: error, confirm, decision | [Message Box](docs/ui-elements/message-box.md) | brief success; field messages |
| Multiple non-blocking messages (form errors) | [Message Popover](docs/ui-elements/message-popover.md) | need to interrupt; small dialogs |
| Multiple messages inside a dialog | [Message View](docs/ui-elements/message-view.md) | form validation; single message |
| Empty or message state with illustration | [Illustrated Message](docs/ui-elements/illustrated-message.md) | decoration; problem messages |
| Unknown wait > 1 s in part of UI | [Busy Indicator](docs/ui-elements/busy-indicator.md) | < 1 s; measurable; page load; blocking |
| Control-level loading (table after filter) | [Busy State](docs/ui-elements/busy-state.md) | < 1 s; many at once; app launch |
| Block the screen during an operation | [Busy Dialog](docs/ui-elements/busydialog.md) | < 1 s; screen must stay usable |
| App launch, app-to-app navigation | [Placeholder Loading](docs/ui-elements/placeholder-loading.md) | — |

## Charts and micro charts

| Need | Component |
|---|---|
| Full chart, chart/table toggle, full screen | [Chart (VizFrame)](docs/ui-elements/chart.md); type: [choose chart type](docs/foundations/best-practices/ui-elements/charts-vizframe/choose-the-correct-chart-type.md) |
| Visual filtering in analytical list page | [Interactive Chart](docs/ui-elements/interactive-chart.md) (bar, donut, line) |
| Condensed trend at a glance (area, bullet, column, delta, line, radial, …) | [Micro Chart](docs/ui-elements/micro-chart.md); not for interactive analytics or extensive data |

## AI elements

| Need | Component | Do not use when |
|---|---|---|
| Access AI functions for an element/page | [AI Button](docs/ui-elements/ai-button.md): sparkles icon, leading; secondary by default; no "AI" in label | no added value; non-AI |
| Inform about an AI service; advised for high stakes (finance, HR) | [AI Acknowledgment](docs/ui-elements/ai-acknowledgment.md) (message box with AI notice text) | success/failure notices; marketing |
| Limited queries, novice prompters, predictable output | [Guided Prompts](docs/ui-elements/guided-prompts.md) | flexible/complex tasks; repetitive tasks |
| Repetitive common actions; task must work without AI | [Quick Prompts](docs/ui-elements/quick-prompts.md) | unpredictable intent; with AI writing assistant |
| Rerun generation; warn before overwriting | [Regenerate](docs/ui-elements/regenerate.md) | non-AI |
| Repetitive text writing in text area / rich text editor | [AI Writing Assistant](docs/ui-elements/ai-writing-assistant.md) | non-text tasks; personalized output (guided prompts) |

## Tooltips

[Using Tooltips](docs/foundations/best-practices/ui-elements/using-tooltips.md):
- Required on icon-only and icon + number buttons; allowed on unlabeled elements and map hotspots.
- Not for replacing labels, help, redundant text, static elements, table column headers (S/4HANA may opt in), shortcuts.
- Truncated text: the general page says no tooltip, make room instead. Component pages are more specific and win: a fixed-width [Button](docs/ui-elements/button.md) or a [Link](docs/ui-elements/link.md) that truncates shows its full text in a tooltip. Elsewhere, wrap or make room.
- Never critical: tooltips need a mouse hover (500 ms delay), keyboard focus (same delay), or a tap on touch ([Timing](docs/foundations/interaction/timing.md)). Replace default icon tooltips (technical names); they show on disabled items too.

## Title hierarchy

[Title Hierarchy Guidance](docs/foundations/best-practices/ui-elements/title-hierarchy-guidance.md):
- Semantic level follows content importance; visual style may differ. One `h1` per page; no skipped levels.
- Use H1/H2 sizes sparingly; keep H6 in nested context. ARIA levels match tags.

## Busy handling

[Handling Busy States](docs/foundations/best-practices/ui-elements/busy-handling.md), [Busy Dialog](docs/ui-elements/busydialog.md), [Busy Indicator](docs/ui-elements/busy-indicator.md):
- Busy only for > 1 s. Block minimally; unblock areas as data arrives.
- App load: busy state at app/layout level, not a busy dialog (it blocks the shell bar).
- Busy dialog: only when the shell must be unusable; show after 1 s, for ≥ 500 ms; *Cancel* plus descriptive text if > 10 s.
- Indicator size: small < 3×3 rem (table rows), medium > 3×3 rem (list items, tiles, dialogs), large = full-screen overlay.
- One busy indicator at a time; no custom icons or cursor changes.
