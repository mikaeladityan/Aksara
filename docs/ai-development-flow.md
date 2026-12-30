# AI Development Flow

This file is the authority for the lifecycle of every agent change: tier, phases, execution
mode, parallel work, reviews, and evidence. `AGENTS.md` keeps the short form and the coding
rules. If the two disagree on the lifecycle, this file wins. Fix `AGENTS.md` in the same change.

This flow uses no personal workflow plugin. Each phase has one project skill (§4). Never load a
`<plugin>:<skill>` workflow skill as a replacement or a helper. `.claude/settings.json` turns such a
plugin off, and `check:workflow` fails when a listed plugin is on.

<!-- workflow-contract:start -->
Phases: start-feature -> feature-discovery -> feature-design -> feature-plan -> feature-context-load -> feature-execute -> branch-finish
Bug: bug-fix
BE entry: feature-context-load -> backend-dev-flow
FE entry: feature-context-load -> frontend-dev-flow
Gates: backend-security-review, backend-code-review, frontend-security-review, frontend-code-review
Verify: backend-verify, frontend-verify
Modes: 1 = Full execution, 2 = Step-by-step
Team: solo | team; positions SA, ARC, BE, FE, QA; QA report docs/qa/<date>-<topic>.md
<!-- workflow-contract:end -->

`bun run check:workflow` compares the block above with the skills on disk. Each phase has one project skill (§4). The layer skills (`backend-*`,
`frontend-*`) carry the SOP. The process skills only route, gate, and record.

## 1. Principles

1. **Every tier discovers, designs, then plans; the depth scales with risk** (§2). Every job
   starts with written requirements, a design, and a task list, shown on the design board. Fast
   and Bug write a plan mini; Standard and Full run `feature-discovery`, then write module docs
   and a full plan.
2. **Layer skills own the "how":** every task names its `REQUIRED SKILL` and rule IDs. A process
   step never replaces a layer skill.
3. **Discover before asking:** read the real code and research known practice with sources
   first (`docs/conventions/discovery.md`). Ask only what the findings cannot answer.
4. **The user decides the business rules:** the agent proposes a sourced default for each
   question; it never fixes a rule alone (`feature-discovery`). Questions go in rounds of at
   most 5, each with a recommended default.
5. **User stops** (§5): on Standard and Full, Ready (requirements), the start bundle (design,
   plan, mode), and the end (report, merge). Fast and Bug stop only at the end. Between the
   stops, work stops only for a blocker of §5.
6. **Plans hold decisions, not code:** a task names files, skill, verification, and owner. The
   code comes from the layer skill templates.
7. **Review at the review points only** (§7): the design and plan bundle, a settled track, the
   final branch. No review per task or per layer. The reviewer is another
   model family than the builder. Different blind spots catch the missed defect and reject the
   builder's false positives. Round 2 and later check only the delta and the open findings.
8. **Verify in two steps:** the module's tests while you work. The full gate (`backend-verify`,
   `frontend-verify`) runs once on the final code: `branch-finish` §2, or O7 under the
   `orchestrator`. `branch-finish` reuses the O7 output when no commit followed it.
9. **Parallel only with disjoint ownership:** with a frontend track, only after the contract lock (§6).

## 2. Choose the job type, then the tier

### 2.0 Job type

`start-feature` step 0 detects the job type and states it with the team mode (`solo` | `team`,
set in `docs/team.md`). Team mode gives each phase an owner position with a
hand-off (`docs/team.md` → Team mode); it does not change the phases. This table is the single source for the job type.

