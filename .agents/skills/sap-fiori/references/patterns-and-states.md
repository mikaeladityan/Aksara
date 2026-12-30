# Global Patterns, States, Interaction and Formatting

Purpose: stack-neutral rules for actions, messages, navigation, object/draft handling, empty/busy states, UI element states, interaction, and data formatting (SAP Fiori 1.154). Parsing what the user types and protecting it while saving: `input-and-saving.md`.

## Contents

1. Action Placement
2. Message Handling (which control for which message; multiple selected items)
3. Navigation
4. Object Handling (create, edit, delete, copy, mass edit; partial, local, and global flows)
5. Draft Handling
6. Empty States
7. Busy States
8. UI Element States (enabled, disabled, hidden, read-only; value states; focus)
9. Interaction Foundations (timing, wrapping and truncation, cursors, gestures, drag and drop)
10. Formatting (dates, times, numbers, currency, units, alignment)

## 1. Action Placement

Place actions next to the content they affect. Navigation (Home, breadcrumbs) sits left; toolbar actions are **right-aligned**.

| Location | Contains | Order / rules |
|---|---|---|
| Header toolbar (title bar) | Global actions on the page entity (*Edit*, *Delete*), page actions (full screen, bookmark) | Sticky; overflow by priority. L→R: Business → Manage content (*Filter*) → Manage layout → Generic (*Share*) |
| Footer toolbar | Workflow/finalizing actions (*Save*, *Post*, *Accept*/*Reject*, *Cancel*) | Sticky. L→R: Forward path → Alternative path → Negative path (*Cancel*, *Close*). Exceptions: object page in display mode puts finalizing actions here only when the whole page must be reviewed (else header toolbar); wizard tab mode adds *Previous Step* left of *Next Step* |
| Table / chart toolbar | Local: add, edit/delete selected, table edit mode, sort/filter/settings, chart view switch | — |
| Inline (field, table row) | Action on one field or one row | Built-in row actions (navigate, edit, delete) = icons at row end. Custom: substantial use case only, **max one per row** |

- Page toolbars are optional; omit when empty.
- Workflow actions belong in the footer, not the header (exceptions: very few actions — place first; object page in display mode puts *Approve*/*Reject* in the header unless the whole page must be reviewed).
- **At most one primary (emphasized) action per page** across header + footer (none is fine when the page has no primary); put it leftmost even if its group is later. With both toolbars, the footer holds it. Exception: wizard step navigation keeps *Previous Step* left of *Next Step*.
- Primary **or** semantic pair (*Approve*/*Reject*), never both. A single strongly semantic action (*Delete*) may be styled semantic.
- Secondary = all others (may collapse into menus). Negative path: usually one.
- Content toolbar with a primary already on the page: use ghost style for its key action.
- Decision pair on selected items in a content toolbar (*Approve*/*Reject* in a worklist table toolbar): Fiori defines Accept/Reject for header and footer toolbars and only Emphasized, Ghost, and Transparent for content toolbars, with Ghost for one highlighted action. Give both outcomes equal weight with two Transparent text buttons; use the Accept/Reject pair only where it is allowed, in the header or footer toolbar (the object page of the item).

Source: [Action Placement](docs/foundations/best-practices/global-patterns/action-placement.md)

## 2. Message Handling

Show errors/warnings clearly; don't interrupt unnecessarily; help recognize, diagnose, resolve. First try to design the message away.

Severities: **Error** (blocks, must fix) · **Warning** (can continue, may fail later) · **Success** · **Information** (non-critical) · **Confirmation** (confirm before executing).

| Case | Control |
|---|---|
| Field validation | Inline value state + in-place message |
| Collected form/table-field messages (page level) | Message popover via message button in footer toolbar; button shows most critical type + its count; hidden when no messages. Does **not** open by itself during entry; opens **automatically** after a finalizing action (*Save*, *Create*, *Submit*) with unresolved errors. It is a popover: it closes when focus moves to a field (choosing a message focuses its field) and never stays open over the field being edited (WCAG 2.4.11) |
| Errors in a partial-edit area, a popover, or a small dialog | No message button or popover: value states on the fields; non-field messages after *Save* in a dialog |
| Action messages not tied to a field, no interruption needed | Message popover group "Last Action: <Action>" (fallback "Last Action") |
| Several action messages, not field-related, user must see them now | Message view in a dialog |
| Non-field message or decision needed | Message box (modal) |
| Success | Toast (auto-dismiss); success message box if user must copy/revisit content |
| Info or object status in content | Message strip |
| Empty container | Illustrated message |
| *Cancel* on create/edit screen | Quick confirmation popover at the trigger |
| Unsaved data on *Cancel* / in-app navigation | Data loss warning (message box) |

