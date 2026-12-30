# Design and Planning Prompt

Use this template to design and plan a change of any tier with one agent, in any CLI (Claude
Code, Codex CLI, OpenCode, AGY CLI). Replace the bracketed values. Delete reference lines you
do not use.

For several agents, use `.agents/prompt-pipeline.md` instead. A Fast or Bug change writes a
plan mini, asks the Plan stop, and then continues (`AGENTS.md` → Workflow → Fast path). No
code before the user approves the plan (flow §5 → Plan gate).

```text
I want to design [feature / module / change] with this scope: [short scope].

Goal:
- [problem to solve]
- [result the user or the system must see]

Initial scope:
- Backend (apps/core-api): [yes / no / unknown]
- Frontend (apps/portal-web / apps/admin-web): [main / admin / both / no / unknown]
- Data, API contract, jobs, integrations: [describe or "unknown"]
- Non-goals: [what is out of scope]

References:
- Existing module docs: [docs/modules/<module>/ or empty]
- Domain notes, PRD, or tickets: [path or empty]
- Existing code: [path or empty]

Follow docs/ai-development-flow.md. Required:

1. Read AGENTS.md and docs/product-context.md. Then run discovery (docs/conventions/discovery.md).
   Lead with the recommendation that the findings support.
2. State the tier (Fast, Standard, Full, Bug) and the reason in one line. If Fast, run
   `start-feature` steps 0–3, write the plan mini (`feature-plan`), render the board, and
   continue. Otherwise run `start-feature`: step 0 states the job type and branch, and step 4
   asks the run shape (pipeline or inline) and the roster before the design.
3. Run `feature-discovery`. Frame the problem and its impact, research the business practice
   with sources, name the weak points of my idea, and map rules and examples. Ask me in rounds
   (at most 4 questions each, in the question dialog, every default with a source) until the coverage list is Clear or
   I say "cukup". Then ask the Ready stop. I decide every business rule.
4. Run `feature-design`. Ask me only the open design choices, each with a sourced default. Write
   docs/modules/<module>/ with `module-documentation`: the complete folder on Full, the delta
   on Standard. Commit. Full: run the DESIGN review now.
5. Run `feature-plan`. Write docs/plans/YYYY-MM-DD-<topic>.md with the task table
   (REQUIRED SKILL, rule IDs, Verification, depends-on), the ownership table, and
   `## Execution Context`. Copy the roster answers from `start-feature` step 4; keep `PENDING`
   only for what is not decided yet (always `Execution mode`). No pasted code. Commit. Run the
   PLAN review (Full) or the DESIGN+PLAN review (Standard). Render the board.
6. Ask the start bundle in ONE message: list every ASSUMPTION, approve the design and the plan
   together, and

   Execution mode?
   1 = Full execution — run to the end. Stop only for a real blocker.
   2 = Step-by-step — stop before every layer.

   Record my answer in the plan. Then continue with .agents/prompt-execution.md.
```

## Agent response contract

- Start with what the code and docs already answer ("Known").
- Ask questions in rounds of at most 4 (question dialog, L001), each with a sourced default. Never one question per
  message.
- Do not invent requirements. Record each answer, and each assumption as an `ASSUMPTION` row, in
  `Clarifications`.
- If the scope touches an open decision in `AGENTS.md` → Open decisions (authentication design,
  list loading mode), put it in the batch; do not choose silently.
- No design on Standard or Full before the Ready stop. No implementation before the start
  bundle is approved. Fast and Bug start
  after the plan mini.
