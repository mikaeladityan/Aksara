---
name: orchestrator
description: 'Run a Standard or Full change end to end with several agents (Orca or CLI): roster, design, plan, contract lock, parallel worktrees, cross-agent review loops, finish, ledger. Use for "jalankan pipeline", "orchestrator", "pakai beberapa agent", "paralel BE FE". Not for Fast, chore, docs, or Bug-tier work.'
---

# Orchestrator

The orchestrator is the session the user opened. It decides who does each step and how each
agent launches. `docs/ai-development-flow.md` owns phases, tiers, and parallel rules; the
layer skills own the code.

Do not use it for the Fast tier, or when one agent can finish the change and the user did not
ask for several agents. Per job type (flow §2.0):
- `feature` (Standard, Full) and any job escalated to Standard or Full: run the phases of its
  tier. Standard skips O1 and O4; Full runs all. Both run O0.5.
- `bugfix` and `hotfix` on the Bug tier (not escalated): never. Run `bug-fix`; its §7 sends the
  fix to the other-family reviewer. A bug that escalates gets a plan (`feature-plan`), then
  follows its new tier here.
- `refactor` on the Fast tier, `chore`, and `docs`: never.

## References

- `references/roster.md` — O0: detection, the roster question, model families.
- `references/transports.md` — before any launch: `orca` and `cli` commands, smoke tests.
- `references/review-loop.md` — every DESIGN, PLAN, and CODE review.
- `references/worker-spec.md` — before each worker launch: the spec template.

## Phases

```
SESSION 1 — with the user
  O0  start-feature (step 0 job type); detect transport and agents; ask the roster (one message)
  O0.5 feature-discovery: research, question rounds → Ready stop (the orchestrator runs it)
  O1  feature-design → DESIGN review loop (Full; Standard reviews in O2)
  O2  feature-plan → PLAN loop (Full) or DESIGN+PLAN loop (Standard) → board
      → start bundle: user approves design + plan, chooses mode
  O3  readiness: smoke test for every roster row not yet verified

UNATTENDED — mode 1 (mode 2 stops before each launch)
  O4  contract lock: main executor in the feature worktree → contract SHA
  O5  fan-out: one worktree per track from the fork SHA; launch tracks in parallel
  O6  per track: security checkpoint → continuation → CODE review loop
  O7  integration: merge tracks into <branch>; backend-verify + frontend-verify;
      whole-branch CODE review loop
  O7.5 UAT on the merged branch when a screen changed (no question, FQ06): 7a, 7b subagent, report
  O8  finish as the roster says: the local merge path, or push + draft PR + CI check with a remote

SESSION 2 — with the user
  O9  report (format below); the user decides merge, revise, or close
```

## Phase notes

**O0 — roster.** Ask every role in one message with the detected options (`references/roster.md`).
Record the answers in the plan's `Execution Context`; before the plan exists, keep them in the
session until O2. An empty field stops the pipeline.

**O0.5 — discovery.** The orchestrator runs `feature-discovery` itself, because the user
answers its rounds. A worker never asks the user. O1 starts only after the Ready stop.

**O1, O2 — documents.** The doc author writes; the doc reviewer reviews (cap from the roster,
delta rounds from round 2). Launch a doc author other than the orchestrator with the worker spec
in docs mode. Set the PRD rows to `designed` after O1, and to `planned` after the start bundle.
The start bundle is one message (flow §5): approve the design and the plan, and
`Execution mode? 1 = Full execution, 2 = Step-by-step.` Then, with `GitHub tracking: yes`, run
`github-tracking` → Plan approved and record the numbers in the plan.

**O3 — readiness.** Every roster row needs a passing smoke test from `references/transports.md`
for the same agent, transport, and CLI version. Run the missing probes now. A failed probe
stops here; offer a verified alternative. Never add a broader permission flag without the
user's explicit approval recorded in the plan. Also, while the user is present:
1. Create one Postgres database per track from `Environment per track` (`createdb <name>`; it
   asks). Workers cannot run `createdb`.
2. Tell the user which unattended commands are on the `ask` list of `.claude/settings.json`, or
   on no list (they prompt by default): `git worktree add` and `remove`, `git merge`,
   `env DATABASE_URL=… bun run --cwd apps/core-api migrate`, `git push`, and `gh.ts pr create`.
   The `branch-finish` checks (`bun scripts/check-*.ts`) are allowed. The user approves them
   for this session now, or answers each prompt when it appears. A pending prompt is not a
   pipeline failure.
3. Does the plan touch a frontend path, `openapi.json`, or root config? Then O7 runs the
   Vitest `browser` project unattended, without a question (FQ06).

**O4 — contract lock.** Only on Full with a frontend track. The main executor runs the
`contract` tasks in the feature worktree and commits. Record the contract SHA in the plan.
Before fan-out, check every `ui.md` Elements data name against the OpenAPI DTO.

**O5 — fan-out.** Before the first launch, set the PRD rows to `in progress`. `<branch>` is the
plan's branch with its job-type prefix (for example `feature/quota-transfer`).
1. Create one worktree per track with `references/transports.md` §1. Base it on the **fork SHA**: the contract SHA when O4 ran, else the
   plan branch HEAD at fan-out. Record it in the plan as `Fork SHA`. Tracks: `<branch>-be`,
   `<branch>-fe`, and `<branch>-be-<module>` for a second backend module.
