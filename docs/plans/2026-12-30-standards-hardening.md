# Plan: Harden the backend, database, and frontend standards

Date: 2026-12-30 · Branch: `feature/foundation` · Tier: Full, one track
Status: done 2026-12-30. Revision 2 was approved by the user after a wider research.
Modules: none. Order: after `2026-12-30-platform-sop.md`, before MFA.

## Discovery

### Problem and impact

The owner asked if the rules are strict, follow best practice, and are ready for production, also for a frontend
framework that the owner has never used. An audit on 2026-12-30 says: not yet.
Success signal: a builder copies a working example, and a script refuses a migration that breaks a rule.
Not in scope: product screens, MFA, the account follow-up of the platform SOP plan.

### Findings

| # | Area | Finding | Evidence |
|---|---|---|---|
| F1 | DB | No script checks a migration. Most D rules depend on review | `rules.md`, column "Enforced by" |
| F2 | DB | Text columns without a length `CHECK`: `audit_logs.action`, `outbox_jobs.queue`, `outbox_jobs.last_error` | the migrations of 2026-12-30 |
| F3 | DB | Two `CHECK` constraints of `idempotency_keys` have no name (D13) | `20261230100002` |
| F4 | DB | `admin_divisions`, `admin_positions`, `admin_position_permissions`, `admin_accounts`, and `admin_sessions` give `UPDATE` on the whole table. The rule asks for columns | `20261230110000` to `20261230110002` |
| F5 | DB | No rule for a lock timeout during a migration, and none for Row Level Security | grep |
| F6 | BE | Index and slice access can still panic (`items[5]`). G01 does not cover it | `Cargo.toml` lints |
| F7 | BE | The skills name code that does not exist: a `Money` type, `seed_full_tenant`, `modules/members/repository.rs`. `deny.toml` and one migration comment name removed parts | grep over docs and code |
| F8 | FE | `use:enhance` is deprecated in Svelte 5.63. The gate runs with `--fail-on-warnings`, so it fails | probe |
| F9 | FE | The hook types moved to `@sveltejs/kit/hooks`. No skill says so | probe |
| F10 | FE | A 401 or 403 of a `/bff/*` call inside `+page.ts` becomes a 500 page. No skill maps it | probe |
| F11 | FE | No complete example exists, and no frontend code exists to copy | `ls` of the skill folders |

The frontend probe was one list with a table, a form, and a `/bff/*` route, built from the skill text. It type-checked and built
after F8 and F9. No session, no key, a wrong input, and a foreign origin were refused. 200 mixed requests showed no data to a
request without a session. Not probed: CSP, a real browser, shadcn-svelte components, accessibility.

RLS probe on PostgreSQL 18, role `aksara_app`, 200 000 rows, 5 Tenants:

| Case | Result |
|---|---|
| No Tenant set | 0 rows |
| Tenant set, query without a filter | rows of that Tenant only |
| Insert or update for another Tenant | refused, or 0 rows |
| Same connection after the transaction | 0 rows: the setting ends with the transaction |
| Page of 21 rows | index scan; the policy value is computed once |
| Superuser | sees everything: RLS does not apply |

### Research of 2026-12-30

Three read-only researches compared the rules with official docs, public repos, and articles: backend, database with security
and law, frontend. Each gap was checked against the repo. "Probe" means a scratch program ran it.
Checked again in this session: R1, R3, R5, R7, R9, R15 to R17.

