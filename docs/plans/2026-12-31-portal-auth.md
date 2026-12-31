# Plan: Portal auth

Date: 2026-12-31 · Branch: `feature/portal-auth` (flow §2.0) · Tier: Full
Modules: [portal-auth](../modules/portal-auth/README.md) · Decision: [ADR 0021](../architecture/0021-portal-sign-in-and-mail.md)

## Change brief

- The first Portal module: registration by mail link, sign-in, password reset, Google, own account
  ([rules](../modules/portal-auth/README.md#business-rules), [screens](../modules/portal-auth/ui.md), [API](../modules/portal-auth/api.md),
  [tables](../modules/portal-auth/data.md), [flows](../modules/portal-auth/flow.md)).
- New: the route group `/portal/*`, seven tables, the mail sender, the first real worker jobs, and the app `apps/portal-web`.
- Two new Rust libraries: `lettre` (SMTP) and `reqwest` (Google).
- `Ready: 2026-12-31, user`. The start bundle shows these open points for the approval:
  - ASSUMPTION: the password is set after the confirmation (accepted at Ready).
  - ASSUMPTION: no consent of a parent. It blocks the public launch.
  - ASSUMPTION: the SMTP provider of production is open.
  - ASSUMPTION: the limits of BR21, BR22, BR24, and BR27 have no source.
  - New after Ready: BR25, BR26, BR27, and the text of BR20.
  - S11 exceptions of three routes, and "at most once" for each mail (README → SOP decisions, J03).
- Not in scope: MFA, Lembaga, change of the email, deletion of the account, HTML mail, a deploy.

## Tasks

| # | Track | Layer | Files | REQUIRED SKILL | Rules | Verification | Depends |
|---|---|---|---|---|---|---|---|
| T1 | contract | platform | `crates/platform/src/{mail,lib}.rs`, `crates/platform/src/auth/token.rs`, `crates/platform/Cargo.toml`, `Cargo.toml`, `Cargo.lock`, `apps/core-api/Cargo.toml`, `apps/core-api/src/config.rs`, `.env.example`, `.github/workflows/ci.yml` | `backend-auth`, `backend-jobs`, `backend-testing` | S03, S04, S20, S25, C04 | `cargo test -p platform` and `cargo test -p core-api config` (fail first); `cargo deny check`; `bun scripts/check-ci-env.ts` | – |
| T2 | contract | migration | `apps/core-api/migrations/` (one new pair), `portal_schema.rs` in `apps/core-api/tests/it/`, `apps/core-api/tests/it/main.rs` | `backend-database`, `backend-testing` | D01, D07, D11, D13, D15, S17 | `cargo test -p core-api --test it portal_schema` (constraints and grants, fails first); `bun run check:migrations` | T1 |
| T3 | contract | module scaffold | new module folder `portal/auth` (ADR 0006), `apps/core-api/src/modules/mod.rs`, `app.rs`, `state.rs`, `portal_session.rs` in `apps/core-api/tests/it/` | `backend-module`, `backend-auth`, `backend-testing` | A01, A04, A05, S01, S05, S15, S20, S25, D12 | `cargo test -p core-api portal::auth` and `cargo test -p core-api --test it portal_session` (login, logout, me, sessions, password; AC5–AC8, AC20, AC21, AB2, AB7, AB13; fail first) | T2 |
| T4 | contract | endpoint | module `portal/auth`, `portal_links.rs` in `apps/core-api/tests/it/` | `backend-endpoint`, `backend-testing` | S11, S15, D03, D12, J02, T07, T08 | `cargo test -p core-api --test it portal_links` (AC1–AC4, AC9–AC13, AC19, AC26, AB1–AB4, AB14–AB16; fail first) | T3 |
| T5 | contract | endpoint | module `portal/auth`, `portal_google.rs` in `apps/core-api/tests/it/`, `apps/core-api/tests/it/common/` | `backend-endpoint`, `backend-auth`, `backend-testing` | C04, S20, S21, S23, D12, D13 | `cargo test -p core-api --test it portal_google` (AC14–AC18, AC24, AB5, AB6, AB8; fail first), see N2 | T4 |
| T6 | contract | openapi | `apps/core-api/openapi.json`, `.sqlx/`, `packages/api-client/src/index.ts` | `frontend-api-client`, `backend-verify` | H06, H07 | `bun turbo run openapi --filter=core-api && bun turbo run build --filter=@aksara/api-client`; `cargo test -p core-api --test it openapi_contract`; `bun turbo run check --filter=admin-web` | T5 |
| T7 | be | jobs | `apps/core-api/src/{jobs,schedules}.rs`, module `portal/auth`: `jobs.rs`, `mail.rs` | `backend-jobs`, `backend-testing` | J01, J03, J04, J05, J07, J12, S03 | `cargo test -p core-api portal::auth::jobs` and `cargo test -p core-api schedules` (AC22, AC25, AB9, AB10, AB12, AB17; fail first) | T6 |
| T8 | be | tests | `uat_google.rs` in `apps/core-api/src/bin/`, `apps/core-api/Cargo.toml`, `apps/core-api/package.json` | `backend-testing` | S24, G01 | `cargo test -p core-api --bin uat_google` (fails first), see N2 | T7 |
| T9 | fe | ui | `packages/web-core/`, `packages/ui/`, and in `apps/admin-web/src/lib/` the callers of each moved helper | `frontend-ui`, `sap-fiori`, `frontend-testing` | FA01, FA08 | `bunx vitest run` in `packages/web-core`; `bun turbo run check test --filter=admin-web`, see N3 | T6 |
| T10 | fe | route | `apps/portal-web/` (config, hooks, session, shell, `(app)` layout, home, logout, `/health`), `bun.lock`, `scripts/planned-paths.json`, `.claude/settings.json`, `.github/workflows/ci.yml` | `frontend-route`, `frontend-auth`, `frontend-ui`, `sap-fiori`, `frontend-testing` | FA02, FA05, FA07, FS01, FS02, FS08, FS13, FU02 | `bunx vitest run --project server` in `apps/portal-web` (session, guard, CSP; fails first); `bun turbo run check build --filter=portal-web` | T9 |
| T11 | fe | form | in `apps/portal-web/src/`: the feature `auth`, routes `login`, `register`, `forgot-password`, `reset-password` | `frontend-forms`, `frontend-auth`, `frontend-ui`, `sap-fiori`, `frontend-testing` | FF02, FF06, FS04, FS06, FS11, FU04 | in `apps/portal-web`: `bunx vitest run src/lib/features/auth src/routes/login src/routes/register src/routes/forgot-password src/routes/reset-password` (AC1–AC4, AC6, AC9–AC12, AC20). First red test: "registration shows the same answer for a known email" | T10 |
| T12 | fe | form | in `apps/portal-web/src/routes/login/`: `google`, `link` | `frontend-auth`, `frontend-forms`, `frontend-ui`, `sap-fiori`, `frontend-testing` | FS02, FS04, FS08 | in `apps/portal-web`: `bunx vitest run src/routes/login/google src/routes/login/link` (every `reason`, both cookies, N4; AC14–AC18, AC23, AC24, AB5, AB11). First red test: "the callback without a flow cookie goes to google_failed" | T11 |
| T13 | fe | route | in `apps/portal-web/src/routes/`: `(app)/account`, `bff/sessions`, `bff/preferences` | `frontend-route`, `frontend-forms`, `frontend-api-client`, `frontend-ui`, `sap-fiori`, `frontend-testing` | FS01, FD04, FD10, FF08 | in `apps/portal-web`: `bunx vitest run src/routes/bff "src/routes/(app)/account"` (AC8, AC13, AC21). First red test: "the session list without a session is 401 and calls no API" | T12 |
| T14 | fe | tests | `apps/portal-web/e2e/`, `apps/portal-web/playwright.config.ts` | `frontend-testing` | FQ06, FU10 | `env DATABASE_URL=<UAT database> bun scripts/uat.ts guard`, then `env <UAT values> UAT=1 UAT_TOPIC=portal-auth bunx playwright test --project desktop` in `apps/portal-web`, with Mailpit and the fake Google. First red spec: `registration.spec.ts`. Covers AC1–AC4, AC9–AC18, AC21, AC23, AC24, AC26, AC27, and axe in both themes | T8, T13 |
| T15 | docs | docs | `docs/modules/portal-auth/`, `docs/modules/README.md`, `docs/prd/`, `docs/product-context.md`, `docs/conventions/{privacy,operations}.md`, `docs/architecture/0021-portal-sign-in-and-mail.md`, `AGENTS.md`, `README.md` | `module-documentation` | – | `bun run check:refs`; no row says `planned`; the public launch lists its blockers | T14 |

Notes (only decisions a skill template cannot show):
- N1: The checks of a public route run in this order: body, address limit in Redis, mail slot, work. Argon2 runs before the transaction (S22).
- N2: The Google address is a setting. `uat_google` is a small local server that plays Google: it answers `start`, the code, and the
  token with test identities. A release build accepts only the real Google address, and `uat_google` never ships.
- N3: Only helpers without identity and without a framework move to `packages/web-core` (ADR 0005): `features/auth/device.ts` and
  `lib/query/structure.ts`. `lib/query/client.ts` and `tabs.ts` move only when they pass the same test. `lib/server/form.ts` imports SvelteKit and
  Superforms, so it stays (corrected on 2026-12-31 during T9). It, the session, hooks, shell, and routes get their own copy in `apps/portal-web` (ADR 0005). The admin tests stay green with no change of an assertion.
- N4: The CSP of `apps/portal-web` adds `https://accounts.google.com` to `form-action`. T12 proves it in the browser project: without it Chromium
  blocks the redirect.
- N5: The `portal-web` dev server uses port 5185 and joins `bun run dev`. The Portal BFF has its own secret, different from the Admin one.
- N6: The one live check with the real Google needs the client of the owner. It is a manual UAT row, not a gate of the build.
- N8: Every `fe` task with a screen reads `docs/DESIGN.md` first, then the project adapter of `sap-fiori`. Each command of T11 to T14 needs its
  test files, so it fails before the first edit.
- N7: T14 is the only task that needs both tracks. The orchestrator merges `be` into the `fe` branch before T14.

## Ownership

| Track | Owner | Worktree / branch | May write | Must not write |
|---|---|---|---|---|
| contract, then be | claude:sonnet | `feature/portal-auth-be` from the start; `feature/portal-auth` merges the contract SHA | `crates/platform/`, `apps/core-api/`, `Cargo.toml`, `Cargo.lock`, `.sqlx/`, `.env.example`, `packages/api-client/`; `.github/workflows/ci.yml` in T1 only | the web apps, `packages/ui/`, `packages/web-core/` |
| fe | claude:sonnet | `feature/portal-auth-fe` | `apps/portal-web/`, `packages/web-core/`, `packages/ui/`, the callers in `apps/admin-web/src/` of T9, `bun.lock`, `scripts/planned-paths.json`, `.claude/settings.json`; `.github/workflows/ci.yml` in T10 only | `apps/core-api/`, `crates/`, `openapi.json` |
| docs | orchestrator | `feature/portal-auth`, after the tracks merge | `docs/`, `AGENTS.md`, `README.md` | `apps/`, `packages/`, `crates/` |

## Execution Context

- Execution mode: `1` (Full execution; start bundle approved by the user on 2026-12-31)
- Session environment: `Env: local-dev · Harness: orca 1.4.327 · Session: claude:opus-5-6`
- Transport: `orca`
- Orchestrator: Claude Code, this session
- Doc author: Claude Code, this session
- Doc reviewer: `codex:gpt-6-luna` high (user)
- Main executor (contract, or the only track): `claude:sonnet` (user)
- Parallel executors: `be = claude:sonnet`, `fe = claude:sonnet` (user)
- Code reviewer: `codex:gpt-6-luna` high (user)
- Review cap: `5` (default, shown to the user)
- Finish: push and draft PR with a CI check; the merge waits for the user (user)
- GitHub tracking: `no` (user)
- UAT: `runs`
- Team mode: `solo`
- Positions: `n/a`
- QA report: `n/a — solo mode`
- Contract SHA: `6116693`, then `58236b7` (one description)
- Fork SHA (track worktrees start here): fe `15e2803` with the interim contract (user: run in parallel)
- Base commit: `e9c38ca`
- Environment per track: contract and be `aksara_dev_portal_auth_be`, Redis 10, API 3101; fe `aksara_dev_portal_auth_fe`, Redis 11, API 3102,
  Vite 5185; UAT `aksara_dev_uat_portal_auth`, Redis 12; Mailpit 1025 and 8025. The contract runs in the `be` worktree, because the `.env` of the main checkout names the shared `aksara_dev`. Checked on 2026-12-31: the indexes are empty and the ports free

## Ledger

| Stage | Task | Agent:model | Commit in → out | Command | Exit | Evidence |
|---|---|---|---|---|---|---|
| review-DESIGN | – | codex:gpt-6-luna | 7d8c3e4 → 54af978 | Orca reviewer | r1–r3 APPROVED 54af978 | `docs/reviews/2026-12-31-portal-auth-design-r{1..3}.md` |
| review-PLAN | – | codex:gpt-6-luna | d261c9f → 4d4e7f2 | Orca reviewer | r1–r2 APPROVED 4d4e7f2 | `docs/reviews/2026-12-31-portal-auth-plan-r{1..2}.md` |
| launch | probe | claude:sonnet | e9c38ca → c6b6684 | Orca worker probe, Claude Code 2.1.358 | pass | Two commits and every exit code; throwaway worktree removed |
| verify | baseline | orchestrator | e9c38ca | `cargo test --workspace` | 0 | 462 passed; the first run failed on an unquoted value in the new `.env`, not on the code |
| launch | T1–T3 | claude:sonnet | e9c38ca → e88ede3 | Orca worker in `portal-auth-be` | succeeded | The orchestrator reran `cargo test -p core-api portal`: 30 passed. No admin file changed |
| task | T1 | claude:sonnet | e9c38ca → ac4dd4e | `cargo test -p platform`; `cargo test -p core-api config`; `cargo deny check` | 0 | 137 and 11 passed. One license exception, 0BSD for `quoted_printable` only. A release build asks for TLS mail and an https origin |
| task | T2 | claude:sonnet | ac4dd4e → 8d84d77 | `cargo test -p core-api --test it portal_schema` | 0 | RED 5 of 5, then 5 passed |
| task | T3 | claude:sonnet | 8d84d77 → e88ede3 | `cargo test -p core-api --test it portal_session` | 0 | RED 16 of 16, then 16 passed; two race tests proven by mutation |
| launch | T4–T6 | claude:sonnet | e88ede3 → 6116693 | Orca worker in `portal-auth-be` | succeeded | The orchestrator reran `cargo test -p core-api --test it portal`: 61 passed. No admin file changed |
| task | T4 | claude:sonnet | e88ede3 → 15e2803 | `cargo test -p core-api --test it portal_links` | 0 | RED 21 of 21, then 24 passed; the fix 15e2803 has its own RED |
| task | T5 | claude:sonnet | 15e2803 → 6461686 | `cargo test -p core-api --test it portal_google`; `cargo deny check` | 0 | RED 16 of 16, then 16 passed |
| task | T6 | claude:sonnet | 6461686 → 6116693 | openapi, api-client build, `openapi_contract` | 0 | 15 paths added, none changed. Against the interim contract of the fe track: three Google paths added, nothing else |
| launch | T7–T8, security | claude:sonnet | 6116693 → 0f59cf9 | Orca worker in `portal-auth-be` | checkpoint | Ownership and contract checked by the orchestrator |
| task | T7 | claude:sonnet | 6116693 → 44aec22 | `cargo test -p core-api portal::auth::jobs`; `cargo test -p core-api schedules` | 0 | RED 12 of 13, then 13 passed; one confirmation mail proven through Mailpit |
| task | T8 | claude:sonnet | 44aec22 → 8754e67 | `cargo test -p core-api --bin uat_google` | 0 | RED 5 of 5, then 5 passed |
| security | be | claude:sonnet | e9c38ca → 0f59cf9 | `backend-security-review` | 0 | F1 accepted, rule BR28 by the user; F2, F4, F5, F6 accepted; F3 accepted as a text fix in `api.md`. `docs/reviews/2026-12-31-portal-auth-be-security.md` |
| launch | fix F1, F2, F4–F6 | claude:sonnet | 0f59cf9 → 96b2d67 | Orca worker in `portal-auth-be` | succeeded | 582 tests passed. The contract got one description: SHA `58236b7` |
| review-CODE be | – | codex:gpt-6-luna | 96b2d67 → a85cdb3 | Orca reviewer, 15 slices, then the delta | r1–r2 APPROVED a85cdb3 | `docs/reviews/2026-12-31-portal-auth-code-be-r{1..2}.md` |
| launch | fix CODE r1 be | claude:sonnet | cea55af → a85cdb3 | Orca worker in `portal-auth-be` | succeeded | 583 tests passed |
| review-CODE fe | – | codex:gpt-6-luna | f73e756 → cb7fe00 | Orca reviewer, 11 slices, then the delta | r1–r2 APPROVED cb7fe00 | `docs/reviews/2026-12-31-portal-auth-code-fe-r{1..2}.md` |
| launch | fix CODE r1 fe | claude:sonnet | c5d54f2 → cb7fe00 | Orca worker in `portal-auth-fe` | succeeded | admin 774 and portal 238 passed |
| task | T14 | orchestrator | cb7fe00 | `bunx playwright test --project desktop` on the UAT stack | 0 | 25 of 25 passed at the first run |
| launch | 7b | claude:sonnet subagent | cb7fe00 | Orca browser, `.agents/prompt-uat-explore.md` | done | 8 findings: 6 accepted, X8 and a part of X7 rejected, two follow-ups |
| launch | fix 7b | claude:sonnet | d910c0b → 29ff48d | Orca worker in `portal-auth-fe` | succeeded | X1 to X7; portal 252 and admin 774 passed |
| merge | be, fe | orchestrator | 16b32a5, e70c394 | `git merge --no-ff` | 0 | No conflict. No path outside an ownership row |
| task | T14 | orchestrator | 29ff48d | `bunx playwright test --project desktop` on the UAT stack | 0 | 26 of 26 passed |
| task | T15 | orchestrator | 6e9782b, 2048e70, db43a80, b83a66f | `bun run check:refs`; `check:lessons` | 0 | Shared docs, module docs, lessons L008 to L011, UAT report |
| review-CODE branch | – | codex:gpt-6-luna | e70c394 → b83a66f | Orca reviewer, 3 slices, then the delta | r1–r2 APPROVED b83a66f | `docs/reviews/2026-12-31-portal-auth-code-branch-r{1..2}.md` |
| launch | T9–T11 | claude:sonnet | 15e2803 → 1070f1e | Orca worker in `portal-auth-fe` | succeeded | Started before the contract SHA on the wish of the user, with an interim `openapi.json` of T4 (12 endpoints, skip-worktree). The orchestrator reran the tests of `portal-web`: 120 passed |
| task | T9 | claude:sonnet | 15e2803 → 8058adb | `bunx vitest run` in `packages/web-core`; admin check and test | 0 | 73 and 774 passed; one admin dialog test was flaky once and green alone and on the rerun |
| task | T10 | claude:sonnet | 8058adb → 5985384 | portal server and browser tests; check; build | 0 | RED 6 files, then 61 passed |
| task | T11 | claude:sonnet | 5985384 → 1070f1e | the T11 command of the plan | 0 | RED 6 files, then 70 passed; pictures seen by the orchestrator |
| launch | T12–T13 | claude:sonnet | 1070f1e → 0ca2ea5 | Orca worker in `portal-auth-fe` | succeeded | The orchestrator reran the tests of `portal-web`: 211 passed; pictures seen |
| task | T12 | claude:sonnet | ef85fea → 4f06be7 | the T12 command of the plan | 0 | Chromium followed the redirect of the form (N4) |
| task | T13 | claude:sonnet | 4f06be7 → 0ca2ea5 | the T13 command of the plan | 0 | admin 774 and portal 211 passed |
| launch | BR28, Google mark, T14 specs | claude:sonnet | 0ca2ea5 → 257cf8e | Orca worker in `portal-auth-fe` | succeeded | 24 browser cases written and listed, not run yet; portal 225 and admin 774 passed |
| security | fe | claude:sonnet | 257cf8e → c803935 | `frontend-security-review`, `bun audit`, `verify-greps` | 0 | 1 accepted with another fix (`strict-origin`); 2, 3, 6 accepted; 4 accepted for the Portal, the Admin app is a follow-up; 5 accepted as text in T15 |
| launch | fix fe 1–4, 6 | claude:sonnet | c803935 → a184c2b | Orca worker in `portal-auth-fe` | succeeded | The orchestrator reran the tests of `portal-web`: 234 passed. The origin proof in Chromium was red, then green |
| verify | be | orchestrator | db43a80 | `backend-verify.ts --skip web`; `check:migrations` | 0 | 583 tests passed; fmt, sqlx, clippy, deny, openapi, rules green. Step web ran in the row below |
| verify | fe | orchestrator | db43a80 | `lint:web`; `turbo run check test build`; `verify-greps`; `bun audit` | 0 | web-core 73, ui 114, admin 774, portal 252 passed |
| verify | scripts | orchestrator | db43a80 | `check:refs`, `check:workflow`, `check:lessons`, `bun test scripts ./.agents/skills` | 0 | 289 passed. The later commits change docs only |

## Record

UAT: [2026-12-31-portal-auth](../uat/2026-12-31-portal-auth.md)
UAT sign-off: UAT ok, 2026-12-31

Deviations from the plan, for the owner:
- The frontend track started before the contract SHA, on the wish of the user.
- `form.ts` stayed in the apps (N3, L011).
- `.claude/settings.json` was not changed, although T10 named it: an agent should not widen its own permissions. The owner can add the two
  `apps/portal-web` lines next to those of `apps/admin-web`.
- Mailpit runs from its release binary, not from Homebrew (L010).
