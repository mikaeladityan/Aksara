---
name: export-csv
description: 'Export a list as CSV end to end, backend and frontend: permission, row cap, columns, Excel-safe escaping, audit, streamed download, export button. Use for a CSV or Excel download of a list or selected rows — "unduh CSV", "export peserta", "CSV rusak di Excel".'
---

# Export CSV (backend + frontend)

The API builds the file. It owns the filter, the row cap, the columns, the escaping, and the audit. The
browser never builds a file from the rows on screen: it holds one page only.

**State on 2026-12-30:** no export exists in this repo. The first export builds this pattern and
becomes the example. Fix this skill when the code differs.

## Which path

| Need | Path |
|---|---|
| Up to the row cap (default 5 000) | `POST <base>/export` streams `text/csv` |
| More rows, or longer than the request timeout | `exports` row and a job (`../backend-jobs/references/long-running.md`) |
| A printed page or a PDF | `print-report` |
| Backup of an event before its deletion (JSON, CSV, XLSX, PDF) | a job; rules in `docs/prd/portal.md` PO13–PO16 |
| XLSX for a normal list | not planned; CSV opens in Excel |

## Contract

- Permission `<module>:export`, apart from `:read` (S18).
- Request body: the filter and sort of the list, plus optional `ids` for selected rows. No cursor, no
  limit. A POST keeps names out of the URL (FS11).
- 422 `too_many_rows` holds the count and the cap.
- Headers come from the column list of the import when the module has one (`import-pipeline`).

## Backend

| Step | Rule |
|---|---|
| Count first, then read. Refuse above the cap before any row read | S18, S22 |
| Count and rows in one read-only snapshot, so both agree | C05 |
| The same repository filter as the list; sort from the enum plus `id` | D05, D09 |
| Selected ids: the count must equal the number of ids in scope, else 404 | S05, S09 |
| Escape text cells with `escape_cell`; an import takes the sign off again, so no value changes (`../import-pipeline/references/csv.md` §5) | S18 |
| UTF-8 with a BOM, separator `;`, and CRLF, so Excel with Indonesian settings opens it in columns (`../import-pipeline/references/csv.md` §1) | – |
| Numbers stay raw. An enum is its Indonesian label when the module has an import, so the file imports again | – |
| At most 2 exports at once per API process; the rows stream from a cursor and are never all in memory | S22, C05 |
| `Content-Type: text/csv; charset=utf-8`, `Content-Disposition: attachment`, `nosniff` | S19 |
| One audit entry with the filter and the count, never the rows | S02 |

## Frontend

- "CSV" sits at the right of the table toolbar. With selected rows it reads "CSV (12)".
- The button shows only with the export key. It is disabled while the file is made.
- A POST `/bff/*` endpoint checks the key and streams the answer through. The page saves the `Blob` with a
  file name such as `peserta-2027-01-15.csv`.
- Zero rows: "Tidak ada data untuk diunduh." Over the cap: say the count and the cap, and ask to filter.

## Tests

- Each escape character, a quote, a newline, a comma, the BOM, an empty list.
- 401, 403, other Tenant, over the cap with zero row reads, one audit row.
- The exported file imports again without a change, when an import exists: values with `'`, `=`, `-`, and `+62`.
- Frontend: hidden without the key, one request per click, the error text over the cap.
