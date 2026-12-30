# Stack Mapping: Fiori on React + Tailwind CSS 4 + shadcn/ui

How to build a Fiori page in a project that uses shadcn/ui on Tailwind CSS 4 (React; the kit's TSX is tested with
Radix primitives only, see §1). Fiori decides the page type, structure, actions, messages, states, text, and
accessibility. shadcn supplies the implementation. Map its theme to Horizon.

Other stacks: UI5 Web Components → `components.md` (Technology pages); plain HTML or a stack without a component
library → the Fiori kit in `css-kit.md`; any other library → §12.

## Contents

1. Recognize the stack
2. Apply Horizon within scope
3. Set up
4. Component map
5. Buttons and action placement
6. Page structure
7. Forms, validation, and messages
8. Tables
9. States and feedback
10. shadcn defaults to reject
11. Verify
12. Other libraries

## 1. Recognize the stack

- **shadcn/ui:** `components.json` at the project root; components in `src/components/ui/*.tsx` that the project
  owns and may have changed. Current components carry `data-slot` and, for Button, `data-variant` and
  `data-size`. Read the project's `button.tsx` before you pick variants: projects add or rename variants.
- **Primitives.** The kit's TSX files are written and tested for Radix (`radix-ui` or `@radix-ui/react-*`,
  `asChild`), shadcn's current components (`data-slot` on every part), Tailwind CSS 4.1+, and React 19.
  - **Base UI** (`@base-ui-components/react`, `@base-ui/react`, the `render` prop): untested; port by hand. Change
    `asChild` to `render` on the Tooltip and Popover triggers. In `fiori-messages.tsx`, replace `onCloseAutoFocus`
    with the Popup's `finalFocus` (return the message's field, else the trigger) and pass `collisionPadding` to the
    Positioner (shadcn's Base wrapper forwards only side, align, and offsets). Then press a message and check that
    focus lands on its field.
  - **React Aria** (`react-aria-components`) and others: follow the rules in this file and use the TSX files as a
    reference, not as drop-ins.
  - **Components without `data-slot`** (generated before shadcn's Tailwind 4 release, still common after a
    Tailwind 3 → 4 upgrade): the kit's CSS does not reach them (touch sizes, focus rings, invalid borders, the table
    pop-in), silently. Re-add them with `npx shadcn add <name> --overwrite` after checking local changes, or add the
    `data-slot` attributes. A Button without the `icon-sm` size: `size="icon"` with `className="size-8"`.
- **Package manager.** The commands in this file are written for npm (`npm run`, `npx`). Use what the project
  uses, which its lockfile tells: with `bun.lock` or `bun.lockb`, `bun run <script>` and `bunx <tool>`
  (`bunx shadcn add <name>`); with `pnpm-lock.yaml`, `pnpm <script>` and `pnpm dlx <tool>`. Never add a second
  lockfile. The skill's own scripts run under Node or Bun (`scripts.md`).
- **Tailwind 4:** the main CSS starts with `@import "tailwindcss"` and holds `@theme`. Tailwind 3 (a
  `tailwind.config.js` and HSL channel variables such as `--primary: 222 47% 11%`): `fiori-shadcn.css` and
  `horizon-theme.css` use Tailwind 4 syntax and do not apply, and the TSX files need Tailwind 4.1 (`pointer-coarse:`)
  and the colors `fiori-shadcn.css` defines; use them as a reference. Follow the rules in this file and set colors
  through the project's config.
