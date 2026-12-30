# Plan: <topic>

Date: YYYY-MM-DD · Branch: `<prefix>/<name>` (flow §2.0) · Tier: Standard | Full
Modules: [<module>](../modules/<module>/README.md)

## Change brief

<5–10 lines: what changes, why, links to module doc sections, non-goals.
Standard tier: link the module docs delta or the ADR. Link the `Ready` line and list each
`ASSUMPTION` row from `Clarifications`; the start bundle shows them.>

## Tasks

| # | Track | Layer | Files | REQUIRED SKILL | Rules | Verification | Depends |
|---|---|---|---|---|---|---|---|
| T1 | contract | migration | `apps/core-api/migrations/<ts>_<name>.{up,down}.sql` | `backend-database` | D01, D11 | `sqlx migrate run --source apps/core-api/migrations` (the revert round-trip runs in the main session after `sqlx migrate info` shows the new migration on top; `sqlx migrate revert` asks) | – |
| T2 | contract | module scaffold | `apps/core-api/src/modules/<module>/{mod,model,dto,error,routes,handlers}.rs`, `app.rs`, `state.rs` | `backend-module`, `backend-auth` | A01, H01, S01, G01 | `cargo clippy -p core-api --all-targets -- -D warnings` | T1 |
| T3 | contract | openapi | `apps/core-api/openapi.json`, `packages/api-client` | `frontend-api-client` | H06, H07 | `bun turbo run openapi --filter=core-api && bun turbo run build --filter=@aksara/api-client` | T2 |
| T4 | be | service | `apps/core-api/src/modules/<module>/{service,repository}.rs`, `tests.rs` | `backend-database`, `backend-testing` | A04, A05, D03, S02 | `cargo test -p core-api <module>::` (fails first) | T3 |
| T5 | fe | BFF layer | `apps/<app>/src/lib/features/<module>/{<module>.server,schema,queries}.ts`, `apps/<app>/src/routes/bff/<module>/` | `frontend-api-client`, `frontend-testing` | FA02, FT02 | `bun run --cwd apps/<app> test --project server src/lib/features/<module>` (fails first) | T3 |
| T6 | docs | docs | `docs/modules/<module>/`, `docs/prd/README.md` | `module-documentation` | – | links resolve; status `implemented`; runs before the last CODE review | T4, T5 |

Notes (only decisions a skill template cannot show):
- N1: <decision>

`apps/core-api/src/modules/<module>/` is the code path below `modules/`: `admin/<m>`, `portal/<m>`, or a
domain module `<m>` (ADR 0006). The docs folder keeps its own name.

## Ownership

| Track | Owner | Worktree / branch | May write | Must not write |
|---|---|---|---|---|
| contract | <agent:model, or the position holder in team mode> | `<branch>` | migrations, module scaffold, `app.rs`, `state.rs`, permission registry, `openapi.json`, `packages/api-client/` | the web apps, `packages/ui/`, `packages/web-core/` |
| be | <owner> | `<branch>-be` | `apps/core-api/src/modules/<module>/`, `.sqlx/`, `apps/core-api/tests/` | the web apps, `packages/` |
| fe | <owner> | `<branch>-fe` | `apps/<app>/src/lib/features/<module>/`, the routes and `/bff/*` endpoints of the module | `apps/core-api/`, `openapi.json`, `packages/ui/` and `packages/web-core/` unless a task names them |
| docs | plan owner (inline session or orchestrator) | `<branch>`, after the tracks merge | `docs/modules/<module>/`, `docs/prd/README.md`, the plan's ledger | `apps/`, `packages/` |

When `contract` and `be` write the same backend paths, give them one ownership row, even in
sequence.

## Execution Context

- Execution mode: `PENDING`
- Session environment: `PENDING` (`Env: <local-dev | vps> · Harness: <orca x.y | cli> · Session: <agent:model>`, flow §2.0a)
- Transport: `PENDING` (`inline` | `cli` | `orca`; another agent under the `orca` harness is `orca`)
- Orchestrator: `PENDING`
- Doc author: `PENDING`
- Doc reviewer: `PENDING`
- Main executor (contract, or the only track): `PENDING` (the user's choice; flow §5)
- Parallel executors (one per other track: `be`, `fe`, `be-<module>`; `none` only as the user's answer): `PENDING`
- Code reviewer: `PENDING`
- Review cap: `PENDING`
- Finish: `PENDING`
- GitHub tracking: `PENDING` (`yes` | `no`; `github-tracking`)
- UAT: `PENDING` (`runs` | `n/a — <reason>`; runs without a question when a screen changes, `docs/testing/browser-ui.md` → Browser runs)
- Team mode: `PENDING` (`solo` | `team`, from `docs/team.md`)
- Positions: `PENDING` (`SA=..; ARC=..; BE=..; FE=..; QA=..`; `n/a` for a position the job does not need)
- QA report: `PENDING` (`docs/qa/<file>.md` | `n/a — <reason>`, `docs/qa/README.md`)
- Contract SHA: `PENDING` (or `n/a` without a contract lock)
- Fork SHA (track worktrees start here): `PENDING`
- Base commit: `PENDING`
- Environment per track (database, Redis index, API port, Vite port): `PENDING` (a UAT database is `aksara_dev_uat_<topic>`; `uat.ts guard` refuses a name without `_uat_`)

## GitHub

Only when `GitHub tracking: yes`. Filled by `github-tracking` after the approval.

- Milestone: `PENDING`
- Issues: `PENDING`
- Branch cleanup: auto-delete (repo default). A `keep` choice is a ledger `cleanup` row, never an edit here

## Ledger

Format and writer: `docs/ai-development-flow.md` §7. One row per task, launch, and stage; one
row per review loop, written when it ends.

| Stage | Task | Agent:model | Commit in → out | Command | Exit | Evidence |
|---|---|---|---|---|---|---|

## Record

UAT: <`docs/uat/<date>-<topic>.md` | n/a — <reason> | skipped — user said no>
UAT sign-off: <UAT ok | revisi …>, YYYY-MM-DD (only after a UAT run; `docs/testing/browser-ui.md` → 7c)
