---
name: Aksara Operational UI
description: >-
  Visual language of the Aksara web apps: navy and green, dense, flat, clear borders, on shadcn-svelte.
  The tokens below mirror packages/ui/src/styles.css (light theme).
colors:
  background: "#F6F8F7"
  foreground: "#10213A"
  card: "#FFFFFF"
  card-foreground: "#10213A"
  popover: "#FFFFFF"
  popover-foreground: "#10213A"
  primary: "#1B3358"
  primary-foreground: "#FFFFFF"
  secondary: "#D5E8E1"
  secondary-foreground: "#10213A"
  muted: "#E9EFED"
  muted-foreground: "#52617A"
  accent: "#D5E8E1"
  accent-foreground: "#17473A"
  destructive: "#C0392B"
  destructive-foreground: "#FFFFFF"
  border: "#D3DEDA"
  input: "#7E948B"
  ring: "#2F7D67"
  sidebar: "#10213A"
  sidebar-foreground: "#EDF4F2"
  sidebar-accent: "#5DB89A"
  brand: "#1FA97F"
  qr-background: "#FFFFFF"
  qr-foreground: "#000000"
  google-blue: "#4285F4"
  google-green: "#34A853"
  google-yellow: "#FBBC05"
  google-red: "#EA4335"
  success: "#167249"
  success-foreground: "#FFFFFF"
  warning: "#8A5900"
  warning-foreground: "#FFFFFF"
  info: "#2A5C8F"
  info-foreground: "#FFFFFF"
typography:
  fontFamily: Poppins
rounded:
  sm: 4px
  md: 6px
  lg: 8px
  full: 9999px
spacing:
  control-filter: 36px
  control-default: 40px
  topbar: 56px
  sidebar: 256px
---

# Aksara Design System

This file owns every UI rule and visual token of the web apps. `packages/ui/src/styles.css` owns the
token values after it exists; the front matter mirrors it. Fix both in one change. Each rule has a
stable ID (`DS-xxx`) that plans and reviews cite. The `sap-fiori` skill answers what this file leaves open. **MUST** blocks a review. **SHOULD** needs a reason
to deviate. **[GATED]** means that `verify-greps.ts` checks it.

## Overview

The product is a daily work tool: tables, forms, and status, not a landing page.

- Navy for structure and the main action. Green as the accent: active item, focus ring, soft surface.
- Dense: compact tables and forms, small bold labels, tabular digits.
- Flat: borders and surfaces make the hierarchy, not shadows.
- Mobile-first and full width.
- One component layer: shadcn-svelte on Bits UI, in `packages/ui`.

The owner approved this direction on 2026-12-30 from a mockup with invented data:
[sign-in](design/admin-login.png), [list](design/admin-accounts.png), [create sheet](design/admin-account-sheet.png),
[object page in the dark theme](design/admin-position-dark.png). When a picture and a rule differ, the rule wins.

Each app has its own name in the shell: Aksara Admin, Aksara Portal, Aksara Ujian. Branding of one
Lembaga or one event (a logo) comes with the Portal and never changes a semantic color.

## Colors

| Role | Utility | Light | Dark |
|---|---|---|---|
| Canvas | `bg-background`, `text-foreground` | `#F6F8F7`, `#10213A` | `#0B1626`, `#E6EEF0` |
| Card, popover | `bg-card`, `bg-popover` | `#FFFFFF` | `#122135` |
| Main action | `bg-primary`, `text-primary-foreground` | `#1B3358`, `#FFFFFF` | `#8DB1DE`, `#0B1626` |
| Soft surface | `bg-secondary`, `bg-accent` | `#D5E8E1` | `#1D3F38` |
| Text on accent | `text-accent-foreground` | `#17473A` | `#BFE3D6` |
| Quiet surface | `bg-muted`, `text-muted-foreground` | `#E9EFED`, `#52617A` | `#1A2C42`, `#A3B4C4` |
| Border | `border-border` | `#D3DEDA` | `#263C55` |
| Control border | `border-input` | `#7E948B` | `#5C7793` |
| Focus | `ring-ring` | `#2F7D67` | `#5DB89A` |
| Behind a sheet or dialog | `bg-overlay` | `#10213A66` | `#000000A6` |
| Sidebar | `bg-sidebar`, `text-sidebar-foreground`, `text-sidebar-accent` | `#10213A`, `#EDF4F2`, `#5DB89A` | `#081120`, `#EDF4F2`, `#5DB89A` |
| Logo mark, green part | `fill-brand` | `#1FA97F` | the same |
| QR code (a scanner needs black on white) | `fill-qr-background`, `fill-qr-foreground` | `#FFFFFF`, `#000000` | the same |
| Google mark (its brand rules fix the colors; use it for nothing else) | `fill-google-blue`, `-green`, `-yellow`, `-red` | `#4285F4`, `#34A853`, `#FBBC05`, `#EA4335` | the same |
| Success | `bg-success`, `text-success` | `#167249` | `#4CC38A` |
| Warning | `bg-warning`, `text-warning` | `#8A5900` | `#E0A83A` |
| Information | `bg-info`, `text-info` | `#2A5C8F` | `#8DB8E3` |
| Danger | `bg-destructive`, `text-destructive` | `#C0392B` | `#F07167` |

