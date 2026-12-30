---
name: print-report
description: 'Print or save as PDF, backend and frontend: print data endpoint, print route, A4 layout, repeated headers, signature block, selected rows. Use for a print button, a report layout, exam cards, attendance lists, or result sheets — "cetak", "print PDF", "kartu peserta", "daftar hadir".'
---

# Print and Report Output

A print is a normal page of the app that the browser prints or saves as PDF. The API returns data, never
HTML and never a PDF.

**State on 2026-12-30:** no print exists in this repo. The first print builds this pattern and
becomes the example. Fix this skill when the code differs.

## Two shapes

| Shape | Use for | Data |
|---|---|---|
| Table report | a list, all rows or selected rows | the export request with the same filter, cap, and audit (`export-csv`), as JSON |
| Document | one record: exam card, attendance list, result sheet | the detail endpoint, or `GET <base>/{id}/print-data` when it needs its own fields or key |

**The browser makes the PDF** ("Simpan sebagai PDF"), with Chrome and Edge as the reference (owner, 2026-12-30). The
server makes a PDF only for the event backup (`docs/prd/portal.md` PO14). Another server PDF needs a new decision.

## Backend

- A print that shows more than the list needs its own key, for example `<module>:print`.
- Count before you read; the cap of `export-csv` holds (S18).
- Scope each id to the Tenant (S09). Write one audit entry for a report with personal data (S02).

## Frontend

- A print route inside the app, `/print/<what>/[id]`, with its own layout: no sidebar, no topbar.
- The page loads its data like any page, waits for fonts and images, then calls `window.print()` once.
  A visible "Cetak" button repeats it.
- Open it in a new tab from the click itself, before any `await`, or the browser blocks it.
- Svelte escapes the text. Never build an HTML string.
- Do not put names or a selection of names in the URL. A selected-rows print keeps the ids in
  `sessionStorage` under a random key, or posts them.

## Layout (DS-P01)

- `@page { size: A4; margin: 12mm }`. Landscape only for a wide table.
- Grayscale. `thead { display: table-header-group }`, `tr { break-inside: avoid }`.
- Header: Lembaga, title, filter in words, print time, and who printed it. Footer: page number.
- Page number: `@page { @bottom-right { content: counter(page) " / " counter(pages) } }`. Chrome and Edge print it
  from version 131 (<https://developer.chrome.com/blog/print-margins>). Another browser leaves it out, so the
  title and the print time also stand in the page header.
- Numbers right, tabular digits. A signature block stays on one page.
- Cards (participant cards): a grid with a fixed size in `mm`, `break-inside: avoid`, and the same number per page.
  What a card may show, and how a lost card is replaced: ADR 0016.

## Check

- [ ] Print preview with 1 row, one full page, and several pages, in the light theme.
- [ ] A long name wraps and moves no column off the page.
- [ ] Above 500 rows: the page stays usable while it prepares, and the count shows before the print.
- [ ] Print from Chrome: the page numbers and the repeated header are on each page.
- [ ] Tests: 401, 403, other Tenant, over the cap; the page waits for its data before it prints.
- [ ] Zero rows: "Tidak ada data untuk dicetak."
