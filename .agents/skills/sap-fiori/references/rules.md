# SAP Fiori for Web rule catalog

Apply this catalog to desktop design and browser implementation. For phone and tablet, the [responsive guide](web/responsive.md) assigns layout, navigation and interaction patterns to Fiori for Android. Keep applicable browser, accessibility and data rules at every width.

Read this catalog before you plan, build, change, or audit
a screen (for a small change, the sections it touches), and read it again after a context compaction: it is not
kept in context the way `SKILL.md` is. Each section names the reference that holds the detail and the sources.
When a curated file and a source page disagree, the source page wins; when two source pages disagree, the curated
file says which one it followed.

Open a source page (`docs/**/*.md`) before you settle a consequential decision (`SKILL.md`, Workflow step 3),
and for detail the curated files lack, such as the states or keyboard behavior of a component you are building.
Follow the source link in the curated file, or find the page with
`grep -i "<word>" docs/INDEX.md` (one line per page; never read the index whole). Pages are long (some over 1,000
lines): list the headings first (`grep -n '^#' <file>`) and read only the sections you need.

## Contents

1. Page structure
2. Components
3. Actions
4. Messages and states
5. Entered data: numbers and user work
6. Visual language
7. Visual hierarchy
8. UI text
9. Accessibility and responsiveness

## Design principles

When more than one Fiori pattern fits, use the relevant question below to compare the options against the user's task. The questions apply the [SAP Fiori Design Principles](docs/discover/sap-design-system/vision-and-mission/design-principles.md) during discovery and review.

| Principle | Question to guide the decision |
|---|---|
| Role-based | Who is doing the work, and what information do they need at the moment they act? |
| Adaptive | At the device sizes and with the input methods this role uses, can the person still see the deciding information and complete the task? |
| Simple | Is the essential action easy to find? Which secondary fields or choices can wait until the person needs them? |
| Coherent | Across the list, detail, and confirmation, do the same words and actions keep the same meaning and follow familiar Fiori patterns? |
| Delightful | As the person moves to the next task, where could the flow spare them an interruption, repeated entry, or uncertainty about the result? |

## 1. Page structure

- A page is a **dynamic page**: a header (title bar + optional collapsible header content +
  optional anchor/tab navigation), a content area of **content blocks** (title, optional
  toolbar, one layout: form, table, chart, list), and an optional sticky footer toolbar. A
  **floorplan** fills the whole page for one use case, never only the content area. A
  **flexible column layout** shows up to three pages side by side. Which page type for which
  goal: `page-catalog.md`; details: `floorplans-and-layouts.md`.
- **Header title bar:** title (plural object type for lists: "Purchase Orders"; name or ID for
  one object), optional subtitle, breadcrumbs above, key information middle-left, global
  actions on the right. Every page has one static heading, visually hidden if needed.
- **Header content** collapses on scroll (snap) and can be pinned. The generic default is
  expanded; the blueprints give each floorplan's own default (a list report starts expanded
  while no query has run; once data has loaded it starts collapsed on S and M and stays
  expanded on L and XL; the overview page and the initial page start collapsed). No pin on
  small screens or when the header would take more than 60% of the screen.
- **List report:** filter bar in the header (prefer live update; manual Go only for table load
  performance problems), a filter summary when collapsed, a table or chart in the content,
  sticky table toolbar with title and count. Footer only for the message button. On phones (S)
  the filter bar is never shown, before or after a query: a header button with the number of
  active filters opens the filters in a dialog, and the summary line stays visible. Build that
  dialog; a collapsible header does not replace it.
- **Object page:** header with title, key facets, and global actions; anchor bar (default) or
  tabs; sections → subsections, one subsection per form. Edit and create keep the display
  layout; the sticky footer holds Save/Create + Cancel (non-draft) or Discard Draft (draft).
  About 8 fields or fewer can be created or edited in a dialog instead.
- **Forms** group related fields under titles, in the user's order, labels above.

## 2. Components

Pick the Fiori component for the job, then the stack equivalent. The full need → component →
"do not use when" tables: `components.md`. Key rules:

