---
name: bug-fix
description: 'Bug tier, backend or frontend: root cause before any fix — reproduce with a failing test, test one hypothesis at a time, smallest fix, verify; escalate the tier when needed. Use for "bug", "tidak jalan", "kenapa 500", "test merah", "regresi", a failing CI job, or a failed Verification.'
---

# Bug Fix

No fix before the cause is known. A guess that hides the symptom usually moves the bug.

## 1. Branch

On `main`: run `start-feature` steps 0–3 before the first commit. They create
`bugfix/<short-name>`, or `hotfix/<short-name>` from `main` for a production emergency.
Inside `feature-execute`: stay on the plan's branch and run §2–§6 only. Skip §7–§8: the task's
`Verification` and the track gates cover the fix, and the ledger row holds the root cause
(flow §8). The plan is approved there, so §3 writes the failing test on the branch.

Outside an approved plan, the plan gate holds (flow §5): §3 and §4 change nothing in the
checkout. Probes run in a scratch worktree that is never committed:

```bash
git worktree add --detach /tmp/<topic>/repro HEAD
cp .env /tmp/<topic>/repro/.env       # Rust tests; gitignored file
export CARGO_TARGET_DIR="$PWD/target"                    # no second 1 GB build
(cd /tmp/<topic>/repro && bun install)                   # frontend tests only
```

Remove it after the Plan stop: `git worktree remove /tmp/<topic>/repro`.

Cargo can reuse a build of the scratch worktree from the shared `target/`. A RED run then passes against the old sources (L012). Before the
first Rust run in the checkout, run `find apps crates -name '*.rs' -exec touch {} +`.

## 2. Capture

Before you read code, run `bun docs/lessons/lessons.mjs find <error or symptom words>` and read each
hit. Then write down:

- The exact symptom: error text, status code, wrong value, screenshot path.
- The trigger: request, input, user, data state.
- The expected result and its source (module docs, test, user).
- When it started, if known: a commit, a deploy, a dependency change.

When no module doc or test states the expected result, do not choose it. Ask the user in one
message: the symptom, the expected result you propose, its source or
`[Guessing]`, and one alternative. This is a material ambiguity (flow §5). Record the answer in
the plan mini's `## Design`.

## 3. Reproduce with a failing test

Write the test in the scratch worktree (§1). It moves to the branch as T1 after the Plan stop.
Pick the lowest layer that shows the bug:

| Symptom in | Test |
|---|---|
| SQL, constraint, transaction | `#[sqlx::test]` on the repository or service (`backend-testing`) |
| Status code, auth, validation, response shape | HTTP test in `apps/core-api/tests/` |
| BFF handler, form action, schema, query options | Vitest `server` project (`frontend-testing`) |
| Rendering or interaction only | Written repro (steps + screenshot); a component test only for a behavior risk |

Run it and keep the failing output. The failure must match the symptom. If you cannot
reproduce it, stop, report the attempts, and ask for data or steps. Do not fix an
unreproduced bug.

For a UI bug, reproduce it on every screen in scope before the Plan stop. Drop a
screen without the symptom.

## 4. Trace the cause

1. Follow the code path from the entry (route, handler, load, action) to the failing point.
   Use CodeGraph first (`docs/conventions/discovery.md` §1): `codegraph_explore` through MCP,
   or `codegraph callers` / `codegraph impact` from the CLI when `.codegraph/` exists.
2. Gather evidence instead of reading harder:

   | Area | Evidence |
   |---|---|
   | Rust | `RUST_LOG=debug`, `cargo test -p core-api <name> -- --nocapture`, `AppError` mapping in `error.rs` |
   | SQL | The query from the repository; `EXPLAIN (ANALYZE, BUFFERS)` for slow queries; constraint names in the error |
   | sqlx offline | "no cached data" → `.sqlx` stale (`backend-database`) |
   | SvelteKit | Server log of the handler or action, the `ApiError` from the `.server.ts` layer, the query cache, the network tab |
   | Regression | `git log -S '<symbol>'`, `git bisect` with the failing test |

