# Wireframe mini-language

A `wireframe` fenced block in `ui.md`, or the `wireframe` field of a board card. The board
renders it as boxes. Other Markdown viewers show the text, which still reads as a layout.

## Syntax

- One line = one row of boxes. Rows stack vertically.
- Cells split on `|`. Each cell is a label with optional tags: `Label @tag @tag`.
- Tags: `primary` (filled button or title bar), `muted` (secondary action, pager),
  `table` (a striped block), `sidebar` (left column that spans the rows below it),
  `danger` (destructive action).
- Empty lines are ignored.

## Example

````markdown
### List `/quota-transfers`

```wireframe
Sidebar @sidebar | Quota transfers | + New @primary
Search | Status | Outlet
Table @table
< Previous | Next > @muted
```

### Receive dialog

```wireframe
Receive transfer #123
Line | Sent | Received
Confirm receive @primary | Cancel @muted
```
````

## Rules

- One wireframe per screen or dialog. Put it under the screen heading in `ui.md`, above the
  screen's `Elements` table (`module-documentation/templates/ui.md`).
- Layout and labels only. The data names, actions, and permissions of a screen go in its
  `Elements` table, not in the wireframe. The frontend skills decide components, spacing, and
  colors from `docs/DESIGN.md`.
- Keep it under 8 rows. A longer wireframe is a sign the screen needs splitting.
- Start from the screen's floorplan (`frontend-ui/references/ux-decisions.md` → Wireframes).
  Tag one `@primary` button per screen or dialog (DS-B01); put it last in a footer, after
  `Batal` (DS-B02). A title is plain text, never `@primary`.
