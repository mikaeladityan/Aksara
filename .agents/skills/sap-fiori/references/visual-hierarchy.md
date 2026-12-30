# SAP Fiori Visual Hierarchy (v1.154)

How Fiori decides what the user sees first, second, and last on a screen, and how to plan and
check it. SAP has no single "visual hierarchy" page. The rules below come from typography,
title hierarchy, color, button, object display, table formatting, floorplan, and shadow pages;
each section links its sources.

**The core idea:** in Fiori, hierarchy comes from **where** something sits on the page and from
the **built-in emphasis of the standard component** you pick for it. It does not come from
styling you add (extra bold, color, shadow, size). Each way of emphasizing something has a budget.
Spend it on the few things that matter for the role's task, and keep everything else calm.

## Contents

1. Four hierarchy levels
2. The emphasis channels
3. Budget table
4. Format table content (the cheat sheet)
5. Titles on the object page
6. Plan the hierarchy before building
7. Check the hierarchy
8. Mistakes that break Fiori hierarchy

## 1. Four hierarchy levels

Plan every screen in four levels. Fiori floorplans already reserve a place for each level, so
the plan is mostly about choosing *what* goes in each place.

| Level | Purpose | Typical content | Where Fiori puts it |
|---|---|---|---|
| **L1 Orientation** | Where am I, what is this, what state is it in | Page or object title, the one key status or number | Header title bar, top left; object status or key value facet in the header |
| **L2 Main work** | What the user came to do | The main table, form, or chart; the one primary action | Content area (first section); emphasized button in the toolbar that owns the action |
| **L3 Support** | What helps the main work | Filters, secondary facets, section titles, secondary actions, status columns | Header content, anchor bar, content toolbars, table columns |
| **L4 Quiet** | Context to read only when needed | Labels, units, timestamps, IDs under names, metadata, helper text | Label color, small text (timestamps and units only), secondary text lines |

A screen has **one L1 title and at most one L1 fact**. If you want to make three things L1,
the role and task are not clear yet. Go back to the brief.

## 2. The emphasis channels

### 2.1 Position

- Users read the header first, then the top of the content, then the footer. The header title
  bar (title left, actions right) is always visible, even when the header content collapses.
  Source: [Dynamic Page Layout](docs/page-types/page-layouts/dynamic-page-layout.md)
- Key information or KPI tags sit in the header title bar, left-aligned in the middle area. KPI
  tags are currently used only by the analytical list page and the worklist. On other pages, put
  key numbers in object page header facets or overview page cards, not in a row of tiles above
  a table. Source: [Dynamic Page Layout](docs/page-types/page-layouts/dynamic-page-layout.md)
- On an overview page, users assume bigger cards and cards at the top are more important, and
  related cards sit next to each other. Order cards on purpose and show only cards the role
  needs. Source: [Overview Page – Top Tips](docs/page-types/floorplans/overview-page.md)
- Within an object page, the most important section comes first in the anchor bar.

### 2.2 Title styles and semantic levels

- Visual style and semantic level are separate. Pick the heading tag (`h1`–`h6`, ARIA level) by
  the content's place in the structure, and the title *style* by its role. One `h1` per page; no
  skipped levels; ARIA levels match the tags.
- Use Header 1 and Header 2 styles sparingly. Keep Header 6 inside small nested groups, and do
  not promote it above its parent.
- When content is added, re-check the order so visible title sizes still reflect importance.
- Horizon title sizes (theme tokens `sapFontHeader1Size`…`sapFontHeader6Size`): H1 3rem, H2 2rem,
  H3 1.5rem, H4 1.25rem, H5 1rem, H6 0.875rem. Titles use 72 Bold, and 72 Black for key titles.
- **The page title in the dynamic page header is the `h1`, but it is not styled as Header 1.**
  It uses `sapObjectHeader_Title_FontSize` (1.5rem), and `sapObjectHeader_Title_SnappedFontSize`
  (1.25rem) when the header is collapsed. Header 1 and Header 2 sizes are for rare display
  titles, not for app pages.

Sources: [Title Hierarchy Guidance](docs/foundations/best-practices/ui-elements/title-hierarchy-guidance.md),
[Typography – Horizon](docs/foundations/visual/typography/typography-horizon.md), SAP Theming Base
Content 11.36.5 (`sap_horizon/css_variables.css`)

### 2.3 Type weight and size

- **Medium text (14px)** is the default for controls, tables, and forms. **Large text (16px)**
  is for stand-out text such as the title of a standard list item. **Small text (12px)** is only
  for timestamps and units, never main UI text.
- KPI and display numbers may use custom sizes and weights. Light weights only at large sizes,
  never for small text or labels.
