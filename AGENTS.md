# AGENTS.md

Entry point for every coding agent in this repo (Claude Code, Codex, OpenCode, Antigravity,
Cursor). This file is the source of truth. `CLAUDE.md` imports it and adds Claude notes.
`GEMINI.md` adds Antigravity notes through `.gemini/settings.json`.

## Project

Aksara is a multi-tenant SaaS platform for computer-based exams (`docs/product-context.md`). Turborepo
monorepo. **Rust backend** `apps/core-api` (Axum + sqlx + utoipa): a **modular monolith organized by
feature**. **SvelteKit frontend**, one app per identity (ADR 0005). Each app is a **BFF**: only its
server code calls the Rust API. The contract flows one way:
Rust DTO → `utoipa` → `openapi.json` → `packages/api-client` (generated TS) → Svelte.

**State on 2026-12-31.** Built: `apps/core-api` with Internal Admin sign-in, MFA, sessions, Accounts, and the organization
(Divisions, Positions, Roles; ADR 0020), Portal registration, sign-in, password reset, and Google (ADR 0021), and the Lembaga with members,
roles, and invitations (stage 1, ADR 0022); `crates/platform`;
`apps/admin-web` and `apps/portal-web` with the screens of them. Planned: MFA for the Portal, object storage (`docs/prd/README.md`), then `apps/exam-web` and
`apps/exam-api` with its own database (ADR 0008).

## Communication rules

Apply to every reply in this repo.

1. Do not open with agreement or praise. Name a weakness, gap, or risky assumption in the first
   sentence. If the idea is solid, say so in one line. Never invent objections.
2. Label confidence on important claims: **[Certain]**, **[Likely]**, **[Guessing]**. If most
   of an answer is a guess, say so first.
3. No filler: "Great question", "You're absolutely right", "That makes sense".
4. When the user is wrong: "I disagree because [reason]. Here is what I will do instead:
   [alternative]. The risk of your approach is [specific impact]."
5. Lead with the uncomfortable truth.
6. No introduction paragraph. Start with the most useful thing.
7. When the user pushes back, keep your position unless they give a new fact or your claim
   was labeled [Guessing].
8. Ask every question and every approval through the selectable question tool (Claude Code:
   `AskUserQuestion`), so the user picks an answer and gets a notification (L001). The recommended
   option comes first. Put the facts for the choice in the message or the document before the dialog.
   Use plain chat only when the agent has no such tool.

**Precedence:** this file and the files it names override generic personal agent instructions
(for example a TypeScript module SOP, CHANGELOG, or TODO rules). This repo has no CHANGELOG or
TODO file; module docs and plans replace them.

**Language:** reply to the user in Indonesian. Write code, identifiers, code comments, docs,
skills, OpenAPI descriptions, commit messages, and PR text in English.

## Writing standard (simplified ASD-STE100)

For docs, specs, plans, skills, code comments, OpenAPI descriptions, commits, and PRs
(full form: `docs/conventions/writing-standard.md`):
- Procedural sentence: max 20 words. Descriptive sentence: max 25 words.
- One instruction per sentence. Command form, active voice.
- One term for one meaning. Use the names from the code.
- Before you change a rule, grep its id and key phrase in `.agents`, `AGENTS.md`,
  `docs/conventions`, `docs/testing`, and `docs/modules`. Fix every hit in one commit.
  Grep a renamed UI word as a whole word.
- Do not rewrite code, identifiers, generated files, or approved historical records.

## Coding guidelines

1. **Think before coding.** State assumptions. Name each reading of an unclear request. If
   something is unclear, stop and ask.
2. **Discover first** (`docs/conventions/discovery.md`): CodeGraph for the code, sourced research
   for business rules and libraries, memory as a hint only. Lead with a supported recommendation.
3. **Reuse before you write (DRY).** Use an existing primitive from `crates/platform/src/`,
   `packages/web-core`, or `packages/ui`. A pattern that appears a second time moves into the
   shared place; one use stays local. Identity code (auth, session, navigation, shell, routes)
   stays in each app (`docs/conventions/discovery.md` §4).
