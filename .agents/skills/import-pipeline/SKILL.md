---
name: import-pipeline
description: 'Import a CSV end to end, backend and frontend: template, upload, preview with row errors, execute in the worker, progress, result. Use for any bulk import (participants, questions), its endpoints, wizard, or plan rows — "import peserta", "template CSV", "import macet".'
---

# Import Pipeline (backend + frontend)

Every bulk import uses one pipeline: **template → preview → execute → result**. The API stays free for other
users: it checks the file inside fixed limits, and the worker writes the rows.
Rules: S05, S06, S09, S18, S19, C01, D09, D13, J02–J04, J11, S27.

**State on 2026-12-30:** no import exists in this repo. The first import builds this pattern and
becomes the example. Fix this skill when the code differs. The object storage (ADR 0013) comes first.

| Reference | Read when |
|---|---|
| `references/csv.md` | Template, separator, encoding, lost zeros, formula signs |
| `../backend-jobs/references/long-running.md` | The table, the worker, dead runs, clean-up |

## Limits (owner, 2026-12-30)

| Limit | Value |
|---|---|
| File | 5 MB, 10 000 rows, CSV only |
| Running imports per Lembaga | 1, across all modules |
| Running imports in the whole system | 2 (worker concurrency) |
| Previews at the same time per API process | 2; a third one waits, and gets 503 after 5 seconds |
| Rows per transaction | 500 |
| Life of the file and of the wrong-rows file | 7 days after the end |

The first import ships with a k6 run of these limits (T12). The numbers are defaults until then.

## Flow

```
template  → GET  <base>/imports/template   → CSV with the header row, from the column list
upload    → POST <base>/imports            → store the file, check EVERY row, write no business row → 201, status previewed
confirm   → POST <base>/imports/{id}/start → previewed → pending + outbox job, one transaction → 202
worker    → 500 rows per transaction, counters and pg_notify after each
follow    → GET  <base>/imports/{id}       → status, counters; SSE as a signal, polling as the fallback (`live-updates`)
result    → GET  <base>/imports/{id}/rejected → CSV of the wrong rows with a reason column
```

```mermaid
stateDiagram-v2
  [*] --> previewed
  previewed --> pending: start
  pending --> running: worker
  running --> done
  pending --> failed: no progress for 15 minutes
  running --> failed: error, or no progress for 15 minutes
```

## Contract (first task of the plan)

- Permission key `<module>:import` for every route above. It is a sensitive action (`rbac` §1). No other key.
- **One column list** in the backend: name, required, type, length for a code, example, help text. The template,
  the parser, the help on the upload page (`GET <base>/imports/columns`), and the export headers read it.
- Preview answer: import id, counts (`valid`, `rejected`, `existing`), warnings, and the first 100 wrong rows
  with row number, column, and message.
- `start` takes `existing`: `skip` (default) or `update`. A module that forbids an update offers `skip` only.
- Errors: 413 too large; 422 `unsupported_file`, `wrong_header` (names the missing columns), `too_many_rows`;
  404 other Lembaga; 409 `import_running`; 409 `invalid_state` for a second `start`.

## Backend

| Step | Work |
|---|---|
| Upload | body limit on the route; content check; random storage key (`file-upload`) |
| Check | in `spawn_blocking`: decode, find the separator, compare the header, count the rows, check each cell |
| Database checks | in batches with `= ANY($1)`: existing natural keys, and the ids behind names. Never per row |
| Duplicates inside the file | the first row wins; each later one is a wrong row that names the first row |
| Start | conditional `UPDATE … WHERE status = 'previewed'`; the unique index refuses a second running import |
| Worker | reads the file again, checks the owner again, and checks the rows again: the data can be old by now |
| Write | one `INSERT … SELECT FROM UNNEST … ON CONFLICT` per chunk, with the Tenant from the import row |
| Audit | one entry for the start and one for the end, with counts, never with row data (S02, S03) |

- A wrong row is data, not a failed job. The valid rows go in; the wrong rows go into the result file.
- Match a stored record by a unique, not-null column that the user knows, for example the participant number.
- A money or quota value never comes from a file without its own rules (S10, S12).
- After an import of more than 1 000 rows, run `ANALYZE` on the table.

## Frontend

A wizard on its own route with four steps (DS-F05). The import id is in the URL, and the step comes from the
stored status, so a reload or a second tab continues.

1. **Unggah.** "Unduh template" first, then the drop zone. A table shows each column: name, required, example,
   help. Say the limits. No example row inside the template: users import it by mistake.
2. **Periksa.** Counts first, then the warnings, then the wrong rows. The choice "Lewati data yang sudah ada" or
   "Perbarui data yang sudah ada", with the count of rows that it touches. "Proses 97 baris" names the number. An
   import of participants also needs the consent confirmation of `docs/conventions/privacy.md` §4.
   With no valid row, the button does not show.
3. **Proses.** Progress from the counters. The user may leave the page; say so.
4. **Hasil.** Added, updated, skipped, rejected. "Unduh baris yang salah" when there is one. The file has the same
   columns plus `alasan`, and it can be fixed and uploaded again: the parser ignores `alasan`.

After the end, invalidate the keys of the module once, here and in the other tabs (FD10). The module page
shows a running import, so a colleague sees why a second one is refused.

## Tests

Backend:
- [ ] The template with one filled row passes the check.
- [ ] The cases of `references/csv.md` §6.
- [ ] 100 rows with 3 wrong ones: 97 stored, 3 in the file with a reason.
- [ ] 10 001 rows, and a file above 5 MB: refused, no row stored, no import row left in `pending`.
- [ ] Two parallel starts: one import. Another Lembaga can start at the same time.
- [ ] Two workers run the same import at the same time: each chunk is written and counted once.
- [ ] The job runs twice, or stops after chunk 1 and runs again: no double row, right counters.
- [ ] A killed run is `failed` after the limit, a late chunk writes nothing, and the next import starts.
- [ ] Other Lembaga: 404 on every route. Without the key: 403 on every route.
- [ ] The statement count of the check is the same for 20 and for 2 000 rows (T09).

Frontend: a reload in each step; a double click on "Proses" sends one start; the stream fails and polling
finishes the screen; no key hides the entry.
UAT: one file saved by Excel with Indonesian settings, one from Google Sheets, with accents, quotes, a comma in a
name, and an empty last line.

## Plan rows

`contract` (migration, key, column list, DTO) → `be` template and preview → `be` start, worker, clean-up → `fe` BFF
and queries → `fe` wizard → `docs` → `qa`. An import with its wizard is a Full change.