In the dark theme each solid status color takes the foreground `#0B1626`. Checked on 2026-12-30: every
text pair is at least 4.5:1 in both themes, also on a 10% tint. The lowest is `destructive` on its
tint, 4.69:1. A test in `packages/ui` MUST repeat this check.

- **DS-C01 [GATED]** MUST NOT use a named Tailwind palette (`slate-*`, `blue-*`, `red-*`, and so on).
- **DS-C02 [GATED]** MUST NOT write a color literal (hex, `rgb()`, `hsl()`, `oklch()`) in a component.
  Add a token to `styles.css` first.
- **DS-C03** MUST NOT put a customer or deployment name in a token or component name.
- **DS-C04** MUST pair a solid semantic surface with its own foreground:
  `bg-success text-success-foreground`.
- **DS-C05** Status meaning wins over brand color.
- **DS-C06 [GATED]** MUST NOT use `bg-black`. SHOULD NOT use `bg-white` or `text-white`: they break
  the dark theme.
- **DS-C07** A tint uses the opacity of a token (`bg-primary/10`, `border-info/25`).
- **DS-C08** One semantic color has one meaning: negative `destructive`, critical `warning`, positive
  `success`, information `info`, neutral `muted`. One state per element. Never decorate with a status
  color.
- **DS-C10 [GATED]** MUST NOT put an opacity on a text color (`text-foreground/60`). Use
  `text-muted-foreground`.

## Typography

Poppins is the only font, served from the app itself. `font-mono` means tabular digits in Poppins.

| Use | Class |
|---|---|
| Page title | `text-2xl font-bold tracking-tight` |
| Dialog and sheet title | `text-base font-bold text-foreground` |
| Body, secondary text | `text-sm`, `text-sm text-muted-foreground` |
| Main cell of a table | `text-sm font-bold text-foreground` |
| Table metadata | `text-[10px] text-muted-foreground` |
| Form label | `text-[10px] font-extrabold uppercase text-muted-foreground` |
| KPI label, value | `text-[10px] font-black uppercase tracking-widest`, `text-2xl font-bold tabular-nums` |
| Status badge | `text-[10px] font-black uppercase tracking-widest` |
| Table header | `text-[10px] uppercase` |
| Number, code, money | `font-mono tabular-nums` |

- **DS-T01** MUST NOT use another font.
- **DS-T02** Numbers that the user compares in a column MUST be `tabular-nums` and right-aligned.
- **DS-T03** UI text is Indonesian. Dates, numbers, and money use the shared formatters
  (`id-ID`, `Asia/Jakarta`).
- **DS-T04 [GATED]** MUST NOT set text below 10px, and MUST NOT use an `em` text size.

## Layout

- App shell: `flex h-screen w-full overflow-hidden bg-background`. Desktop sidebar
  `hidden w-64 shrink-0 lg:block`, which can collapse to icons (⌘B or Ctrl+B). Topbar `h-14` with the
  menu button, the breadcrumb, and the account menu. Main `flex-1 overflow-auto p-4 md:p-6`.
- Page root: `flex w-full flex-col gap-5`.
- Filter row: `flex flex-col gap-4 rounded-md border border-border bg-muted/50 p-4 md:flex-row
  md:items-center md:justify-between`. Left: search and filters, `h-9 text-xs bg-card`. The reset
  button shows only while a filter is active.
- Sign-in pages: one centered card, 420px wide, with the logo above the form.

- **DS-L01** MUST NOT limit the page width (`max-w-* mx-auto` on the page root). Only dialogs, sheets,
  popovers, their forms, and the sign-in card have a limit.
- **DS-L02** Mobile-first: base style for a small screen, then `sm`, `md`, `lg`, `xl`.
- **DS-L03** The mobile sidebar MUST be a `Sheet` with an `sr-only` title.
- **DS-L04** A topbar element that is not essential hides on a small screen.
- **DS-L05** The page MUST NOT scroll sideways. A wide table scrolls in its own container.
- **DS-L06** Sidebar groups follow the order of the work. At most one level below a group label. A
  group name is a word the user knows, not "Core" or "System". Own-account pages sit in the account
  menu.