4. **Readable code.** Names use the domain terms of `docs/product-context.md`. One responsibility
   per function and file. Follow each library's official guidance at the version in Stack.
5. **Simplicity first.** Minimum code. No speculative features, single-use abstractions, or
   configurability nobody asked for.
6. **Surgical changes.** Touch only what the task needs. Match the existing style. Do not
   refactor unrelated code; mention dead code instead of deleting it. Remove only what your own
   change made unused.
7. **Goal-driven execution.** Turn the task into checks ("fix the bug" → failing test, then
   pass). For multi-step work, write a short plan with a verify step per line.
8. **Scratch stays out of the package.** Probes, script fixtures, and temporary output go to
   `/tmp/<topic>/` or `.design-board/`, never under `apps/`, `packages/`, `crates/`, `docs/`, or
   `.agents/`. Never run a recursive delete on those paths (`docs/ai-development-flow.md` §8.1).
9. **This repo is self-contained.** (Exception: the `SOURCE.md` of a vendored skill.) Never name, cite, copy from, or compare with another
   repository of the owner. This holds in replies, docs, plans, reviews, and lessons. The
   sources are this repo, its docs, and the library docs. A reference to another repo widens
   the context and invites invented facts.
10. **Clean up at the end.** After the merge, remove the branch worktrees, the scratch in
   `/tmp/<topic>/`, and the stale build caches (`branch-finish` §7). Check `target/` size;
   `cargo clean` when it passed 5 GB or the toolchain changed.

## Monorepo orientation

- **Bun** is the JS package manager and runtime (`bun install`, `bun run`, `bunx`). Never npm,
  yarn, pnpm, or node. **Cargo** builds Rust; Turbo wraps it through `apps/core-api/package.json`.
- `apps/core-api` — library + binaries `core-api`, `worker`, `migrate`, `openapi`, `create_admin`,
  `uat_seed_admin`, `uat_google`.
- `apps/admin-web` — Internal Admin BFF, port 5184, cookie `__Host-admin-session`.
- `apps/portal-web` — Portal BFF, port 5185, cookie `__Host-portal-session`.
- `crates/platform` — Rust primitives that know no feature; later shared with `apps/exam-api` (ADR 0004).
- `packages/ui` (`@aksara/ui`) — shadcn-svelte primitives, shared composites, design tokens.
- `packages/web-core` (`@aksara/web-core`) — BFF logic that knows no identity and no Svelte.
- `packages/api-client` (`@aksara/api-client`) — generated `schema.d.ts` and `operations.ts` (gitignored, never edit) + `index.ts`.
- Each app owns its auth, navigation, shell, and routes. An app never imports another app.

```
crates/platform/src/                 # auth, audit, db, jobs, outbox, schedules, retention, extract (Validated*),
                                     #   idempotency, pagination, rate_limit, search, client_ip, test_support
apps/core-api/src/modules/<feature>/ # mod, routes, handlers, service, repository, model, dto, error, jobs, tests
                                     #   <feature> = admin/<f>, portal/<f> (one identity) or <f> (domain, ADR 0006)
apps/core-api/migrations/            # sqlx, reversible
apps/core-api/tests/it/              # HTTP integration tests: one binary (main.rs + common/)
apps/<app>/src/lib/server/           # session, API client per request, env, error mapping
apps/<app>/src/lib/features/<feature>/ # schema, labels, <feature>.server, queries, components/
apps/<app>/src/routes/               # thin routes; bff/** holds the JSON endpoints of the query cache
.sqlx/                               # offline query metadata, committed
```

## Stack (checked 2026-12-30)

