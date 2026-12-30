---
name: feature-execute
description: 'Execute an approved plan task by task: gate check, baseline, REQUIRED SKILL per task, failing test, implement, Verification, commit, ledger, review gates; inline or parallel per track. Use for "eksekusi plan", "mulai implementasi", "lanjut task berikutnya", or a pipeline worker.'
---

# Feature Execute

**Team mode position:** the owner of the track: `ARC` (contract, docs), `BE` (be), `FE` (fe) (`docs/team.md` → Position boundary).

Run the plan, not your memory of it. The layer skills own the code; this skill is the loop.

## 1. Gate

Stop before any code when one of these fails:

- The plan exists in `docs/plans/` and the user approved it: the start bundle (Standard, Full)
  or the Plan stop (Fast, Bug). No approval → no code (flow §5 → Plan gate).
- `Execution mode` is `1` or `2`. If `PENDING`, ask the flow §5 start bundle. Never infer it.
- Every track executor is the user's answer (flow §5 → Executor rule, mandatory gate):
  `Main executor`, and `Parallel executors` with one entry per other track of the plan.
  `none` is valid only as the user's answer. Ask each `PENDING` one as a choice, with the mode.
- The rest of the roster is filled: `Doc reviewer`, `Code reviewer`, `Review cap`, `Finish`,
  `GitHub tracking` (`yes`/`no`). Never fill a role from detection, an earlier run, or
  silence. A plan mini needs `Main executor`, `Code reviewer`, `Review cap`, and `Finish` only.
- This session's `agent:model` is the recorded `Main executor` (or its worker spec names it).
  If not, stop and ask the user (flow §5 → Executor rule).
- `Code reviewer` is not the agent and model family of any executor whose code it reviews
  (`.agents/prompt-review.md` rule 1).
- Every task row has `REQUIRED SKILL` and `Verification`. If not, fix the plan.
- You are on the plan's branch or worktree, not `main`.
- `Session environment` is recorded and matches a fresh flow §2.0a check. Another machine or
  harness → stop and ask; the transport may change.
- `Transport` is recorded. Who checks it:
  - **Controlling session** (the user opened it): `inline` → continue. `cli` or `orca` → use
    `orchestrator`. `PENDING` or empty → ask the `start-feature` step 4 run-shape question.
    Never choose `inline` silently.
  - **Pipeline worker** (started with an `orchestrator/references/worker-spec.md` spec): do
    not route again. Check that the spec names this plan, tasks, worktree, branch, mode, and
    your `May write` paths. Stop on a mismatch. Never ask the roster; the orchestrator owns
    it and the transport.

## 2. Preflight (once per track)

0. Plan owner only (the inline session or the orchestrator, never a worker): before the first
   launch, set the existing module rows in `docs/prd/README.md` to `in progress` in one commit.
   That file is outside every track's `May write`.
1. Run `feature-context-load` for the track.
2. For `be` and `contract`: run `pg_isready && redis-cli ping`. Check that `DATABASE_URL`
   in `.env` is this worktree's database from `Environment per track`. Inline plan
   owner: before the first task, replace a `PENDING` `Base commit` or `Environment per track`
   with the current `HEAD`, database, and Redis index (flow §6.4).
3. Run the baseline: the track checks from `orchestrator/references/worker-spec.md` on the
   current commit. A failing baseline stops the work. Report it, not as a fault of the change.

## 3. Task loop

Take tasks in `Depends` order. For each task:

1. Announce: `Invoking <skill> for <T#> <layer>.` Mode 2: wait for the go-ahead.
2. Load every `REQUIRED SKILL` in full. Reload one already in context only if it changed.
3. **RED** — where `docs/conventions/testing-policy.md` requires TDD, write and run the test.
   It must fail for the expected reason. Keep the output.
4. **GREEN** — write the minimum code that passes, inside the task's `Files` only. After a
   scripted move, run `grep -nB1 '^pub' <file>`: an orphan doc line sits above a moved item.
5. Run the task's `Verification`. Keep the output and the exit code. It runs the tests of the
   module or feature only (`backend-testing` → Run, `frontend-testing` → Commands). The full
   gate waits for `branch-finish` or O7 (flow §1 principle 8).
