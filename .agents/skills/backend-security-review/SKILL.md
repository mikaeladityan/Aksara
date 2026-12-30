---
name: backend-security-review
description: 'Backend security gate after the tests and before the code review: authorization, Tenant isolation, IDOR, SQL injection, N+1, validation, fraud and integrity (money, idempotency, races), data leaks, limits, secrets, cargo deny. Use when an endpoint is done or for "cek keamanan", "fraud", "race condition".'
---

# Backend Security Review (Gate)

**Fixed gate:** run it, record the findings, give each a disposition, and fix the accepted ones
test-first. It does not wait for the user (flow §5). It stops only for a flow §5 blocker, for
example a high finding the fix cannot close.

Position: implementation (module/endpoint + auth) → tests written → **security review** → code
review → verify.

Rules: S01–S28 (`../backend-dev-flow/references/rules/security.md`), D04, D05, D09, D10,
D12–D14, E04, H02, H03, H05, T07–T11. `rules/owasp.md` maps every OWASP item to these rules.

## Scope

Review the changed files plus every route of every touched module. A missing gate on an untouched
sibling route is still a finding. List the routes first:

```bash
grep -n '#\[utoipa::path' apps/core-api/src/modules/<module>/handlers.rs
grep -n 'routes!(' apps/core-api/src/modules/<module>/routes.rs
```

## Checklist

### 1. Authorization (S01, S05, S27)

- [ ] Every business rule (BR) of the module docs names at least one test. A rule with no test is
      not implemented; list the gaps before the walk.
- [ ] Every handler in `routes!` does one of these: extracts its route group identity (`actor: Actor`,
      or the session type that carries it, `AdminSession` on `/admin`) and calls `require` first;
      is authenticated-only with a comment (S01 exception); or is public with a comment saying so.