- **DS-L07** Form columns: 1 at base, up to 2 from `md`, up to 3 from `lg`. Page padding belongs to the
  shell.

## Elevation and shape

- **DS-E01** Flat by default: `border border-border` and a surface step
  (`bg-background` → `bg-card` → `bg-muted`).
- **DS-E02** Only `shadow-card` and `shadow-elevated`. MUST NOT write a literal shadow. The active
  sidebar item may use `shadow-[inset_2px_0_0_var(--sidebar-accent)]`.
- **DS-E03** Layers follow the primitives. MUST NOT raise a z-index by hand.
- **DS-S01 [GATED]** Radius comes from `--radius`: `rounded-md` for cards, inputs, and buttons,
  `rounded-full` for a badge. MUST NOT use `rounded-xl` and up, or an arbitrary radius.

## Components

`packages/ui` holds only the components that a screen uses. Add one when its first screen needs it.

| Need | Use |
|---|---|
| Button, link that acts | `Button` with `variant` and `size` |
| Text, long text | `Input`, `Textarea` inside a `Form` field |
| One of a few options | `RadioGroup`, `Select`; many options: combobox (`Popover` + `Command`) |
| On or off | `Checkbox` in a form, `Switch` when it applies at once |
| Date | `Calendar` in a `Popover` |
| Create or edit | `Sheet` |
| Decision | `AlertDialog` |
| Row menu | `DropdownMenu` |
| Data table | the shared `DataTable`; a small fixed table: `Table` parts |
| Status | `StatusBadge` |
| Result message | `toast.success` of `svelte-sonner` |
| Loading | `Skeleton` |

- **DS-N01** MUST NOT render a raw interactive element (`<button>`, `<input>`, `<select>`) in a
  feature or a route. It may appear only in a primitive of `packages/ui`.
- **DS-N02 [GATED]** MUST NOT use a native select, dialog, date, checkbox, radio, or range control,
  `alert()`, `confirm()`, `prompt()`, a raw `<table>`, or `title=` as a tooltip.
- **DS-N03** A file input is the one exception. Hide it and open it from a `Button` or a drop zone.
- **DS-N04** A component is missing: search `packages/ui`, then add it from the shadcn-svelte registry
  and tune it to the tokens, then compose it from existing primitives. MUST NOT add another UI kit.
- **DS-N05** A new primitive uses semantic tokens, works with the keyboard, shows a focus ring, passes
  `class` through `cn()`, and holds no business logic.

Shared patterns:

- Sidebar item: `text-sidebar-foreground hover:bg-sidebar-foreground/5`; active:
  `bg-sidebar-accent/15 text-sidebar-accent` with the inset line of DS-E02.
- Card: `rounded-md border border-border bg-card p-4`.
- Table: sticky header `bg-muted`, a border on each row and column, a sort button in the header.
- Badge: `rounded-full border px-2 py-0.5` plus `border-success/25 bg-success/10 text-success` or the
  matching state of DS-C08.
- Sheet and dialog header: an icon in `rounded-md bg-primary/10 p-2.5 text-primary`, the title, and one
  line of help.

## Screens

- **DS-F01** Every screen MUST name one floorplan in the module `ui.md`: list, worklist, object page,
  wizard, overview, or sign-in.
- **DS-F02** A list shows, top to bottom: title with the create button at its right, optional tabs,
  filter row, table. A worklist has tabs with counts and no filter row.
- **DS-F03** An object page keeps one layout for reading and editing. Its header shows a back link, the
  name, the status, and the actions. It stays visible during scroll. A key-fact group shows at most 5
  pairs.
- **DS-F04** Create and edit use a right `Sheet` when the form has at most 8 fields, one group, and no
  line items. Otherwise use an object page. A dialog is for a decision, not for a form.
- **DS-F05** A wizard has 3 to 8 steps and ends with a read-only summary. The user submits only there.
- **DS-F06** Every page has one `h1`.

### Lists

- **DS-G01** A filter applies at once. Filters, tab, sort, and cursor live in the URL (FD04). A search
  text that can hold a name or an email does not (FS11).
- **DS-G02** The identifier is the first data column, bold, and always visible.
- **DS-G03** Text, codes, and status align left. Numbers align right. A header aligns like its cells.
- **DS-G04** The action column is last. At most two buttons in a row; the rest go into a menu. A
  destructive item is last, after a separator.
- **DS-G05** MUST NOT disable a row checkbox. Disable a bulk action when no selected row qualifies. A
  partial run warns first with the counts.
- **DS-G06** Each empty case has its own text: no record yet, no match, load failed, filter needed.

### Forms

- **DS-O01** The label sits above the field. The field component adds the required mark. One column on
  a phone and in a sheet.
- **DS-O02** Control by option count: radio up to 8, select 2 to 12, combobox above 12, server search
  above about 200.