- **Project rules for UI:** the project's design doc, UI skill, lint or architecture tests (for example a palette
  test that bans raw hex values), and its existing shared components (a DataTable, a ConfirmDialog, a status
  pill). Use them to identify constraints and reusable implementations. Apply [design authority](../SKILL.md#design-authority) when a constraint conflicts with SAP.

## 2. Apply Horizon within scope

| Situation | Look | Files to copy |
|---|---|---|
| New screen or an in-scope theme change | Horizon | Reuse compatible project components. Add `fiori-shadcn.css`, the needed kit components and the Horizon token and theme mappings from §3 where absent |
| User explicitly limits the change to interactions or approves a theme exception | Keep the specified theme within that scope. Record any differences from Horizon | Use existing components and behavior mappings. Add missing state and focus styles |

- For a Horizon mockup of a branded app, scope the theme to that preview. A change to the shared
  application theme needs a request covering the whole app.
- Treat generated theme defaults as implementation details. Use the §3 mapping for a Horizon surface.
- **Check the project's theme tokens against WCAG AA**, in light and dark, before you rely on them. The inspector
  finds these failures on the rendered page:
  - `--input` (field border) against `--background` and `--card`: at least 3:1 (1.4.11). shadcn's generated
    `--input` (`oklch(0.922 0 0)`) gives 1.26:1 and fails. `oklch(0.556 0 0)` passes in light and dark.
  - `--ring` (the focus ring) against `--background` and `--card`: at least 3:1 (1.4.11). shadcn's generated light
    `--ring` (`oklch(0.708 0 0)`) gives 2.58:1 and fails; `oklch(0.556 0 0)` passes in light (4.74:1) and dark.
    `fiori-shadcn.css` removes shadcn's half opacity (`ring-ring/50`, also on an InputGroup's wrapper), so the
    ring is exactly `--ring`.
  - `--muted-foreground` on `--muted` and on `--background`, and `--primary-foreground` on `--primary`: 4.5:1.
  - Invalid fields: shadcn's dark mode draws the error border at 50% opacity (below 3:1); `fiori-shadcn.css`
    makes it solid.
  - A failing token that a project rule sets (a design doc, a palette test): follow `SKILL.md` (a WCAG AA failure
    is a violation even when a project rule causes it). Report it with a passing value and ask before you change
    a shared token. A generated default that fails: fix it and mention the fix in the report.
- **Status colors.** `fiori-shadcn.css` adds the Tailwind colors `text-positive`, `text-critical`,
  `text-negative`, and `text-information` (and `-element` variants for icons and borders). With the Horizon look
  they come from the Horizon tokens. A project with its own theme defines them in its token file, where its other
  colors live (so a palette lint that bans raw colors elsewhere stays green): its own status tokens if it has
  them (`--fiori-positive: var(--success-foreground);`), else Horizon's values below. Unlayered or in
  `@layer base`, both work: the kit defines no defaults for them. Check each text color reaches 4.5:1 on the
  backgrounds it sits on.

  ```css
  :root {
    --fiori-positive: #256f3a; --fiori-critical: #b44f00; --fiori-negative: #aa0808; --fiori-information: #0064d9;
    --fiori-positive-element: #30914c; --fiori-critical-element: #e76500; --fiori-negative-element: #f53232;
    --fiori-information-element: #0070f2;
  }
  .dark {   /* only when the project has a dark mode */
    --fiori-positive: #97dd40; --fiori-critical: #ffdf72; --fiori-negative: #fa6161; --fiori-information: #4db1ff;
    --fiori-positive-element: #97dd40; --fiori-critical-element: #ffdf72; --fiori-negative-element: #fa6161;
    --fiori-information-element: #4db1ff;
  }
  ```

## 3. Set up

Copy from `<skill>/assets/` into the project, for example `src/components/fiori/`:

| File | What it gives you |
|---|---|
| `shadcn/fiori-shadcn.css` | Status colors as Tailwind colors; the touch standard (44px targets and 16px input text on coarse pointers, also for small checkboxes through an invisible hit area, in LTR and RTL); focus rings without shadcn's transparency and solid invalid-field borders; the responsive table pop-in; sticky offsets; dialog sizing (opt-in). No raw color values |
| `shadcn/fiori-page.tsx` | `FioriPage`, `FioriPageHeader`, `FioriPageContent`, `FioriBlock`, `FioriPageFooter`: a page after Fiori's dynamic page with one `h1`, header content that collapses with a labelled toggle (no snap on scroll, no pin: §6), the list report's filter dialog on phones (`filters`, §6), block toolbar with title and count, sticky footer above the home indicator, and scroll-padding from the measured app bar, header, and footer so the browser scrolls focus clear of them (WCAG 2.4.11) |
| `shadcn/fiori-object.tsx` | `ObjectStatus`, `ObjectNumber`, `ObjectIdentifier` |
| `shadcn/fiori-messages.tsx` | `FioriMessageButton`: the footer message button (most critical type and its count) and message popover, height-bounded and scrollable, each message's type read out and linked to its field |
| `shadcn/fiori-number.ts` | `parseLocaleNumber` (the tested parser of `input-and-saving.md` §1, typed), Intl formatters, `formatDate` (date-only values keep their day), `toISODate` |
| `shadcn/fiori-hooks.ts` | `announce()` (a polite live region, like Invisible Message), `useAnnouncer()`, `useUnsavedChanges()` |
| `fiori-horizon.css`, `fiori-horizon-hc.css`, `shadcn/horizon-theme.css` | Horizon look only: official tokens; shadcn variables mapped to them; Horizon button types, fields, focus ring, selection, and overlays through `data-slot` |

