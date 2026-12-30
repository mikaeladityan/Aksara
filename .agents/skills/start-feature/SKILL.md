---
name: start-feature
description: 'MUST run first for any job (feature, bugfix, hotfix, refactor, chore, docs), design, brainstorm, or plan: detects the job type, branch, and entry skill, then asks the run shape and the roster. Use for "mulai fitur", "brainstorm", "buat modul baru", "mulai dari mana".'
---

# Start Feature — Branch First

**Iron law:** No design and no code before an active branch with the prefix of its job type
(`docs/ai-development-flow.md` §2.0): `feature/`, `bugfix/`, `hotfix/`, `refactor/`, `chore/`,
or `docs/`. No exception for size, for one file, or for design-only work.

**Plan gate:** before the user approves the plan, write only the planning artifacts. Ask
each track's executor as a choice; none has a default (`docs/ai-development-flow.md` §5 →
Plan gate, Executor rule).

A branch switch does not move commits already on `main`, so create the branch before the design.
The branch model is trunk-based: `main` only. If the task names a different base, follow it and
say so.

## Required steps

**Step 0 — Check the session environment, then detect the job type.**

First run the env check of `docs/ai-development-flow.md` §2.0a. State its line:

```
Env: <local-dev | vps> · Harness: <orca x.y | cli> · Session: <agent:model>
```

Under the `orca` harness, start every other agent, worktree, and server through Orca (§2.0a).
Never start a background agent CLI there.

Then detect the job type with the table in §2.0. The current branch prefix wins. State one
line and let the user correct it:

```
Job: <type> · Branch: <prefix>/<short-name> · Entry: <skill> · Reviewer: <agent:model | none> · Team: <solo | team>
```

`Team` comes from the `Mode:` line in `docs/team.md`. In `team` mode, also
state the positions this user holds, and act only for those (`docs/team.md` → Position boundary). `ARC`
owns the contract.

Then route:
- `bugfix`, `hotfix` → steps 1–3, then `bug-fix` (its plan mini holds the bug report). Skip step
  4; ask the reviewer in the step 0 line.
- `chore`, `docs` → steps 1–3, then the plan mini (`feature-plan`) and its Plan stop, then
  edit. Skip step 4.
  - A `docs` job that touches `.agents/`, the agent docs, the flow, `docs/team.md`, `POLICY.md`,
    `.claude/`, `.gemini/`, or `scripts/` needs a reviewer.
  - A `chore` job that touches `.claude/`, `.gemini/`, `scripts/`, or `.github/workflows/` needs
    a reviewer.
  - Name that reviewer (another model family) in the step 0 line (flow §2.0). Run
    `.agents/prompt-review.md`, stage DESIGN, on the final commit before the PR.
- `refactor` → steps 1–3. Step 4 on Standard or Full. Design only on Full.
- `feature` → steps 1–3, plus step 4 on Standard or Full, then `feature-discovery`.
- Fast `feature` or Fast `refactor` → skip step 4. Write the plan mini (`feature-plan`), ask
  its Plan stop, edit on the branch, then run `backend-verify` / `frontend-verify`.
- Any job that escalates to Standard or Full runs step 4 and `feature-discovery` before its
  next edit.

**Step 1 — Check the active branch and the working tree.** The repo has no Git hooks
(`docs/ai-development-flow.md` §8.2), so this step is the only check before the first commit.

```bash
git symbolic-ref --short HEAD
git status --short
```

**Step 2A — Already on a branch with a §2.0 prefix:** go to step 4 (or the entry of step 0).
Do not create a new branch.

**Step 2B — On `main` or on another branch:** stop and create the branch first.

- If another agent session works in this checkout, do not switch its branch. Create a separate
  worktree (`docs/ai-development-flow.md` §6.1 and §6.4). Harness `orca`:

  ```bash
  orca worktree create --name <short-name> --branch <prefix>/<short-name> --base-branch main --no-parent --setup skip --json
  ```

  `--branch` takes the full name; Orca adds no prefix to it. Check `result.worktree.branch`: Orca
  adds a number to a taken name. Harness `cli`:

  ```bash
  git worktree add ../aksara-<short-name> -b <prefix>/<short-name> main
  ```

