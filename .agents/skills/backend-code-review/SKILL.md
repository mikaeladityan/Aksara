---
name: backend-code-review
description: 'Review Rust backend code (apps/core-api, crates/) against the backend rule IDs; report findings by severity with file:line and a fix. Use for "review backend", a diff, branch, or snippet, and as the backend code review gate. Not for frontend code.'
---

# Backend Code Review (Gate)

This is a **fixed gate** at the end of a backend feature. Another model family runs it
(flow §7). An `APPROVED` CODE review verdict closes the gate; it does not wait for the user
(flow §5). Open high or medium findings at the review cap stop the work for the user.

## Modes

- **Pending change** — `git diff` and `git diff --staged` (or `git diff <base>...HEAD` for a branch).
- **Files** — the files the user names, plus the module files they depend on.
- **Snippet** — only the pasted code; say which rules could not be checked without context.

The gate review of a feature runs in the plan's `Code reviewer`, a different model family
(`.agents/prompt-review.md`). A self-review never closes the gate. If you review code you wrote,
say that it is a self-review, and be stricter, not looser.

## Procedure

1. Read `../backend-dev-flow/references/rules.md` (the index). Open a detail file in
   `../backend-dev-flow/references/rules/` only for rules you need to confirm.
2. Confirm the earlier gates actually ran. Flag as 🔴 if visibly skipped:
   - `backend-security-review` for route, SQL, upload, or job changes;
   - tests for each changed service method and endpoint (T01, T02);
   - concurrency, idempotency, N+1, and Tenant tests where they apply (T07–T10).
3. Check the diff against the high-miss table below, then against the rest of the catalog.
   Also check reuse and readability (`AGENTS.md` → Coding guidelines 3–4): new code that
   duplicates a `platform::` primitive or another module, and names that do not match the domain
   terms in `docs/product-context.md`. Search for an existing version with Grep, or
   `codegraph query <name>` when you have a shell (`docs/conventions/discovery.md` §1).
4. Run the tool checks that are cheap and decisive.
   A read-only cross-family reviewer (the code review gate, flow §7) does not run them
   (`.agents/prompt-review.md` rule 6): the author runs them and puts the output in the review
   spec. The reviewer reads that evidence.
   ```bash
   cargo clippy --workspace --all-targets -- -D warnings
   bun .agents/skills/backend-verify/scripts/check-backend-rules.ts --candidates   # A01–A04, A06, D04; review-only lines included (G01 is clippy's job)
   # Scans the whole backend: skip in Snippet mode; in Pending-change mode keep only hits in changed files.
   ```
5. Write the report in the format below. Cite the rule ID in every finding.

## High-miss checks