- The TSX files import `@/components/ui/button`, `@/components/ui/dialog`, `@/components/ui/popover`,
  `@/components/ui/tooltip`, and `@/lib/utils` (`cn`). Change these to the aliases in the project's `components.json`; add a missing shadcn
  component with `npx shadcn add <name>`. Never read the CSS files into your context; this table says what they
  hold.
- **Palette lint:** the kit's TSX files and `fiori-shadcn.css` hold no raw color values, and they show tooltips
  with the Tooltip component, never `title`. `fiori-horizon*.css` are token files with the official values: a
  project that lints raw colors treats them like its own token file (exempt), never edits them.
- **Main CSS** (`src/index.css` or the project's equivalent):

  ```css
  @import "tailwindcss";
  @import "tw-animate-css";                          /* keep the project's own imports */
  @import "./components/fiori/fiori-horizon.css";     /* Horizon look only */
  @import "./components/fiori/fiori-horizon-hc.css";  /* Horizon look only */
  @import "./components/fiori/horizon-theme.css";     /* Horizon look only */
  @import "./components/fiori/fiori-shadcn.css";
  ```

  For the Horizon look, delete shadcn's `@custom-variant dark` line and its font import: `horizon-theme.css` makes
  `dark:` follow the Horizon theme and sets the font. Keep the `@theme inline { --color-…: var(--…) }` block
  (`--color-chart-1…5` included: `horizon-theme.css` maps `--chart-1…5` to Horizon's chart colors). shadcn's
  `:root { --background: … }` and `.dark { … }` blocks may stay or go (`html:root` in `horizon-theme.css` wins for
  every variable it maps); keep any variable the project added there.
- **Theme (Horizon look):** `<html data-theme="morning|evening|auto|hcb|hcw">` (`auto` follows the OS dark mode
  and Increase Contrast). With next-themes, let the CSS do the system part: `<ThemeProvider attribute="data-theme"
  themes={["auto", "morning", "evening", "hcw", "hcb"]} defaultTheme="auto" enableSystem={false}>`; `resolvedTheme`
  is then `"auto"`. next-themes' own system mode resolves to light or dark only, so it would never switch to high
  contrast. The brand look keeps the project's own dark mode (usually the `.dark` class).
- **RTL:** `dir="rtl"` on `<html>`, and wrap the app in Radix's `DirectionProvider dir="rtl"` (from `radix-ui`:
  `Direction.DirectionProvider`): Radix components read the direction from it, not from the DOM.
- **Tailwind must see the kit's class names.** Tailwind 4 scans the project's files but skips gitignored paths and
  `node_modules`. If the kit files sit in such a place, register them: `@source "./components/fiori";`. Without
  it, classes such as `sticky` and `bottom-0` that only the kit uses are never generated, and the footer stops
  sticking without any error.
- **Fonts (Horizon look):** `fiori-horizon.css` loads the 72 font from jsDelivr. Offline or under a Content
  Security Policy without `cdn.jsdelivr.net` in `font-src`, the text falls back to Arial (the inspector WARNs
  `font-loaded`); self-host the font files then.

## 4. Component map

Pick the Fiori component with `components.md`, then build it with the shadcn component below. "Add" is what the
shadcn component lacks for Fiori.

When implementing a mockup, check imports in a similar project form first. For example, compose a login from the
existing `Input`, `Checkbox` and `Button`, using the project's field wrappers where they provide labels or validation.
Use the components' variants for control states and Tailwind utilities in the owning component's `className` for
layout and spacing. If a rule needs custom CSS, scope it to that component using the project's convention.
Keep global stylesheets for shared rules such as theme tokens. For a single screen, apply any missing focus or
touch treatment locally; importing a kit stylesheet can change controls elsewhere. Leave standalone mockup selectors in the preview.

| Fiori | shadcn/ui | Add |
|---|---|---|
| Dynamic page, header, footer toolbar | none | `fiori-page.tsx` (§6; header snaps on click only) |
| Content block with toolbar | none (Card is not a content block) | `FioriBlock`: h2 title, count, actions right-aligned |
| Filter bar | FieldGroup with `role="search"` as the header content | Search first, then the filter fields with labels above (`components.md`); on phones the filter dialog: `filters` on `FioriPageHeader` (§6) |
| Button types | Button variants | §5 |
| Menu button | DropdownMenu + Button with a chevron icon | Items are actions; never navigation lists |
| Segmented button | ToggleGroup `type="single"` | 2–5 options that switch a view |
| Input field | Input + Field, FieldLabel, FieldError (or Label) | Label above; value state (§7); `autocomplete`, `inputMode`, `enterKeyHint` |
| Numeric input (amount, quantity) | Input `inputMode="decimal"` or `"numeric"` | `parseLocaleNumber`; right-aligned; never `type="number"` (§7) |
| Text area | Textarea | |
| Select (2–12 options) | Select | |
| Combo box (13–200 options) | Combobox (Popover + Command) | Typing filters the list; the trigger has a visible label |
| Multi combo box, multi-input | Popover + Command with checkboxes; selected items as removable tokens | |
| Select dialog, table select dialog (200–1,000 options, or 3+ attributes per option at any count) | Input with suggestions plus a Dialog with a searchable list (Command) or a Table | Opens from the input; the count and attributes decide (`components.md`, decision matrix) |
| Value help dialog (more than 1,000 options, or conditions and ranges) | Dialog with search fields, a Table, and a conditions part | |
| Date picker | Input that accepts typed dates in the locale + Popover with Calendar | Typing is the main path; the calendar is a help |
| Checkbox, radio button group | Checkbox, RadioGroup | Radio group for up to 8 options, all visible |
| Switch | Switch | Only for settings that take effect at once, never in a form saved with Save |
| Responsive table | Table (+ TanStack Table for sorting and selection) | §8 |
| Grid table | TanStack Table with virtualization | Desktop and tablet, many rows and columns; phones get a responsive table or a list instead |
| Object identifier, number, status | none (a Badge is not an object status) | `fiori-object.tsx` |
| Message strip | Alert | Near the content it is about; `role="status"` for info and success (shadcn's Alert has `role="alert"`, which interrupts) |
| Message toast | sonner `toast.success` | Success only (§9) |
| Message box | AlertDialog | Verb buttons; §5 for order and types |
| Message popover | none | `FioriMessageButton` (§7); not in a small dialog or a partial-edit area |
| Dialog | Dialog | `<DialogContent data-fiori-dialog>` with the fields in one `data-fiori-dialog-body` element (a `<form className="contents">` around body and footer): full screen on S; on M and L at most the screen height minus 4rem at the top and bottom, the body scrolls and the title and actions stay in view. Footer: finalizing action, then Cancel last; Cancel closes it (`showCloseButton={false}`) |
| Popover | Popover | |
| Busy indicator, placeholder loading | Spinner, Skeleton | §9 |
| Illustrated message (empty state) | Empty | Title says why, description says what next, an action when there is one |
| Icon tab bar | Tabs | |
| Breadcrumbs | Breadcrumb | Above the title, inside the header |
| Tooltip | Tooltip | Icon-only and icon + number buttons; a fixed-width button or link that truncates. Never on labels, column headers, or static text (`components.md` → Tooltips; §5) |
| Side navigation | Sidebar | |
| Card (overview page) | Card | Overview page or another card host (a home page); never a wrapper for every section |
| Side panel | Sheet | Rare in Fiori: use an object page, a dialog, or a flexible column layout for details |
| Growing ("More", scroll to load) | none (Pagination is paging) | Fiori loads more items; paging is a project choice (§8) |

## 5. Buttons and action placement

| shadcn variant | Fiori type | Use |
|---|---|---|
| `default` | Emphasized | The one primary action: at most one per page (a dialog has its own) |
| `outline` | Ghost in header and footer toolbars; Standard elsewhere | Secondary actions in the header and footer. In a content toolbar, the one highlighted action when the page already has its primary (Create on a list report with a footer Save). Horizon draws Ghost and Standard alike on its white bars |
| `ghost` | Transparent | Secondary actions in content toolbars (table, form); Cancel |
| `link` | Link | Navigation only, never an action; render the anchor: `<Button variant="link" asChild><a href="…">…</a></Button>` or the router's Link |
| `destructive` | Reject | Only the negative half of a decision pair in a header or footer toolbar. Never for Delete (SAP allows it only when Delete is the page's single primary action in a header or footer) |
| `secondary` | none | Avoid; `horizon-theme.css` draws it as Standard |

- **Placement** (`patterns-and-states.md` §1): header → global actions on the object (Edit, Delete, Share last),
  `outline`; footer (edit and create) → Save or Create (`default`), then Cancel (`ghost`) last, right-aligned;
  table toolbar → Create, then actions on selected items (`ghost`, disabled until something is selected).
- **Decision pairs** (Approve and Reject) get equal weight. In a header or footer toolbar: `data-button="accept"`
  and `data-button="reject"` on `outline` buttons (Horizon's semantic colors with `horizon-theme.css`; a brand
  theme shows two equal outline buttons). In a table toolbar: two `ghost` (Transparent) buttons. Never a `default`
  Approve beside a quiet Reject, and never an Emphasized button on a page with a semantic pair.
- **Delete** is a standard action (`ghost` in a table toolbar, `outline` in a header) that opens an AlertDialog,
  SAP's Delete message box: the title "Hapus" (Delete), a warning icon (`AlertDialogMedia` with lucide
  `TriangleAlert` in `text-critical-element`), the question in the body ("Hapus 2 permintaan yang dipilih?"), and
  the buttons Hapus and Batal. The action button repeats the verb, never "OK", "Ya", or "Continue". In the JSX, put
  AlertDialogAction before AlertDialogCancel so the action comes first and Cancel last, give Cancel
  `variant="ghost"`, and give the footer `className="flex-col sm:flex-row"` (shadcn's `flex-col-reverse` shows Cancel
  first on S while Tab reaches the action first).
- **Icon-only buttons** (Export, Settings) get an `aria-label` and a shadcn Tooltip around the button, never
  `title` (it shows neither on keyboard focus nor on touch). No tooltip on a disabled button.
- **Toolbar overflow** is yours to build: `FioriBlock` and `FioriPageHeader` wrap their actions; they do not move
  them into an overflow menu as Fiori's toolbars do. On S keep Create and at most one more action visible and put
  the rest, the lowest priority first from the end, in a DropdownMenu behind an icon-only "More" button:

  ```tsx
  <Button variant="ghost" className="max-[599px]:hidden" disabled={!selected} onClick={copy}>Salin</Button>
  <DropdownMenu>
    <Tooltip>
      <TooltipTrigger asChild>
        <DropdownMenuTrigger asChild>
          <Button variant="ghost" size="icon" className="min-[600px]:hidden" aria-label="Lainnya"><Ellipsis aria-hidden="true" /></Button>
        </DropdownMenuTrigger>
      </TooltipTrigger>
      <TooltipContent>Lainnya</TooltipContent>
    </Tooltip>
    <DropdownMenuContent align="end">
      <DropdownMenuItem disabled={!selected} onSelect={copy}>Salin</DropdownMenuItem>
    </DropdownMenuContent>
  </DropdownMenu>
  ```
- **Busy lock while saving:** keep the pressed button focusable. Set `aria-disabled="true"` and ignore presses
  instead of `disabled` (which drops focus to `<body>`, WCAG 2.4.3), make the submitted fields `readOnly`, set
  `aria-busy="true"` on the form, and unlock when the outcome is known.
- The inspector reads a shadcn Button's variant as its Fiori type (`default` is Emphasized, also on a
  `Button asChild` link), so two `default` Buttons on a page fail `emphasized-count`. Declare any other button
  with `data-button="emphasized|standard|ghost|transparent|accept|reject"` (`scripts.md` §1).

## 6. Page structure

```tsx
<FioriPage>
  <FioriPageHeader
    title="Permintaan Pembelian"                       /* h1: plural object type, or the object's name */
    actions={<Button variant="outline">Bagikan</Button>}
    summary="Status: Diajukan"                          /* list report: active filters when collapsed */
    filters={{ label: "Filter", count: 1, closeLabel: "Tutup" }} /* list report: the filter dialog on phones */
    expandLabel="Bentangkan header" collapseLabel="Ciutkan header" regionLabel="Header halaman"
  >
    {/* header content: the filter bar (list report) or key facets (object page) */}
  </FioriPageHeader>
  <FioriPageContent>
    <FioriBlock title="Permintaan" count={rows.length} locale="id-ID" stickyToolbar flush actions={…}>
      {/* one layout: a table, a form, a chart */}
    </FioriBlock>
  </FioriPageContent>
  {editing ? <FioriPageFooter label="Aksi formulir" start={<FioriMessageButton … />}>…</FioriPageFooter> : null}
</FioriPage>
```

- Pass every text in the UI language; the components have English defaults only as a fallback.
- **List report:** the filter bar is the header content (labels above fields; `role="search"`); the header starts
  expanded while no query has run; once data has loaded it starts collapsed on M (`expanded` and a media query)
  and shows the active filters in `summary`. The table block has `stickyToolbar`. No footer except for the message
  button.
- **Filters on phones, for every list report:** SAP shows no filter bar on S, before or after a query; the filters
  are reached through a filter dialog. Pass `filters={{ label, count, closeLabel }}` to `FioriPageHeader`: `count`
  is the number of filters that have a value (the search text included) and `closeLabel` the closing button's text
  ("Tutup"); `clearLabel` with `onClear`, and `locale`, are optional. Below 600px the header then shows a button
  with the count ("Filter (2)") and the `summary` line in place of the bar and its toggle; the button opens the
  same fields in a full-screen Dialog and gets focus back when it closes. A header that only collapses is not this
  dialog.
  - It is for a bar with live update (the default): the fields apply as they change, so the dialog has only a
    Transparent closing button. A bar with a Go button (manual update) needs SAP's OK and Cancel over draft values
    instead: build that dialog from Dialog, without `filters`.
  - Keep the filter values in state above the header: the fields are mounted in the header or in the dialog, never
    both, and the dialog is outside any `<form>` around the header.
- **Header behavior:** `FioriPageHeader` collapses its content with the toggle only (Fiori's snap on click). It does
  not collapse on scroll (snap on scroll) and has no pin button, which Fiori turns on by default. While it fits the
  60% rule below, the expanded header stays sticky, which is how a pinned header behaves; Fiori offers no pin on S.
  So start list reports collapsed on M (above; on S the filters are in the dialog), and list "header snaps on click only, no snap on scroll or
  pin" under "Differences from Fiori".
- **Object page:** header with the title, key facets, and global actions; sections as `FioriBlock`s (or Tabs for an
  icon tab bar); edit and create keep the display layout and add `FioriPageFooter`.
- **App shell:** when the app has a sticky top bar in the same scroll container, set `--fiori-shell-h` (its height)
  on the page's parent: the header sticks below it, and `FioriPage` adds it to the sticky toolbar's offset and the
  `scroll-padding`. A page inside its own scrolling element below the bar works as is: `FioriPage` finds that scroll
  container, measures it, and sets its `scroll-padding` (restoring the container's own value on unmount).
- A header taller than 60% of the room left in its scroll container after the app bar and the footer (phones in
  landscape, 400% zoom) stops sticking, as Fiori stops pinning it; its collapse button stays inside it.

## 7. Forms, validation, and messages

```tsx
<Field data-invalid={!!error}>
  <FieldLabel htmlFor="qty">Jumlah <span aria-hidden="true">*</span></FieldLabel>
  <Input id="qty" required aria-required="true" inputMode="numeric" enterKeyHint="next"
    aria-invalid={!!error} aria-describedby={error ? "qty-error" : undefined} className="text-right" … />
  {error ? <FieldError id="qty-error">{error}</FieldError> : null}
</Field>
```

- **Value state:** `aria-invalid` plus a visible message linked with `aria-describedby`, never color alone. The
  message says how to fix the entry (`ux-writing.md`); an empty required field uses Fiori's standard wording in the
  UI language.
- **Validation timing** (`docs/ui-elements/form-field-validation.md`): always on Save or Create. On Save with errors, validate
  every field, set the value states, and open the message popover (`FioriMessageButton` with `open`). It does not
  open by itself while the user types. With react-hook-form: `mode: "onSubmit"`, `shouldFocusError: false` (the
  popover takes focus; each message moves focus to its field), and the errors mapped to `FioriMessage`s.
- **Not in a small dialog or a partial-edit area** (`rules.md` §4): there, value states on the fields and no
  message popover; focus the first field in error, and put a message that belongs to no field in a message box
  (AlertDialog).
- **Message button:** it shows the most critical type and how many messages have that type (SAP Message Popover);
  `buttonLabel(count, type, total)` names both, and `typeLabels` (in the UI language) gives each message its type
  for screen readers. A message whose field is hidden at that moment (collapsed header content, an inactive tab, a
  collapsed section): reveal it in `onNavigate` (expand the header, switch the tab), which runs before the popover
  closes, so focus can move there; otherwise focus stays on the message button. Not built: the type filter and the
  full-screen popover on phones; list them under "Differences from Fiori" when a page shows many mixed messages.
- **Never toast a validation error** (`toast.error`). Errors not tied to a field: a "Last Action: Save" message
  group in the popover, or an AlertDialog when the user must react now.
- **Numbers and amounts:** a text input with `inputMode`, parsed with `parseLocaleNumber` in the UI locale.
  `type="number"`, `Number(value)`, `parseFloat`, and `z.coerce.number()` read Indonesian `1.200` as 1.2 and lose
  data silently. With zod: `z.string().superRefine` that calls the parser, and send `exact` for money. `min` and
  `max` come from the data contract or a written rule, never invented.
- **Dates:** a date-only value (`"2026-11-02"`) is a calendar day: `formatDate` shows that day in every time zone.
  Store today's date with `toISODate()` (the local day), never `toISOString().slice(0, 10)` (the UTC day, which is
  yesterday or tomorrow near midnight).
- **Unsaved changes:** `useUnsavedChanges(dirty)` for reloads and closing the tab, plus the router's blocker for
  in-app navigation (TanStack Router `useBlocker`, React Router `useBlocker`) showing the same AlertDialog as
  Cancel. "Dirty" means different from the saved values. Save outcomes, conflicts, and locking:
  `input-and-saving.md` §2.
- **Touch fields:** `inputMode`, `enterKeyHint` ("next" on fields that are not last; "done" or "send" on the last,
  where Enter must not submit the form by accident), `autoComplete`. `fiori-shadcn.css` sets 16px input text and
  44px heights on touch.

## 8. Tables

- Use the project's Table (or its shared DataTable on TanStack Table); never a grid of `div`s.
- **Title and count:** `FioriBlock title count`; hide the count when it is 0, and when items load in growing mode.
- **Alignment:** amounts, quantities, dates, and times right-aligned (`text-right` on the TableHead and TableCell,
  `ObjectNumber` for the key amount); IDs and phone numbers stay left-aligned and unformatted.
- **Selection:** a first column with Checkbox; the header checkbox is "Select all" with an accessible name; row
  `data-state="selected"`; selection-dependent toolbar actions disabled without a selection.
- **Row navigation:** the whole row may react to a click, but the keyboard path is a link or button with an
  accessible name in a last `data-fiori-nav` cell (chevron icon).
- **Pop-in below 600px of table width** (responsive table): `<Table data-fiori-popin>`, `data-fiori-select` on the
  selection cells, `data-label="<column name>"` on every cell after the identifier, `data-fiori-nav` on the
  navigation cell. `fiori-shadcn.css` stacks each row into a block with labels above values. A grid table scrolls
  sideways inside its container instead.
- **Growing versus paging.** Use the screen's loading decision and the matching shared table mode.
  A component supporting pagination alone cannot establish that decision when the project requires a choice per screen.
  The Fiori responsive list report grows on scroll. Record project paging under "Differences from Fiori".
- **Sorting:** a button in the column header and `aria-sort` on the `th`. When the table can pop in, also offer
  sorting from the block toolbar (a Sort button that opens a menu or a dialog, SAP's View Settings): the pop-in
  hides the column headers and takes their controls out of the tab order.

## 9. States and feedback

- **Loading:** Skeleton rows when the layout is known; a Spinner only after about 1 s; `aria-busy="true"` on the
  block while it loads.
- **Empty:** the Empty component inside the table area: "no data yet" and "no results for these filters" are
  different texts, each with a next step (Create, Clear Filters). Its action is a standard (`outline`) button, or
  none when the toolbar's Create is visible: never a second filled Create.
- **Success:** `<Toaster position="bottom-center" />` (Fiori's default), `toast.success(text)` only, and the result
  also visible on the page. On phones a bottom toast can cover the focused control or the footer toolbar (WCAG
  2.4.11): give sonner a `mobileOffset` that clears the footer, or show toasts at the top on S. sonner announces
  toasts and pauses them while hovered, so no extra announcement. Surface a written restriction on toasts as a
  [design conflict](../SKILL.md#ask-the-user-about-a-design-conflict). After Create, show the new item: in a paged list go to the page that holds it,
  mark the row, and move focus to it; when the active filters hide it, say so in the toast
  (`docs/foundations/best-practices/global-patterns/object-handling/manage-simple-objects.md`).
- **Focus after a dialog** (`input-and-saving.md` §2: back to the control that opened it, never `<body>`): a
  Dialog or AlertDialog opened by a button uses `DialogTrigger` or `AlertDialogTrigger`, and Radix returns focus to
  it. A controlled dialog (`open=` without a Trigger) leaves focus on `<body>` when it closes, because Radix focuses
  the trigger it does not have: pass `onCloseAutoFocus={(e) => { e.preventDefault(); opener.current?.focus() }}`. A
  nested confirmation (the data-loss AlertDialog over a Dialog) saves `document.activeElement` when it opens and
  focuses it again, so "continue editing" returns the user to where they were. The target must still exist and be
  enabled: after Create, the new row; after Delete the Delete button is disabled (nothing selected), so the table's
  title (`tabIndex={-1}`) or the next row.
- **Status messages:** `announce()` result counts after filtering, deletions, and refreshes (an automatic one:
  once for the update, `dashboard.md` §4); call `useAnnouncer()`
  once in the app root so the first announcement is heard.
- **Errors:** fields → value states; page-level → message popover; must interrupt (network, conflict) →
  AlertDialog with explicit verbs. A message strip (Alert) only for persistent information about the content.

## 10. shadcn defaults to reject

Generated shadcn screens drift from Fiori in the same ways. Check every plan and page against this list, as well as
`ai-defaults.md`:

- Status as filled Badge pills in many colors → `ObjectStatus`: semantic text color with an icon.
- A red `destructive` Delete button → a standard action with a confirmation dialog.
- Cards around every section, KPI card rows on pages that are not an overview page → `FioriBlock`s on one page.
- `toast.error` for validation or failed saves → value states, the message popover, or an AlertDialog.
- A placeholder as the only label, or floating labels → a visible label above the field.
- `type="number"` or `z.coerce.number()` for amounts → `parseLocaleNumber`.
- Resolve growing or paging for this screen with the [list interaction checks](blueprints/list-report.md#11-list-interaction-checks). Carry its selection scope through a redesign.
- A "⋯" DropdownMenu with many actions on every row → toolbar actions on selected items; one row action at most,
  plus navigation.
- A Sheet for an object's details → an object page, or a dialog for about 8 fields or fewer.
- `secondary` gray buttons, several `default` buttons → one Emphasized action, the rest per §5.
- AlertDialog buttons labeled "Continue", "OK", or "Yes" → the verb of the action.
- English accessible names that shadcn and sonner ship, in a UI in another language → translate them: sonner's
  `<Toaster containerAriaLabel>` ("Notifications"), the sr-only "Close" in `dialog.tsx` and `sheet.tsx`, "More" in
  `breadcrumb.tsx`, `aria-label="Loading"` in `spinner.tsx`.
- `text-xs` for body text → 14px (`text-sm`); 12px only for timestamps and units.
- shadcn's generated `--input` and half-opacity ring left unchecked → §2.

## 11. Verify

- Run the project's own checks: typecheck, lint, tests, and the build (`npm run build`).
- Render the real app and inspect its URL: `npx vite build && npx vite preview` (or the dev server), then
  `node <skill>/scripts/inspect.mjs http://localhost:4173/<route>` (a route behind a login: `scripts.md` §7). Add `--theme class=dark` when the project uses
  class-based dark mode; Horizon themes are detected from `data-theme`. Reach states with `--setup` and `--label`
  (open the create page, press Save with empty fields to see the message popover). Which findings are yours to fix:
  `workflow/verifying.md` §2. All flags, exit codes, and how to read the report:
  `scripts.md` (you do not need `css-kit.md` in a shadcn project).
- The inspector reads oklch and other modern color formats, shadcn Button variants as Fiori button types,
  Radix checkboxes as checkboxes, a shadcn Tooltip as a tooltip, and an `InputGroup` as one field (the wrapper's
  border and focus ring are the field's). With a Radix dialog open through `--setup`, it measures the topmost
  layer (an AlertDialog over a Dialog, a popover inside a dialog), and the page's `h1` behind it still counts.
- Exercise the risky paths in the running app (`workflow/verifying.md` §4). Code you could not run stays
  "unverified" for runtime behavior; say so in the report.

## 12. Other libraries

MUI, Ant Design, Vuetify, Angular Material, and others are not mapped here yet. Use the same method:

1. Find the project's theme tokens and shared components that implement the chosen Fiori patterns.
2. Map Horizon to the library's theme variables within the requested scope (§2).
3. Map each Fiori component to the library's component and list what it lacks (the "Add" column in §4: the
   message popover, object status, the dynamic page, locale number parsing, and the touch standard are usually
   missing).
4. Map the library's button variants to Fiori button types and declare them with `data-button` for the inspector.
5. Verify the rendered app with the inspector.