- **Buttons:** Emphasized = the one primary action: at most one per page (a dialog has its
  own), none when the page has no primary (overview page). Secondary actions: Ghost in header
  and footer toolbars, Transparent in content toolbars (table, form, chart), where Ghost
  instead highlights the key action when the page already has a primary. Negative path
  (Cancel) = Transparent. Never mix an emphasized action with a semantic pair (Accept/Reject).
  A decision pair (Approve/Reject) gets equal weight: Accept/Reject, or the same style for
  both, never an Emphasized Approve beside a quiet Reject. Text buttons for business actions;
  icon-only only for generic actions (Share, Settings), with a tooltip and an accessible name.
- **Selection** by option count: radio group (up to 8, all visible), select (2–12), combo box
  (13–200), input + select or value help dialog beyond.
- **Tables:** responsive table by default; grid, analytical, and tree tables only on
  desktop/tablet when the data needs them. Numbers, amounts, dates, and times right-aligned.
- **Overlays:** dialog for a focused task or decision (no long object forms, except a modal
  wizard); popover for light context; message box to interrupt; quick view for a preview.
- **Tooltips:** required on icon-only buttons; never as a label, for help, on static elements
  or column headers, or for critical information. A fixed-width button or link that truncates
  shows its full text in a tooltip (this beats the general "no tooltip for truncated items").

## 3. Actions

Toolbars are right-aligned; empty ones are hidden. Details: `patterns-and-states.md`
§1; each blueprint has its action table.

- **Header toolbar:** global actions on the whole object (Edit, Delete, Copy), Share last.
- **Footer toolbar:** finalizing actions in edit or create mode (Save, Create, Submit), Cancel
  last. On a display-mode object page, Approve/Reject go there only when the whole page must
  be reviewed first, otherwise in the header.
- **Table toolbar:** actions on its items; selection-dependent ones disabled without a
  selection, Create always enabled. Row actions: icons at the row end, one custom at most.

## 4. Messages and states

| Situation | Show |
|---|---|
| One field is invalid | Inline value state (Error/Warning/Success/Information) + message text on the field |
| Field messages while the user fills a form | Message button in the footer (the most critical type and the count of that type) → message popover; it does not open by itself during entry |
| Save/Create/Submit with errors left (page level) | Validate the whole form; the message popover opens automatically |
| Errors in a partial-edit area, popover, or small dialog | No message popover: value states on the fields; non-field messages in a dialog |
| Action failed for reasons not tied to a field (page level) | Message popover group "Last Action: <Action>" if it need not interrupt; message box if it must |
| Action succeeded | Message toast (auto-dismiss); the result also stays visible on the page |
| Decision needed, or an error that must interrupt (network, connection) | Message box (modal) with explicit action labels |
| Persistent info or status about the content | Message strip near the content it is about; do not stack several |
| Container has no data | Illustrated message that says why and what to do next |
| Unsaved changes on Cancel or in-app navigation | Data-loss confirmation |
| Waiting | Busy indicator only after about 1 s; skeleton (placeholder loading) when the layout is known |

- Every data view has loading, empty, error, and success states. **Never use color alone**: a
  value state also has an icon or text. Bulk actions: all succeeded → toast with the count;
  some or none → a message view with per-item results.
- **Disabled** = not usable now, and it is obvious how to enable it (Copy with no selection).
  **Hidden** = never usable here (no authorization, not in this mode). **Read-only** = in edit
  mode, a value that cannot change but must stay readable.
- **Validation timing** (`docs/ui-elements/form-field-validation.md`): always on
  Save/Create; add focus-out validation for few fields, on-Enter (or Validate) for many.
- **Numbers the role monitors or decides from** (KPIs, charts, counts that refresh): `dashboard.md`
  (a skill standard) covers their definition, problems, freshness, and checking.
- **Drafts** need backend support (autosave, locking, resume); without it, Save + Cancel with a
  data-loss warning. Object handling and drafts: `patterns-and-states.md` §4–§5.

## 5. Entered data: numbers and user work

**Before you build a form, a save, or a decision dialog, read `input-and-saving.md`**
(the full rules and a tested parser). The rules it details:

