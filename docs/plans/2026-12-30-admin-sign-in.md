# Plan: Admin web, sign-in and own account

Date: 2026-12-30 · Branch: `feature/admin-sign-in` (flow §2.0) · Tier: Standard
Modules: [admin-auth](../modules/admin-auth/README.md)

## Change brief

- The first screens of the product: sign-in, the code step, the forced setup, the shell, the home page, and the own account
  ([ui.md](../modules/admin-auth/ui.md)). The API is complete; the contract does not change.
- It also fills `packages/ui` and `packages/web-core`, only with the parts that these screens use.
- The code starts from the proven example `.agents/skills/frontend-dev-flow/templates/app`.
- A new screen `/setup` replaces the idea of forced steps inside `/account`: three clear steps, no sidebar.
- Not in scope: the Account and organization screens. Their menu items and shortcuts appear when the pages exist.

## Clarifications

- ASSUMPTION: "Ingat perangkat ini" is not offered. Each sign-in needs a code (ADR 0014).
- ASSUMPTION: the QR code comes from the package `uqr` (MIT, no dependency), drawn on our own server. The secret never goes to
  another service.
- ASSUMPTION: the theme choice (light, dark, system) is part of the account menu from the start.

## Tasks

| # | Track | Layer | Files | REQUIRED SKILL | Rules | Verification | Depends |
|---|---|---|---|---|---|---|---|
| T1 | fe | ui | `packages/ui/` | `frontend-ui`, `sap-fiori` | FU01, FU02, FU05 | contrast test of the tokens (fails first); `bun turbo run check test --filter=@aksara/ui` | – |
| T2 | fe | shared | `packages/web-core/` | `frontend-api-client`, `frontend-testing` | FA07, FS04, FD03 | tests of redirect, error, log, query, and tab helpers (fail first) | – |
| T3 | fe | auth | `apps/admin-web/src/{hooks.server.ts,hooks.client.ts,env.ts,app.d.ts,app.html}`, folder lib/server in `apps/admin-web/src/`, `apps/admin-web/vite.config.ts` | `frontend-auth`, `rbac` | FS01, FS02, FS05, FS07, FS12 | `bun run --cwd apps/admin-web test --project server` (fails first) | T2 |
| T4 | fe | form | `apps/admin-web/src/lib/features/auth/`, route login in `apps/admin-web/src/routes/` | `frontend-auth`, `frontend-forms`, `frontend-ui` | FF02, FF06, FS06, FS11, FQ04 | server tests of both sign-in actions (fail first) | T1, T3 |
| T5 | fe | form | route setup in `apps/admin-web/src/routes/` | `frontend-forms`, `frontend-ui` | FF06, FS02, FQ02, FQ04 | server and browser tests of the three steps (fail first) | T4 |
| T6 | fe | route | route group (app) and route logout in `apps/admin-web/src/routes/` | `frontend-route`, `frontend-ui`, `live-updates` | FD05, FU03, FU09, FS12 | server tests of the guards; browser test of the cache clear (fail first) | T4 |
| T7 | fe | ui | route account and route bff/sessions in `apps/admin-web/src/routes/` | `frontend-route`, `frontend-forms`, `frontend-ui` | FA06, FD10, FU04, FQ04, FQ07 | server and browser tests (fail first) | T5, T6 |
| T8 | fe | tests | folder e2e in `apps/admin-web/`, `apps/admin-web/package.json` | `frontend-testing` | FQ06 | Playwright on the UAT database: AC6, AC7, AC10, AC12 to AC15 at 390 px and 1280 px, light and dark, with axe | T7 |
| T9 | docs | docs | `docs/modules/admin-auth/`, `docs/prd/README.md`, `AGENTS.md`, the .env.example of `apps/admin-web/` | `module-documentation` | – | `bun run check:refs`; no row of `ui.md` says `planned` | T8 |

Notes:
- N1: T2 takes only code that knows no identity. Cookies, the actor, and the guards stay in `apps/admin-web` (ADR 0005).
- N2: The challenge token and the redirect target of the code step live in the server and the cookie, never in the page data.
- N3: The CSP allows no inline script except the nonce of SvelteKit. The theme class comes from the server.
- N4: Each protected action has a test without a session. The own-account actions have no 403 test (S01 exception).
- N5: Playwright computes the TOTP code from the seeded secret with Web Crypto, so the tests need no package for it.

## Ownership

| Track | Owner | Worktree / branch | May write | Must not write |
|---|---|---|---|---|
| fe | main executor | Orca worktree, `feature/admin-sign-in-fe` | the files of the tasks | `apps/core-api/`, `crates/` |

## Execution Context

- Execution mode: `1` (Full execution)
- Session environment: `Env: local-dev · Harness: orca 1.4.326 · Session: Claude Opus 5.6`
- Transport: `orca` for the build; `cli` for the reviewer (Codex, read-only, as in the earlier plans)
- Orchestrator: Claude Code, this session: design, worker specs, acceptance of each launch, and the final gate
- Doc author: Claude Code, this session
- Doc reviewer: `none` (user)
- Main executor: Claude Sonnet workers in one Orca worktree, a fresh session per launch (user)
- Parallel executors: `none` (one track)
- Code reviewer: Codex CLI, `gpt-6-luna`, effort high (user), read-only
- Review cap: until APPROVED
- Finish: commit on `feature/admin-sign-in`; the merge waits for the owner
- GitHub tracking: `no` (no remote)
- UAT: `runs`
- Team mode: `solo`
- Contract SHA: `n/a` (the contract does not change)
- Base commit: `99a3d86`
- Environment per track: UAT database `aksara_dev_uat_admin_sign_in`, Redis index 10 when free, API 3100, web 5184

## Ledger

| Stage | Task | Agent:model | Commit in → out | Command | Exit | Evidence |
|---|---|---|---|---|---|---|
| Build | T1, T2 | Claude Sonnet 5.6 | `0745c50` → `cbd22d4` | track checks | 0 | the coordinator found wrong error codes in its own brief; fixed in `6ccb2b0` |
| Build | T3, T4 | Claude Sonnet 5.6 | `cbd22d4` → `2af88b6` | track checks | 0 | one relaunch of the turn after a lost connection |
| Build | T5, T6 | Claude Sonnet 5.6 | `2af88b6` → `787b9b2` | track checks | 0 | the coordinator walked 15 screens in Chromium: blocked fonts, a missing logo |
| Build | T7, T8 | Claude Sonnet 5.6 | `787b9b2` → `35819fc` | Playwright | 0 | found L003 |
| Review | rounds 1, 2 | Codex `gpt-6-luna` high | `35819fc` → `b27277c` | `codex exec -s read-only` | APPROVED | `docs/reviews/2026-12-30-admin-sign-in-code-r1.md`, `r2.md` |
| UAT | 7a | Claude Opus 5.6 | `b27277c` | Playwright, 4 workers | 1 | 41 of 42; AC10 on the phone lost a one-time code to the parallel desktop run of the same admin, and passed alone |
| Gate | full, frontend | Claude Opus 5.6 | final code | the frontend commands of `AGENTS.md` | 0 | 325 unit and component tests, example check with Chromium. No Rust file changed |

## Record

- Lessons: L003
- UAT: `docs/uat/2026-12-30-admin-sign-in.md` · UAT sign-off: UAT ok, 2026-12-30