| Job | Detect when the request or the repo shows | Branch | Entry | Tier | Skips | Code reviewer default |
|---|---|---|---|---|---|---|
| `feature` | New module, endpoint, screen, field, filter, or flow ("tambah", "bikin fitur", "kita butuh") | `feature/` | `start-feature` → `feature-discovery` (Standard, Full) or `feature-plan` plan mini (Fast) | Fast, Standard, or Full | Roster except `Main executor` (§5), doc review, Ready stop, and start bundle on Fast | Roster (`start-feature` step 4) |
| `bugfix` | Wrong behavior, an error, a failing test or CI job ("bug", "gagal", "kenapa 500", "data salah") | `bugfix/` | `bug-fix` (its plan mini holds the bug report) | Bug | Module docs, roster except `Main executor` (§5), doc review | Other model family, asked in the step 0 line |
| `hotfix` | Production is broken now and cannot wait ("urgent", "prod down", "pelanggan tidak bisa bayar") | `hotfix/`, always from `main` | `bug-fix`, smallest fix only | Bug | Module docs, roster except `Main executor` (§5), doc review, refactors | Other model family, review cap 2 (`bug-fix` §7) |
| `refactor` | Same behavior, new structure or speed ("rapikan", "refactor", "pecah file", "lambat") | `refactor/` | The layer skill; the existing tests pass before and after | Fast; Standard when it touches the contract or more than one module; Full when it crosses modules with a contract change | As its tier | Roster (`start-feature` step 4) on Standard and Full |
| `chore` | Dependency, toolchain, config, CI, or script change | `chore/` | Plan mini, Plan stop (§5), then `backend-verify` / `frontend-verify`, plus `cargo deny` / `bun audit` | Fast | Module docs, roster except `Main executor` (§5), doc review | Other model family when the change touches `.claude/`, `.gemini/`, `scripts/`, or `.github/workflows/`; `none` otherwise, unless the user asks |
| `docs` | Docs, skills, or agent config only | `docs/` | Plan mini, Plan stop (§5), then edit | Fast | Build, app tests, roster except `Main executor` (§5) (item 2a script tests still run) | Other model family when the change touches `.agents/`, `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `docs/ai-development-flow.md`, `docs/team.md`, `POLICY.md`, `.claude/`, `.gemini/`, or `scripts/`; `none` otherwise |

Detection rules:

1. The current branch prefix wins. On `bugfix/x`, the job is `bugfix`; do not ask again.
2. Otherwise classify the request with the table. If two jobs fit, ask with both as options.
3. Before any edit, state one line that the user can correct:
   `Job: bugfix · Branch: bugfix/order-total-rounding · Entry: bug-fix · Reviewer: codex:<model>`.
4. The tier, not the job, decides the roster: every job on Standard or Full runs `start-feature`
   step 4. A `bugfix` or `refactor` that hits a Standard or Full trigger changes its tier, not
   its branch. Before its next edit, run `start-feature` step 4 (roster), then
   `feature-discovery`, `feature-design`, and `feature-plan`. Its plan mini becomes the
   discovery input.
5. `branch-finish` §1 checks the branch name (§8.2). It refuses `main`, a branch without a prefix
   from this table, and a name that is not kebab-case.

### 2.0a Session environment

`start-feature` step 0 checks where the work runs, before the job line:

```bash
uname -s
printf 'ssh=%s orca=%s chat=%s\n' "${SSH_CONNECTION:-<unset>}" "${ORCA_TERMINAL_HANDLE:-<unset>}" "${ORCA_AGENT_SESSION_ID:-<unset>}"
ORCA="${ORCA_CLI_COMMAND:-orca}"  # an Orca chat session sets ORCA_CLI_COMMAND, not orca on PATH
[ -n "${ORCA_TERMINAL_HANDLE:-}${ORCA_AGENT_SESSION_ID:-}" ] && $ORCA status --json
```

| Value | Detect |
|---|---|
| Env `local-dev` | `Darwin` and no `SSH_CONNECTION`: the owner's Mac (`AGENTS.md` → Local setup) |
| Env `vps` | `Linux`, or `SSH_CONNECTION` set. Its databases can hold real data |
| Harness `orca` | One of the two Orca variables is set, and `orca status` shows `result.app.running: true` |
| Harness `cli` | Any other case |

State one line and let the user correct it: `Env: <local-dev | vps> · Harness: <orca x.y | cli> ·
Session: <agent:model>`. Record it in the plan. When signals disagree, ask.

- **Env `vps`:** no `brew` command. Before the first write to a database, show its name and ask. A
  `#[sqlx::test]` or `_uat_` database needs no question.
- **Harness `orca`:** Orca starts every other agent, worktree, and server, and shows its ports. Never use a
  background shell job or `git worktree add` for them. Each launch is a fresh session. Commands:
  `orchestrator/references/transports.md` §1 and §3. The session's own subagents stay allowed for reads,
  research, and the 7b run. A `cli` row needs the user's choice, with the reason in the plan.

### Tier

State the tier in one line before you edit a file. The user can override it. If a change fits
two tiers, choose the higher one and say why.