| # | Area | Gap | Source |
|---|---|---|---|
| R1 | BE | No log line per request: tower-http logs answers at DEBUG, the filter is `info`. The alerts of `operations.md` have no data. 401, 403, and 429 leave no trace | <https://sre.google/sre-book/monitoring-distributed-systems/>, OWASP ASVS 5.0 16.3.2 |
| R2 | BE | A panic message goes to stderr through the default hook. `app-and-state.md` says that it never reaches the log | <https://doc.rust-lang.org/std/panic/fn.set_hook.html>, probe |
| R3 | BE | The API stop has no upper limit. One half-sent header kept it alive for 75 seconds | <https://github.com/tokio-rs/axum/pull/3478>, probe |
| R4 | BE | No rule for a cancelled request: steps after `commit()` can be skipped, and a 504 can follow a stored change | <https://github.com/tokio-rs/axum/issues/2610> |
| R5 | BE | The job template sets no timeout and no panic capture | <https://docs.rs/apalis/latest/apalis/layers/trait.WorkerBuilderExt.html> |
| R6 | BE | Clippy can enforce G06, C01, C05, and H03, which depend on review today | <https://doc.rust-lang.org/clippy/lint_configuration.html> |
| R7 | BE | No release profile: an integer overflow wraps silently in production | <https://doc.rust-lang.org/cargo/reference/profiles.html> |
| R8 | BE | Ids of a Tenant, an event, and a participant share one type | <https://rust-lang.github.io/api-guidelines/type-safety.html> |
| R9 | DB | Audit rows have no Tenant, actor type, or request id. The Account update stores name and email in a row that is never deleted | UU 27/2022 Pasal 42–43, OWASP ASVS 5.0 16.2.1 |
| R10 | DB | The text order depends on the operating system. An OS upgrade can break a text index | <https://www.postgresql.org/docs/18/locale.html> |
| R11 | DB | `SET NOT NULL` scans the table under a lock. PostgreSQL 18 has `NOT NULL … NOT VALID`. A failed `CONCURRENTLY` leaves an invalid index | <https://www.postgresql.org/docs/18/sql-altertable.html>, <https://www.postgresql.org/docs/18/sql-createindex.html> |
| R12 | Law | PP 33/2026 implements UU 27/2022 and is in force on 2027-01-16. No document names it | <https://www.datahukum.com/peraturan/PP_33_Tahun_2026.html> (a third-party copy) |
| R13 | Law | Data of a child is specific personal data. Our coverage list names health and finance only | <https://pasal.id/peraturan/uu/uu-no-27-tahun-2022/pasal-4> |
| R14 | Law | No breach runbook, no way to serve a request of a data subject, no processing record, no repeat of deletions after a restore | UU 27/2022 Pasal 30, 32, 46; PP 33/2026 |
| R15 | FE | The documented `QueryClient` splits into two caches: the layout makes a new client on each reload, the provider keeps the first | <https://svelte.dev/docs/kit/load>, `QueryClientProvider.svelte` 6.4, probe |
| R16 | FE | Superforms reloads every `load` after a save by default, against FD05 | `superForm.js` 3.1, line 25 |
| R17 | FE | Query repeats a 403 and a 504 three times in the browser | `query-core/src/retryer.ts` |
| R18 | FE | No `handleError`: an `ApiError` of 409 and wrong input both answer 500 | <https://svelte.dev/docs/kit/hooks>, probe |
| R19 | FE | A filter change moves the focus to the page body | `GotoOptions.reset`, probe |
| R20 | FE | A strict CSP blocks style attributes, and Zod triggers an eval report | <https://cheatsheetseries.owasp.org/cheatsheets/Content_Security_Policy_Cheat_Sheet.html>, probe |
| R21 | FE | Not named: `src/env.ts`, page titles, `createContext`, `$state.raw`, `<svelte:boundary>`, `refreshAll`. Wrong: `#lib/...` without `.ts`, `render` without `await`, `return { search }` that drops the form | <https://svelte.dev/docs/kit/migrating-to-sveltekit-3>, probe |
| R22 | FE | adapter-node limits a body to 512 KB, so a 5 MB import fails. No health route, no JSON log, no client error report, no notice of a new version | <https://svelte.dev/docs/kit/adapter-node> |

Password blocklist and a key id per encrypted secret (NIST SP 800-63B-4, OWASP ASVS 5.0 11.1) touch the parked MFA files. They join
the MFA work, not this plan.

**Not adopted, on purpose:** OpenTelemetry, problem JSON (RFC 9457), ETag, API versions in the URL, a coverage quota, fuzzing,
a database per Tenant, encrypted name columns, hash-chained audit rows, partitions before a measurement, pgaudit, remote functions, async Svelte,
CSRF tokens, Storybook, an i18n library. Each one costs more than it gives for one server and one language. Triggers to look
again: a second service, a public API, or a customer contract that asks.