3. Write one hypothesis: "X happens because Y, shown by Z." Test it with one change or one
   probe in the scratch worktree (§1) or `/tmp/<topic>/`, never in the checkout (flow §5,
   §8.1). Record the result, then write the next hypothesis.
4. After three failed hypotheses, stop. Report the evidence and question the design with the
   user.
5. Write the plan mini (`feature-plan` → Plan mini, `feature-plan/templates/plan-mini.md`) on a `bugfix/` or
   `hotfix/` branch: the capture, the failing test, and the root cause in `## Design`; T1 is the
   fix with the failing test as its `Verification`. Render it on the board, then ask the Plan
   stop (`feature-plan` step 6): approval and `Main executor` as a choice. No edit in the checkout before
   the answer. Inside `feature-execute`, skip this step: the plan's ledger row holds the cause.

## 5. Fix

- First copy the failing test from the scratch worktree to the branch and see it fail there.
- Fix the cause in the layer where it lives. Do not hide it with a guard in a later layer.
- Keep the change inside one module where possible. Follow the layer skill for that file.
- The failing test passes. The neighbor tests still pass.
- When it is cheap, add a test for each sibling case the cause can also break.
- If the baseline already fails for another reason, stop. Report it as a separate problem.

## 6. Escalate

Stop and change the tier when the fix needs a migration, a new permission, an auth change, a
contract change for the frontend, cross-module behavior, a destructive data change, or a
business rule decision. Then follow `docs/ai-development-flow.md` §2.0 rule 4 on the same
branch: `start-feature` step 4, `feature-discovery`, `feature-design`, then `feature-plan`.
The plan mini is the discovery input.

## 7. Review

First run `backend-verify` or `frontend-verify` for the touched track (§8 reports it), so the
reviewer sees a fix that passes the gate. Then run both review gates in this order:

1. **Security.** Run `backend-security-review` or `frontend-security-review` on the diff of the
   touched track. Write the findings and dispositions under `Security:` in the bug report.
   Zero findings is a valid result; say what was checked.
2. **CODE.** The builder never closes this gate on its own fix.
   - Send the diff to the reviewer from the `start-feature` step 0 line (another model family).
     Use `.agents/prompt-review.md`, stage CODE, with `Plan: -` and the bug report (§8 format,
     written now) as `Bug report`.
   - Launch it read-only with the reviewer row of `orchestrator/references/transports.md`.
     OpenCode is never valid. When that row has no `pass` for the installed CLI version, run its
     reviewer probe (`transports.md` §4) first. A `partial` or `fail` row is not valid.
   - Save each round in `docs/reviews/<date>-<topic>-code-branch-r<n>.md` with the dispositions.
   - After each review-fix round, add each new test's RED line and the new run to the Record first.
   - `bugfix`: the normal loop (`orchestrator/references/review-loop.md`), review cap 5.
   - `hotfix`: the same loop, review cap 2. If round 2 is not `APPROVED`, stop and report to the
     user. The user decides: ship with the open findings listed in the PR (readiness at most
     "Ready for PR"), or continue the loop on the same `hotfix/` branch with review cap 5.
     Write the decision in the bug report. Never close the gate on a commit the reviewer did
     not see.
   - Reviewer `none` (the user said so): write `Review: none (user decision)` in the report.

## 8. Report

When the mistake can repeat, record a lesson (`lessons-learned`). Its rule goes to the skill or catalog
that owns the topic, or becomes a lint, a test, or a script check. The report ends with the `Lessons:`
line; `branch-finish` §3 does not repeat this step.

With the verify output from §7, write the report into the plan mini's `## Record`:

```markdown
Bug: <symptom>
Root cause: <one or two sentences> — evidence: <path:line, log, test>
Fix: <what changed> (<commit>)
Test: <test name> — failed before, passes after (outputs attached)
Verification: <verify report>
Security: <findings and dispositions, or "none — checked: <what>">
Review: <docs/reviews/... file and verdict, or "none (user decision)">
Related risks: <sibling cases not covered, if any>
Lessons: <L0NN | none — reason>
```