| Part | Choice |
|---|---|
| Toolchain | Rust latest stable (`rust-toolchain.toml` channel `stable`), edition 2024 |
| HTTP | `axum` 0.8, `tower-http`, `tokio` 1 |
| DB | PostgreSQL 18 + `sqlx` 0.9 (`query!` macros, offline `.sqlx/`) |
| OpenAPI | `utoipa` 6 + `utoipa-axum` |
| Errors | `thiserror` 2 in modules; `anyhow` only at the edges |
| Validation | `validator` through `ValidatedJson<T>`, `ValidatedQuery<T>`, `ValidatedPath<T>` |
| Auth | PASETO v4.local, Argon2id, `secrecy`; TOTP with `totp-rs` 6 (ADR 0014) |
| Background jobs | Redis 8 + `apalis` 1.0 (ADR 0003) |
| Mail, Google | `lettre` 0.11 over SMTP from the worker, `reqwest` 0.13 for the code exchange (ADR 0021) |
| Object storage | private S3-compatible bucket, planned (ADR 0013) |
| JS tooling | Bun 1.4 + Turborepo 2 |
| Frontend | SvelteKit 3.7 + Svelte 5 (runes), Vite 8, `adapter-node` on Bun |
| TypeScript | TS 7 in the apps; `svelte-check` with `@sveltejs/ts-content-mapper`. TS 6 at the root, only for ESLint |
| FE lint | ESLint 10 (`eslint.config.js`) and Prettier 3 (`.prettierrc`), one run from the root |
| FE data | TanStack Query 6 for Svelte, through `/bff/*`; URL for list state (ADR 0007) |
| FE contract | `openapi-typescript` 7 + `openapi-fetch` (server code only) |
| FE forms | Superforms 3 + Zod 4 + SvelteKit form actions |
| FE UI | shadcn-svelte on Bits UI, Tailwind 4, TanStack Table 9, `svelte-sonner`, Lucide |
| FE tests | Vitest 5 (`server` Node project, `browser` Chromium project), Playwright for UAT |

## Workflow

`docs/ai-development-flow.md` is the lifecycle authority. It uses no
personal workflow plugin.

**Plan gate (flow §5).** Before the user approves the plan, write only the planning artifacts:
`docs/plans/`, `docs/modules/`, `docs/reviews/`, the PRD status row, `.design-board/`, and
`/tmp/<topic>/`. Every other path waits for the approval, on every tier.

**Executor rule (flow §5).** Ask each track's executor as a choice, once per plan; no
default. Any `PENDING` one blocks execution.

**Environment first.** Before the job line, state `Env: <local-dev | vps> · Harness: <orca | cli>`
(flow §2.0a). Under the `orca` harness, Orca starts every other agent, worktree, and dev server;
never a background agent CLI. Each dispatch starts a fresh agent session.

**Job type first.** Before any edit, run `start-feature` step 0 and say the job type in one line:
`feature`, `bugfix`, `hotfix` (from `main`), `refactor`, `chore`, or `docs`. The branch prefix
is the job type (`feature/`, `bugfix/`, ...). The current branch prefix wins. A `bugfix` or
`refactor` that hits a Standard trigger escalates its tier, not its branch. Entry skill, roster,
and reviewer rules per job: flow §2.0.

### Fast path

A small, reversible change inside one module. It has **none** of these triggers:
- migration, new endpoint, new permission, or auth change;
- contract change: any `openapi.json` diff;
- transaction or data-integrity change, cross-module behavior, or destructive operation;
- unclear business rule, or a bug with an unknown root cause.

Write the plan mini first (`feature-plan/templates/plan-mini.md`): brief, design of at most 10
lines, 1–3 tasks. Render it on the design board. Then ask the Plan stop: the user approves
the plan mini and chooses `Main executor` (flow §5). Then change the code, add or adjust its
test, and run `backend-verify` (or `frontend-verify` for a web app or the packages). No module docs, no doc review, no mode question. Frontend triggers: `frontend-dev-flow`.

### Standard and Full path

Standard: one track and one module. Full: anything bigger (flow §2). Read
`docs/product-context.md` before product-domain work. Before UI work, read `docs/DESIGN.md` and the
`sap-fiori` adapter (`.agents/skills/sap-fiori/references/project-adapter.md`).

