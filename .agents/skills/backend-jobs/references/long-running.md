# Long-Running Jobs — Imports, Large Exports

The state that a user sees lives in Postgres (J10). This page owns the table, the worker rules, and the clean-up.
The routes, the limits, and the CSV rules of an import: `import-pipeline`.

## `imports` table (shared by all modules)

```sql
-- Delete strategy: never. The clean-up schedule removes the files, not the row (history).
CREATE TYPE import_status AS ENUM ('previewed', 'pending', 'running', 'done', 'failed');
CREATE TABLE imports (
    id               UUID PRIMARY KEY,
    tenant_id        UUID NOT NULL REFERENCES tenants(id),
    module           TEXT NOT NULL,
    file_key         TEXT,                    -- NULL after the clean-up
    rejected_key     TEXT,                    -- NULL after the clean-up, or without a wrong row
    status           import_status NOT NULL DEFAULT 'previewed',
    total_rows       INT NOT NULL,
    processed_rows   INT NOT NULL DEFAULT 0,
    added_rows       INT NOT NULL DEFAULT 0,
    updated_rows     INT NOT NULL DEFAULT 0,
    skipped_rows     INT NOT NULL DEFAULT 0,
    rejected_rows    INT NOT NULL DEFAULT 0,
    failure          TEXT,                    -- a code, never an internal error text
    created_by       UUID NOT NULL,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    finished_at      TIMESTAMPTZ
);
CREATE UNIQUE INDEX imports_one_running_uq ON imports (tenant_id) WHERE status IN ('pending', 'running');
CREATE INDEX imports_stale_idx ON imports (updated_at) WHERE status IN ('pending', 'running');
```

The partial unique index replaces a Redis lock. A second start gets a unique violation → 409 `import_running`.

## Handler rules

- Take the run: `UPDATE … SET status = 'running' WHERE id = $1 AND status IN ('pending', 'running')`. No row → the
  run was ended: `AbortError`.
- Go through the file in order. On a retry, start after `processed_rows` (J03).
- One chunk is one transaction, in this order:
  1. `SELECT … FROM imports WHERE id = $1 AND status = 'running' AND processed_rows = $start FOR UPDATE`. No row → stop.
  2. The bulk write (`UNNEST`, `ON CONFLICT`, D09).
  3. The counters, with `processed_rows = $start + n`, and `pg_notify` (`live-updates`).

  The queue can give one job to two workers (J03). The lock makes the second one wait. It then finds another
  `processed_rows` and stops, so no chunk counts twice. A run that was ended writes nothing more.
- Give the connection back between chunks. Never hold one transaction over the whole file: it blocks the
  clean-up of old rows and loses all progress on an error.
- Parse in `spawn_blocking` (C01). Do not hold more than the file and one chunk in memory.
- Check `WorkerContext::is_shutting_down()` between chunks and stop cleanly; the retry continues.
- Worker concurrency 2 for imports, on the pool of the worker. Never on the pool of the API.
- Row problems are data. Only an infrastructure error fails the job. The last failed retry sets `failed` with a
  code.

## Schedules (J09, J11)

| Schedule | Every | Work |
|---|---|---|
| `imports.end_stale` | 5 minutes | `pending` or `running` with `updated_at` older than 15 minutes → `failed`, code `stopped` |
| `imports.clean_files` | night | `file_key` and `rejected_key` 7 days after `finished_at`, or 7 days after `created_at` for `previewed`: delete the object through the outbox, then set NULL |

A stale run keeps the rows that it stored. The user uploads the file again; the mode `skip` passes over them.

## Large exports

Same pattern: an `exports` row and a job, the file in object storage, a status endpoint, and a download through a
short-lived signed URL. The same two schedules cover it. Small exports stream from the request (`export-csv`).