- **Form labels use the default style:** no manual bold. Values carry the weight; labels are
  quieter (label color).
- 72 Semibold Duplex gives action text more weight without changing its width.

Sources: [Typography – Horizon](docs/foundations/visual/typography/typography-horizon.md),
[Form](docs/ui-elements/form.md)

### 2.4 Color

- Horizon backgrounds are subtle, calm, reduced, and minimal. Foreground colors are vibrant to
  carry importance and prominence. Color is a signal, not decoration.
- **Brand blue** marks what is interactive and the one primary action.
- **Semantic colors** (negative, critical, positive, information, neutral) show a value
  state, or mark a semantic action such as the Accept/Reject buttons for *Approve* and
  *Reject*, and they mean the same everywhere. Users expect terms like "Urgent" or "Out of Stock"
  to carry a semantic color. Never use a semantic color for decoration, and never as the only
  signal: add text and/or an icon.
- **Text vs. element colors:** status *text* uses the `sap*TextColor` tokens. The
  `sap*ElementColor` values are for icons, borders, and charts. Using `#E76500`
  (`sapCriticalElementColor`) for 14px text gives 3.36:1 on white and fails WCAG 1.4.3. The text
  token `sapCriticalTextColor` `#B44F00` gives 5.17:1.
- **Text levels:** main text and titles `sapTextColor` / `sapTitleColor`; labels, subtitles,
  and placeholders `sapContent_LabelColor`.
- Accent colors are decorative and never style controls. Indication colors only in tables and
  object status, with text, when an industry convention defines their meaning.

Sources: [Morning Horizon](docs/foundations/visual/colors/morning-horizon.md),
[Colors](docs/foundations/visual/colors-overview.md),
[Semantic and Industry-Specific Colors](docs/foundations/best-practices/ui-elements/how-to-use-semantic-colors.md),
[Overview Page – Top Tips](docs/page-types/floorplans/overview-page.md)

### 2.5 Action type

| Type | Look | Use |
|---|---|---|
| Emphasized | Brand-blue fill, white text | The one primary action (max one per page; a dialog has its own) |
| Standard (UI5 Default; Ghost where action placement asks for it) | White, subtle border | Secondary actions |
| Transparent | No fill, no border | Tertiary actions, the negative path (Cancel), most content-toolbar actions |
| Accept / Reject | Semantic | Approve/Reject pairs; never together with an emphasized button |

Sources: [Button](docs/ui-elements/button.md), [Action Placement](docs/foundations/best-practices/global-patterns/action-placement.md)

### 2.6 Object display components

These are Fiori's built-in emphasis tools for data. Prefer them over custom bold or color.

- **Object identifier:** the readable name as the bold title, the ID as descriptive text below
  it (only when needed to tell items apart). Prefer the display text over the ID.
- **Object number:** emphasized by default. Keep emphasis for the **key attribute** (usually the
  value of a value-unit pair, such as a total); other numbers in the content area are
  non-emphasized. Emphasize it when it is a line item status. **Large** object numbers belong in
  header key value facets (large numbers cannot also be emphasized). **Inverted** object numbers
  are for crucial numbers only, **at most two per page**.
- **Object status:** semantic text color plus an optional icon, for business status.
- **Object marker:** technical state (draft, locked, unsaved changes, favorite, flagged).

Source: [Object Display Components](docs/ui-elements/object-display-elements.md)

### 2.7 Elevation

Shadow levels are tied to container types: level 0 page content, 1 menus and floating footer,
2 popovers and toasts, 3 dialogs (tokens `sapContent_Shadow0`…`3`). Elevation shows layering,
not importance. Do not lift a content card above its siblings with a stronger shadow to make it
stand out. Source: [Shadow Concept](docs/foundations/visual/shadow-concept.md)

### 2.8 Icons

Base 16px; up to 48px only for avatars, tiles, or highlight areas. Non-interactive icons carry
less visual weight than interactive ones. Icons add a second channel to color or save space in
toolbars; they never decorate. Source: [Iconography – Horizon](docs/foundations/visual/iconography/iconography-horizon.md)

### 2.9 Grouping

Group with the page's own structure: content blocks (one title, one optional toolbar, one
layout), object page sections and subsections, form groups with titles. Do not add boxes,
dividers, or colored bands to group things. Keep one content density for the page.
Sources: [Dynamic Page Layout](docs/page-types/page-layouts/dynamic-page-layout.md),
[Form](docs/ui-elements/form.md), [Content Density](docs/foundations/visual/cozy-compact.md)

## 3. Budget table