| Tier | Use when | Discovery and design (`feature-discovery`, `feature-design`) | Plan (`feature-plan`) | Doc review | Gates |
|---|---|---|---|---|---|
| **Fast** | Small, reversible change in one module or feature folder, with none of the triggers in `AGENTS.md` → Fast path | The `## Design` section of the plan mini, at most 10 lines, with its `Coverage:` line | Plan mini (`templates/plan-mini.md`): brief, design, 1–3 tasks | None | `backend-verify` / `frontend-verify`; the job's reviewer (§2.0) |
| **Standard** | One track (backend only or frontend only) and one module. Allowed triggers: migration, new endpoint, an additive contract change, new route, form, or action, new permission key, a transaction or data-integrity change inside the module | Discovery to Ready, then the delta in the touched files of `docs/modules/<module>/` (or an ADR for a platform change) | Full plan (`templates/plan.md`) | One combined DESIGN+PLAN review | Security and code review of the track, then verify |
| **Full** | Both tracks, a new module, cross-module behavior, a destructive data operation, an unclear business rule, a breaking contract change, or an open decision from `AGENTS.md` | Discovery to Ready, then the complete `docs/modules/<module>/` | Full plan | DESIGN review, then PLAN review | Contract lock, then security and code review per track, then verify |
| **Bug** | Unexpected behavior | The bug report in the plan mini: symptom, repro, expected result with its source (the user confirms it when no doc or test states it), root cause, fix | Plan mini with the failing test as T1 | None | Security and code review (`bug-fix` §7); escalate to Standard or Full when the fix hits their triggers |

Every tier renders its design and plan on the design board before work starts
(`design-board`). Documentation-only and skill-only changes use the Fast tier and run no build
or app test. Their merge needs the `POLICY.md` item 2a script tests. The dev-flow skills say "Fast path" for Fast and "Standard/Full path" for every higher
tier. "Full execution" is an execution mode (§5), not a tier.

### 2.1 Fast tier finish

A Fast change has a plan mini and no ledger table. Commit it on the branch of its job type
(§2.0). The verify output goes in the plan mini's `## Record` and the PR. `branch-finish` skips
its ledger and gate checks, unless the job has a reviewer (§2.0).

### 2.3 Foundation

The first build (the backend platform, Admin login and RBAC, `apps/admin-web`, and this flow) started
before the plan gate existed, so `check:plan-gate` does not apply to `feature/foundation`. Every later
branch uses this flow in full.

## 3. Phases and skills

| # | Phase | Skill | Output | Exit |
|---|---|---|---|---|
| 0 | Branch | `start-feature` | Branch or worktree | Branch active |
| 0.5 | Discovery and refinement (Standard, Full) | `feature-discovery` | Module README: problem, findings with sources, rules, examples, coverage, clarifications | The user answers the Ready stop (§5) |
| 1 | Design (every tier, depth per §2) | Standard, Full: `feature-design` + `module-documentation`. Fast, Bug: `feature-plan` → Plan mini (`bug-fix` §2–§4 first for Bug) | Standard, Full: `docs/modules/<module>/`; with screens, `ui.md` first, then `api.md`, `data.md`, `flow.md` (`feature-design` step 3). Fast, Bug: the plan mini's `## Design` | Design written; doc review done (Standard, Full) |
| 2 | Plan (every tier) | `feature-plan` | `docs/plans/YYYY-MM-DD-<topic>.md` (plan mini for Fast and Bug) | Board rendered. Standard, Full: the user approves the start bundle (§5). Fast, Bug: the user answers the Plan stop (§5) |
| 3 | Context | `feature-context-load` | Context message per track | Contract found |
| 4 | Contract lock (Full with a frontend track) | `backend-dev-flow` → layer skills | Contract commit SHA | `openapi.json` and `api-client` build pass |
| 5 | Build | `feature-execute` → `backend-dev-flow` / `frontend-dev-flow` | One commit per task | Each task's `Verification` passes |
| 6 | Gates | `backend-security-review`, `backend-code-review`, `frontend-security-review`, `frontend-code-review` | Findings with dispositions | Every finding has a disposition; CODE review `APPROVED` (§5: no user stop unless a blocker) |
| 6.5 | UAT (a job that changes a route, screen, form, or user flow) | `docs/testing/browser-ui.md` → UAT phase | `docs/uat/<date>-<topic>.md`, PNG in Git, videos on the `uat-evidence` release | 7a cases pass, 7b findings have dispositions; rerun the affected cases after a fix. Every other job writes `UAT: n/a — <reason>`; the run needs no question (FQ06); a run the user stopped writes `UAT: skipped — user said no` |
| 7 | Verify and QA | `backend-verify` / `frontend-verify`; `docs/qa/README.md` | Verification report; the QA report when it is required | All steps green; QA result `PASS` |
| 8 | Finish | `branch-finish` | Commit, end report; a PR when a remote exists | `Finish` as the plan says; the merge into `main` needs the user (the end stop) |
| — | Bug | `bug-fix` | Plan mini with the bug report → failing test → fix | Test passes, verify green |
| — | Multi-agent run | `orchestrator` | Pipeline report | User decides merge |
| — | GitHub tracking (optional, asked in phase 0) | `github-tracking` | Milestone, one issue per track, ticks per task | Issues and milestone closed at finish |

