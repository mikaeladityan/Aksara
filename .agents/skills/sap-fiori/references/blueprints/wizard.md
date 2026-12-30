# Wizard blueprint

Guide the user through a long or unfamiliar create or edit task in 3–8 steps, ending on a read-only summary where they submit.

**Use when:** a create or edit task is long (a questionnaire) or unfamiliar, splits naturally into 3–8 steps, or branches by earlier choices. Typical requests: "multi-step form", "step-by-step onboarding", "form pendaftaran vendor bertahap", "buat pengajuan klaim langkah demi langkah", "guided setup for a new contract".
**Do not use when:** the task has only 2 steps or users do it daily → object page in edit/create mode (or a dialog for about 8 fields or fewer); it needs more than 8 steps → restructure the task; users only display the object → object page (the wizard has no display mode); the app is standalone and unrelated to the triggering page → full-screen wizard, not a modal dialog.

Sources: [Wizard – Usage](../docs/ui-elements/wizard.md), [Object Handling](../docs/foundations/best-practices/global-patterns/object-handling/manage-objects.md), [Object Page – Create](../docs/page-types/floorplans/object-page.md), [Page Catalog](../page-catalog.md)

Sections: 1 Zones · 2 Hierarchy plan · 3 Components · 4 Actions · 5 States and messages · 6 Titles and text · 7 Responsive and density · 8 Accessibility · 9 Common mistakes · 10 Mockup checklist

## 1. Zones

See the [desktop example](../web/visuals.md#wizard).

```text
+------------------------------------------------------------------------------+
| Shell bar                                                                    |
| New Sales Order (h1, fixed for every step)                                   |
| (✓) Customer ─── (2) Items ─── (3) Delivery ─── (4) Payment   (progress bar) |
| 1. Customer      [Acme Corp.        ]  [Germany          v]   (completed)    |
| 2. Items                                                  (current step)     |
|    Add the products and quantities.                   (explanatory text)     |
|    Product *                       Quantity *                                |
|    [HT-1000                  ][⧉]  [            5]                           |
|                                                          [Next Step]         |
| [⚠ 1]                                  [Save as Draft]  [Cancel]   (footer)  |
+------------------------------------------------------------------------------+
```

- **Header title bar** (mandatory): title left-aligned, unchanged across all steps. No header content and no snapping: the wizard brings its own step-based header.
- **Progress bar** (mandatory, below the header): one circle per step (numbers, or icons for all steps), completed and current steps highlighted, click to jump; a dotted line when branching steps follow.
- **Walkthrough content** (mandatory): each step = step title ("2. Items"), optional explanatory text, a form (or other controls such as value help). Anchor mode: steps reveal in sequence on one scrolling page, *Next Step* below the current step. Tab mode: each step is its own subpage.
- **Summary screen** (mandatory): all steps read-only, one section per step with *Edit*. Anchor mode: no progress bar or anchors. Tab mode: the summary is the last step in the progress bar.
- **Footer toolbar** (always, for *Cancel*): *Cancel*, optional *Save as Draft*, message button left; tab mode adds *Previous Step*/*Next Step*; the summary adds the finalizing action.
- **Container:** full-screen dynamic page (also as the rightmost column of a flexible column layout) or a modal dialog. After finishing or canceling, the user always returns to the triggering page.

Sources: [Wizard – Structure, Layout, Dynamic Page](../docs/ui-elements/wizard.md), [Floorplans and Layouts](../floorplans-and-layouts.md)

## 2. Hierarchy plan

| Level | Element | Fiori means (position, title style/heading level, object display, color token, action type) |
|---|---|---|
| L1 Orientation | Wizard title ("New Sales Order") · the current step | Header title bar, top left, `h1`, fixed; current step highlighted in the progress bar with its number and label |
| L2 Main work | Current step's form · *Next Step* (summary: *Create*/*Submit*) | Content right below the progress bar; *Next Step* Emphasized below the step (anchor) or in the footer (tab); summary finalizing action Emphasized in the footer |
| L3 Support | Progress bar steps, step titles, explanatory text, *Previous Step*, *Save as Draft*, summary *Edit* buttons | Step titles `h2`, form group titles `h3`; secondary actions Ghost in the footer; *Edit* Transparent in summary sections |
| L4 Quiet | Labels, "(Optional)" labels, units, hints, *Cancel* | `sapContent_LabelColor`, default weight; *Cancel* Transparent, last in the footer |

