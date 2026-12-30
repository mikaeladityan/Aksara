---
name: frontend-ui
description: 'Visual UI: shadcn-svelte on Bits UI, Tailwind tokens, app shell, DataTable, sheets, dialogs, badges, toasts, empty/loading/error states, dark theme, responsive, a11y, splitting big components. Use to build or restyle a page, table, or dialog — "rapikan tampilan", "bikin tabel", "komponen terlalu besar".'
---

# Frontend — UI and Components

`docs/DESIGN.md` owns every visual rule (`DS-xxx`) and token. Read it before UI work and cite its IDs.
`references/ux-decisions.md` picks the floorplan, the place of an action, and the message channel.
For what these two leave open, use `sap-fiori`. Read its project adapter first: it lists the parts to use,
the approved differences, and the component map (`.agents/skills/sap-fiori/references/project-adapter.md`).

## Order of work

1. Read the screen in `ui.md`. When it has no floorplan, choose one and write it there (DS-F01).
2. Look for the component: `packages/ui`, then the app's `src/lib/components`, then the closest feature.
3. Build the states with the screen: loading, empty, error, no permission (DS-M08).
4. Look at it in the browser: 390px and 1280px, light and dark, keyboard only.

## Where a component goes

| Component | Place |
|---|---|
| Primitive (button, sheet) | `packages/ui/src/components/ui/`, added from the shadcn-svelte registry when its first screen needs it |
| Composite that knows no feature (data table, page header, status badge) | `packages/ui/src/components/` |
| Shell and navigation | `src/lib/components/` of the app |
| Feature component | `src/lib/features/<feature>/components/` |

A pattern that appears a second time moves up. One use stays local.

Add one with a `components.json` in `packages/ui` and `bunx shadcn-svelte@latest add <name> --yes < /dev/null`. Do not run `init`: it waits for
answers. The files import `#lib/utils.js`: change it to `.ts`.

After you add a primitive: replace its colors with tokens, set `rounded-md`, remove a second shadow, and
run `verify-greps.ts --include-ui`.

## Component rules

- `let { ... }: Props = $props()`, `$derived` for computed values, snippets for slots (FT04–FT06).
- A Bits UI trigger that renders another component uses the `child` snippet and spreads its `props`.
- Merge classes with `cn()`. Never build a class name from pieces: Tailwind cannot see it.
- An id for a label comes from `$props.id()`.
- A sheet that a row button opens has no trigger of its own: remember the focused element and give the focus back
  (`../frontend-dev-flow/templates/app/src/ui/sheet.svelte`).
- Large data that is only replaced, never changed in place, uses `$state.raw`. A panel that may fail alone sits in
  `<svelte:boundary>`.
- Shared state of a layout: `const [use, set] = createContext<T>()` from `svelte`.

## Data table

- One shared `DataTable` in `packages/ui` wraps `createTable` of `@tanstack/svelte-table` v9 with getter
  options: `get data() { return rows }`. A feature gives columns, rows, and the sort state.
- The API sorts, filters, and pages (FU06). A header button changes the URL.
- Identifier first and bold, numbers right, action column last (DS-G02–G04).
- A wide table scrolls in its container. The header sticks.
- Show the old rows, dimmed, while the next page loads. A skeleton shows on the first load only.

## Split a large component (FA08)

Split by responsibility, not by line count: a section with its own data, a repeated row, a dialog.
Move logic that needs no markup into a `.ts` or `.svelte.ts` file and test it there.

## Check

- [ ] `verify-greps.ts` has no hit.
- [ ] One primary action; "Batal" left of it; no error in a toast.
- [ ] The focus returns to the trigger after a sheet or dialog closes.
- [ ] Text and status are readable in both themes.
