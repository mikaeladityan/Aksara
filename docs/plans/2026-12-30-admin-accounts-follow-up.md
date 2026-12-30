# Plan: admin-accounts follow-up

Date: 2026-12-30 · Branch: `feature/admin-accounts-follow-up` (flow §2.0) · Tier: Standard
Modules: [admin-accounts](../modules/admin-accounts/README.md), [admin-auth](../modules/admin-auth/README.md)

## Change brief

- The list comes from `2026-12-30-platform-sop.md` → After this plan. It is the last API work before the Admin screens.
- Today the Account form needs `admin_org:read` to show the Position choices. That breaks ADR 0017: one key finishes one task.
  Options endpoints close the gap (BR25).
- Today two operators can overwrite each other on one Account. Divisions and Positions already have a `version` (BR24).
- Five files are over the 500-line limit (G16). They split by responsibility, without a change of behavior.
- Each operation documents its key in the contract, and `packages/api-client` turns that into a typed map. The frontend then
  asks for an operation and never writes a key (FS12).
- Not in scope: screens, new keys, SSE, import, export.

## Clarifications

- ASSUMPTION: the status actions (suspend, reactivate) take no `version`, as for Divisions and Positions. They have a reason and
  a state check (409 `invalid_state`).
- ASSUMPTION: the options leave out Super Admin Positions only. A Position with other keys that the actor lacks stays in the
  list, because the filter of the Account list needs it. The save refuses it with 403 `permission_not_held`.
- ASSUMPTION: an options search has a limit of 300 requests per minute and Account.

## Tasks

| # | Track | Layer | Files | REQUIRED SKILL | Rules | Verification | Depends |
|---|---|---|---|---|---|---|---|
| T1 | main | refactor | `apps/core-api/src/modules/admin/accounts/`, `.agents/skills/backend-verify/scripts/check-backend-rules.ts` | `backend-dev-flow` | G16, A04 | the same tests pass before and after; `openapi.json` has no diff; `LARGE_FILES` is empty | – |
| T2 | main | migration | `apps/core-api/migrations/`, `apps/core-api/tests/it/admin_grants.rs` | `backend-database` | D01, D12, D15, S17 | `bun run check:migrations`; grant test (fails first); revert round trip | T1 |
| T3 | main | service | `apps/core-api/src/modules/admin/accounts/`, `apps/core-api/tests/it/` | `backend-endpoint`, `backend-testing` | D12, D14, H06, T07 | `cargo test -p core-api --lib admin::accounts::` (fails first) | T2 |
| T4 | main | auth | `apps/core-api/src/permission.rs`, `crates/platform/src/`, `apps/core-api/src/modules/admin/` | `rbac`, `backend-endpoint` | S15, S27, D10, T02, T09 | `cargo test -p core-api` for the options and the AB24 test (fails first) | T3 |
| T5 | main | contract | handlers of admin-auth and admin-accounts, `check-backend-rules.ts` with its test, `apps/core-api/openapi.json` | `rbac` | H08 | `check-backend-rules` fails first without the early return, then passes | T4 |
| T6 | main | api-client | `packages/api-client/` | `frontend-api-client`, `rbac` | FD01, FS12 | tests of the generator (fail first); `bun turbo run check test build --filter=!core-api` | T5 |
| T7 | main | docs | `docs/modules/admin-accounts/`, `docs/modules/admin-auth/api.md`, `.agents/skills/rbac/SKILL.md`, `docs/prd/README.md` | `module-documentation` | – | `bun run check:refs`; every rule of the change names a test | T6 |

Notes:
- N1: T1 moves code only. Each of `handlers`, `dto`, and `repository` gets one file per area: Accounts, Divisions, Positions.
- N2: `GET /admin/me` gets the open references beside the keys, so the BFF can decide without a key name.
- N3: `version` in the Account bodies is a breaking contract change. No client exists yet, so H06 allows it now.
- N4: Lock order stays: advisory lock, Division, Position, Account, sessions.

## Ownership

| Track | Owner | Worktree / branch | May write | Must not write |
|---|---|---|---|---|
| main | main executor | `feature/admin-accounts-follow-up` | the files of the tasks | `apps/admin-web/src/`, `packages/ui/` |

## Execution Context

- Execution mode: `1` (Full execution)
- Session environment: `Env: local-dev · Harness: cli`
- Transport: `inline`
- Orchestrator: `none`
- Doc author: Claude Code, this session
- Doc reviewer: `none` (user)
- Main executor: Claude Code, this session (user)
- Parallel executors: `none` (one track)
- Code reviewer: Codex CLI, `gpt-6-luna`, effort high (user), read-only
- Review cap: until APPROVED
- Finish: commit on `feature/admin-accounts-follow-up`; the merge waits for the owner
- GitHub tracking: `no` (no remote)
- UAT: `n/a — no screen changes`
- Team mode: `solo`
- Contract SHA: `n/a` (no frontend track)
- Base commit: `d91d735`
- Environment per track: `aksara_dev`, Redis indexes 8 and 9

## Ledger

| Stage | Task | Agent:model | Commit in → out | Command | Exit | Evidence |
|---|---|---|---|---|---|---|
| Build | T1 | Claude Code | `d91d735` → `18a5b5e` | all Rust tests | 0 | 316 tests before and after; `openapi.json` without a diff |
| Build | T2 to T4 | Claude Code | `18a5b5e` → `ab5ab52` | all Rust tests, red first | 0 | migration round trip on `aksara_dev` |
| Build | T5 to T7 | Claude Code | `ab5ab52` → next commit | checker, contract, and generator tests, red first | 0 | the new checks found 6 operations that a script had missed |
| Gate | full | Claude Code | `ab5ab52` → next commit | the commands of `AGENTS.md` | 0 | 454 Rust tests; later commits change the checker and docs only, 289 script tests |
| Review | rounds 1 to 4 | Codex `gpt-6-luna` high | the last build commit, then each delta | `codex exec -s read-only` | APPROVED | `docs/reviews/2026-12-30-admin-accounts-follow-up-code-r1.md` to `r4.md` |

## Record

- Lessons: none; the findings are now tests of the checker
- UAT: n/a — no screen changes