### Decisions of the owner (2026-12-30)

- Q: Fix all gaps before MFA? → A: yes, backend, database, and frontend.
- Q: Who collects the consent of a parent for imported pupils? → A: the Lembaga. It states this at the import, and Aksara stores who,
  when, and which text version. A lawyer confirms it.
- Q: How much data may a total loss cost? → A: 1 minute, back within 1 hour. The owner plans a load balancer and partitioned
  tables later. (A load balancer does not protect the database: the backup does.)
- Q: How long does the audit history stay? → A: 2 years.
- Q: Row Level Security for Tenant-owned data? → A: yes, as a second protection. The query filter (S09) stays.

## Design

### D1. Migration checker

`scripts/check-migrations.ts` reads every `*.up.sql` and fails with the rule id. It reads the final state over all
files, so a later migration can repair an older one.

| Check | Rule |
|---|---|
| Each table has a delete strategy in its header comment, a primary key, and `created_at` | D11, D07 |
| Each `TEXT` column has a `CHECK` that names it | schema-design §2 |
| Each constraint has a name. No `VARCHAR`, `TIMESTAMP` without zone, `FLOAT`, `REAL`, `MONEY`, or `SERIAL` | D13, D07 |
| Each foreign key has `ON DELETE` and an index that starts with its columns | D02 |
| `CASCADE` has a reason in a comment | schema-design §2 |
| Runtime grants are present; `UPDATE` names its columns; no `TRUNCATE` | S17 |
| `tenant_id` is `NOT NULL`, leads each unique index, and the table has RLS `ENABLE` and `FORCE` with a policy | S09, D16 |
| `DROP`, `RENAME`, `SET NOT NULL`, or a type change has a `-- D15:` line that says why the running release still works | D15 |
| Each up file has a down file | D01 |

It cannot judge normalization or whether an index serves a real query. Those stay in the review.

### D2. Row Level Security

- `platform::db::begin_tenant(pool, tenant_id)` opens a transaction and sets `app.tenant_id` for that transaction only. Every
  query on a Tenant-owned table runs in it.
- Policy: `tenant_id = (SELECT nullif(current_setting('app.tenant_id', true), '')::uuid)`, with `FORCE`.
- The API and the worker refuse to start in production when their role is a superuser, has `BYPASSRLS`, or owns the tables. In
  development they run `SET ROLE aksara_app` on connect, so a missing filter shows early.
- A job across Tenants loops over the Tenants, one transaction each. No runtime role gets a bypass.
- The Tenant tests (T10) add one query without a filter and expect no foreign row.
- New: rule D16, ADR 0019. The first Tenant-owned table comes with the Portal, so no table changes now.

### D3. Migrations

One new migration repairs F2 to F4. The old files stay as they are (D01). New rule D17: a migration sets
`lock_timeout` (5 seconds), so it fails instead of blocking the API. A large table gets its `CHECK` with `NOT VALID`,
then `VALIDATE` in a second migration.

### D4. Backend

- Lints `indexing_slicing` and `string_slice` as `deny` outside tests. The code changes to `get`, iterators, or patterns.
- Each false name of F7 is corrected, or marked `planned` with the first user. `check:refs` learns to check
  `platform::<module>` names against `crates/platform/src/`.

### D5. Frontend

- A complete example in `.agents/skills/frontend-dev-flow/templates/`: hooks, session, permission, error mapping, layouts, one list
  with URL state and table, one form in a sheet, the `/bff/*` route, and its tests. It has its own `package.json`.
- `scripts/check-frontend-template.ts` copies it to a cache folder, installs, type-checks, tests, and builds it. It runs when the
  template or a frontend library version changes.
- Before it counts as an example, it passes in a real browser: hydration, keyboard, 390 and 1280 pixels, both themes, a
  strict CSP, and no console error. shadcn-svelte supplies the sheet, the dialog, and the fields.
