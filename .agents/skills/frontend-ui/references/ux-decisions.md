# UX decisions — choose the layout before you build

`docs/DESIGN.md` holds the rules. This file helps to pick one. When no row covers a case, look in
`sap-fiori` (its adapter names the reference). When that does not settle it, ask the user
with the two closest rows as options.

## 1. Floorplan (DS-F01)

| The main task of the user | Floorplan | Shape |
|---|---|---|
| Find records in a growing set, then act | List | title and create button → filter row → table |
| Work through a queue | Worklist | title → tabs with counts → table |
| Read one record and act on it | Object page | sticky header with status and actions → sections |
| Create or change one record | Sheet, or object page | §2 |
| Do an unfamiliar task in 3 to 8 steps | Wizard | steps → one step → summary |
| See several areas at once | Overview | at least 3 cards |
| Sign in | Sign-in | one centered card |

One screen has one floorplan. Two tasks mean two screens.

## 2. Create and edit (DS-F04)

| The form | Pattern | After success |
|---|---|---|
| Only a reason or a confirmation | `AlertDialog` | close, toast, refresh |
| At most 8 fields, one group | right `Sheet` | close, toast, refresh the list |
| More fields, groups, or line items | object page | open the record, toast |
| Steps that depend on each other | wizard | open the result, toast |

## 3. Place of an action (DS-B01–B05)

| The action | Place | Variant |
|---|---|---|
| Create from a list | page header, right | `default` |
| Act on the whole record | object page header, right | `outline`; destructive last |
| Save | footer, rightmost | `success` |
| Cancel | footer, left of the save button | `outline` |
| Act on selected rows | table toolbar, next to the count | `outline` |
| Export, print | table toolbar, right | `outline` |
| Act on one row | last column; more than two go into the menu | `ghost` |

## 4. Message channel (DS-M01)

| Event | Channel |
|---|---|
| Saved, created, sent | `toast.success` |
| Nothing changed | `toast.info` |
| Wrong value | at the field; focus the first one |
| Save refused or failed | `Alert` above the submit button; it gets the focus |
| Action in a dialog failed | `Alert` in that dialog |
| The record is locked or suspended | `Alert` under the page header |
| The page failed to load | error view with "Coba lagi" |

## 5. Loading

| Case | Show |
|---|---|
| Under 1 second | nothing |
| Navigation | a progress line in the topbar |
| First load of a region | skeleton in the final layout |
| Submit | the button only |
| Next page or refetch | the old rows, dimmed |

## 6. Empty (DS-G06)

| Case | Title | Action |
|---|---|---|
| No record yet | "Belum ada <objek>." | create, when allowed |
| No match | "Tidak ada <objek> yang cocok." | "Hapus filter" |
| A filter is needed | "Pilih <filter> untuk menampilkan data." | none |
| Load failed | "Data belum bisa dimuat." | "Coba lagi" |

## 7. Navigation

- A list, worklist, overview, or settings page gets a sidebar item. A detail page does not; its list
  item stays active.
- An object page has a back link to its list, with the old filters.
- Hide a sidebar item that the actor may not open.

## Wireframe examples for `ui.md`

````markdown
```wireframe
Sidebar @sidebar | Peserta | + Tambah peserta @primary
Cari | Status | Hapus filter @muted
Table @table
Sebelumnya | Berikutnya @muted
```

```wireframe
Tambah peserta
Nama
Nomor peserta
Batal @muted | Simpan @primary
```
````