1. `start-feature`: job type, branch, run shape, roster, GitHub tracking (with a remote only). Never commit to `main`.
   Parallel agents use separate worktrees. A builder never reviews its own code.
2. `feature-discovery`: sourced research, rules and examples, question rounds until the
   coverage list is `Clear`, then the Ready stop. The user decides the business rules.
3. `feature-design` writes `docs/modules/<module>/`: the complete folder on Full, the delta of
   the touched files on Standard.
4. `feature-plan` writes `docs/plans/YYYY-MM-DD-<topic>.md`. Every task has `REQUIRED SKILL`,
   rule IDs, and `Verification`. Backend contract tasks come before the frontend tasks.
5. Doc review (Full: DESIGN, then PLAN; Standard: one DESIGN+PLAN), then the design board.
6. Start bundle, the second user stop: approve the design and the plan, choose the mode
   ("1 = Full execution, 2 = Step-by-step"). A missing mode or a `PENDING` roster field blocks
   execution (flow §5). No code before this stop (flow §5 → Plan gate).
7. Build layer by layer; `feature-context-load` once per track; on Full with a frontend track
   the contract lock comes first (flow §6.2).
8. Gates: `backend-security-review` / `frontend-security-review` in the building session, then
   the code review by another model family, once per complete track (flow §7). Gates stop only
   for a flow §5 blocker.
   Then UAT for a user-visible change: scripted Playwright cases, an exploratory subagent, and
   the user's sign-off (`docs/testing/browser-ui.md` → UAT phase, ADR 0009).
9. `branch-finish`: the full gate once, then the local merge path. Push and PR only when a remote exists.
10. The end stop: the user approves the merge after `POLICY.md` → Merge rule (ADR 0012).

Explicit user instructions to skip the module docs or the plan win; do not recreate them.
`feature-execute` and `feature-context-load` need a plan.

### Prompt templates

| File | Use when |
|---|---|
| `.agents/prompt-brainstorming.md` | Design or plan with one agent. No mode question before the plan is approved |
| `.agents/prompt-execution.md` | Executing an approved plan. The mode is required |
| `.agents/prompt-review.md` | Reviewing another agent's docs, plan, or code (read-only, other model family). Never your own code |
| `.agents/prompt-pipeline.md` | Running a change end to end with several agents (`orchestrator`) |
| `.agents/prompt-uat-explore.md` | The 7b exploratory UAT run: a new subagent, no diff. Orca browser (Live QA) under the `orca` harness, else Playwright MCP |

## Backend rules (summary)

Binding catalog: `.agents/skills/backend-dev-flow/references/rules.md` (IDs G, C, A, E, D, H, S, T, J).

- A source file holds at most 500 lines without tests (G16). A migration works with the running release (D15).
- One feature = one folder in `src/modules/`; other modules use only its `XxxService` (A01–A03).
- handler → service → repository; thin handlers; SQL only in repositories (A04, A05).
- No `unwrap`/`expect`/`panic!`/`unsafe`/`println!`/lossy `as` outside tests (G01–G04).
- Every protected handler starts with `actor.require(Permission::X)?` (S01). One key finishes one task: a choice
  from another module comes from an options endpoint, never from its read key (S27, `rbac`).
- Every mutation writes an audit entry in the same transaction (S02, D03).
- Parameterized SQL; sort columns from an enum; no queries in loops (D04, D05, D09).
- Delete strategy per table; soft delete needs partial indexes, an archive table, and a retention job (D11).
- Jobs run in `bin/worker.rs`; DB-caused jobs go through the outbox; handlers are idempotent (J01–J03).
- Tests use real Postgres (`#[sqlx::test]`); each endpoint tests 401, and 403 when it checks a
  permission; an authenticated-only endpoint tests 401 and own-row scope (T02, T04).
