# 0004 Platform primitives

Status: Accepted 2026-12-30

## Context

Every module needs lists, money, idempotent writes, and a way to trace one request through the
BFF and the API. Without shared code, each module writes its own version, and the versions
drift. The first draft of the list references paired a user sort with an id-only cursor. That
pairing skips or repeats rows when sort values are equal.

## Decision

- **Request id.** The API keeps an inbound `x-request-id` only when it matches
  `^[A-Za-z0-9-]{8,64}$` (the BFF pattern). Otherwise it makes a UUID. The id is in the trace span
  and on every response (`platform::request_id`).
- **Request log.** One line per request with the route pattern, the status, and the time (`platform::access_log`).
- **Logs.** `LOG_FORMAT=json` in production, `pretty` in a terminal. `RUST_LOG` sets the filter;
  the default is `info`.
- **Health.** `/health` is liveness. `/health/ready` checks Postgres and Redis with a 2 s timeout
  each and returns 503 `service_unavailable` with no driver text. The result is cached for 1 s
  behind one mutex, so a flood of probes runs at most one check per second. Expose it only to
  the load balancer and the deploy.
- **Security headers.** Every API response has `nosniff`, `Cache-Control: no-store` (unless the
  handler sets one), `default-src 'none'; frame-ancestors 'none'`, and `no-referrer`. HSTS
  belongs to the TLS proxy.
- **Lists.** `platform::pagination`: keyset pagination over `(sort column, id)`, a `SortKey` enum
  whitelist, an opaque base64url cursor (≤ 512 characters) bound to its sort, and
  `CursorPage<T>` = `{ items, next_cursor }`. A cursor whose value type differs from the sort
  column (`SortKey::kind`) is 400. The cursor has no signature: it only selects rows
  that the same query, with its own filters and Tenant scope, already allows.
- **Money.** Whole rupiah in `i64` with `checked_*` arithmetic only. The shared type arrives with the
  first billing feature.
- **Idempotency (S11).** `platform::idempotency` + the `IdempotencyKey` extractor. The claim, the
  effect, and the stored response share one transaction. The fingerprint covers the operation
  name and the body. A duplicate waits at most 1 s on the first request's lock, then gets 409,
  so duplicates cannot drain the pool. Rows live 24 h; an hourly schedule deletes older rows.
- **Frontend.** `packages/web-core` holds the list query helpers and `CursorPage<T>`. The idempotency key
  is one key per form instance (`frontend-forms`).

## Consequences

- `next_cursor` is a string, not a UUID. Clients pass it back unchanged.
- Every sort column is `NOT NULL` and needs a `(column, id)` index.
- `idempotency_keys` has no Tenant column yet. The Portal design adds it before the first S11 endpoint.
- `platform::rate_limit` counts per account or per client IP. Behind the BFF every request has the
  BFF's address, so the IP comes from a header that only the BFF secret makes trusted (S15).

## Revisit when

- A screen needs a total count or page jumps (keyset has neither).
- A list must sort on a nullable column.
- The product needs more than one currency.