- **DS-O03** Hide a control the user can never use. Show a fixed value as text. Disable a control only
  when the way to enable it is clear.
- **DS-O04** The whole form validates on save. A message sits at its field and says how to fix it. MUST
  NOT disable the save button because the form is invalid.
- **DS-O05** A changed sheet or page form asks "Buang perubahan?" before it closes, with "Buang" and
  "Batal". No question when nothing changed.
- **DS-O06** A delete or a suspend goes through `AlertDialog` and names the object. MUST NOT promise an
  undo.

### Actions

- **DS-B01** At most one primary action per page and per dialog. The save button uses the `success`
  variant and counts as that action.
- **DS-B02** Finishing actions sit in the footer: "Batal", then the primary at the right. Page actions
  sit in the header at the right. Table actions sit in one toolbar above the table: counts and
  selection left, view tools and export right.
- **DS-B03** The variants `success`, `destructive`, and `warning` keep their meaning.
- **DS-B04** When space runs out, secondary actions move into a menu named "Lainnya".
- **DS-B05** An icon-only button serves only a well-known action. It has an `aria-label` and a
  `Tooltip`.

### Messages and states

- **DS-M01 [GATED]** Choose the channel by the case. Success: `toast.success`. Nothing changed:
  `toast.info`. A field problem: at the field. A failed save: an `Alert` directly above the submit
  button, which gets the focus. A page state: an `Alert` under the header. A decision: `AlertDialog`.
  MUST NOT use a toast for an error or a warning.
- **DS-M02** MUST NOT confirm a success with a dialog. Exception: a value shown once, such as recovery
  codes.
- **DS-M03** Confirm only what destroys saved data, ends access, or drops unsaved work.
- **DS-M04** A busy state covers only the region that waits. After 1 second, not before. Never block the
  shell.
- **DS-M05** Work that can take more than 10 seconds runs in the worker. The page shows its progress.
- **DS-M06** A field has one validation state at a time. A read-only field has none.
- **DS-M07** A save whose answer was lost shows an uncertain outcome, never a failure: "Status
  penyimpanan belum pasti", with "Kirim Ulang" (same `Idempotency-Key`) and "Periksa Data".
- **DS-M08** Every data view handles loading (skeleton), empty (DS-G06), error (with "Coba lagi"), and
  no permission.
- **DS-M09** When the record of an open form changed elsewhere, an `Alert` (`info`) shows above the form: "Data
  ini sudah berubah." with the button "Muat ulang". It names no person, takes no focus, and is announced
  politely (`role="status"`). The draft stays until the user presses the button.

### Writing

- **DS-W01** One verb, one meaning: Buat (a document or process), Tambah (a master record or an item),
  Simpan (a change), Terapkan (settings), Hapus (a saved object), Keluarkan (an unsaved line), Buang
  (unsaved changes), Batal (stop a dialog), Tutup (dismiss).
- **DS-W02** Sentence case for messages, buttons, and labels. An ellipsis marks wait text only.
- **DS-W03** An error says what happened and what to do. No code, no field name of the API. A toast names
  the object and the result: "Divisi disimpan."
- **DS-W04** A confirmation asks the action as a question: "Tangguhkan akun Budi?" Its buttons are the
  verb and "Batal". MUST NOT use "Ya", "Tidak", or "OK".
- **DS-W05** An empty state has a headline that names the object, one line, and an action when the user
  may act.

## Themes

- The class `dark` on `<html>` redefines the same variables. Component code never names a theme.
- The user picks light, dark, or system in the account menu. The choice is a cookie, so the server
  renders the class. "Ikuti sistem" has no class: a media query sets the same variables under `:root:not(.light)`, because
  the server cannot know the system. So nothing flashes.
- `color-scheme` follows the theme. The toaster reads the active theme. Print is always light.

## Accessibility

- **DS-A01** Text contrast is at least 4.5:1 (large text 3:1). A control border is at least 3:1.
- **DS-A02** Every control works with the keyboard and shows a focus ring.
- **DS-A03** An icon button has an `aria-label`. A decorative icon is `aria-hidden`.
- **DS-A04** A dialog and a sheet have a title. It may be `sr-only`.
- **DS-A05** Color is never the only sign of a state. There is always a text.

## Print

- **DS-P01** A print layout is grayscale on A4: strong borders, a repeated table header, page numbers.
  Literal black and white are allowed only in `packages/ui/src/components/print/` and `@media print`.

## Checklist for a UI change

- [ ] The floorplan is in `ui.md`.
- [ ] Only semantic tokens; no native control.
- [ ] Loading, empty, error, and no-permission states exist.
- [ ] Checked at 390px and 1280px, light and dark, with the keyboard.