- Tenant-owned queries filter by the actor's Tenant from the token, never the request;
  cross-Tenant access returns 404 (S09). Row level security is the second protection: every such query runs in
  `platform::db::begin_tenant` (D16, ADR 0019). Own rows across Tenants: `begin_account` (ADR 0022).
- Every `.await` can be the last line that runs: a needed effect goes into the transaction or the outbox (C07).
- An audit row of a participant holds no value of personal data (S28, `docs/conventions/privacy.md`).
- The server computes money, status, and owner fields; money and quota POSTs require an
  `Idempotency-Key` (S10, S11).
- State changes are one conditional UPDATE or a locked check-then-act in one transaction, backed
  by DB constraints (D12–D14).
- Money, quota, and status changes have race, idempotency, statement-count, Tenant isolation,
  and abuse-case tests (T07–T11).

## Frontend rules (summary)

Binding catalog: `.agents/skills/frontend-dev-flow/references/rules.md` (IDs FA, FT, FD, FF, FU, FS, FQ).

- Start from the working example `.agents/skills/frontend-dev-flow/templates/app` (`bun run check:template`). New to
  Svelte: `docs/conventions/svelte-guide.md`.
- BFF: only server code reaches the API. The browser never holds a token (FA02, FS02).
- Feature code in `src/lib/features/<feature>/`; thin routes; `#lib/...` imports (FA01, FA05).
- One owner per value: server data in TanStack Query, list state in the URL, form values in Superforms,
  UI state in runes (ADR 0007).
- One `QueryClient` per request on the server. No request or user data in a module (FA07).
- Every `/bff/*` handler and every form action checks the session and the permission first. A layout
  guard and a hidden button are UX only (FS01).
- DTO types come from `@aksara/api-client`; form schemas `satisfies` them (FT02, FF02).
- API errors become a field error, a form message, or a generic text (FD03, FF06, FS06).
- Svelte 5 runes only; no `$effect` to derive or fetch (FT04, FT05).
- `packages/ui` components and semantic tokens only; `docs/DESIGN.md` owns the UI rules (FU01, FU02).
  `sap-fiori` answers what it leaves open; `docs/DESIGN.md` wins on a conflict.
- The frontend asks for an operation, never for a key by hand (FS12).
- An open form shows a banner when its record changed elsewhere. Every edit sends its `version` (FD11, D12).
- After a mutation, invalidate only the related keys, here and in the other tabs (FD10). Clear the cache on sign-out, session end, and
  account change (FD05).
- Money, quota, and exam submits send one `Idempotency-Key` per form instance. The client never sends a
  price, a total, or a score (FS09, FS10).
- Names, emails, and answers never go into a URL or a log (FS11).

## Docs

| File | Owns |
|---|---|
| `docs/ai-development-flow.md` | Lifecycle: tiers, phases → skills, mode, parallel work, contract lock, evidence |
| `docs/product-context.md` | Product identity, vocabulary, Tenant and identity invariants |
| `docs/prd/README.md` | Feature list with status; requirements of the Portal (`portal.md`) and the Exam (`exam.md`) |
| `docs/team.md`, `docs/qa/` | Team mode (`solo` or `team`), the positions SA, ARC, BE, FE, QA, and their hand-offs; QA reports |
| `docs/architecture/` | Architecture decision records |
| `docs/DESIGN.md` | UI rules `DS-xxx` and visual tokens |
| `docs/conventions/` | `writing-standard.md`, `testing-policy.md`, `discovery.md`, `operations.md` (alerts, backups, server settings, release), `privacy.md` (law, data register, leaks), `svelte-guide.md` |
| `docs/testing/` | Verification playbooks: API, browser/UI, CI (`ci.md`), k6 tiers (`k6.md`, T12) |
| `docs/modules/<module>/` | Permanent module docs: PRD-lite, ERD, flows, API, UI |
| `docs/plans/` | One plan per change: tasks, ownership, Execution Context, ledger |
| `docs/reviews/` | Cross-agent review records and security evidence |
| `docs/lessons/` | Lessons from agent mistakes: one rule each, with an index and a checker |
| `docs/uat/` | UAT records and the case template (ADR 0009) |