- **Entered numbers and amounts:** parse in the UI locale before formatting, with the locale's
  own separators and grouping (`Intl`, not "groups of three"). Reject a malformed entry (`1.2`
  or `12..50` for a whole quantity, mixed separators, a sign or range the field does not allow)
  with an Error value state and a message that says how to fix it; the entry stays visible,
  never silently converted. Valid entries such as `1.200` (Indonesian) must be accepted. Copy
  the tested parser (§1 there) instead of writing one; it also returns `exact`, a decimal
  string, to send for money.
- **Never lose user work** (§2 there): Cancel or Escape with entered data asks before
  discarding; a typed reason or comment is restored on reopening by every close path unless the
  user confirmed discarding it; "changed" means different from the saved values. While a save
  or decision runs, lock the submitted fields (`aria-busy`, read-only, `aria-disabled` on the
  pressed button: never `disabled` on the focused control). The write must throw when it fails;
  whole-record saves send their version; every submission needs an operation identity. Verify how the service reconciles it. A versioned write alone does not establish a status lookup. Outcomes: field errors go to the fields; a rejected save keeps entries and edit mode and
  never reports success; an unknown outcome (timeout) stays pending and is looked up by ID,
  never "unchanged" and never a second submit; a conflict keeps the user's changes unless a
  draft was really taken over.
- **No backend yet** (sample data, device storage, an API that does not exist; §2 there): for
  the writes the task includes, the stand-in behaves like the backend it stands for. A new
  object gets an ID no object has had (generated, or from a counter that only grows): never
  the row count or the highest remaining ID plus one, which gives a deleted object's ID to
  the next one. A stand-in for a server save is asynchronous and can reject and lose its
  answer, so the rejected and the unknown outcome are built now. A save that is meant to stay
  on the device has no unknown outcome once its write has reported back: the report says so
  and names the function a server call would replace.

## 6. Visual language

`visual-foundations.md` holds values and token names. Short form:

- **Theme:** Morning Horizon (light) is the default; Evening Horizon (dark) and the
  high-contrast themes (HCB/HCW) are user options. A dark theme does not replace high contrast.
- **Color:** semantic tokens only (background, shell, text, brand, positive, critical,
  negative, information, neutral), never raw palette values in components. Calm backgrounds;
  vibrant colors only for what matters. **Status text uses the `sap*TextColor` tokens**
  (critical `#B44F00`); the element colors (`#E76500`, neutral `#788FA6`) are for icons and
  borders and fail WCAG contrast as small text.
- **Type:** font "72" with the fallback `"72", "72full", Arial, Helvetica, sans-serif`; text
  14px, 12px only for timestamps and units. The dynamic page title is the `h1` but uses
  `sapObjectHeader_Title_FontSize` (1.5rem; 1.25rem collapsed), not the Header 1 size (3rem).
- **Units and density:** rem (1rem = 16px). Cozy (touch, 44px targets) on phones and tablets;
  compact (32px rows) with mouse and keyboard; inherit the host's density where there is one.
  Never mix both on one page. Breakpoints: S ≤599px, M 600–1023px, L 1024–1439px, XL ≥1440px.
- **Elevation** by container: 0 page content, 1 menus and floating footer, 2 popovers and
  toasts, 3 dialogs. **Icons:** base 16px, max 48px; never decoration or a replacement for an
  essential label (89 Horizon icons in `assets/fiori-icons.svg`).

## 7. Visual hierarchy

`visual-hierarchy.md`. In Fiori, hierarchy comes from **where** something sits and
from the **built-in emphasis of the standard component** chosen for it, not from extra bold,
color, shadow, or size. Plan every screen in four levels:

- **L1 Orientation:** the title and at most one key fact. On an approval page that is the
  measure being authorized (a PO or order total, or the quantity or days for other approvals): a
  key value facet with a large object number, still visible when the header collapses
  (`blueprints/object-page.md` §2).
- **L2 Main work:** the main block and the one primary action.
- **L3 Support:** filters, secondary actions, section titles, and status.
- **L4 Quiet:** labels, units, timestamps, and IDs.

