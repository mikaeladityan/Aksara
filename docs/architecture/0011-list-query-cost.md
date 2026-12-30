# 0011 List query cost

Status: Accepted 2026-12-30

## Context

ADR 0004 makes every list keyset-paged: the cost of a page does not depend on its depth. A probe on
Postgres 18 with 1 000 000 account rows found three other costs:

1. **Generic plan.** sqlx caches each list statement per connection. After 5 runs, Postgres may
   reuse a generic plan that does not see `q`. A search with no match then walks the whole sort
   index: 2 120 ms instead of 0.2 ms.
2. **Search shape.** With a custom plan, the planner either walks the sort index and filters each
   row, or reads the trigram matches and sorts them. The walk wins for a dense term (`mail`:
   2.9 ms vs 951 ms). The trigram read wins for a sparse or clustered term (`budi`: 151 ms vs
   520–3 486 ms). The planner picks the wrong one for clustered terms.
3. **Missing sort index.** `admin_accounts` has no B-tree index for the `name` and `created_at`
   sort keys, so each page sorts the whole table.

The connection-wide `statement_timeout` is 10 s (S22). A list request has no tighter bound.

## Decision

- **List read transaction.** Every list endpoint reads its page inside one transaction from
  `platform::db::begin_list_read`: `REPEATABLE READ, READ ONLY` (`Pool::begin_with`). The two
  statements of a hybrid search therefore read one snapshot. Its first statement sets two
  transaction-local values:
  `statement_timeout` = 5 s (`LIST_STATEMENT_TIMEOUT`) and `plan_cache_mode` =
  `force_custom_plan`. Both end with the transaction, so no pooled connection keeps them. A
  cancelled statement (SQLSTATE `57014`) maps to 504 `timeout` through `platform::db::app_error`.
- **Hybrid search.** A list query with `q` runs at most two statements:
  1. **Window walk.** Read the first `SEARCH_WINDOW` (5 000) rows after the cursor in sort order
     through the sort index. Inside the window, apply only a scope filter that leads that index
     (a Tenant or owner column); the Admin lists have none. Apply `q` and the other filters
     to those rows, then take `limit + 1`. If `limit + 1` rows match, this is the page.
  2. **Trigram read.** Otherwise, read every row that matches `q` and the filters through the
     trigram indexes (a `MATERIALIZED` CTE of `id` and the sort column), sort only those, and
     take `limit + 1`.

  Both steps start after the same cursor, sort by the same `(column, id)`, and read the same
  snapshot. Step 1 reads a prefix of the sort order, so its matches are the first matches of the
  whole list. The page is the same in both paths. The full row (joins, session counts) is read only for the page ids.
- **Scope of the hybrid.** The Admin accounts list. Divisions and Positions are bounded and not paged since ADR 0020.
- **One index per sort key.** Each `SortKey` of a list has a B-tree index on `(sort column, id)`, so the
  window walk and the plain page read one index range. An equality column that every query of the list
  filters on may lead. A unique sort column needs no `id`.
- **Contract.** Each list operation documents 504 `timeout` with `ErrorBody`. This is additive
  (H06).
- **BFF and frontend (planned).** The API error mapping keeps status 504 and code `timeout`. A list screen
  asks for a narrower search when the user searched, else it offers a retry. The query client does not
  retry a 504 `timeout`: a retry repeats a statement that already ran for 5 s.
- **Evidence.** Plan-shape tests prove the index use; an equivalence test proves the hybrid page
  equals a plain filtered and sorted read. Probe
  numbers from a dev machine compare variants only. They are not latency claims (T12).

## Consequences

- A list request costs one extra round trip for the transaction and the settings.
- A search page costs at most one window walk plus one trigram read. The trigram read grows with
  the number of matches, and the 5 s timeout bounds it.
- `SEARCH_WINDOW` is one constant. A change to it needs the probe again.
- A new list must use `begin_list_read`, the hybrid when it has `q`, and one index per sort key.
  `backend-database` and `backend-endpoint` state this rule.

## Revisit when

- One list passes 10 000 000 rows, or a trigram read passes 1 s in the staging probe: consider a
  search engine outside Postgres.
- Postgres changes how `plan_cache_mode` or row comparisons work.
