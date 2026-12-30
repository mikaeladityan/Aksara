# AI Defaults to Reject in Fiori Screens

Patterns that generated "Fiori-style" screens tend to produce, and that break Fiori. Check the
page plan, the mockup, and the final code against this list. Each line names what to use
instead.

## Contents

- Structure
- Actions
- Data display
- Visual
- Feedback
- Accessibility

## Structure

- **A row of KPI tiles (big numbers, icons in tinted squares) above a table.** Key numbers go in
  the header: object page key value facets, or KPI tags on worklists and analytical list pages.
  A role dashboard is an overview page with cards.
- **A sidebar of filters, or filters in a card above the table.** On a list report, the filter
  bar lives in the dynamic page header and collapses into a filter summary.
- **A left navigation rail for an app with a single navigation target.** Side navigation is the
  main navigation across a product with several targets, opened from the shell bar, with "Home"
  as its first item. It is never used to structure one page's layout. Within one app, navigate
  by drilldown and breadcrumbs ([Side Navigation](docs/ui-elements/side-navigation.md)).
- **Cards for everything.** A card stands for an app or page: an entry point, a KPI, or a
  preview ([Card](docs/ui-elements/cards.md)). Use overview page cards on an overview page,
  integration cards in other hosts, and a flexible grid of non-editable card-like items on a
  dynamic page. Lists of objects are tables or lists inside content blocks; never wrap a form
  or table in a card for decoration.
- **A hero banner, a gradient header, or a welcome message on a work screen.** The header title
  bar holds the title, key information, and actions.
- **Long forms in a dialog.** Dialogs are for about 8 fields or fewer. Use an object page in
  create or edit mode, or a wizard.
- **Edit fields in display mode, or a separate edit layout.** Display and edit share the
  layout; edit switches fields to inputs and shows the footer toolbar.

## Actions

- **Several blue (emphasized) buttons.** At most one per page (a dialog has its own);
  none on a page without a primary action (overview page) or with an Accept/Reject pair.
  Everything else is Standard, Ghost, or Transparent per action placement
  ([Toolbar Overview](docs/ui-elements/toolbar-overview.md)).
- **A blue Approve next to a quiet Reject.** That picks the outcome for the user. Give a
  decision pair equal weight: Accept/Reject, or the same style for both
  ([Action Placement](docs/foundations/best-practices/global-patterns/action-placement.md):
  a primary or a semantic action, never both).
- **Save in the header, or Cancel styled as a primary.** Finalizing actions (Save, Create,
  Submit, Cancel) sit in the sticky footer toolbar in edit and create mode. Cancel is
  Transparent and comes last.
- **"Yes"/"No", or "OK" or a generic "Submit", for a specific decision.** Use the verb of the
  action: "Delete Order", "Discard Changes", "Reject". "OK" stays right where the
  [Message Box](docs/ui-elements/message-box.md) page asks for it: a warning that needs no
  decision ("OK"), or one that only asks whether to continue (a statement + "OK", "Cancel").
- **A committed delete with no confirmation, or confirmation through `window.confirm`.** In
  display mode, always confirm in an in-page message box that names the action and the object.
  In edit mode, removing a non-critical subitem from a table may skip it
  ([Delete Objects](docs/foundations/best-practices/global-patterns/object-handling/delete-objects.md)).
- **Disabled buttons with no clue why.** A disabled action must make it obvious how to enable
  it (select a row). Actions that never apply in this context are hidden.

## Data display

- **Status as a colored pill with a strong fill in every row.** Use object status: descriptive
  text in the semantic text color. Add an icon only when its meaning is clear in context; there
  is no generic neutral icon ([Object Display Components](docs/ui-elements/object-display-elements.md)).
- **The ID as the bold row title while a readable name exists.** Object identifier: name bold,
  ID as secondary text.
- **Numbers, dates, or times left-aligned or centered.** Right-align them (IDs and phone numbers
  stay left).
- **Every number bold.** Emphasize only the key attribute (usually the total).
- **Sample data that does not add up.** For example, the title says "Orders (12)" over 8 rows,
  totals do not match their lines, dates are impossible, or statuses contradict values.
- **`$` or "USD" hard-coded for a local business.** Format currency, dates, and numbers with the
  user's locale and ISO currency codes.

## Visual

- **Shadows, gradients, glows, or colored borders to make something "pop".** Elevation follows
  the container type (0–3). Hierarchy comes from position, title style, and object display
  components.
- **Brand blue or semantic colors on titles, icons, or backgrounds for decoration.**
- **Element colors (`sap*ElementColor`) for small status text.** Status text uses
  `sap*TextColor` (contrast).
- **Bold labels, or labels as dark as values.** Labels use the default style and
  `sapContent_LabelColor`.
- **Emoji or decorative icons in titles, tabs, or menu items.** Icons in tabs are a listed list
  report mistake.
- **Inter, Roboto, or a system font declared as if it were the Fiori font.** Use the 72 stack
  `"72", "72full", Arial, Helvetica, sans-serif`, and verify the font actually loads. Record any explicitly approved font deviation.
- **Mixed densities.** For example, 44px buttons in a 32px compact table toolbar.
- **Fixed pixel heights that clip text at 200% zoom.**

## Feedback

- **Errors in a toast.** Field errors go on the field (value state) and in the message popover.
  Blocking errors use a message box. Toasts only confirm success.
- **A spinner for every short wait.** Show a busy indicator after about 1 second; use a
  skeleton when the layout is known.
- **Empty tables that say "No data".** Say why the table is empty and what to do next, and tell
  "no results for these filters" apart from "nothing created yet".
- **Several message strips stacked.** One strip per area, near the content it is about.
- **Numbers parsed by stripping separators.** `1.2` silently becomes 12 and `12..50` becomes
  1250. Parse in the UI locale with its own separators and grouping, reject malformed entries on
  the field, and accept valid ones such as `1.200` in Indonesian; a hard-coded "groups of three"
  rule is the opposite mistake ([Input and Saving](input-and-saving.md) §1).
- **Lost work.** Cancel or Escape silently clears typed text; fields stay editable while a save
  runs; a failed save still says "Saved". See [Input and Saving](input-and-saving.md) §2.

## Accessibility

- **`outline: none` on focus.** Keep the Fiori focus ring.
- **Icon-only buttons without an accessible name or tooltip.**
- **Placeholder text as the only label.**
- **Sticky header or footer covering the focused field** (WCAG 2.4.11).
- **`user-scalable=no` in the viewport meta.**
- **Status changes announced visually only** (no live region).