- **Tab mode:** *Next Step* moves into the footer with *Previous Step* to its left from step 2 on; the last *Next Step* becomes *Review*, then *Create*/*Submit* on the summary tab.
- **Edit scenario:** title names the object with a unique ID ("Sales Order 4815162342"); the *Cancel* popover says "Discard changes?".
- **Modal dialog:** dialog title = wizard title; steps, progress bar, and footer live inside the dialog.
- **Branching:** later steps depend on earlier choices; show a dotted line after the known steps and warn before changing a parent step deletes dependent data.

Sources: [Visual Hierarchy](../visual-hierarchy.md), [Wizard](../docs/ui-elements/wizard.md), [Action Placement](../docs/foundations/best-practices/global-patterns/action-placement.md), [Toolbar Overview – Styles](../docs/ui-elements/toolbar-overview.md)

## 3. Components

| Need | Component | Notes / do not use when |
|---|---|---|
| Show and jump between steps | Wizard progress bar | Numbers by default; icons only if every step gets a unique icon; labels on all steps or none |
| Step content | Form, column layout, labels above | Other controls allowed (value help dialog); no filter bar in a wizard |
| Help for a step | Text or Formatted Text under the step title | Not a placeholder; not shown on the summary |
| Skippable step | "(Optional)" label below the step label | — |
| Unknown or changing number of steps | Branching wizard | Use standard type when steps are known and linear |
| Field values | Selection control by option count (see `components.md` → Selection) | — |
| Field errors | Value state on the field + message popover via the footer message button | — |
| Loading a step part (>1 s) | Busy state on that part; error message strip if it fails | Not a busy dialog |
| Confirm *Cancel* | Quick confirmation popover at *Cancel* (lighter than the data loss message box) | Leaving by navigation with entries → data loss warning |
| Wizard tied to the triggering page | Modal dialog: 80% wide × 70% high for much content, sized to content otherwise; *Enter Full Screen* icon top right; draggable, not freely resizable | Standalone app unrelated to the trigger → full screen |
| Draft already exists on entry | Dialog informing the user (draft handling) | — |

Sources: [Wizard – Styles, Types, Error and Draft Handling, Busy States](../docs/ui-elements/wizard.md), [Form](../docs/ui-elements/form.md), [Filter Bar](../docs/ui-elements/filter-bar.md), [Message Handling – Quick Confirmation](../docs/foundations/best-practices/global-patterns/messaging/messaging.md), [Dialog](../docs/ui-elements/dialog.md)

## 4. Actions

| Toolbar | Action | Button type | Enabled / visible rule | Order |
|---|---|---|---|---|
| Below current step (anchor) | *Next Step* | Emphasized | Appears once the step's required fields are filled; validates the step on press | — |
| Below last step (anchor) | *Review* | Emphasized | Replaces *Next Step* on the last step; opens the summary | — |
| Footer (tab) | *Previous Step* | Ghost | From step 2 on | 1 (left of *Next Step*) |
| Footer (tab) | *Next Step* → *Review* → *Create*/*Submit* | Emphasized | Validates the step; label changes on the last step and on the summary | 2 |
| Footer (both) | *Save as Draft* | Ghost | Optional, for long forms the user may need to save before finishing | after the forward actions |
| Footer (both) | *Cancel* | Transparent | Always; exits the wizard; on S it may move to the overflow | last |
| Footer (summary, anchor) | *Create* / *Submit* / *Save* | Emphasized | Only on the summary; validates the whole form | 1 |
| Summary section | *Edit* | Transparent | One per step section; returns to that step | right of section title |
| Footer | Message button | Semantic (most critical type + count) | Only while messages exist | far left |

- One Emphasized button visible at a time. The wizard is the exception to "primary leftmost": *Previous Step* sits left of *Next Step*.
- Never place the finalizing action on walkthrough steps; it lives on the summary only.

Sources: [Wizard – Walkthrough, Summary](../docs/ui-elements/wizard.md), [Action Placement](../docs/foundations/best-practices/global-patterns/action-placement.md), [Toolbar Overview – Styles](../docs/ui-elements/toolbar-overview.md), [Message Popover](../docs/ui-elements/message-popover.md)

## 5. States and messages