- Otherwise, update `main` and branch from it:

  ```bash
  git switch main
  git remote | grep -q . && git pull origin main   # only when a remote exists
  git switch -c <prefix>/<short-name>    # prefix from step 0
  ```

- If `git status` shows uncommitted changes that are not yours, stop and ask the user.

**Step 3 — Confirm the branch to the user:**

```
Active branch: <prefix>/<short-name>
Worktree: <path>
Next: <entry skill from step 0>
```

**Step 4 — Ask the run shape and the roster (every job on Standard or Full).** Do this before any
design or plan. This is the only place that decides the run shape. Never pick it silently. A
builder never reviews its own code.

1. Detect the agents (`orchestrator/references/roster.md` §1). Harness `orca`: also run
   `orca agent installed --json`; its `agents[].id` values are the Orca agent ids.

   ```bash
   for c in claude codex agy opencode; do command -v "$c" >/dev/null && "$c" --version; done
   ```

2. Ask in the question dialog (L001), at most 4 questions per dialog:

   ```text
   Run shape for <topic>? Detected CLIs: <list with versions>
   1 = Pipeline (orchestrator): several agents, parallel BE and FE tracks in worktrees,
       cross-agent review loops. Needs two or more model families.
   2 = Inline: this session builds every track. Another model family still reviews.
   ```

   Propose `1` when two or more model families are available and the change has a backend and
   a frontend track, or more than one backend module.

3. Pipeline → load `orchestrator` now. Its O0 asks the full roster: orchestrator, transport,
   doc author, doc reviewer, BE executor, FE executor (and other parallel executors), code
   reviewer, review cap, and finish.
4. Inline → ask the short roster in the same message as step 2. Ask one executor per track,
   as a choice (main, then `be`, `fe`; flow §5 → Executor rule). Then ask the doc reviewer, code reviewer
   (`agent:model` + effort), review cap, finish (`roster.md` §2, line 8: `git remote` decides the options). Each reviewer's model family must differ from this session's
   (`roster.md` §4). Never OpenCode as a reviewer. Under the `orca` harness, each executor and
   reviewer other than this session runs as an Orca agent (flow §2.0a).
5. GitHub tracking, only when `git remote` prints one, in the same message for inline runs (a pipeline asks it
   as roster item 9). Without a remote, record `no`:

   ```text
   Perlu buat issue dan milestone di GitHub, lalu update otomatis saat task selesai? ya / tidak
   ```

   `ya` → `github-tracking` runs at the moments its table lists, starting after the plan is
   approved. `tidak` → nothing on GitHub beyond the PR. Record the answer as `GitHub tracking`
   in the plan's `Execution Context`.
6. Keep the answers in the session. `feature-plan` writes them into `## Execution Context`.
   Inline records `Transport: inline` (or `orca` when a track executor is another agent under
   the `orca` harness, flow §2.0a), `Session environment` from step 0, `Orchestrator: none`, `Main executor` and `Parallel
   executors` from the step 4.4 answers (never a default `none`), `Doc author: <this session's agent:model>`, and
   `Team mode` from `docs/team.md`, plus the answers to step 4.4. `Base commit` and
   `Environment per track` stay `PENDING`; `feature-execute` §2 fills them.

Then go to the next phase in `docs/ai-development-flow.md` §3: `feature-discovery` on Standard
and Full (then `feature-design`), the plan mini of `feature-plan` on Fast and Bug.

## Naming rules

| Job | Prefix | Example | Commit type |
|---|---|---|---|
| New feature | `feature/` | `feature/quota-transfer` | `feat` |
| Bug that is not urgent | `bugfix/` | `bugfix/order-total-rounding` | `fix` |
| Production emergency | `hotfix/` | `hotfix/token-refresh-null` | `fix` |
| Same behavior, new structure | `refactor/` | `refactor/split-invoice-service` | `refactor`, `perf` |
| Dependency, toolchain, CI | `chore/` | `chore/bump-sqlx-0-10` | `build`, `ci`, `chore` |
| Docs, skills, agent config | `docs/` | `docs/<topic>` | `docs` |

- Use lowercase kebab-case with 2–4 words.
- Do not use personal names or dates.

## Cross-references

`feature-context-load` (primer before the first code task of a track); `backend-dev-flow` /
`frontend-dev-flow` (layer order and skills).