| Document | Lifetime | Owner skill |
|---|---|---|
| `docs/prd/README.md` | Permanent; the package-level feature list with status | `feature-discovery` (`idea`, `ready`), `feature-design` (`designed`) |
| `docs/team.md` | Permanent; the team mode line | the user |
| `docs/modules/<module>/` | Permanent; updated by every change to the module | `module-documentation` |
| `docs/plans/YYYY-MM-DD-<topic>.md` | One per change, every tier (plan mini for Fast and Bug) | `feature-plan` |
| `docs/reviews/YYYY-MM-DD-<topic>-<stage>-r<n>.md` | One per review round | `orchestrator`, `.agents/prompt-review.md` |

Prompt templates (`AGENTS.md` → Prompt templates): `prompt-brainstorming.md` for phases 0.5–2,
`prompt-execution.md` for phases 3–7, `prompt-uat-explore.md` for the 7b run of phase 6.5.

## 4. Phase skills

Each phase in §3 has one project skill. Load it; it holds the steps and the checks. Two helpers
have no phase row:

- Codebase discovery and research: `feature-discovery` step 2, and step 1 of `feature-design`
  and `feature-plan`, by `docs/conventions/discovery.md`.
- Visual check: `design-board`, one local HTML page for every tier; the user answers in the
  terminal.

## 5. User stops and execution mode

This section owns the user stops, the plan gate, the executor rule, and the execution mode.
Standard and Full have **three** user stops; Fast and Bug have **two** (the Plan stop and the end):

1. **Ready** (Standard, Full), at the end of `feature-discovery`. The user confirms the problem,
   the rules, the examples, and the `ASSUMPTION` rows. The discovery question rounds come
   before it; they are part of this stop, not blockers.
2. **Start bundle** (Standard, Full), after the doc review is `APPROVED`. In one message, the
   user approves the design and the plan as one set. The user also chooses the execution mode
   and fills any `PENDING` roster field. The roster itself is asked earlier, in `start-feature` step 4.
   **Plan stop** (Fast, Bug), after the board of the plan mini. In one message, the user
   approves the plan mini (`ya` | `revisi <apa>`) and chooses `Main executor`. The plan mini
   runs in mode 1. A `hotfix` has this stop too: keep the message short. No doc review comes
   before this stop; the reviewer of a Fast or Bug job reviews the final commit (§7).
3. **End** (every tier): the finish report and the merge (`branch-finish`, `POLICY.md`). After
   a UAT run, the UAT sign-off on the result (`UAT ok` or `revisi <apa>`) is part of this stop.
   The UAT run itself needs no question (FQ06, `docs/testing/browser-ui.md` → Browser runs).

**Plan gate** (every tier and job). Before the user approves the plan, write only `docs/plans/`,
`docs/modules/`, `docs/architecture/`, `docs/reviews/`, the status row in `docs/prd/README.md`,
`.design-board/`, and scratch in `/tmp/<topic>/`. Every other path waits. Reading code, running existing
tests, and probes in a scratch worktree are allowed. An explicit user instruction to skip the plan
approves the stated work; the executor rule still applies. `bun run check:plan-gate` checks the commit
order, not the consent.

