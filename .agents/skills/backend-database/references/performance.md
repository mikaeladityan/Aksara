# Query Performance and Index Design

## Read the plan first

```sql
EXPLAIN (ANALYZE, BUFFERS) <the exact query with real parameter values>;
```

Look for: `Seq Scan` on a large table, row estimates far from actual rows, `Sort` with
`external merge` (spills to disk), and nested loops over many rows.

## Index design (D02)

| Query shape | Index |
|---|---|
| `WHERE fk_id = $1` | `(fk_id)` — required for every FK |
| `WHERE a = $1 AND b = $2 ORDER BY created_at DESC` | `(a, b, created_at DESC)` — equality first, then sort |
| Keyset list `WHERE id < $1 ORDER BY id DESC` | Primary key, or partial `(id DESC) WHERE deleted_at IS NULL` |
| `WHERE status = 'pending'` on a mostly-done table | Partial `(created_at) WHERE status = 'pending'` |
| `name ILIKE '%x%'` | `CREATE EXTENSION pg_trgm;` + `GIN (name gin_trgm_ops)`; the term has at least 3 letters or digits in a row, or Postgres scans the table |
| `WHERE payload @> '{"k": "v"}'` | `GIN (payload jsonb_path_ops)` |
| Soft-delete table | Every normal index partial: `WHERE deleted_at IS NULL` (D11) |

Every index slows writes and uses disk. Add one for a real query, not "just in case".
Remove an index that `pg_stat_user_indexes.idx_scan` shows as unused.

## Common fixes

- N+1 → one `= ANY($1)` query (D09).
- `OFFSET 10000` → keyset pagination (D10).
- `count(*)` on a large table for every list page → drop the total, or use an estimate.
- `SELECT *` → select only the columns the model needs.
- Function on an indexed column (`WHERE lower(email) = $1`) → expression index `(lower(email))`
  or store the normalized value.
- Large aggregation for reports → materialized view refreshed by a job, or a summary table.

## Write-heavy tables

Unindexed columns, `fillfactor`, autovacuum, and the one-query hot path: `schema-design.md` §4.

## Connection pool

`DB_MAX_CONNECTIONS` (default 10) per API instance. Total across instances, plus jobs, plus
test runs, must stay below Postgres `max_connections`. Long transactions hold a connection;
keep them short (D03).
