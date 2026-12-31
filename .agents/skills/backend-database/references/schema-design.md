# Schema Design

Read this before you write the migration of a new table or a big schema change. It extends D02,
D07, D11, and D13. The result of the check goes into `docs/modules/<module>/data.md`.

## 1. Normalization check

Target: BCNF, or 3NF when BCNF costs a table that nothing reads. Fill one row per table:

| Table | Determinants (keys) | Check | Form |
|---|---|---|---|

Ask these questions:

1. A column holds a list, an array, or JSON of values you filter on → move them to a child
   table, one row per value (1NF). Example: permission keys are rows, not a `TEXT[]`.
2. A column depends on part of a composite key → move it to its own table (2NF).
3. A column depends on a non-key column → move it (3NF). Example: a Division name does not
   belong in the Account table.
4. A value can be computed from other columns → do not store it (for example a `slug` copied
   from `name`).

Allowed denormalization. Write the reason in the migration header comment:
- A snapshot that must not change later: the price at sale time, or `expires_at` made from a
  policy that can change.
- A counter that SQL updates atomically (D08).
- A reporting summary table that a job fills.

Other rules:
- Split a 1:1 table only when the two parts have a different lifecycle, a different permission,
  or a different read path. A 1:1 split is not a normal-form rule and it adds a join.
- A list owned by code (an enum, permission keys) stays `TEXT` with a format `CHECK`. A mirror
  table goes stale. Add a catalog table only when the database must enforce the foreign key.
- `JSONB` only for data with no fixed shape that you never filter by field.

## 2. Column and constraint conventions

| Need | Use |
|---|---|
| Id | `UUID`, made with `Uuid::now_v7()` in Rust (D07) |
| Time | `TIMESTAMPTZ` |
| Client IP | `inet` |
| Status | Postgres `ENUM`; the down migration drops the type (D01) |
| Normalized text (email) | store the normalized value and add `CHECK (email = lower(email))` |
| Client text | length `CHECK (char_length(x) BETWEEN a AND b)` on every column |
| Format | `CHECK` for a key format or a hash prefix |
| Counter | `SMALLINT` or `INT` with `CHECK (x >= 0)` |
| Time order | `CHECK (expires_at > created_at)` and similar |
| Foreign key | `RESTRICT` by default; `CASCADE` only for rows that live and die with the parent |

- A unique rule on a function of a column is an expression index: `UNIQUE (lower(name))`.
- Every FK has an index. A unique index that starts with the FK column already covers it (D02).
- Name every constraint and index (D13).

## 3. Writes and time

- Compare time with the database clock (`now()`), not with the clock of an API instance. Skew
  between instances can extend a session or a lock.
- Throttle a write with one conditional statement:
  `UPDATE ... SET last_seen_at = now() WHERE id = $1 AND last_seen_at < now() - interval '1 minute'`.
- A check that depends on a row lock names its lock order in the migration or module docs
  (D14). Example: the Account row, then its sessions.
- Lock a parent row with `FOR NO KEY UPDATE`. `FOR UPDATE` blocks every insert that points to it (L015).
- A table filled from a seed command uses `ON CONFLICT DO NOTHING`. Migrations hold no data.

## 4. Hot path and storage

- A lookup that runs on every request is one query with joins on primary keys. Add a statement
  count test for it (T09).
- Do not index a column that changes often (`last_seen_at`, a counter, a lock time). An update
  of unindexed columns can be HOT (heap-only) and creates less bloat.
- For a table with steady updates, set `fillfactor` (80 to 90) so HOT updates find room. Set a
  low `autovacuum_vacuum_scale_factor` (for example 0.05) on the table with steady churn.
- Do not add partitioning or a cache without a measurement (`performance.md`). A small table
  gains nothing from either. The owner plans partitions later, so decide the key now: a table that grows by time or by
  event names its future partition key in the header comment. PostgreSQL needs that key in the primary key and in each
  unique index.

## 5. Privileges

`apps/core-api/tests/it/schema_security.rs` reads the catalog and is the authority. `bun scripts/check-migrations.ts` tells you earlier.

For a table that holds identity or audit data, follow the pattern of the `audit_logs`
migration (S17). A table owner bypasses table privileges. Run migrations as an owner role and
run the API and worker as a role that owns nothing. List the grants per table in the module `data.md`.

- `REVOKE TRUNCATE` on the table from the application role `aksara_app`.
- `REVOKE DELETE` when the module never deletes rows (D11 "never"). Keep it for a table that a
  purge job cleans.
- Skip the revoke with a `RAISE WARNING` when the role does not exist (local and `#[sqlx::test]`
  databases). Add a grant test that runs where the role exists. It checks that the runtime role is
  not the table owner and that `has_table_privilege` matches the grants.
- Add a new table to its module grant test in the commit of its migration. The test lives in
  `apps/core-api/tests/it/`, so a module-scoped run does not show the gap.
- A new Tenant-owned table joins the deletion of a Lembaga and of an event, with its test. The lembaga module makes that
  fixture.
- Grant `UPDATE` to `aksara_app` only on the columns the service changes, never on the whole
  table. The grant test checks each column.

## 6. Migration split

One logical change per migration (D01). Order the migrations by foreign key. Create an enum in
the migration of its first table. The down script drops tables in reverse order, then the enum.
Run the revert round-trip (`SKILL.md` → Migration workflow).

## 7. A reference schema from another repo

A schema from another project is evidence, not a spec. Do not copy it.

1. For each table and column, ask: does this feature read or write it?
2. Keep an element only when the answer is yes. Normalize what you keep (section 1).
3. Write the decision for each dropped or changed element, with the reason, in the
   `Reference check` table of the module `data.md`. Name the source file and lines.
4. Do not add a term that `docs/product-context.md` does not have. Ask the user first.