- Error mapping: a failed `/bff/*` call in a load becomes `redirect` to the sign-in for 401, `error(403)` or
  `error(404)` for these, and the generic page for the rest. In the browser, the query layer does the same.
- The skills use `{@attach fromAction(enhance)}` and `@sveltejs/kit/hooks`. ESLint refuses `use:`.
- A page `docs/conventions/svelte-guide.md` for a person who is new to SvelteKit: the request path, which file runs where, runes in
  one page, and the ten most common mistakes with the rule id.

### D6. Request log, panic, stop, and cancel (R1 to R7)

- One INFO line per request: method, matched route (never the raw path of an id), status, and `latency_ms`. Denials are WARN.
- A panic hook writes the location through `tracing` and leaves the message out.
- The API stops at the latest 10 seconds after its request timeout. Every 401 has `WWW-Authenticate: Bearer`.
- New rules: C07 (each `.await` can be the last one; a needed effect goes into the transaction or the outbox; a 504 means "unknown
  result", see DS-M07), J12 (each queue has a timeout and catches a panic), G17 (ids that travel together have own types, from the
  first Tenant table on), T13 (property tests for cursors, CSV, and scores).
- Release profile: `overflow-checks = true` and line tables for a useful backtrace.

### D6a. Ready for several servers

The owner plans a load balancer and partitioned tables. The rules say so now; nothing is built for it.
- An API process keeps no state that another process needs. A limit in memory (Argon2, previews, streams) protects one process and
  says so. A shared limit lives in Redis or PostgreSQL. Schedules run once (J09).
- A table that will grow by time or by event (audit, answers) names its future partition key in its header comment. PostgreSQL needs that
  key inside the primary key and each unique index, so the design decides it early. Partition only after a measurement.

### D7. Audit and privacy (R9, R12 to R14)

- The retention schedule deletes audit rows after 2 years, in batches, with a role that may do only this (S17).
- `audit_logs` gets the nullable columns `tenant_id`, `actor_type`, and `request_id`.
- New rule S28: an audit row of a participant holds ids and names of fields, never the value of personal data.
- `docs/product-context.md` names PP 33/2026 and child data. The coverage list and the source list of the discovery follow.
- New page `docs/conventions/privacy.md`: data classes, purpose, retention, recipients, consent record, requests of a data subject, and
  the breach runbook. Each legal row says "a lawyer confirms this".
- `operations.md`: deletions repeat after a restore, the settings of the web app, slow-query log without values, logs off the server.

### D8. Frontend corrections (R15 to R22)

The example (D5) is built with these from the start, and each skill text follows the example: one `QueryClient` per tab, no reload after a
save, a retry only for a lost network, `handleError` with a typed `App.Error`, the focus kept, `src/env.ts`, a CSP that works, page titles,
and the file extension in each `#lib` import. The browser run checks R15, R16, R19, and R20 with a test each.

## Tasks