2. Copy the gitignored `.env` into each worktree. Set its `DATABASE_URL` and
   `REDIS_URL` from `Environment per track`: one database and Redis index per worker (flow §6.4).
3. Prefix the migrate run and the worker launch with `env DATABASE_URL=<track db> REDIS_URL=<track redis>`.
   An exported variable wins over `.env` (`references/transports.md` §1).
4. Run that migrate (`bun run --cwd apps/core-api migrate`) in each `be` worktree.
5. Launch the tracks in parallel.

**O6 — tracks.** Each track runs its tasks up to its security checkpoint (after its last task;
`feature-plan` rule 6), writes the evidence file, and ends with `Outcome: checkpoint`.
Disposition each finding (accept, or reject with evidence). Dispatch the continuation: accepted
fixes and the final track checks. Each launch is a fresh agent session with the track's handoff
file (`references/transports.md` §3, `worker-spec.md` → Handoff). The CODE review loop is the code review gate, never the
worker (flow §7). At `Outcome: succeeded` the track is settled: run its CODE review loop. With
`GitHub tracking: yes`, tick each reported task (`issue tick`) with its ledger rows; workers
never call GitHub.

**O7 — integration.** Before each track merge, diff the track outside its ownership row:
`git diff --stat <fork>..<head> -- <paths outside the row>`. Restore each hit in the track branch first.

Merge each settled track branch into `<branch>` with `git merge --no-ff`.
Start the subject with `Merge`, for example `Merge track be of <topic>`.
A merge conflict means the ownership failed: stop and report. Run the plan's `docs` tasks on
`<branch>` (the orchestrator owns them) and commit them: the status edits must be in the
approved commit (flow §7). Run the whole-branch CODE review loop on `git diff <base>..HEAD`.
After the approved commit, run the one full gate in the feature worktree: `backend-verify`
and `frontend-verify` (`branch-finish` §2). `branch-finish` §2 reuses its output when no commit followed it.

**O7.5 — UAT.** With `UAT: runs`, the orchestrator runs the UAT phase on `<branch>`
after the approved CODE review (`docs/testing/browser-ui.md` → UAT phase). It launches the 7b
subagent itself; a track worker never runs UAT. A failed case goes to the track owner as a
fix dispatch. The sign-off joins the session-2 report. Before a headless 7a launch, put one reviewed DB helper on the worker's allowlist. It refuses a database without `_uat_` and prints no secret.

**O8 — finish.** Run the finish the roster chose. Without "push + draft PR", stop with the
branch ready and report. After the user reports the merge, run `branch-finish` §7 (cleanup):
the track worktrees, the scratch, `target/`, and the harness caches.

## Rules

- The orchestrator never edits worker code; it sends a fix dispatch to the owner.
- Launch every reviewer as `references/transports.md` says: under the `orca` harness, an Orca
  agent in its own reviewer worktree with the containment check; under `cli`, the read-only rows.
- Never send a second unit to a settled worker session. A `context compacted` checkpoint or a
  report that `git log` does not confirm → release the worker, then relaunch it fresh.
- A reviewer's model family differs from the author's (`references/roster.md`): a different
  family rejects the author's false positives and finds what the author missed.
- A review loop starts only on a complete target: all docs, the whole plan, a settled track, or
  the merged branch (flow §7). Never per task.
- Every launch adds one row to the plan's `## Ledger`; every review loop adds one row when it
  ends (flow §7). Only the orchestrator writes it. Insert each row after the `## Ledger` heading,
  never by matching a table separator.
- A worker report is a claim. Before you accept `succeeded`, check that its commit exists and
  rerun one `Verification`.

## Stop rules

Stop and report in the session-2 format when:

- a roster field is empty, or a reviewer shares the author's model family;
- a roster row has no passing smoke test;
- a stop of flow §5 applies (material ambiguity, failed baseline, destructive action, missing
  authority, open `AGENTS.md` decision, external blocker);
- a review returns `BLOCKED`, or high or medium findings stay open after the review cap;
- a reviewer gives no verdict, an empty reply, or a non-zero exit twice for one round
  (`references/review-loop.md`); report the raw output path;
- a worker reports `failed` (no automatic retry);
- a worker times out and inspection shows it waits on a permission prompt;
- a merge conflict happens in O7;
- contract drift happens after the frontend track already paused once for the same contract.

## Session-2 report

```markdown
## Pipeline report — <topic>
- Branch / PR: <branch> / <PR url or "not pushed">
- Tier / mode / transport: <Standard|Full> / <1|2> / <orca|cli>
- Roster: doc author <a:m>, doc reviewer <a:m>, main <a:m>, parallel <track a:m, ...>, code reviewer <a:m>
- Contract SHA: <sha or "n/a">; Fork SHA: <sha>; HEAD: <sha>

### Ledger
<copy of the plan's ledger; one row per review loop>

Lessons: <L0NN | none — reason> (`branch-finish` §3)

### Open findings (need your decision)
- ...

### Accepted risks (low only)
- ...

Decision needed: merge / revise / close
```
