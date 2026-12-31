---
name: feature-plan
description: 'Write the plan for every tier in docs/plans/: a plan mini for Fast and Bug, a full plan for Standard and Full (tasks with skill, rule IDs, and Verification, ownership, ledger), then the design board and the start bundle. Use before any edit, or for "bikin plan", "pecah jadi task".'
---

# Feature Plan

**Team mode position:** `ARC`. The plan mini follows rule 4 of `docs/team.md` → Position boundary.

A plan says **who does what, in which order, checked how**. The layer skills hold the code
templates; the plan does not repeat them. Every tier has a plan, so every agent knows its focus
and the expected result.

| Tier | Template | Gate before it |
|---|---|---|
| Full | `templates/plan.md` | `feature-design` wrote the module docs, and the DESIGN review is done |
| Standard | `templates/plan.md` | `feature-design` wrote the module docs delta (no review yet) |
| Fast, Bug | `templates/plan-mini.md` | `start-feature` steps 0–3; for Bug, `bug-fix` §2–§4 (capture, scratch repro, cause) |

## Plan mini (Fast, Bug)

1. Copy `templates/plan-mini.md` to `docs/plans/YYYY-MM-DD-<topic>.md`.
2. Fill `## Brief` and `## Design` (at most 10 lines). Bug: the `bug-fix` capture, the failing
   test that T1 writes, and the root cause with `path:line`. Fast: the approach, the files, and
   the reason.
   Fill the `Coverage:` line with the categories of `feature-discovery/references/coverage.md`
   §1 that the change touches. A `Missing` category needs one question round with sourced
   defaults (`feature-discovery` step 6) before the edit. A business rule that is still unclear
   after it means a wrong tier: escalate.
3. Write 1–3 tasks in the same table shape as the full plan, so the board draws them. A fourth
   task, a second track, or a Standard trigger means a wrong tier: escalate (flow §2.0 rule 4).
   Count the tasks before the Plan stop; a gate or a verify row is not a task.
4. Fill `## Execution Context`: mode `1`, `Main executor: PENDING`, the reviewer from the step 0
   line, and the cap. Plan minis have no other roster field, so `Finish` is `local merge`
   without a remote and `stop before push` with one, unless the user named another. A plan
   mini that changes a screen runs the UAT phase before the merge or the push (`branch-finish` §5).
5. Run `design-board` with `--plan <plan>` (no `--open` needed; give the user the path).
   Commit the plan mini with the first task, or alone as `docs(plan): <topic>`.
6. Ask the Plan stop in one message (flow §5): the plan path, the board path, `Setujui plan?
   ya / revisi <apa>`, and `Main executor?` as a choice of the detected `agent:model` values
   (flow §5 → Executor rule). Never pre-fill the executor. Record both answers in `## Execution Context`. Then start in mode 1. No doc
   review.

## Full plan (Standard, Full)

## Steps

1. **Read** the module docs that `feature-design` wrote (the whole folder on Full, the delta on
   Standard). Also read the rule catalog of each track (`backend-dev-flow/references/rules.md`,
   `frontend-dev-flow/references/rules.md`) and the layer → skill maps in
   `backend-dev-flow` and `frontend-dev-flow`.
2. **Write the change brief** (5–10 lines): what changes, why, links to the module doc sections,
   non-goals. Standard adds the codebase findings (`docs/conventions/discovery.md` §5) and links
   the docs delta or the ADR.
3. **Write the tasks** as one table (rules below) in `docs/plans/YYYY-MM-DD-<topic>.md`. A
   platform change already has this file with its `## Discovery` section (`feature-discovery`):
   keep that section and add the template sections after it.
4. **Write the ownership table** for every track (rules below).
5. **Add `## Execution Context`** and an empty `## Ledger`. Copy the run shape and roster answers
   from `start-feature` step 4 (`Transport`, `Orchestrator`, executors, `Doc author`, reviewers,
   cap, finish, `GitHub tracking`, `Team mode`). Keep `PENDING` for every undecided field.
   `Execution mode` is always `PENDING` here; the start bundle asks it. Before a plan assigns a
   Redis index, check it with `dbsize` and `--scan`; never flush a shared index.
   Give a branch with a migration its own dev database `aksara_dev_<topic>`; never migrate the shared one.
6. **Check** the plan against the checklist. Commit it (`docs(plan): <topic>`).
7. **Review, board, start bundle:**
   1. Run the doc review. Full: stage PLAN. Standard: stage DESIGN+PLAN, one loop over the docs
      delta and the plan. In a pipeline, the orchestrator runs the loop. Inline, run
      `.agents/prompt-review.md` when `Doc reviewer` is not `none`.
   2. Load `design-board` and run its render script with `--plan <plan>` and `--open`. Add
      `--module docs/modules/<module>` when that folder exists. Add `--doc <file>` for each ADR
      or design doc the brief links. Render after the last edit.
   3. Ask the start bundle in ONE message (flow §5). The user approves the design and the plan
      as one set, chooses the execution mode, and fills any `PENDING` roster field. Ask each
      `PENDING` track executor as a choice (flow §5 → Executor rule). List every
      `ASSUMPTION` row from `Clarifications`; the approval accepts them. When the change touches
      a user-visible screen, add the MCP install question only when the machine has none
      (`docs/testing/browser-ui.md` → Browser runs). This is the second of
      the three user stops (Ready is the first). Fix requested changes, rerun the affected
      review round, and ask again.