| Situation | What to show | Text pattern |
|---|---|---|
| Wizard starts (>1 s) | Busy state on the wizard, removed when it is ready | — |
| Step part loads (>1 s) | Busy state on that part; on failure an error message strip, content not shown | Problem + next step ("The product list couldn't be loaded. Try again later.") |
| *Next Step* with invalid fields | Section validation: value states + message popover; clicking an item scrolls to the field | "<Label> is a required field (*)." / "Select a supplier" |
| *Create* with errors | Whole-form validation incl. back-end checks (duplicates); message popover opens | Group "Last Action: Create" for non-field messages |
| Finished | Back to the triggering page + message toast | "Sales order 4500012345 created" |
| *Cancel* with entries | Quick confirmation popover at *Cancel*, action *Discard* | Create: "Discard this <object>?" · Edit: "Discard changes?" |
| Leaving by navigation with entries | Data loss warning (message box); browser back/close: native prompt only | Warning + action button and *Cancel* |
| Changing a parent step removes dependent data | Warning before the dependent step changes or is deleted | Statement + [*OK*, *Cancel*] |
| Draft exists on entry | Dialog: resume or discard | "We saved a draft of your changes to <object> on <date time>." [*Resume*, *Discard*] |
| Step changed, draft saved | Announce in a live region | "Step 2 of 4: Items" · "Draft saved" |

Sources: [Wizard – Busy States, Error and Draft Handling](../docs/ui-elements/wizard.md), [Form Field Validation](../docs/ui-elements/form-field-validation.md), [Message Handling](../docs/foundations/best-practices/global-patterns/messaging/messaging.md), [Message Box – Warning](../docs/ui-elements/message-box.md), [Draft Handling – Deep Linking](../docs/foundations/best-practices/global-patterns/object-handling/draft-handling.md), [Invisible Message](../docs/ui-elements/invisible-message.md), [UX Writing](../ux-writing.md)

## 6. Titles and text

- **Wizard title:** create "New <Object>" ("New Sales Order"); edit "<Object> <ID>". Never change it per step.
- **Step names:** nouns ("Customer", "Payment"). The same text appears in the progress bar, as the step heading ("3. Payment"), and as the summary section heading.
- **Explanatory text:** one instruction per step, sentence case ("Enter the payment details."); not shown on the summary.
- **Buttons:** *Next Step*, *Previous Step*, *Review*, *Create* / *Submit* / *Save*, *Save as Draft*, *Edit*, *Cancel*; popover action *Discard*.
- **Labels:** "(Optional)" under optional step labels; field labels without typed asterisks or colons; required error "<Label> is a required field (*)."
- **Headings:** `h1` wizard title, `h2` each step and each summary section, `h3` form groups. Capitalization: English Title Case for titles, labels, buttons; sentence case for explanatory text and messages; other languages follow their own convention.

Sources: [UI Text Guidelines – Wizard Steps, Messages](../docs/foundations/writing-and-wording/ux-writing/ui-text-guidelines-for-sap-fiori.md), [Wizard – Labels, Optional Steps](../docs/ui-elements/wizard.md), [Object Handling – Naming](../docs/foundations/best-practices/global-patterns/object-handling/manage-objects.md), [Title Hierarchy Guidance](../docs/foundations/best-practices/ui-elements/title-hierarchy-guidance.md), [Form](../docs/ui-elements/form.md)

## 7. Responsive and density