Browser back/refresh/tab close can only show the native browser prompt.

**Multiple selected items**: enable an action if it always works or fits ≥1 selected item; disable if it fits none or the count is wrong (*Compare* with 1). Keep selection after the action.

| Result | Pattern |
|---|---|
| All succeeded | Toast "<n> <items> were <action>." |
| None processable | Disable action; explain via item states |
| None processed | Message view dialog "No <items> were <action>." + per-item messages; *Close* |
| Partial (backend) | Message view "<x> of <total> <items> were <action>." + errors, warnings; *Close* |
| Some ineligible | Warning first: "<x> of <total> <items> can't be <action>. Do you still want to <action> the remaining <n> <items>?" [<Action>, *Cancel*] → toast, or summary with info per excluded item |
| Manual validation | Warning [<Action>, *Skip*], interrupt once for all; skipped → info "The <item> was skipped and not <action>." |
| Field errors from mass action (edit mode) | List in summary dialog; on close, popover shows field issues only |

Sources: [Message Handling](docs/foundations/best-practices/global-patterns/messaging/messaging.md), [Processing Multiple Items](docs/foundations/best-practices/global-patterns/messaging/processing-multiple-items.md), [Message Popover](docs/ui-elements/message-popover.md), [Message Toast](docs/ui-elements/message-toast.md)

## 3. Navigation

- Hub-and-spoke from home + network of apps. Logo → home; Back → previous page. Hide Back for a deep link with no app history.
- Links, rows, buttons navigate forward; in-app and cross-app targets look the same. Pass context between apps.
- A link either navigates or opens a quick view — consistently within the app.
- New tab/window only for non-native/legacy apps or when in-place would lose data; users may open tabs via browser.

| Change | Browser history |
|---|---|
| New app or new page | **Push** entry |
| Partial page change (select in list column on desktop, arrow paging, filter) | **Replace** URL |
| Selection; display↔edit | **Keep** URL (draft adds a draft ID) |

- Multi-column layout: Back closes rightmost column or full screen; on phones each column is a page.
- Deep links restore the URL state (layout widths, selected item scrolled into view); missing/inaccessible object → empty page. Without drafts, deep links open display mode only.

Source: [Navigation](docs/foundations/best-practices/global-patterns/navigation/navigation.md)

## 4. Object Handling

Object page for create/edit/display; wizard for create/edit only; a dialog is an option for ≤8 fields. **Simple** = one page (tabs/anchors/wizard count). **Complex** = main page + item subpages. Pick one flow per object; never mix:

| Flow | Behavior | Use when |
|---|---|---|
| Partial | Save per section, no footer | Few editable values |
| Local | Save main page and each subpage separately; only edited page locked | Multiple users/teams, partial ownership, heterogeneous or deep data |
| Global | One *Save* on main page; free navigation; whole object locked | One owner, homogeneous data |

| Action | Trigger → finalizing | Title |
|---|---|---|
| Create (new) / Add (existing) | *Create*→*Create* / *Add*→*Add* | "New <Object>" |
| Edit | *Edit*→*Save* | unchanged |
| Copy | *Copy*→*Create* | "Copy of <ID>" |
| Items (create/add/edit/copy) | same trigger → *Apply* | "New <Item>" / "Copy of <ID>" |

