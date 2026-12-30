# Project adapter: Aksara web apps

This file is local to this repo (`SOURCE.md`). It wins over the upstream text of this skill. Read it
before every UI plan and every UI task.

Stack: SvelteKit, Svelte 5, shadcn-svelte on Bits UI, Tailwind 4. Shared UI: `packages/ui`.

## 1. Who decides

1. `docs/DESIGN.md` (`DS-xxx`) wins on every point it covers: tokens, font, layout, actions, messages,
   and writing.
2. `frontend-ui/references/ux-decisions.md` is the short table to pick a floorplan, an action place, and a
   message channel.
3. This skill answers what those two leave open. Typical cases: the parts of a floorplan, filter and
   selection behavior, edit flows, unsaved data, long text, keyboard and focus details.
4. A conflict that §3 does not list is a question for the user. Use the format of `SKILL.md` → "Ask the
   user about a design conflict". Then add the answer to `docs/DESIGN.md` or to §3.

Aksara roles, terms, and rules come from `docs/product-context.md` and the module docs. Never copy the
purchase order example or its English text into the product.

## 2. What to use and what to skip

| Upstream part | In this repo |
|---|---|
| `references/blueprints/`, `floorplans-and-layouts.md`, `page-catalog.md` | Use. Pick one floorplan of DS-F01 |
| `patterns-and-states.md`, `input-and-saving.md`, `accessibility-and-devices.md` | Use with §3 |
| `ux-writing.md`, `shared/ux-writing.md` | Use for Indonesian text, under DS-W01 to DS-W05 |
| `audit.md`, `checklist.md`, `ai-defaults.md` | Use for a UI review. Report the `DS-xxx` id when one exists |
| `web/responsive.md`, `mobile/layouts.md`, `mobile/actions.md` | Use for the phone and tablet layout of a web screen |
| `mobile/guide.md` and native Android checks | Skip. No native app is planned |
| `stack-mapping.md`, `assets/shadcn/` | Read for the idea only. The code is React; write Svelte in `packages/ui` |
| `css-kit.md`, `assets/*.css`, `assets/fiori-kit.js`, the Horizon theme | Skip. Never copy a theme or a CSS file into an app |
| `shared/workflow.md`, mockup steps | Skip. `docs/ai-development-flow.md` and `design-board` own the process |
| `workflow/lessons.md` | Skip. A lesson goes to `docs/lessons/` (`lessons-learned`) |

## 3. Approved differences

The owner approved `docs/DESIGN.md` on 2026-12-30. Do not ask about these rows again.

| This skill says | This repo does |
|---|---|
| Horizon colors and the SAP font | Aksara tokens and Poppins (DS-C01 to DS-C10, DS-T01) |
| Save first, Cancel last in the footer | "Batal", then the primary at the right (DS-B02) |
| Save is the emphasized button | Save uses the `success` variant and counts as the primary action (DS-B01) |
| Delete is never red | `destructive` for a destructive action, always behind `AlertDialog` (DS-B03, DS-O06) |
| Status is colored text with an icon, not a pill | `StatusBadge`: a tinted pill that always has text (DS-C08, DS-A05) |
| No sheet for the details of an object | Create and edit use a right `Sheet` up to 8 fields; reading uses an object page (DS-F04) |
| One row action, no row menu | At most two buttons in a row, the rest in a menu (DS-G04) |
| Letterboxing at 1280 px when there is little content | Full width on every page (DS-L01) |
| Text of 14 px, 12 px for timestamps | Labels, badges, and table headers of 10 px, body of 14 px (DESIGN.md → Typography) |
| Title case in English | Sentence case in Indonesian (DS-W02); small labels are uppercase by class |
| Message popover with a counter in the footer | The message at the field, plus an `Alert` above the submit button (DS-M01, DS-O04) |
| A filter dialog on a phone holds choices until "apply" | A filter applies at once and lives in the URL (DS-G01) |
| Layout ranges 600 and 1024 px | Tailwind `sm`, `md`, `lg`, `xl`; checks at 390 px and 1280 px (DS-L02) |

## 4. Component map

Build a shared part in `packages/ui` when its first screen needs it (DS-N04).

| Fiori concept | Aksara |
|---|---|
| List report, worklist table | the shared `DataTable` |
| Object status | `StatusBadge` |
| Message box | `AlertDialog` |
| Message strip | `Alert` |
| Message toast | `toast.success` or `toast.info` |
| Value help | combobox (`Popover` with `Command`) |
| Side navigation | the app shell; a `Sheet` on a phone (DS-L03) |
| Busy state | `Skeleton` on the first load; the button only on submit (DS-M04) |

## 5. Browser checks

Use the repo flow (`docs/testing/browser-ui.md`). The inspector is optional:

```bash
bun .agents/skills/sap-fiori/scripts/inspect.mjs <url> --theme class=dark --out /tmp/<topic>/fiori
```

Keep its output out of the repo. A finding that §3 explains is not a defect. A check that did not run is
`pending`, never a pass.

## 6. Plan and report

- A UI task names `sap-fiori` next to `frontend-ui` in `REQUIRED SKILL`.
- `ui.md` names the floorplan (DS-F01).
- The task report ends with `Fiori differences: <new ones> | none`. The rows of §3 are not new.
