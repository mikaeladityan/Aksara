---
name: backend-verify
description: 'Required gate before you call backend work done: fmt, clippy, tests, cargo deny, .sqlx check, OpenAPI regeneration, frontend type check; report results as they came out. Use before "done", "selesai", a push, or a PR, even for a one-line change, and for "CI lolos?". Task work runs the module tests only.'
---

# Backend Quality Gate

"Done" is valid only with output from commands run in this session. A one-line change can
break the OpenAPI contract or the `.sqlx` cache, and CI or the frontend would find it later.

## Bounded verification

- While working: run only the module's tests: `cargo test -p core-api <module>::`. Add
  `cargo test -p core-api --test it <module>_http::` when an endpoint changed. This is the task
  `Verification`. Never run the full suite here.
- At the end: run the full gate below once on the final code, in `branch-finish` §2 or O7.
  A task commit does not run it.
- After a small follow-up fix: rerun the steps whose inputs changed; keep valid evidence for
  the rest and say which evidence you reused.
- Documentation-only or skill-only changes: no build or app tests; check links and the diff.
  A PR of them still runs the `POLICY.md` item 2a script tests before the merge.

## Full gate (from the repo root; stop at the first failure and fix it)

One script runs the eight steps in order and stops at the first failure. For the `.sqlx`
step it uses an exported `DATABASE_URL`, else the value in `.env`. Exit codes: 1 = a
step failed, 2 = bad arguments or no `Cargo.toml`. `--only` and `--skip` do not combine.
Step `web` checks every package that depends on `api-client`: the web apps, `packages/web-core`, `packages/ui`.

```bash
bun .agents/skills/backend-verify/scripts/backend-verify.ts            # all steps
bun .agents/skills/backend-verify/scripts/backend-verify.ts --skip sqlx,deny,openapi,web   # name the irrelevant steps
bun .agents/skills/backend-verify/scripts/backend-verify.ts --only fmt,clippy,test         # a subset
```

| Step | Id | Command | Rule |
|---|---|---|---|
| 1 | `fmt` | `cargo fmt --all -- --check` (check only; run `cargo fmt --all` yourself when it fails) | G13 |
| 2 | `sqlx` | `cargo sqlx prepare --workspace [--check] -- --all-targets --all-features` (before clippy: with `SQLX_OFFLINE=true` a changed `query!` does not compile until `.sqlx` is regenerated). Before the gate, migrate the dev database with `SQLX_OFFLINE=true`. Restore `.sqlx` when prepare deletes files | D06 |
| 3 | `clippy` | `cargo clippy --workspace --all-targets -- -D warnings` | G01–G11, C02 |
| 4 | `test` | `cargo test --workspace` (Postgres must run; includes T07–T11) | T04 |
| 5 | `deny` | `cargo deny check` | S08, G15 |
| 6 | `openapi` | `bun turbo run openapi --filter=core-api`, then `git diff --stat apps/core-api/openapi.json` | H07 |
| 7 | `web` | `bun turbo run check --filter=...core-api` | H06 |
| 8 | `rules` | `.agents/skills/backend-verify/scripts/check-backend-rules.ts` (architecture checks; `backend-code-review` and CI run the same script) | A01–A04, A06, G16, H08 |
| – | – | `bun run check:migrations` when a migration changed; the test `schema_security` checks the same in the catalog | D01–D17, S17 |

When an ADR moves code paths, add a probe of the new path shape to `check-backend-rules.test.ts`.

Steps 2 (`sqlx`) and 5–7 may be skipped only when clearly irrelevant. State the reason in the report.

Integrity tests (races, idempotency, statement count, Tenant isolation, abuse cases: T07–T11)
are normal `#[sqlx::test]` tests. Step 4 (`test`) runs them. A missing T07–T11 test for a changed money,
quota, status, list, or Tenant-owned path is a gap; report it.

k6 is not part of this gate (T12). It writes to the dev database, so it runs only when the user
says yes. Tier 2 latency runs only on the VPS or staging. See `docs/testing/k6.md`.

## Fixing failures

| Fails at | Usual cause | Action |
|---|---|---|
| fmt | Not formatted | `cargo fmt --all`, rerun |
| clippy `unused_imports` | Unused re-export in `mod.rs` | Remove it (A01) |
| clippy `unwrap_used`/`expect_used` | Panic in non-test code | `?` + error variant (G01) |
| clippy `cast_*` | Lossy `as` | `From`/`TryFrom`, or a smaller source type (G04) |
| clippy `allow_attributes_without_reason` | Bare `#[allow]` | `#[expect(.., reason = "...")]` (G05) |
| test: connection refused | Postgres down / wrong `DATABASE_URL` | Fix the environment; never skip tests |
| test: `relation does not exist` | Migration missing or misnamed | Check `apps/core-api/migrations/` |
| sqlx check | `.sqlx` stale | `backend-verify.ts --only sqlx` (it loads `DATABASE_URL`; a bare `cargo sqlx prepare` from the root does not), commit `.sqlx/` |
| rules | A02 cross-module import | Call the other module's `XxxService` instead of its repository or model |
| cargo deny | Advisory, license, or source | Run `cargo deny check` on the base lock first; bump only the crates that this branch flags, in one commit. Bump the crate with `cargo update -p <crate> --precise <fixed>`; a plain `-p` update can keep the old version. Ignore only with reason + date in `deny.toml` |
| openapi | Path or schema missing | Handler not in `routes!`, or module not nested in `app.rs` |
| web check | Breaking contract change | Fix the web apps or restore compatibility (H06) |

Never "fix" the gate with `#[allow]`, `#[ignore]`, removed assertions, or relaxed lints (T05).

## Report

```
Backend verification:
- fmt ✅  clippy ✅  test ✅ (42 passed)
- .sqlx ✅ updated (2 new queries)
- cargo deny ⏭️ skipped — no dependency change
- openapi.json ✅ +1 path: POST /portal/orders/{id}/cancel
- web check ✅
```

If any step failed or could not run (toolchain missing, DB down), put that in the first line
and do not call the work done.