**Simple object** (the source flows assume standard draft handling): *Create* → empty page, footer [*Create*, *Discard Draft*]; *Edit* (header, or list toolbar with selection) → footer [*Save*, *Discard Draft*]. Without drafts: footer [*Create*/*Save*, *Cancel*] and a data loss warning on *Cancel* or leave. After finalizing: display mode + toast (default), stay in edit, or back to list with toast + highlighted row. *Discard Draft* → confirmation popover.

**Complex object items**

| | Global | Local |
|---|---|---|
| Main page | Must be in edit | Display or edit |
| After item finalize | No toast; row indicator; saved only with main *Save* | Toast |
| Sequential | *Create and Next* / *Apply and Next* | *Create and Next* / *Save and Next* |

- Order [X and Next, X, Cancel]; emphasize only "X and Next". Use "and Next" **or** up/down item arrows, never both.
- No standard drafts: data loss warning when leaving changed pages (global: not main → subpage).
- Global validation on focus out and *Save*/*Apply*; main-page popover groups subpage errors; rows flag failing subpages.

**Partial edit**: in place (preferred) — transparent *Edit* in section header → [*Save*, *Cancel*], data loss message on leave/*Cancel*. Dialog variant for selected objects; *Cancel* discards silently; >8 fields → use a page.

**Delete**: confirm → toast; *Cancel* keeps selection/display. Object *Delete* usually only in display mode (header); items via table toolbar or subpage header. Display mode: **always** confirm (no undo). Edit mode: may skip for non-critical item deletes from table, or subpage in global flow. Local flow: also offer delete in the main table.

**Copy** (unrelated duplicate): item in table → single select → prefilled page in edit until *Create*; other object/template → action sheet [*Copy*, *Copy from Object*, *Copy from Template*] → picker dialog → prefilled page; whole object → *Copy* in object header. *Cancel* → data loss message.

**Create with reference** (links, copies nothing): *Create* → dialog (≤8 fields) or page; checkbox reveals *Reference Type* + *Reference ID* (value help). *Cancel* → data loss warning.

**Mass edit** (multi-select + *Edit* → dialog; shared editable fields only): one select/combo box per visible column, values alphabetical, no duplicates; a choice overwrites all.

| Column values | Preselect |
|---|---|
| Differ | `< Keep Values >` (always first) |
| Identical | that value |
| Empty | `< Leave Blank >` |

Optional `< Clear Values >` (never for mandatory) and `< Use Value Help >` (restore old value on *Cancel*). Select for checkbox/radio/switch/toggle/rating; combo box for inputs and dates (`< Select New Date >`); slider: combo box, select if ≤10 steps. No time fields.

Sources: [Object Handling](docs/foundations/best-practices/global-patterns/object-handling/manage-objects.md), [Simple Objects](docs/foundations/best-practices/global-patterns/object-handling/manage-simple-objects.md), [Global Flow](docs/foundations/best-practices/global-patterns/object-handling/manage-objects-with-the-global-flow.md), [Local Flow](docs/foundations/best-practices/global-patterns/object-handling/manage-objects-with-local-flow.md), [Partial Edit](docs/foundations/best-practices/global-patterns/object-handling/manage-parts-of-an-object.md), [Delete](docs/foundations/best-practices/global-patterns/object-handling/delete-objects.md), [Copy](docs/foundations/best-practices/global-patterns/object-handling/copy.md), [Create with Reference](docs/foundations/best-practices/global-patterns/object-handling/create-with-reference.md), [Mass Edit](docs/foundations/best-practices/global-patterns/object-handling/mass-editing.md)

## 5. Draft Handling

**Prerequisite:** drafts need backend support (persisted draft, autosave endpoint, locking, resume). Promise draft behavior only when the backend provides it; otherwise use the non-draft branch: *Save* + *Cancel* and a data loss warning ([Object Page footer](docs/page-types/floorplans/object-page.md): "Cancel (for non-draft applications)").

- Auto-save draft **every 20 s**; *Save* activates it. Exclusive owner; lock expires after **30 min** idle, then others may take over (old draft discarded).
- In edit, replace *Edit* with a draft/saved-version switch by the title.

| Status (filter) | Edit | Update (*Post*) | Delete |
|---|---|---|---|
| Active (Unchanged) | allow | allow | warn |
| Own Draft | allow | case-dependent | warn |
| Locked by Another User | error | error | error |
| Unsaved Changes by Another User | warn: "If you take over, those changes will be lost" | warn | warn |

- Status marker opens popover (owner, time; unknown user → "another user"). Non-responsive tables: *Editing Status* column. *Draft* is text-only.
- Discard with changes → popover "Discard this draft?" / "Discard all changes?" → "Draft discarded" / "Changes discarded". No changes → delete silently.
- Outdated save → error "<Object> cannot be saved. A more recent version is available. Any changes you didn't save were discarded." [*Close*].
- Leave with changes → warning: *Save* / *Keep Draft* / *Discard Draft*, [*OK*, *Cancel*].
- Link to entity with own draft → "Resume Editing" [*Resume*, *Discard*]; no extra history entry. Deleted target → "The <entity> is no longer available."

Source: [Draft Handling](docs/foundations/best-practices/global-patterns/object-handling/draft-handling.md)

## 6. Empty States

| Type | Trigger | Do |
|---|---|---|
| No data | First use | Say what will appear and how to add it |
| User action | No search/filter results, task done | Explain; offer next step |
| Error | Permissions, config, system | Explain and give a fix |

Headline (one line) + description (≤3 lines on this page; the [Illustrated Message](docs/ui-elements/illustrated-message.md) page says ≤3 sentences — keep both: short enough to meet each). Optional CTA as secondary button/link (user must have permission) — **never primary**. No illustration below medium-card size (tiles, toasts, strips). Avoid several illustrated empty states per screen.

Source: [Empty States](docs/foundations/best-practices/global-patterns/designing-for-empty-states.md)

## 7. Busy States

| Duration | Feedback |
|---|---|
| < 1 s | None |
| ≥ 1 s | Busy indicator after ~1 s delay (0 ms if instant needed); show ≥500 ms |
| > 10 s | Detailed progress/placeholder; blocking dialog adds *Cancel* + text |

- Set busy on the smallest container; unblock regions as data arrives. Never block the shell for app/page loading; full-screen busy dialog only when the user must not leave. Overlaps: show the uppermost one only.
- Skeleton (placeholder loading): app launch and app-to-app navigation. Busy indicator: later loads (search, filter, table, save).

Sources: [Busy Handling](docs/foundations/best-practices/ui-elements/busy-handling.md), [Timing](docs/foundations/interaction/timing.md), [Busy Dialog](docs/ui-elements/busydialog.md), [Busy State](docs/ui-elements/busy-state.md), [Placeholder Loading](docs/ui-elements/placeholder-loading.md)

## 8. UI Element States

| Control state | Use when |
|---|---|
| Enabled | Usable; or unclear how to enable (message on misuse); finalizing actions; toolbar action valid for ≥1 selected item or selection-independent |
| Disabled | Not usable now **and** obvious how to enable (*Copy* with no selection) |
| Hidden | Never usable (authorization), responsive, not in this mode/state (edit-only buttons in display) |
| Read-only | Edit mode, value not changeable but must be readable/submitted |
| Display only | Display mode; never-editable field in edit (generated ID) |
| Value help only | Restricted values where typing isn't faster |

- Never disable row-selection checkboxes. Inaccessible link: plain text if meaningful, else hide.
- Most restrictive wins: Hidden > Disabled > Display only > Read-only > Value help only > Enabled. Display mode: Hidden, Display only, Enabled only.

Value states (inputs, edit mode only; most severe wins): **Error** (blocks finalizing) > **Warning**/Critical (may fail later) > **Success** (user needs info later; else toast) > **Information** (AI suggestion, highlight) > **None** (default, before/after clean validation). **Custom** only if no semantic state fits.

- Interaction: Regular, Hover (pointer only — never essential info), Down/Pressed. Priority Pressed > Hovered > Toggled > Regular.
- Focus: visible on every interactive element; never on disabled/hidden, except a few special cases such as a disabled menu item. Tab/Shift+Tab; F6/Shift+F6 between groups; arrows inside lists/tables. Initial focus: first editable (required) field or likeliest first element.
- Selection: selected / unselected / indeterminate (mixed tree children). Required: mandatory edit input only.
- Hidden/disabled combine with nothing; read-only/display-only + pressed (toggle) + selected; read-only also focus; enabled with anything.

Sources: [UI Element States](docs/foundations/best-practices/ui-elements/ui-element-states.md), [Component States](docs/foundations/interaction/states/interaction-foundations-component-states.md), [Focus States](docs/foundations/interaction/states/interaction-foundations-focus-states.md), [Interaction States](docs/foundations/interaction/states/interaction-foundations-interaction-states.md), [Selection States](docs/foundations/interaction/states/interaction-foundations-selection-states.md), [Value States](docs/foundations/interaction/states/interaction-foundations-value-states.md), [State Combinations](docs/foundations/interaction/states/interaction-foundations-state-combinations.md)

## 9. Interaction Foundations

| Timing | Range | Examples |
|---|---|---|
| Fast | ≤100 ms | Hover/state change, checkbox, dialog |
| Normal | 100–1,000 ms | Tooltip, popover, search debounce |
| Slow | 1–3 s | Toast, busy indicator |
| Very slow | >3 s | Must show progress |

- Enter slower than exit. Hover intent 300–500 ms. Tooltip in 500 ms, out 500 ms, 200 ms between tooltips; instant on touch. Toast 3,000 ms (extend for long text), exit 1,000 ms.
- **Wrap by default** (crucial text, labels, status, links, titles). Truncate only single-line space-saving parts or secondary info, with full text in **one interaction** (built-in, detail view, or *Show More*). Wrap-then-truncate for teasers/tiles. Never wrap/truncate standalone numbers. Button text does not wrap; if it does not fit (fixed width), it truncates and **always** gets a tooltip with the full label.
- Cursors: pointer only on clickable; grab → grabbing while dragging; not-allowed on invalid drop; copy for upload; column/row resize; no wait cursor for busy dialogs.
- Gestures: tap = one predictable result; long tap only secondary; drag after hold or via handle; pan never triggers commands; swipe only reversible actions; pinch/stretch only for zoom. Always offer keyboard/menu alternatives.

| Drag and drop | Rules |
|---|---|
| Reorder | Not for fixed order or thousands of items. Ghost follows cursor; origin disabled; drop indicator between items; focus on dropped item; multi-drag ghost shows count |
| Resize | Live; edge = bidirectional cursor, corner = diagonal; Shift keeps aspect; optional min/max/snapping |
| Move | Via header/area/handle; focus unchanged; value move (slider): Esc resets |
| Data transfer | Across components/apps, file upload; transform format on drop; busy on uploading files; empty target hints limits |

Auto-scroll at edges; support RTL; Esc or cancel area snaps back; Ctrl+Z undo; provide context-menu and keyboard alternatives.

Sources: [Timing](docs/foundations/interaction/timing.md), [Wrapping and Truncation](docs/foundations/interaction/wrapping-and-truncation.md), [Cursors](docs/foundations/interaction/cursors.md), [Gestures](docs/foundations/interaction/gestures.md), [Drag and Drop](docs/foundations/interaction/drag-and-drop-overview.md), [Reorder](docs/foundations/interaction/drag-and-drop/reorder.md), [Resize](docs/foundations/interaction/drag-and-drop/resize.md), [Move](docs/foundations/interaction/drag-and-drop/move.md), [Data Transfer](docs/foundations/interaction/drag-and-drop/data-transfer.md)

## 10. Formatting

Format by user locale; never hard-code separators or list commas.

| Data | Default | Alternatives |
|---|---|---|
| Date | **Medium** (Aug 17, 2023) | Short, long, full (weekday), relative (±6 days) |
| Time | **Short** (11:15 AM) | Medium = seconds, long = time zone; user's zone |
| Number | **Standard** (10,000,000) | Short 1.57M, long 1.57 million |
| Currency | Standard, locale order | The currency formatter sets the decimals per currency (most have 2, some 3, such as TND). Don't work out the count yourself: check what the formatter in your stack outputs (`Intl.NumberFormat` shows IDR and JPY with no decimals). Fiori's formatter rounds amounts down; `Intl.NumberFormat` rounds to the nearest value unless you set `roundingMode: 'trunc'` |
| Percent | Standard | Value ×100 automatically |

- Intervals: spaced en dash "Feb 16, 2016 – Feb 18, 2016".
- Never number-format IDs or phone numbers. Minimal decimals. Empty amount → blank, never "N/A".
- Units: translated long text, short only for common units; "/" for price per quantity.
- Right-align numbers/amounts (not IDs or phone numbers) in tables and edit forms. In responsive tables, also right-align dates and times ([Responsive Table – Content Formatting Cheat Sheet](docs/ui-elements/responsive-table/responsive-table-content-formatting-cheat-sheet.md)).
- Trim leading/trailing blanks on IDs and fixed-length fields; not on free text, code, file names.

**Entered numbers** (quantities, amounts, prices) are parsed before they are formatted: the rules and a tested parser are in `input-and-saving.md` §1. Cancel and Escape with entries, locking while a save runs, and failed or unknown saves: `input-and-saving.md` §2.

Sources: [Formatting Overview](docs/foundations/best-practices/ui-elements/formatting/formatting-data-overview.md), [Dates](docs/foundations/best-practices/ui-elements/formatting/formatting-dates.md), [Time](docs/foundations/best-practices/ui-elements/formatting/formatting-time.md), [Numbers](docs/foundations/best-practices/ui-elements/formatting/formatting-numbers.md), [Units](docs/foundations/best-practices/ui-elements/formatting/units-of-measurement.md), [Blank Removal](docs/foundations/best-practices/ui-elements/formatting/leading-trailing-blank-removal.md), [Responsive Table](docs/ui-elements/responsive-table.md), [Form](docs/ui-elements/form.md)