For phones and tablets follow the [responsive guide](../web/responsive.md#android-patterns-on-the-web) first. The small and medium Web rules below apply only where compatible with the selected Android pattern.

| Size | Behavior |
|---|---|
| S ≤599 | Progress bar groups steps and stacks the outer ones; only the current step shows its label; a stack opens a list of hidden steps; forms 1 column; *Cancel* moves to the footer overflow if space runs out; a modal wizard opens full screen |
| M 600–1023 | Steps group as width shrinks; forms max 2 columns |
| L 1024–1439 | All step labels when they fit; forms max 3 columns |
| XL ≥1440 | Forms up to 6 columns for large forms (columns follow the form's width) |

- Modal wizard: 80% × 70% for much content, smaller for little. In a flexible column layout the wizard is always the rightmost column.
- Compact density on desktop with mouse, cozy on touch; never mix on one page.

Sources: [Wizard – Responsiveness and Adaptiveness, Labels](../docs/ui-elements/wizard.md), [Form – Column Layout](../docs/ui-elements/form.md), [Dialog – Size S](../docs/ui-elements/dialog.md), [Content Density](../docs/foundations/visual/cozy-compact.md)

## 8. Accessibility

- One `h1` (wizard title); in a modal dialog, label the dialog by its title (`aria-labelledby`), trap focus, return focus to the trigger on close, and treat Escape like *Cancel* (WAI-ARIA dialog pattern).
- Progress bar: a named list of steps; mark the current one (`aria-current="step"`); say "completed" in text, not by color alone; each step has an accessible name ("Step 2, Items").
- Initial focus: first editable control of the first step; deep link to a step or *Edit* from the summary → first editable control of that step. After *Next Step*, move focus the same way and announce the step in a live region.
- *Next Step* appears only after required fields are filled: mark required fields (`aria-required`) and announce when it appears (WCAG 4.1.3).
- Errors: value state text linked by `aria-describedby`, `aria-invalid` on the field; message popover items move focus to the field.
- Never ask again for data entered in an earlier step: carry it forward or prefill (WCAG 3.3.7). The read-only summary is the review step before submission (WCAG 3.3.4).
- Sticky header, progress bar, and footer must not hide focus: `scroll-padding-top`/`-bottom` (WCAG 2.4.11).
- Targets ≥24×24 px compact (WCAG 2.5.8), 44 px cozy on touch; touch input text 16px; footer padded with `env(safe-area-inset-bottom)`; no horizontal page scroll at 320 px (WCAG 1.4.10); never disable zoom.

Sources: [Wizard – Initial Focus, Error Handling](../docs/ui-elements/wizard.md), [Message Popover](../docs/ui-elements/message-popover.md), [Invisible Message](../docs/ui-elements/invisible-message.md), [Page Header – Accessibility](../docs/page-types/page-layouts/page-header.md), [Accessibility and Devices](../accessibility-and-devices.md)

## 9. Common mistakes

- A wizard for 2 steps, a daily routine task, more than 8 steps, or display only.
- Title that changes per step; step names as verbs or sentences.
- Numbers on some steps and icons on others; labels on only some steps.
- *Next Step* in the footer in anchor mode; *Previous Step* right of *Next Step*; *Save as Draft* also Emphasized.
- *Create* on every step instead of only on the summary; no summary, or an editable summary without per-step *Edit*.
- Re-asking earlier data; validating only at the very end.
- Snapping header or header content; a filter bar inside a step.
- Modal wizard for a standalone app; a freely resizable dialog; navigating onward after finishing instead of returning to the trigger.
- *Cancel* without confirmation when entries exist; silently dropping dependent-step data.
- Instructions in placeholders; labels bolder than values.

Sources: [Wizard](../docs/ui-elements/wizard.md), [Action Placement](../docs/foundations/best-practices/global-patterns/action-placement.md), [Components – Filter Bar](../components.md), [Form](../docs/ui-elements/form.md), [AI Defaults](../ai-defaults.md)

## 10. Mockup checklist

- **[Phone and tablet](../web/responsive.md).** Preserve the current step, progress and entered data through resizing. Show how to review and return to an earlier step.
- Draw the walkthrough at L width in the chosen mode (anchor or tab): shell bar, fixed title, progress bar (one completed, the current, upcoming steps), current step title + explanatory text + form, *Next Step*, footer.
- Draw the summary as a second frame: read-only sections per step with *Edit*, *Create*/*Submit* Emphasized in the footer.
- Realistic sample data in the UI language; the steps the brief's task really has (3–8; never pad a short task with an invented step); required markers on the current step.
- `data-level="1"`: `h1` title and the current step in the progress bar. `"2"`: current step form and *Next Step* (summary: finalizing action). `"3"`: other steps, step titles, explanatory text, *Previous Step*, *Save as Draft*, *Edit*. `"4"`: labels, "(Optional)", hints, *Cancel*.
- Add the plan's accessibility block (headings, landmarks, initial focus per step, step and button names, announcements, touch).
- List in the plan instead of drawing: busy states, validation and message popover, *Cancel* popover, data loss, branching, draft dialog, modal variant.

Sources: [Visual Hierarchy – Plan](../visual-hierarchy.md), [Accessibility and Devices – Page Plan](../accessibility-and-devices.md), [Wizard](../docs/ui-elements/wizard.md)