| Rule | Check | 🔴 when |
|---|---|---|
| S01 | Every protected handler starts with `actor.require(..)?` | A handler has no `require` and no "public" comment |
| S27 | A choice from another module comes from an options endpoint with `id`, `label`, `hint` | The task needs the read key of another module; an options answer holds more; the save trusts the id |
| H08 | `x-permission` equals the `require` call | Missing or different |
| S02 | Every mutating service method writes `audit::record` in its transaction | Mutation without audit, or audit outside the transaction |
| D03 | Two or more writes in one transaction | Sequential writes on the pool |
| E03 | Unique/FK/check violations mapped to business variants | Constraint error reaches the client as 500 |
| E02 | No `From<sqlx::Error> for AppError` | Present |
| A02 | No cross-module repository/model/table access | Present |
| A04 | Handler has no business logic; service has no `axum` | Violated |
| H01 | `#[utoipa::path]` lists security and every error status | Missing 401/403/404/409/422 that the handler can return |
| H02 | `ValidatedJson` + `deny_unknown_fields` | `Json<T>` input, or DTO without the attribute |
| H03 | `ValidatedPath` / `ValidatedQuery` | Raw axum `Path<T>` or `Query<T>` in a handler (plain-text rejection) |
| D09 | No `.await` on a query inside a loop | Present |
| D11 | Soft-delete table: reads filter `deleted_at IS NULL`, indexes partial, retention registered | Any part missing |
| J02/J03 | Jobs after a DB change use the outbox in the same transaction; handlers idempotent | Redis push inside or right after a transaction; handler unsafe to repeat |
| G01–G04 | Clippy clean | Any clippy error |
| T01/T02 | Tests per method / per endpoint incl. 401 and 403 with `app.admin_token(..)` (an authenticated-only endpoint: 401 and own-row scope, no 403) | Missing |
| S09 | Tenant-owned table and query scoped to the actor's Tenant | `tenant_id` nullable, no composite FK, a query without `tenant_id`, or Tenant read from path/query/body |
| S10 | Server computes money, status, owner, and timestamps | A request DTO carries a price, total, discount, status, owner, or `tenant_id` |
| S11 | `Idempotency-Key` on money, quota, document, or side-effect POSTs | Missing without an approved S11 exception row (`rules/security.md` → S11 exceptions), or the key is stored outside the effect's transaction |
| S12 | Amounts > 0, `checked_*` arithmetic, refund ≤ paid | Unchecked `+`/`*` on money, `saturating_*`/`wrapping_*`, float money, or no range check |
| S13 | Posted records are immutable; corrections are reversals | UPDATE/DELETE on a posted record, or a client-set `posted_at` |
| S14 | Sensitive actions have a dedicated permission, reason, and before/after audit | Reused generic permission, no reason, or self-approval possible |
| S15 | Abuse-prone endpoints rate limited per account and IP | No limit, or the response reveals that an account exists |
| S16 | Webhook HMAC, timestamp, unique event id, provider re-read | Any check missing, non-constant-time compare, or "paid" from a redirect |
| S17 | `audit_logs` append-only by DB grants | Migration grants UPDATE, DELETE, or TRUNCATE to the app role |
| S18 | Export permission, cap or job, audit, formula escaping | Any part missing |
| S19 | Upload size, magic-byte type, random name, private storage, signed URL | Any part missing, or user content served inline with its own type |
| D12 | State change is one conditional UPDATE, or a locked check-then-act in one transaction (D14); `rows_affected` checked; `version` for every edit | Read status without a lock then plain UPDATE, or `rows_affected` ignored |
| D15 | The running release still works after the migration | A rename, a drop, or `NOT NULL` on a column that the running release writes or reads |
| C06, J11 | A stream ends; a dead run ends | A stream without a limit, a session check, or an end at shutdown; a status `running` that nothing ends |
| D13 | Each invariant has a `CHECK`/`UNIQUE`/partial `UNIQUE` | Service-only check |
| D14 | Check-then-act in one transaction with `FOR UPDATE` or one statement | Read and write in separate transactions, or locks not in id order |
| T07 | ≥ 10 parallel calls assert the invariant for money, quota, status | Missing |
| T08 | Idempotency tests: replay, reused key 422, parallel one effect | Missing for an S11 endpoint |
| T09 | Statement count equal for 1 and 20 rows (`count_queries`) | Missing for a list or detail method |
| T10 | Tenant B gets 404 and an empty list for Tenant A's data | Missing for a Tenant-owned endpoint |
| T11 | One test per Abuse cases row in the module README | A row without a test |
| T12 | k6 correctness has no latency thresholds; perf only on VPS/staging | Latency threshold in `tests/k6/correctness/`, or perf aimed at local or production |

## Report format

````markdown
# Code Review — <scope> (<mode>, self-review: yes/no)

## 🔴 Critical (must fix)
### 1. <short title> (<rule ID>)
`path/to/file.rs:42`
Problem: <what is wrong and the concrete consequence>.
Fix:
```rust
<corrected code>
```

## 🟡 Should fix
### 1. ...

## 🟢 Nits
### 1. ...

## ✅ Good
- <specific things done well, max 3>

Gates: security review <ran / not applicable / MISSING>, tests <present / MISSING>, clippy <clean / N errors>.
Coverage: the report block of `../backend-dev-flow/references/rules/owasp.md`, by exception: the three integrity lines, the `Checked, not found:` line, and one line per found or n/a item.
````

No findings → write "No issues found", list the rules checked, and the gate status line.
Keep findings actionable: each one has a location, a rule, a consequence, and a fix.