## Testing policy

Owner: `docs/conventions/testing-policy.md`. Recipes: `docs/testing/README.md`.

- Backend services and endpoints, frontend logic, and every bug fix are test-first.
- Presentation-only UI needs visual evidence, not a new test. Playwright runs without a question,
  except an E2E write to a non-`_uat_` database (FQ06, `docs/testing/browser-ui.md` → Browser runs).
- Per task, run only the tests of the module or feature under change. The full gate runs once
  on the final code, in `branch-finish` or O7 (`docs/conventions/testing-policy.md` → Bounded).
- Documentation-only or skill-only changes run no build or app tests; the merge needs the
  `POLICY.md` item 2a script tests.
- Never skip, `#[ignore]`, or weaken a test or a lint to get green.
- k6: dev and CI check integrity only, with no latency claims; performance runs only on the VPS
  or staging (T12).

## Definition of done (backend)

All green, run from the repo root, with output seen in this session. This full gate runs once
on the final code (`branch-finish` §2 or O7); task work runs the module's tests only:

```bash
rustup check                             # before a push: stable must show "up to date"
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo sqlx prepare --workspace --check -- --all-targets --all-features   # when a query! changed
cargo deny check                         # when dependencies changed
bun run check:migrations                  # when a migration changed
bun turbo run openapi --filter=core-api       # when the contract changed; commit openapi.json
bun turbo run check --filter=...core-api      # frontend still compiles against the contract
```

If a step cannot run (toolchain missing, Postgres down), say which step and why. Do not call
the work done.

## Definition of done (frontend)

All green, with output seen in this session (details in `frontend-verify`):

```bash
bun turbo run build --filter=@aksara/api-client   # when openapi.json changed
bun run lint:web                                   # Prettier and ESLint, all frontend code
bun turbo run check test build --filter=!core-api --concurrency=1
bun .agents/skills/frontend-verify/scripts/verify-greps.ts
bun run check:template                             # when the example or a library version changed
bun audit                                          # when dependencies changed
```

The `browser` test project needs Chromium once per machine: `bunx playwright install chromium`
(ask first).

## Local setup

No Docker (ADR 0002). Postgres and Redis run on the host and are shared with other projects.

| Service | Local value |
|---|---|
| Postgres 18 | Database `aksara_dev`. `#[sqlx::test]` creates a temporary database per test from `DATABASE_URL`, so the role needs `CREATEDB` |
| Redis 8 | Index 8 for development (`REDIS_URL`), index 9 for tests (`REDIS_TEST_URL`). Check an index before you take another one |
| API | `127.0.0.1:3100` |
| Admin web | `http://localhost:5184` |
| Portal web | `http://localhost:5185`. Google sign-in needs `GOOGLE_CLIENT_ID` and `GOOGLE_CLIENT_SECRET` |
| Mailpit | SMTP `127.0.0.1:1025`, inbox `http://127.0.0.1:8025`. On an Intel Mac take the release binary, not Homebrew (L010) |
| versitygw (S3) | Only for the storage adapter tests, when ADR 0013 is built |

The API, the worker, and the HTTP and job tests run as the role `aksara_app` (ADR 0019). The local role must be a superuser, or
run `psql -c 'GRANT aksara_app TO <your role>'` once per cluster. CI connects as the superuser.
The local Redis has no AOF: acceptable for development only (J08).

```bash
pg_isready && redis-cli ping              # both services up
createdb aksara_dev                       # once
createuser --no-login aksara_app          # once per cluster: the tests run as this role (S17)
cp .env.example .env                      # then fill the empty keys with `openssl rand -hex 32`
cargo install sqlx-cli --version 0.9.0 --no-default-features --features rustls,postgres
cargo install cargo-deny
bun install
bun run --cwd apps/core-api migrate       # embedded migrations; sqlx-cli is for authoring
bun run --cwd apps/core-api create-admin <email> "<name>"  # asks for the password
bun run dev                               # API, worker, Admin web, and Portal web together
```