Spend each emphasis channel within its budget: one `h1`; one emphasized object number per row
(the key attribute); at most two inverted object numbers per page; large object numbers only
in header facets; semantic color only on value states and semantic actions (Accept/Reject),
never as decoration; shadows only by container level.

Format table content the Fiori way: object identifier (name bold, ID secondary), object number
for the key amount, object status (descriptive text; an icon only when its meaning is clear),
and numbers, dates, and times right-aligned.

## 8. UI text

`ux-writing.md`. Short form:

- An approachable expert: concise, second person, active voice; no hype, humor, or blame.
  Buttons start with a specific verb ("Create Order", "Delete"), not Yes/No in decisions.
- Messages say what happened, then what to do. Prevent the issue first. Field errors say how
  to fix the entry ("Select a supplier", not "Invalid entry"); an empty required field uses
  Fiori's standard wording, "<Label> is a required field (*).", in the UI language.
- UI language: the one the project's existing screens use or its rules name. With neither,
  use the language the user writes to you in, and say which you chose. A rules file written
  in English does not by itself choose English, because teams often write specs in English
  for screens in another language.
- English: Title Case for short texts (titles, labels, buttons, column headers, menu items,
  tooltips); sentence case for messages, descriptions, and placeholders. Other languages (such
  as Indonesian) follow their own capitalization and keep the rest: verb-first actions, no
  string concatenation, separate plural strings, locale formatting.
- Wrap by default (translations can be much longer); truncate only where the component allows
  it. Format dates, times, numbers, currencies, and units with the user's locale; ISO
  currency codes.

## 9. Accessibility and responsiveness

`accessibility-and-devices.md` holds the WCAG 2.2 criteria Fiori screens often miss
(with their exceptions) and browser compatibility checks.

- **A WCAG 2.2 AA failure is always a 🔴 Violation, even when a project rule causes it.**
  When building, ask the user before you follow a project rule that would fail AA. Cite the
  criterion number. Never call a screen "WCAG compliant"; say what you checked and what stays
  unverified. Check the criterion's exceptions before you record a failure.
- Contrast at least 4.5:1 for normal text and 3:1 for large text (24px regular or 19px bold)
  and for the visual cues that identify a control and its state (field boundary, focus ring,
  selected state). Disabled elements, decoration, and logos are exempt.
- **Sticky parts must not hide keyboard focus** (WCAG 2.4.11): header title bar, anchor bar,
  table toolbar, column headers, and footer toolbar. Use `scroll-padding`.
- Targets at least 24×24px, or spaced so 24px circles centered on them overlap no other
  target (WCAG 2.5.8). Fiori's default cozy touch area is 44px. Dragging has a single-pointer alternative (2.5.7). Do not ask again for data
  entered earlier in the same process (3.3.7). Toasts stay while hovered or focused, and are
  announced.
- **Touch browser checks:**
  - Input text is 16px, so iOS Safari does not zoom on focus. This is not a "Difference from
    Fiori".
  - The sticky footer pads itself with `env(safe-area-inset-bottom)`, so its buttons sit above
    the home indicator. Never disable zoom. Hover styles live in `@media (hover: hover)`.
  - Follow the OS: Dark Mode → Evening Horizon and Increase Contrast → high contrast, when the
    app offers an automatic theme; Reduce Motion → minimal animation.
- Every input has a visible label (a search or send field may use its icon) and every control
  an accessible name. Focus is visible, follows the visual order, and skips disabled and hidden
  elements (with a few component exceptions); initial focus goes to the first editable field
  or the likeliest first element.
- Announce status messages in a live region, like the Invisible Message control: the result of a
  search or filter, a save, a deletion, a refresh, data that was updated automatically, a failure.
  One message for an update, and none for a poll that changed nothing (`dashboard.md` §4). Give
  assistive tech the context sighted users see, like Invisible Text (`aria-describedby`), never
  information sighted users lack.
- One `h1` per page, no skipped heading levels. No horizontal page scroll at 320px (WCAG
  1.4.10): tables scroll or pop in inside their container; a flexible column layout shows one
  column on S and at most two on M.
- Follow the Accessibility and Responsiveness sections of the component's page
  (`docs/ui-elements/*.md`) where it has them.
