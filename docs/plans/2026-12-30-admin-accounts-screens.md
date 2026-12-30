# Plan: Admin web, accounts and organization

Date: 2026-12-30 · Branch: `feature/admin-accounts-screens` (flow §2.0) · Tier: Standard
Modules: [admin-accounts](../modules/admin-accounts/README.md)

## Change brief

- Four screens on the finished API: `/accounts`, `/accounts/[id]`, `/organization`, `/positions/[id]`
  ([ui.md](../modules/admin-accounts/ui.md)). The contract does not change.
- The owner approved the look on 2026-12-30: [list](../design/admin-accounts.png), [create sheet](../design/admin-account-sheet.png),
  [object page](../design/admin-position-dark.png). List mode: `paged`.
- The shared parts that a second feature needs move to `packages/ui`: the form sheet with its draft question, then the data table, the
  combobox, the reason dialog, and the stale banner.
- T5 and T6 are replaced by [the organization plan](2026-12-30-admin-org-structure.md): the owner rejected the flat model on 2026-12-30.
- Not in scope: import, export, print, an audit screen.

## Clarifications

- ASSUMPTION: "Sebelumnya" uses the browser history, because the API gives a next cursor only.
- ASSUMPTION: the actions show also when the target holds keys that the actor lacks; the save then explains the refusal. Only a Super Admin
  target hides them.
- ASSUMPTION: "Buat acak" makes the temporary password in the browser, and a dialog shows it once after the save.

## Tasks

| # | Track | Layer | Files | REQUIRED SKILL | Rules | Verification | Depends |
|---|---|---|---|---|---|---|---|
| T1 | fe | ui | `packages/ui/` | `frontend-ui`, `rbac`, `live-updates`, `sap-fiori` | FU01, FU05, FU06, FA08 | browser tests of each shared part (fail first) | – |
| T2 | fe | BFF | `apps/admin-web/src/lib/features/`, `apps/admin-web/src/routes/` | `frontend-api-client`, `rbac`, `frontend-route` | FA04, FS01, FS11, FS12, FD04, FQ04, FQ07 | server tests of every `/bff/*` handler: 401, 403, one API call (fail first) | – |
| T3 | fe | route | route accounts in `apps/admin-web/src/routes/` | `frontend-route`, `frontend-forms`, `frontend-ui` | FD04, FD05, FF06, FU04 | server and browser tests of the list and the create sheet (fail first) | T1, T2 |
| T4 | fe | form | route accounts/[id] in `apps/admin-web/src/routes/` | `frontend-forms`, `live-updates`, `frontend-ui` | FF06, FF08, FD10, FD11 | tests of the edit sheet and every reason action (fail first) | T3 |
| T5 | fe | route | route organization in `apps/admin-web/src/routes/` | `frontend-route`, `frontend-forms`, `frontend-ui` | FD04, FD10, FD11 | tests of both tabs, the sheets, and the status dialogs (fail first) | T3 |
| T6 | fe | form | route positions/[id] in `apps/admin-web/src/routes/` | `frontend-forms`, `rbac`, `frontend-ui` | FF06, FD11, FS12 | tests of the name form and the permission editor (fail first) | T5 |
| T7 | fe | tests | `apps/admin-web/e2e/` | `frontend-testing` | FQ06, FU10 | Playwright on the UAT database: AC1, AC3 to AC9, AC11, AC12, AC19 to AC25, desktop viewport (N5), axe in both themes | T4, T6 |
| T8 | docs | docs | `docs/modules/admin-accounts/`, `docs/prd/README.md`, `AGENTS.md` | `module-documentation` | – | `bun run check:refs`; no row says `planned` | T7 |

Notes:
- N1: The search text travels in a POST body to `/bff/*` and never enters the URL, a log, or a title (FS11).
- N2: The menu and the home page show an area only with `can()`. A direct URL without the key gives the 403 page.
- N3: Playwright runs with 4 workers. Each test has its own actor account; the admin of the seed signs in in one project only.
- N4: BR22 has a test: no two elements of a page share an id, also with a dialog open.
- N5: The owner decided on 2026-12-30: the agents test at desktop size only. The FE team tests tablet and phone later. The `phone` project stays in
  the Playwright config for that team.

## Ownership

| Track | Owner | Worktree / branch | May write | Must not write |
|---|---|---|---|---|
| fe | main executor | its own worktree and branch, `-fe` | the files of the tasks | `apps/core-api/`, `crates/` |

## Execution Context

- Execution mode: `1` (Full execution)
- Session environment: `Env: local-dev · Harness: orca 1.4.326 · Session: Claude Opus 5.6`
- Transport: `orca` for the build; `cli` for the reviewer
- Orchestrator: Claude Code, this session
- Doc author: Claude Code, this session
- Doc reviewer: `none` (user)
- Main executor: Claude Sonnet workers in one Orca worktree, a fresh session per launch (user)
- Parallel executors: `none` (one track)
- Code reviewer: Codex CLI, `gpt-6-luna`, effort high (user), read-only
- Review cap: until APPROVED
- Finish: merge into `feature/foundation` after the owner's sign-off
- GitHub tracking: `no` (no remote)
- UAT: `runs`; 7a Playwright, 7b Live QA in the Orca browser by a Claude Haiku worker, `claude-haiku-5-5` (user)
- Team mode: `solo`
- Contract SHA: `n/a` (the contract does not change)
- Base commit: `e7afe73`
- Environment per track: UAT database `aksara_dev_uat_admin_accounts`, Redis index 10, API 3100, web 5184

## Ledger

| Stage | Task | Agent:model | Commit in → out | Command | Exit | Evidence |
|---|---|---|---|---|---|---|
| build | T1, T2 | Claude Sonnet | `71a6da3` → `fae9043` | check, test | 0 | 588 frontend tests |
| build | T3 to T6 | Claude Sonnet | `fae9043` → `e247ff2` | check, test, lint | 0 | 738 admin-web tests |
| fix | coordinator review F1 to F8, R1 to R4 | Claude Sonnet, Claude Opus | `e247ff2` → `053463c` | check, test, lint, verify-greps | 0 | 8 defects closed, shared parts merged |
| security | FE gate | Claude Opus | `b79021d` | – | – | `docs/reviews/2026-12-30-admin-accounts-screens-fe-security.md` |

## Record

- UAT sign-off: "Oke, sesuai, gabungkan", 2026-12-31, user
- Merge: local, into `feature/foundation` (ADR 0012)