8. **After the approval**, in one commit with the mode (`docs(plan): <topic> approved`):
   - Set the module rows in `docs/prd/README.md` to `planned` with the plan link. Only rows that
     exist; a Standard change without a row skips this.
   - Replace each `planned (<plan path>)` placeholder in `docs/modules/<module>/` with the plan
     path.
   - When `Execution Context` says `GitHub tracking: yes`, run `github-tracking` → Plan
     approved. Add the `## GitHub` section with the milestone and issue numbers.

## Task rules

| Column | Rule |
|---|---|
| `#` | `T1`, `T2`, … Numbers are labels, not order. `Depends` sets the order |
| `Track` | `contract`, `be`, `fe`, `be-<module>` (a second backend module), or `docs` |
| `Layer` | The layer name from the dev-flow map: migration, module scaffold, endpoint, auth, jobs, api-client, route, form, ui, tests, docs |
| `Files` | Exact paths or folders. Tests the task writes are listed too |
| `REQUIRED SKILL` | One or more skill names from the dev-flow maps. Never empty. A task that plans or builds UI lists `frontend-ui` |
| `Rules` | Rule IDs that the reviewer checks for this task |
| `Verification` | A command scoped to the module or feature (`backend-testing` → Run, `frontend-testing` → Commands), or `visual: <screen>` for presentation-only UI. Never the full suite. When the task changes a shared constant, run the tests of every module that reads it (`codegraph callers`) |
| `Depends` | Task IDs separated by commas, or `–`. No range (`T1–T4`) and no note: the board graph cannot parse them. Open the rendered board before you report it |

A task that applies a per-field rule (a required mark, a label rule) lists its call sites from a
parse of every field element, feature wrappers and plain imports included, not from one
component pattern.

1. **One task = one commit** in one layer and one track, not one task per file. Split a task
   that needs two skills from different tracks.
2. **Contract first.** On Full with a frontend track, the `contract` tasks come first:
   migration → `model.rs`, `dto.rs`, permission keys, `routes.rs` with `#[utoipa::path]`,
   registration in `app.rs` and `state.rs` → `openapi.json` → `api-client` build. Every
   registered route has a working handler and its HTTP test (flow §6.2). Every `fe` task
   depends on the last contract task. A required request header or response field breaks the
   web check at the Contract SHA: say so in its `Verification`, and name the `fe` tasks that
   fix every caller and fixture. So does a new Permission or enum value, through each
   exhaustive `Record` over it.
3. **Test-first is visible.** Where `docs/conventions/testing-policy.md` requires TDD, the
   `Verification` names the test that fails first. Tests go in the task they verify, never in a
   final "write tests" task.
4. **No code** in the plan; name the skill, which holds the template. Add a short note under the
   table only for a decision the skill template cannot show, for example a query shape or a
   lock order. Link it from the task: `see N3`.
5. **Docs last.** The last task updates `docs/modules/<module>/` (status `implemented`).
6. **Gates are not tasks.** The security and code review gates run per track after its last
   task. The `orchestrator` calls this point the track's "security checkpoint".
7. **A move names every caller.** A task that deletes moved code lists each caller file, jobs
   and tests included, from a grep. A move into a shared package first compares the imports of the file with the rule of
   that package (L011).
8. **A required field names its fixtures.** When a task makes a DTO field required, list every
   hand-written fixture of that DTO in a task.
9. **A detail or write method names its T09 test.** List a T09 statement-count test for every new
   or changed detail or write method.
10. **A new cap names its fixtures.** When a task adds a cap to a create path, list every test
   that creates past it, from a grep of its calls in loops.
11. **A text or flow change greps e2e.** When a task changes a UI text, grep it in `apps/<app>/e2e` as well as `src`.
   When a task removes or moves an element, grep the e2e steps that use it.

## Ownership rules

One row per track. A worker writes only its `May write` paths.

- Files in `docs/ai-development-flow.md` §6.3 have exactly one owner in the plan.
- `contract` owns `apps/core-api/migrations/`, `app.rs`, `state.rs`, the permission registry, and
  `openapi.json` until the contract SHA exists. After that, `be` owns them. A contract change
  after the lock goes through `be` and pauses `fe`.
- `be` owns `.sqlx/`. `fe` owns its feature folder, its routes, and its tests.
- `docs` belongs to the plan owner on `<branch>`. Its tasks run after the tracks merge and
  before the last CODE review (flow §7), so the approved commit holds the status edits.
- Two tracks never share a file. If they must, merge the two tasks into one track.
- When `contract` and `be` write the same backend paths, give them one ownership row, even in
  sequence.
- A task that changes a function signature or adds a prop gives its caller files to its track.

## Checklist

- [ ] Every task has `REQUIRED SKILL`, `Rules`, and `Verification`.
- [ ] No `fe` task can start before the contract SHA (Full with a frontend track).
- [ ] Every file in §6.3 that the plan touches has one owner.
- [ ] No two tracks list the same path.
- [ ] Every acceptance criterion maps to a task's `Verification`. Every business rule (BR) from the module
      docs maps to a test name before the security gate; a BR with no test is not implemented.
- [ ] The last task updates the module docs.
- [ ] An acceptance grep over a module skips `#[cfg(test)]` code, or the row says tests are in
      scope.
- [ ] `Execution Context` exists. Roster answers are copied; undecided fields and
      `Execution mode` are `PENDING` (plan mini: mode `1`, `Main executor` `PENDING` until the
      Plan stop).
- [ ] The board renders the plan without an error.
- [ ] No pasted code beyond short notes.