6. Commit: `<type>(<module>): <T#> <summary>`. One task, one commit.
7. On an incident (blocked command, wrong assumption, retry, user correction), record it in
   the ledger row. Add the evidence: command, error text, or finding id. `branch-finish` §3
   decides whether it becomes a rule.
8. Rewrite `/tmp/<topic>/handoff-<track>.md` (`orchestrator/references/worker-spec.md` →
   Handoff). After a context compaction, read the plan, its ledger, and this file before the next
   step. Never continue from the compacted summary alone.
9. Add a ledger row to the plan (flow §7). Keep `Command` short. Commit it with the next task,
   never alone. The plan owner may always write the ledger. A subagent never
   writes the plan: it reports its rows, and the coordinator copies them in.
10. When `GitHub tracking` is `yes`: `github-tracking` → Task committed (`issue tick`). Report a
   failed tick in the ledger row; do not retry it or undo the commit. Pipeline workers never
   tick (no network or keychain). The orchestrator ticks each task with its ledger row, after
   it accepts the worker report.

A file outside the task's `Files` → stop. Exception: the plan's ledger. Otherwise the plan is wrong (fix it
with the user) or the change is out of scope.

## 4. Gates per track

After the last task of a track:

1. Run `backend-security-review` or `frontend-security-review`. Write the findings to
   `docs/reviews/YYYY-MM-DD-<topic>-<track>-security.md`, with a `security` ledger row that
   points to it. Do not wait for the user (flow §5); under `orchestrator`, a worker ends with
   `Outcome: checkpoint`.
2. Fix the accepted findings test-first. Rerun the affected checks. Write each disposition under
   its finding. An accepted finding is an incident (flow §8): record it in the ledger row.
3. Last track only, plan owner: run the plan's `docs` tasks now. Without a `docs` task, make the
   status edits (`branch-finish` §3: module docs items `implemented`, `docs/prd/README.md`
   rows). Commit them. The last CODE review must see them (flow §7).
4. Run the code review gate (flow §7): the plan's `Code reviewer` runs the CODE review
   (`.agents/prompt-review.md`, `orchestrator/references/review-loop.md`) with the
   `backend-code-review` / `frontend-code-review` checklists, never the builder. Do not wait
   for the user.
5. Fix every accepted finding test-first. Rerun the affected checks. Then send the next round
   to the reviewer in a new session, as a delta round (`review-loop.md` step 2), up to the
   `Review cap`. One round per batch of fixes. Stop at the first `APPROVED`. Add one
   `review-CODE` ledger row when the loop ends.

Both gates run in both modes, also for a small track, without a user stop. They stop only for
a flow §5 blocker. The CODE review starts only after steps 1–3 are closed. Never send one task,
or a track without its security gate (flow §7).

## 5. Parallel subagents (one CLI)

Only for a Full-tier plan with two tracks and one CLI. For different CLIs, cross-agent review,
or a roster, use `orchestrator`.

1. Finish the `contract` tasks yourself, if any. Record the contract SHA.
2. Create one worktree per track from the fork SHA: the contract SHA, else the plan branch
   HEAD (`orchestrator/references/transports.md` §1).
3. Dispatch one subagent per track with the `orchestrator/references/worker-spec.md` template.
   Each runs this skill for its tasks. Harness `orca`: launch each as an Orca worker
   (`transports.md` §3). An own subagent never writes code there (flow §2.0a).
4. Never let two subagents write one path. Never edit a subagent's files; send the fix back.
5. Merge each finished track with `git merge --no-ff`. Start the subject with `Merge`.
   On a conflict (failed ownership), stop and report.

## 6. Failures

Flow §8 owns the failure table. Inside a task:

- RED test passes before the code exists: the test is wrong or the behavior exists. Fix the
  test or tell the user.
- Verification fails: `bug-fix` §1–§6 only; skip its §7–§8 (flow §8). Put the root cause and
  the evidence in the ledger row. Do
  not stack guesses.
- Three failed fixes for one problem: stop. Report the attempts and the evidence.
- Contract change after the lock, or a missing tool or service: flow §8. The task is not done.

## 7. End

When every task and both gates are closed, report the ledger and go to `branch-finish`. Do not
run the full verify gates here; `branch-finish` runs them once on the final code. Under the
`orchestrator`, O7 runs them, and `branch-finish` reuses that output if no commit followed it.
