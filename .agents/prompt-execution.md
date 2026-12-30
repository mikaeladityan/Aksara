# Execution Prompt

Use this template with any agent CLI (Claude Code, Codex CLI, OpenCode, AGY CLI). Start it
after the user approves the plan: the start bundle, or the Plan stop of a plan mini (`docs/ai-development-flow.md` §5). Replace the bracketed values. Execution must not start with
missing context or a missing mode.

```text
I want to execute this implementation plan.

Module docs:
- [docs/modules/<module>/ (the delta on Standard), or "-" for a Fast or Bug plan mini]

Plan:
- [absolute or repository-relative path]

Executors (agent and model per track; recorded as `Main executor` and `Parallel executors` in the plan; the user chooses each, no default):
- [Claude Code / Codex CLI / OpenCode / AGY CLI / other]

Follow the repository execution workflow. Required:

1. Read `AGENTS.md`, `CLAUDE.md`, and `docs/product-context.md`. Load `backend-dev-flow` for
   backend tasks and `frontend-dev-flow` for frontend tasks. For UI tasks, read
   `docs/DESIGN.md` and load `sap-fiori` (its project adapter first). Follow `docs/conventions/testing-policy.md`.
2. Read the module docs and the full plan before you touch an implementation file. Run
   `feature-context-load` once per track.
3. Load `feature-execute` and run its §1 gate before the first task. It checks the plan, the
   mode, the roster, and the transport. `Transport`:
   - `cli` or `orca`: a multi-agent run. Stop and tell me to use `.agents/prompt-pipeline.md`.
   - `inline`: this session builds; continue.
   - empty or `PENDING`: STOP and ask the run-shape question (`start-feature` step 4). Do not
     choose `inline` yourself.
4. If `Execution mode` is empty or `PENDING`, STOP and ask it as the start bundle:

   Execution mode?
   1 = Full execution — run to the end. Stop only for a real blocker.
   2 = Step-by-step — stop before every layer.

   Do not infer the mode from the CLI, the model, the executor, an earlier session, or
   silence. Record my choice in the plan's `Execution Context`.
   If a roster field (`Main executor`, `Parallel executors`, `Doc reviewer`, `Code reviewer`,
   `Review cap`, `Finish`, `GitHub tracking`) is `PENDING`, ask it in the same message (`start-feature` step 4).
   Ask each track executor as a choice. Any `PENDING` executor blocks every task (flow §5).
   If this session is not the executor of its track, STOP and ask. Never fill an executor yourself.
5. Every task row must have `REQUIRED SKILL` and `Verification`. If one is missing, STOP, fix the plan, and do not infer the skill from
   file names or from this conversation.
6. Mode and executor are different. The mode sets the checkpoints. The executor sets how the
   work is orchestrated.
7. Load the skill that the plan requires before you start its task.
8. Do not change the scope, the module docs, or the plan to cover a gap. If a gap is material, stop
   and ask.
9. Work on the plan's job-type branch (`docs/ai-development-flow.md` §2.0). Never on `main`.
10. Scratch and probe files go to `/tmp/<topic>/`, never under `apps/`, `docs/`, or `.agents/`.
    Never run a recursive delete on a product path (flow §8.1).
11. Follow test-first rules: backend services and endpoints (`backend-testing`); frontend API
    functions, loaders, mutations, schemas, and helpers (`frontend-testing`). Presentation-only UI
    needs visual evidence (`docs/testing/browser-ui.md`). Browser runs need no question. Ask
    before an E2E run that writes to a database without `_uat_` (FQ06, `docs/testing/browser-ui.md`
    → Browser runs).
12. After each task, run its `Verification` and show the output.
13. Fixed gates run in both modes without waiting for me. The security gates
    (`backend-security-review`, `frontend-security-review`) run in this session; fix the
    accepted findings. The code review gate is the CODE review by the plan's `Code reviewer`
    (`.agents/prompt-review.md`) with the `backend-code-review` / `frontend-code-review`
    checklists; never review your own code. Loop with delta rounds until `APPROVED`. Stop for
    me only for a flow §5 blocker.
14. Full execution: continue without routine approval after each task passes its verification.
15. Step-by-step: before each task, write `Invoking <skill> for <T#> <layer>.` and wait. After the
    task, report the scope done, the commands and results, review findings, open issues,
    and manual checks. Wait for my explicit approval.
16. Then run `branch-finish`. It runs the full gate once on the final code. Report each step as it
    came out. The merge is my second and last stop.

Start with:
- current branch and `git status`
- the module docs path and plan path you read
- the recorded execution mode
- the executor
- prerequisites and gates already met (for example: `openapi.json` committed, Postgres and
  Redis running, `api-client` generated)
- the first task you will do
```

## Agent response contract

- Missing plan (or missing module docs for Standard and Full): stop. Ask for the path, or suggest `.agents/prompt-brainstorming.md`.
- Missing mode: stop. Ask for the mode.
- Failed baseline or failed test: diagnose with `bug-fix`. Never skip
  a gate, `#[ignore]` a test, or relax a lint.
- Toolchain or service missing (Rust, Postgres, Redis, Chromium): report which step cannot run
  and why. Do not call the work done.
- Step-by-step: never continue without approval.
- Full execution: still stop for a flow §5 blocker: material ambiguity, a destructive action,
  missing authority, an open decision from `AGENTS.md`, an external blocker, or high or medium
  findings open at the review cap.
- Never claim the work is done without fresh command output from this session.