| # | Track | Layer | Files | REQUIRED SKILL | Rules | Verification | Depends |
|---|---|---|---|---|---|---|---|
| T1 | main | scripts | `scripts/check-migrations.ts` with its test | `backend-database` | D01, D02, D07, D11, D13, D15, S09, S17 | script tests, red first; it reports F2 to F4 | – |
| T2 | main | migration | `apps/core-api/migrations/` (one pair for F2 to F4, one for the audit columns), `crates/platform/src/audit.rs`, grant tests | `backend-database`, `backend-testing` | D13, D17, S02, S17 | the checker is green; revert round trip; grant and audit tests | T1 |
| T3 | main | platform | `crates/platform/src/db.rs`, start check in the API and the worker, `.env.example` | `backend-database`, `backend-testing` | D16, S09, C04 | RLS tests on a scratch table, red first | T2 |
| T4 | main | runtime | `apps/core-api/src/{app,main}.rs`, `crates/platform/src/{config,error,request_id}.rs` | `backend-dev-flow`, `backend-testing` | C06, C07, S03, H05 | tests for the log line, the panic hook, the stop limit, and the header, red first | T3 |
| T5 | main | lints | `Cargo.toml`, `clippy.toml`, the files that the lints name, `deny.toml` | `backend-dev-flow` | G01, G06, C01, C05, H03 | clippy and the tests of the changed modules | T4 |
| T6 | main | docs | ADR 0019, backend rules and references, F7, job template, `scripts/check-agent-refs.ts` | `backend-dev-flow`, `backend-database`, `backend-jobs` | D16, D17, C07, J12, G17, T13, S28 | `bun run check:refs`, script tests | T5 |
| T7 | main | docs | `docs/conventions/{privacy,operations}.md`, `docs/product-context.md`, discovery references | `feature-discovery` | S28 | `bun run check:refs`; every legal row has an article and a source | T6 |
| T8 | main | template | the frontend example and its check script | `frontend-dev-flow`, `frontend-ui`, `sap-fiori`, `frontend-testing` | FA, FD, FF, FS, FU | check, test, build, and a browser run with screenshots | – |
| T9 | main | docs | the frontend skills and rules, `eslint.config.js`, the Svelte guide | `frontend-dev-flow` | F8–F11, R15–R22 | `bun run lint:web` tests, `bun run check:refs` | T8 |
| T10 | main | wiring | `AGENTS.md`, `branch-finish`, CI, `POLICY.md` | `branch-finish` | – | full gate on a clean export of the head commit | T7, T9 |

- The parked MFA code stays out of every commit. T5 touches only committed files; MFA files get the same lints when MFA
  continues.
- The MFA migration (`20261230120000`) is not committed. It must pass the checker before its commit.
- The database collation (R10) changes a new database only. `AGENTS.md` gets the new `createdb` line; the owner's local database stays.

## Ownership

| Track | Owner | Worktree / branch | May write | Must not write |
|---|---|---|---|---|
| main | main executor | `feature/foundation` | the files of the tasks | the parked MFA files, `apps/admin-web/src/` |

## Execution Context

- Execution mode: `1` (Full execution)
- Session environment: `Env: local-dev · Harness: cli`
- Transport: `inline`
- Doc reviewer: `none`
- Main executor: Claude Code, this session (user)
- Parallel executors: `none` (one track)
- Code reviewer: Codex CLI, `gpt-6-luna`, effort high (user), read-only, until APPROVED
- Finish: commit on `feature/foundation`; no merge
- GitHub tracking: `no` (no remote)
- UAT: `n/a — no product screen changes`
- Team mode: `solo`
- Contract SHA: `n/a`

## Ledger

| Stage | Task | Agent:model | Commit in → out | Command | Exit | Evidence |
|---|---|---|---|---|---|---|
| Build | T1 | Claude Code | `63ec308` → `66b5481` | `check-migrations` tests | 0 | red first; it found F2 to F4 |
| Build | T2, T3 | Claude Code | `66b5481` → `fe79bba` | platform and grant tests, revert round trip | 0 | plus the catalog test `schema_security.rs` |
| Build | T4, T5 | Claude Code | `fe79bba` → `c22e5c1` | clippy, 397 tests | 0 | half-sent request, panic hook, and log line tests |
| Build | T6, T7 | Claude Code | `c22e5c1` → `c38115d` | `check:refs` | 0 | ADR 0019, `privacy.md`. PP 33/2026 not read at an official source |
| Build | T8 to T10 | Claude Code | `c38115d` → `cd3ac93` | `check:template`, `lint:web` | 0 | 45 browser checks; the two old cache mistakes put back turn it red |
| Gate | full, clean export | Claude Code | `ff34c6d` | the commands of `AGENTS.md` | 0 | one failure (`bun test` read the example), fixed in `cd3ac93` |
| Review | rounds 1, 2 | Codex `gpt-6-luna` high | `cd3ac93`, then the delta | `codex exec -s read-only` | APPROVED | `docs/reviews/2026-12-30-standards-hardening-code-r1.md`, `r2.md` |

## Record

UAT: n/a — no product screen changes
Lessons: L002