| Emphasis | Budget per page | Source |
|---|---|---|
| `h1` | Exactly 1 | Title Hierarchy Guidance |
| Header 1 / Header 2 styles | Sparingly; usually the page or object title only | Title Hierarchy Guidance |
| 72 Black | Key titles only | Typography – Horizon |
| Emphasized button | 1 per page (a dialog has its own); none next to Accept/Reject | Button, Action Placement |
| Inverted object number | ≤ 2 | Object Display Components |
| Large object number | Header key value facets only | Object Display Components |
| Emphasized object number | 1 key attribute per row or object | Object Display Components |
| Semantic color | Value states and semantic actions (Accept/Reject buttons), always with text or icon; never decoration | Colors, Semantic Colors |
| Accent colors | Decoration only, never controls | Visual foundations |
| Shadow | By container type (0–3), never for emphasis | Shadow Concept |
| Icon above 16px | Avatars, tiles, highlight areas; max 48px | Iconography – Horizon |
| Small text (12px) | Timestamps and units only | Typography – Horizon |
| Message strip | One per area, never stacked | Object Page, Message Strip |

## 4. Format table content (the cheat sheet)

For a responsive table, turn a plain one-value-per-cell table into Fiori style in this order:

1. **Align:** left-align text, IDs, phone numbers, URLs, emails, and status. **Right-align
   numbers (except IDs and phone numbers), dates, and times.**
2. Show the key identifier with an **object identifier** (name bold, ID below or in brackets).
3. Emphasize the key attribute with an **object number** (usually the amount with its unit).
4. Show status with an **object status**: descriptive text in the semantic text color. An icon
   is optional; add one only when its meaning is clear in context (there is no generic neutral
   icon; [Object Display Components](docs/ui-elements/object-display-elements.md)).
5. Save columns by putting the ID in brackets after the name.
6. Combine related columns to gain width.

Source: [Responsive Table – Content Formatting Cheat Sheet](docs/ui-elements/responsive-table/responsive-table-content-formatting-cheat-sheet.md)

## 5. Titles on the object page

With anchor bar navigation, show one title with section styling per section, plus extra titles
only to label distinct content:

| Section content | Titles in the content area |
|---|---|
| One subsection | Subsection title only, promoted to the section; its actions align with it |
| Two or more subsections | Section title plus each subsection title |
| One subsection with one table | Table title only (same as the subsection), with the item count: "Bill of Materials (2)" |

Title styles: a section holding only one table or chart, with nothing else, uses **H3 style** for
the control title; with other content, **H4 style**. A table in one of several subsections uses
**H5 style**, and so does a form title in a subsection. ARIA levels follow the structure, not the
style. (The source's case table shows H4 for a single-table section while its "Title Styles"
paragraph says H3; this file follows the paragraph.)
Source: [Object Page – Content Area Titles](docs/page-types/floorplans/object-page.md)

## 6. Plan the hierarchy before building

Write this plan as part of the page plan (Workflow, step 3), before any code or mockup:

```text
L1  <title text> · <the one key fact or status, if any>
L2  <main content block> · <primary action and its button type>
L3  <supporting blocks, filters, secondary actions>
L4  <what stays quiet: labels, units, timestamps, IDs, metadata>
```

Then map each item to its channel: position (zone), title style and heading level, object
display component, color token, action type. Anything without a place in the plan gets L4
treatment or is removed. In the mockup, mark each planned element with `data-level="1"`…`"4"`;
the inspector draws the levels on the screenshot.

## 7. Check the hierarchy

- **Squint test:** look at the L-width screenshot blurred (or from a distance). The first two
  things you notice must be the L1 and L2 items. If a status pill, an icon, a border, or a
  decoration wins, reduce it.
- **Budget check:** count against the table in section 3. `scripts/inspect.mjs` reports
  emphasized buttons, `h1` count and skipped levels, bold labels, number of font sizes, column
  alignment, and contrast.
- **Swap test:** if you swapped two blocks and nothing about the task changed, the order is
  arbitrary. Order by the task.
- **Phone check:** at S width, L1 and the primary action are still on the first screen.

## 8. Mistakes that break Fiori hierarchy

- A row of colorful KPI tiles above a list report table (key numbers belong in the header or on
  an overview page).
- Everything bold, or labels as bold as values.
- Status pills with strong filled backgrounds in every row, louder than the identifier.
- Several emphasized buttons, or an emphasized button next to Accept/Reject.
- The ID as the bold row title while a readable name exists.
- Numbers, dates, or times left-aligned in tables.
- Stronger shadows or colored borders to make one card "pop".
- Section titles in brand color or with icons; colored bands as section separators.
- Two titles saying the same thing (section and its only subsection both visible).
- Element colors (`sap*ElementColor`) used for small status text.