- [ ] Permission matches the action (read / write / delete), sub-routes included.
- [ ] The service scope-checks records with an owner (region, branch, user); out of scope → 404.
- [ ] Each protected endpoint has 401 and 403 tests (403 with a non-system token from
      `app.admin_token(..)`). An authenticated-only endpoint has the 401 test and an own-row scope
      test (another user's id → 404), and no 403 test.

### 2. SQL (D04, D05)

- [ ] No `format!`/concatenation into SQL. `QueryBuilder` values only through `push_bind`.
- [ ] `AssertSqlSafe` only on code-defined strings, with a comment.
- [ ] Dynamic `ORDER BY` columns come from an enum.
- [ ] `LIKE`/`ILIKE` input is bound; consider escaping `%` and `_` when exact matching matters.
- [ ] No query inside a loop (D09). N+1 is a DoS vector: 🔴 on public or list endpoints.
- [ ] Every list and detail method has the statement-count test (T09).

### 3. Input (H02, H03, S06)

- [ ] Bodies use `ValidatedJson<T>`; request DTOs have `deny_unknown_fields` and `#[validate]`
      limits on every string length and numeric range.
- [ ] Ids use `ValidatedPath<Uuid>`; queries use `ValidatedQuery<T>` with `#[validate]` ranges;
      page size is capped (D10). No raw axum `Path`/`Query` (H03).
- [ ] Global body limit unchanged. Uploads have their own limit (only after the upload body limit
      decision in `AGENTS.md`), a MIME check before parsing, and storage keys from
      `Uuid::now_v7()`, never from the filename.

### 4. Data exposure (H04, E04, S03)

- [ ] Responses are DTOs. No password hash, token, internal flag, or column the caller should not see.
- [ ] Error responses carry no DB messages, paths, or stack traces.
- [ ] Logs carry no tokens, passwords, `Authorization` headers, or request bodies.
- [ ] Audit payloads carry no secrets.

### 5. Configuration (S04, S07, S08)

- [ ] No secrets in code, tests, fixtures, or committed `.env` files. New env vars are in `.env.example`.
- [ ] Secret config values use `SecretString`.
- [ ] CORS origins are explicit.
- [ ] A guard on a database URL reads the parsed connect options, never the raw string. It
      refuses a URL without a host or a database.
- [ ] `cargo deny check` passes (new dependencies, advisories, licenses).

### 6. Jobs and integrations

- [ ] Job payloads are re-validated when the job starts.
- [ ] Cache/queue keys come from validated ids, never raw input.
- [ ] Outbound calls have timeouts (C04) and run outside a transaction (D03).

### 7. Tenant isolation (S09, T10)

- [ ] Every Tenant-owned table has `tenant_id NOT NULL`. References to Tenant-owned parents use
      a composite FK `(tenant_id, <ref>_id)`. Every repository query on it filters
      `WHERE tenant_id = $n` (S09).
- [ ] The Tenant comes from the actor (token or session), never the path, query, or body (S09, S10).
- [ ] Another Tenant's id returns 404, not 403 and not the record (S09).
- [ ] Unique indexes on natural keys include `tenant_id` (D13).
- [ ] A two-Tenant test covers detail, list, update, and delete (T10).

### 8. Fraud and integrity (S10–S19, D12–D14)

Apply every check that fits the change.

- [ ] Request DTOs carry ids, quantities, and user text only. The server computes price, total,
      discount, tax, balance, status, owner, `created_by`, and timestamps (S10).
- [ ] Every POST that moves money or quota, creates a financial document, or calls an external
      side effect requires `Idempotency-Key` (S11). A route without it needs an approved S11
      exception row in the module README and the guard tests that row names (security.md →
      S11 exceptions).
- [ ] The idempotency record is written in the same transaction as the effect. Replay, reused key
      (422), and in-progress key (409) behave as S11 states (S11, T08).
- [ ] Amounts and quantities are > 0 unless the type allows 0. Table `CHECK`s exist (S12, D13).
- [ ] Money arithmetic uses `checked_*` and returns an error on overflow. No wrapping, saturating,
      or float (S12).
- [ ] Refund ≤ paid, discount ≤ subtotal, one currency per Tenant (S12).
- [ ] No UPDATE or DELETE on a posted invoice, payment, refund, or quota movement; corrections
      are reversal entries. The server sets `posted_at` (S13).
- [ ] A closed period rejects new entries (S13).
- [ ] Discount above the limit, refund, void, quota adjustment, price change, and role or
      permission change each have a dedicated permission and a required reason (S14).
- [ ] An actor cannot approve their own request or grant a permission they do not hold (S14).
- [ ] The audit entry for a sensitive action holds before and after values, redacted (S14, S17).
- [ ] Migrations grant the app role only INSERT and SELECT on `audit_logs` (S17).
- [ ] Login, OTP, password reset, invitation, export, and message-sending endpoints are rate
      limited per account and per IP (IPv6 by /64). Their responses do not reveal whether an
      account exists (S15).
- [ ] A reused rate-limited check counts the new action's normal repeats and resets the limit on
      success.
- [ ] Webhooks verify the HMAC with a constant-time compare and a timestamp tolerance ≤ 5 min.
      They store the provider event id as unique; a replay returns 200 with no effect (S16).
- [ ] A payment is marked paid only from a verified callback or a provider API read (S16).
- [ ] Exports have a dedicated permission, a row cap or a job, and an audit entry. CSV/XLSX
      cells that start with `=`, `+`, `-`, `@`, tab, or CR get a `'` prefix (S18).
- [ ] Uploads check size per route, type by magic bytes, and use random names (S19, S06). They go
      to private storage and download through short-lived signed URLs (S19).
- [ ] State transitions are one conditional UPDATE with `AND status = $expected`, or a locked
      check-then-act in one transaction (`SELECT ... FOR UPDATE`, D14). Any other check-then-act
      is one conditional statement or runs in one transaction with `SELECT ... FOR UPDATE`.
      Rows lock in id order (D14). The code checks
      `rows_affected` or the locked status; a wrong state → 409 `invalid_state` (D12).
- [ ] After work done before a lock (slow hash, outbound call), re-check under the lock every
      field that work relied on (D14). Check the status, the lock, and a revision column.
- [ ] A create-once resource on an external API (a release, a tag, a bucket) uses the service's
      uniqueness error as its lock; a list retry is never a lock.
      Use a revision column that no side write changes.
- [ ] Concurrent edits use a `version` column; a stale version → 409 `stale_version` (D12).
- [ ] Every business invariant has a DB constraint as well as the service check (D13).
- [ ] Money, quota, and status changes have concurrency tests with N ≥ 10 parallel calls (T07).
- [ ] Each row of the module's Abuse cases table has a test (T11).

### 9. Identity, outbound calls, cost, surface (S20–S26)

- [ ] A route group accepts only its own token audience; another identity's token → 401, with a
      test per group (S20). No identity or role comes from a path, header, or body field.
- [ ] No request goes to a URL from a user, a Tenant setting, or a job payload without the host
      and scheme allowlist and the private-address block after DNS resolution (S21).
- [ ] The API and the worker build their pool with `platform::db::connect_runtime`
      (`acquire_timeout`, `statement_timeout`, `idle_in_transaction_session_timeout`; `migrate`
      excepted). Module errors map `Db` with `db::app_error`. Request DTOs cap array and string
      lengths; text search has an index (S22, D10). A list reads in `begin_list_read` and a list
      search runs the hybrid of ADR 0011 (D10). The 30 s request timeout in `app.rs` stays on.
- [ ] Third-party responses are typed, validated, size-capped, and re-checked before they change
      money, status, or permissions (S23, C04).
- [ ] No debug, test, or documentation route is served in production without auth; every route
      is in `openapi.json` (S24, H07).
- [ ] Passwords use `argon2id` in `spawn_blocking`. Tokens and API keys are stored hashed and
      compared in constant time. A credential change revokes other sessions (S25, C01).
- [ ] User values reach logs as `tracing` Debug fields (`?value`); header values reject CR and
      LF; redirects go to a fixed or allowlisted target (S26).

## Coverage report (always)

Check every row of `../backend-dev-flow/references/rules/owasp.md`, even when the change looks
unrelated. Fill its report block by exception. Write one line each for idempotency, race conditions,
and N+1. Write one `Checked, not found:` line for the OWASP rows, and one line per found or n/a item.

## Abuse-case walk

For every mutating endpoint in scope, write one line per question in the report.

1. The client sends a different price, amount, owner, Tenant, or status. Does the server
   ignore or reject it? (S09, S10)
2. The same request arrives twice, or 10 times in parallel. Is there exactly one effect?
   (S11, D12, D14, T07, T08)
3. A low-privilege actor calls it. Is it 403? Can the actor approve their own request?
   (S01, S14)
4. The id belongs to another Tenant. Is it 404? (S09, T10)
5. The amount is negative, zero, or huge. Is it 422, with no overflow? (S12, D13)
6. The target is a posted record. Is the edit refused? (S13)
7. The input is a CSV formula or a malicious file. Is it escaped or rejected? (S18, S19)

Every answer "no" is a 🔴 finding. Add each new abuse case to the module's Abuse cases table, so
T11 turns it into a test.

## Report format

```markdown
## Security Review — <module or change>
Routes reviewed: N (list)
### 🔴 Must fix
1. **<file>:<line> — <issue> (S01)** Risk: <what an attacker can do>. Fix: <specific change>.
### 🟡 Should fix
### Coverage (owasp.md)
<the report block from `owasp.md`, by exception>
### ✅ Checked, no issue
### Abuse-case walk
| Endpoint | 1 tamper | 2 repeat | 3 low-priv | 4 other Tenant | 5 amount | 6 posted | 7 file/CSV |
|---|---|---|---|---|---|---|---|
| POST /… | ok (S10) | 🔴 no key (S11) | ok | ok | n/a | n/a | n/a |
```

Every finding cites a rule ID. With no findings, say so in one line and list what was checked.
Write the evidence file `docs/reviews/<date>-<topic>-<track>-security.md` in every run shape
(`feature-execute` §4). Then continue with the fixes and the code review gate. Under the
`orchestrator`, a worker ends with `Outcome: checkpoint`.