**Executor rule.** No executor has a default. Ask one executor per track, once per plan, as a selectable
choice (Claude Code: `AskUserQuestion`), in `start-feature` step 4 or in the Plan stop. `Main executor`
runs the contract track or the only track; each other track gets its own question.
- Silence, a blanket "ok", an earlier plan, or the transport fills nothing: the field stays `PENDING`.
- No task runs while an executor of the plan is `PENDING` (`feature-execute` §1). A session that is not
  the executor of its track stops and asks.
- An executor other than this session makes the transport `orca` or `cli` (§2.0a, `orchestrator`).

**Dialog rule.** Every stop and every question of this flow uses the selectable question tool
(`AGENTS.md` → Communication rules, item 8). "In one message" means one dialog. A dialog holds at most 4
questions; a longer round uses a second dialog.

Between the stops, the gates do not wait for the user. A security finding gets its
disposition and its fix. The CODE review loop runs until `APPROVED`
(`orchestrator/references/review-loop.md`). Work stops early only for a blocker:

- material ambiguity, or a change of scope, the module docs, or the plan. A Bug whose expected
  result no doc or test states is a material ambiguity (`bug-fix` §2);
- a failed baseline, three failed fixes for one problem (§8), or a missing tool or service;
- a destructive action, missing authority, or an open decision from `AGENTS.md`;
- a high security finding the fix cannot close, a review `BLOCKED`, or a reviewer failure twice;
- a review cap reached with high or medium findings open.

The mode question: `Execution mode? 1 = Full execution, 2 = Step-by-step.`

- Ask it once, in the start bundle. Record it in the plan. Never infer the mode from the CLI,
  the executor, an earlier session, or silence.
- **1 = Full execution:** before each task, write `Invoking <skill> for <T#> <layer>.` Then
  continue without waiting.
- **2 = Step-by-step:** write the same line, then wait for the user's go-ahead before each task.
  One task is one layer (`feature-plan`), so this is also one stop per layer. Under the
  `orchestrator`, mode 2 launches one task per worker. Mode 2 adds these stops; the gates
  still do not wait.
- Subagents inherit the mode. They do not ask again and do not approve themselves.
- The same rules hold inline and under the `orchestrator`.

## 6. Parallel work

### 6.1 Where parallel work is allowed