Cargo never deletes old `target/` artifacts. Run `cargo clean` after `rustup update`.

## Skills

`.agents/skills/` is canonical; `.claude/skills` is a symlink. Edit skills only there, in
English. Keep each `SKILL.md` short; details go to `references/` or `templates/`. The
`description` in each `SKILL.md` says when to use it. Keep each description at most 1024
characters (the Agent Skills spec limit) and all descriptions at most 11000 characters (`scripts/check-skill-descriptions.ts`). Put the key use case first.

- **Process:** `start-feature` (always first), `feature-discovery` and `feature-design`
  (Standard, Full), `module-documentation`, `design-board`, `feature-plan`, `feature-context-load`,
  `feature-execute`, `orchestrator`, `bug-fix`, `branch-finish`, `github-tracking` (only with a remote),
  `lessons-learned`.
- **Backend:** `backend-dev-flow` (always first), `backend-module`, `backend-endpoint`,
  `backend-database`, `backend-auth`, `backend-jobs`, `backend-testing`,
  `backend-security-review`, `backend-code-review`, `backend-verify`.
- **Frontend:** `frontend-dev-flow` (always first), `frontend-api-client`, `frontend-route`,
  `frontend-forms`, `frontend-ui`, `frontend-auth`, `frontend-testing`,
  `frontend-security-review`, `frontend-code-review`, `frontend-verify`, `sap-fiori` (UX guidance).
- **Backend and frontend together:** `rbac`, `live-updates`, `import-pipeline`, `export-csv`, `print-report`, `file-upload`.

`sap-fiori` and `lessons-learned` are vendored. Edit only the local files that their `SOURCE.md` names.
In the lessons commands below, write `bun` for `node`: this repo runs scripts with Bun.

The security and code review gates record their findings and continue; they stop only for a
flow §5 blocker. The user stops are Ready, the start bundle, and the merge (Fast and Bug: the
Plan stop and the merge).

## Open decisions

These block the parts that depend on them. Ask the user; do not choose silently.

| Decision | Blocks |
|---|---|
| The rows marked `[proposal]` in `docs/prd/portal.md` and `docs/prd/exam.md` | The Ready stop of the module that uses them |
| Registration fee through Aksara: provider, service fee, refund, payout | The payment mode `aksara` |
| List loading mode of each new list screen: `paged` (default), `infinite`, or `infinite-virtual` | That screen; record the answer in `ui.md` |

Decided: stack (ADR 0001), local services (0002), jobs (0003), one web app per identity (0005), layout and
state owners (0007), a separate exam service (0008), UAT (0009), local merge without a remote (0012), object
storage (0013), MFA and account recovery (0014), Portal scopes and roles (0015), participant access and exam
address (0016), one key per task (0017), live updates (0018), row level security (0019), internal organization (0020), Portal sign-in and mail (0021), own rows across Tenants (0022). Product answers of the owner: `docs/prd/portal.md`, `docs/prd/exam.md`.

<!-- lessons-learned:start -->
## Lessons learned

This repo records agent mistakes as lessons in `docs/lessons/` so they do not repeat.

- Before a task that changes code, run `node docs/lessons/lessons.mjs find <keywords>`. Read every hit.
- After a mistake that will likely repeat and is not written down anywhere, record a lesson before the next task. Skip one-offs.
- To record a lesson, use the `lessons-learned` skill. Without the skill, run `node docs/lessons/lessons.mjs new` and fill the five sections.
- End every report with `Lessons: L0NN | none — <reason>`. If you recorded a lesson, run `node docs/lessons/lessons.mjs check` first.
- Gate commits on the check: `node docs/lessons/lessons.mjs check && git commit ...`.
- When `status` or `check` prints `fold: due`, run the fold from the `lessons-learned` skill. In mode `ask`, show the fold table and wait for approval.
<!-- lessons-learned:end -->