| Case | Rule |
|---|---|
| Two features at the same time | One branch and one worktree per feature (`start-feature`). Never two agents in one checkout on different branches |
| One feature, both tracks | Backend ‖ frontend after the contract lock (§6.2). Each track has its own worktree and branch (`<branch>-be`, `<branch>-fe`, from the plan's branch); the orchestrator merges them back. In `team` mode, `BE` and `FE` own the two tracks and review each other's track (`docs/team.md`) |
| Two backend modules in one feature | Parallel only when they share no file from §6.3 |
| Review | A reviewer runs read-only and can run beside any writer |

### 6.2 Contract lock

The frontend track types against `openapi.json`, so it starts only after the contract exists.

1. One backend owner writes the migration and runs it (`backend-database`).
2. The same owner writes `model.rs`, `dto.rs`, permission keys, and `routes.rs` with
   `#[utoipa::path]`, and registers the module in `app.rs` and `state.rs`.
3. Register a route only with a working handler and its HTTP test, written first. Keep a
   route whose handler is not ready out of `routes.rs` and `openapi.json`. Never use
   `todo!()` (G01). `AppError` has no stub variant.
4. Run `bun turbo run openapi --filter=core-api` and `bun turbo run build --filter=@aksara/api-client`.
5. Commit. Record the commit SHA in the plan as the contract SHA.

After the lock, only the backend owner changes the contract. A route added later is a contract
change. The owner regenerates
`openapi.json` and records a new contract SHA. The frontend track pauses until it rebuilds
`api-client` against the new SHA.

### 6.3 Files with one writer

One owner at a time writes these shared files. The plan names the owner.

| Area | Files |
|---|---|
| Rust workspace | `Cargo.toml`, `Cargo.lock`, `apps/core-api/Cargo.toml` |
| Backend wiring | `apps/core-api/src/app.rs`, `apps/core-api/src/state.rs`, `apps/core-api/src/permission.rs` (permission registry) |
| Backend data | `apps/core-api/migrations/` (contract lock owner), `.sqlx/` (`cargo sqlx prepare` by one owner at integration) |
| Contract | `apps/core-api/openapi.json` (generated by the backend owner only) |
| JS workspace | root `package.json`, `bun.lock`, `turbo.json`, `apps/*/package.json`, `packages/ui/package.json`, `packages/web-core/package.json` |
| Frontend wiring | per app: `src/hooks.server.ts`, `src/hooks.ts`, `src/app.d.ts`, `src/app.html`, `src/app.css`, `src/params.ts`, the root and `(app)` layouts, `src/lib/server/`, `vite.config.ts`; shared: `packages/ui/`, `packages/web-core/` |
| Agent docs | `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.agents/` |
| Product status | `docs/prd/README.md` (the inline session or the orchestrator only) |

Within one feature, the backend module folder and the frontend feature folder each have one owner.

### 6.4 Environment isolation

| Resource | Rule |
|---|---|
| Postgres | One database per worktree in `DATABASE_URL`. Migrations run only against that database. `#[sqlx::test]` creates a temporary database per test |
| Redis | One database index per worktree (`redis://localhost:6379/<n>`). The main checkout uses 8, tests use 9. Other local projects use other indexes. Run `redis-cli -n <n> dbsize` and `redis-cli client list` before you assign one; never flush a shared index |
| Cargo | Two cargo commands in one worktree wait for the same build lock. Do not share `CARGO_TARGET_DIR` between worktrees that build at the same time |
| Ports | Different API and Vite ports per worktree. The main checkout uses 3100 (API) and 5184 (admin). Check a port with `lsof` before you use it |

### 6.5 Dispatch prompt

Every subagent or worker prompt contains:

1. Plan path, task numbers, and track.
2. `REQUIRED SKILL` and rule IDs per task, copied from the plan.
3. Files it may write and files it must not write.
4. Base commit, contract SHA, and execution mode.
5. Its database and Redis index (§6.4).
6. The `Verification` command per task.
7. Report format: changed files, commands with exit codes, RED → GREEN evidence, commit SHAs,
   ledger rows for the coordinator to copy (§7), and `Outcome: succeeded | failed | checkpoint`.

The coordinator never edits a worker's files. It sends a fix back to the owner.

## 7. Reviews and evidence

**When.** The four gates run once per track. The security gates (`*-security-review`) run in the building
session, then the CODE review runs. A review starts only on a complete target: every module doc (DESIGN),
the whole plan (PLAN), the closed track (CODE), or the merged tracks (CODE branch).

**Who.** The reviewer is another model family than the author (`orchestrator/references/roster.md` §4,
`.agents/prompt-review.md`). A builder never reviews its own code. The CODE review is mandatory for every
job with a code reviewer in §2.0. A Bug fix skips it only when its report records
`Review: none (user decision)`. DESIGN and PLAN reviews are mandatory under the `orchestrator`; inline,
they run when the roster names a doc reviewer. A `docs` job with a reviewer gets one review of its diff.

**Loop.** Round 1 reads the whole target. Later rounds read the diff since the last reviewed SHA and the
open findings; a new finding outside it needs high severity. Fix every accepted finding of a round before
the next one. Stop at the first `APPROVED` (`orchestrator/references/review-loop.md`). Each finding is
accepted and fixed, or rejected with evidence.

**After the approval.** Status edits land before the last round. After the approved commit, only review
records and ledger rows may follow (`POLICY.md` → Merge rule, item 3).

**Ledger.** One table at the end of the plan, one row per task, launch, and stage: `task`, `launch`,
`security`, `review-<STAGE>`, `verify`, `cleanup`. Only the plan's owner writes it. A worker reports its
rows.

**Commits.** Conventional Commits: `<type>(<scope>): <summary>` with `feat`, `fix`, `docs`, `style`,
`refactor`, `perf`, `test`, `build`, `ci`, `chore`, or `revert`. A plan task adds its ID:
`feat(orders): T4 add cancel service`.

**Claims** need fresh output of this session. A subagent report is not proof: check its commit, and rerun
its `Verification` when in doubt.

## 8. Failures

| Failure | Response |
|---|---|
| Baseline fails before your change | Stop. Show the output. Do not attribute it to the change |
| Test fails during a task | `bug-fix` §1–§6 (root cause, failing test, fix). Inside `feature-execute`, skip `bug-fix` §7–§8: the task's `Verification` and the track gates cover the fix. Record the root cause in the ledger row. Do not stack guesses |
| Contract drift after the lock | Pause the frontend track. Backend owner regenerates. New contract SHA |
| Two writers touched one file | Stop one writer. Compare both diffs. Merge in sequence |
| Toolchain or service missing | Report the step that cannot run. The work is not done |
| Three failed fixes for one problem | Stop and question the design with the user |

A mistake that can repeat becomes a lesson (`lessons-learned`). Record it when the cause is known:
`docs/lessons/` keeps the story, and the skill or catalog that owns the topic gets the rule with the
lesson id. Prefer a lint, a test, or a script check over text. Before the first edit and before the first
debugging hypothesis, run `bun docs/lessons/lessons.mjs find <words>` and read each hit.
`branch-finish` §3 (or `bug-fix` §8) closes this once per job and ends the report with the
`Lessons:` line. A one-step slip or a product decision needs no lesson. A fold is its own `docs` job.

## 8.1 Scratch files and probes

- Scratch, probes, and script fixtures go to `/tmp/<topic>/` or `.design-board/`, never under `apps/`,
  `packages/`, `crates/`, `docs/`, or `.agents/`. Permanent fixtures follow the test layout.
- On a product path, never run a recursive delete, `git reset --hard`, `git clean -f`, or a whole-tree
  `git restore`. The deny rules catch the common forms only. Verify the target before any delete.
- Never send a tool call as a placeholder: it runs.
- After the merge, `branch-finish` §7 removes the worktrees, the scratch, and stale caches.

## 8.2 No hooks

The repo uses no Git hooks (lefthook, pre-commit, pre-push, commit-msg) and no agent hooks
(Claude Code `PreToolUse` or similar); they looped and blocked work. Do not add, install, or require a hook. The agent deny rules keep
refusing `core.hooksPath` changes. Each check runs as an explicit step:

| Check | Where it runs |
|---|---|
| Branch name and job-type prefix | `branch-finish` §1: `bun scripts/check-protected-branch.ts --branch <name>` |
| Conventional Commits | `branch-finish` §1: `bun scripts/check-commit-msg.ts --range <base>..HEAD` |
| Plan approved before other paths change | `branch-finish` §1: `bun run check:plan-gate` |
| Contract block, skill frontmatter, symlink, references | `branch-finish` §1 and CI: `bun run check:workflow` |
| Paths, scripts, and skills named in the docs exist | `branch-finish` §1 and CI: `bun run check:refs`. A path that is planned but not built goes in `scripts/planned-paths.json`; the check fails when that path exists |
| Local Rust stable is current | `branch-finish` §5: `bun scripts/check-rust-stable.ts` |
| Every required env key of `Config::from_env` is in the CI env block | `bun scripts/check-ci-env.ts`; its test runs in CI under `bun test scripts/`. Add a new required key to the `ci.yml` env block in the same commit |
| Each skill description has at most 1024 characters (Agent Skills spec), all descriptions at most 11000 | `branch-finish` §1: `bun scripts/check-skill-descriptions.ts`. CI runs its test (in `backend` and `frontend`) only when the PR changes code, not on a skills-only PR |
| fmt, clippy, tests, `.sqlx`, rule greps | `backend-verify`, `frontend-verify`, and CI |
| Lesson files and their index agree | `branch-finish` §1: `bun run check:lessons` |
| `Lessons:` line | Once per job: `branch-finish` §3, or `bug-fix` §8 |

Before you name a CI step as a guard, check that the `ci.yml` path filter runs it for that
change.

## 8.3 Shell commands

- For a multi-line edit, run a small Python script that asserts one exact match. BSD `sed` on macOS
  differs from GNU `sed`.
- Wait with one background command and an `until` loop, never with a chain of `sleep`.
- zsh: hold a file list in an array, and never name a variable `path`.
- Quote the heredoc marker (`<<'EOF'`) when the text has backticks.

## 9. Anti-patterns

A full plan or module docs for a Fast change; a Fast or Bug change without its plan mini; one
question per message; full code in the plan; a frontend task before the contract SHA; two
agents in one checkout on different branches; a coordinator that edits worker code; "done"
without fresh verification output; a user stop at a gate with no blocker; a review round on an
approved commit; a skill of a personal plugin instead of the project skill; a background agent CLI, a
`git worktree add`, or a background dev server under the `orca` harness (§2.0a).
