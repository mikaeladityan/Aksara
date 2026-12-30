# Cross-Agent Review Prompt

Use this template to have an agent from a different model family (Codex CLI, Claude Code, or
AGY CLI; never OpenCode) review work that another agent produced. The goal is an independent
reviewer whose blind spots differ from the author's. It adds to the repository review skills and
gates; it never replaces them.

## When to use

| Stage | Author | Reviewer | Target |
|---|---|---|---|
| Design review | Agent A | Agent B, new session | Full: module docs at a commit, before the plan is written |
| Plan review | Agent A | Agent B, new session | Full: module docs + plan, before the start bundle |
| Design+plan review | Agent A | Agent B, new session | Standard: the module docs delta (or ADR) + plan, before the start bundle |
| Code review | Builder agent | The other agent, new session | `git diff <base>..HEAD` after the security gate passes, before the branch is finished. This review is the code review gate (flow §7) |
| Workflow docs | Agent A | Agent B, new session | A `docs` job that touches skills, agent docs, the flow, `docs/team.md`, or `POLICY.md` (flow §2.0): the diff `<base>..<head>`, scripts included, and its plan mini; stage DESIGN, no module docs |

## When the review starts

Send a review only when its target is complete (flow §7). DESIGN: every module doc file.
PLAN: the whole plan. DESIGN+PLAN: the docs delta and the whole plan. CODE: the settled track
after its security gate. Branch: the merged branch. Never send a partial doc, one task, or one
layer. Fix every accepted finding of a round before you send the next round. One round per
batch, never one round per finding. Round 2 and later send only the delta since the last
reviewed SHA and the previous review file (`orchestrator/references/review-loop.md` step 2).
The loop ends at the first `APPROVED`.

The reviewer is another model family because its blind spots differ from the author's. A
same-family reviewer confirms the author's assumptions and its false positives. The
cross-family review catches both the missed defect and the invented one.

## Ask the reviewer first

Before the first round of every review, ask the user three questions in one message. Do
not pick the reviewer silently, and do not reuse the choice of an earlier review.

1. CLI: Codex CLI, Claude Code, or AGY CLI.
2. Model: it must be of another family than the author (rule 0,
   `orchestrator/references/roster.md` §4).
3. Effort: for example `low`, `medium`, or `high`. Codex takes
   `-c model_reasoning_effort=<level>`, AGY takes `--effort <level>`
   (`orchestrator/references/transports.md` §2).

Give a recommended option with its reason; the user decides. A roster answer of the same run
(`start-feature` step 4, `orchestrator` O0) is the answer when it names the CLI, the model,
and the effort. Ask for each missing part before the reviewer starts. Later rounds of the same review keep
the answer. Ask again when the user wants to change the reviewer.

Rules:

0. "Different model family" is decided by the model, not the CLI. AGY and OpenCode can run
   Claude and GPT models (`orchestrator/references/roster.md` §4).
1. The builder never reviews its own code. If the coordinator later edits code, the other
   agent reviews those edits too.
2. The reviewer never writes. Under the `cli` harness it is read-only: start it that way, not
   only by instruction. Under the `orca` harness (flow §2.0a) it is contained, not read-only. It
   is an Orca agent in its own reviewer worktree, and the author runs the containment check after
   each round (`transports.md` §3 → Reviewers under Orca). Under `cli`, use the reviewer rows of
   `orchestrator/references/transports.md` §2 literally; they also apply outside a pipeline:
   - Codex CLI: `codex exec -s read-only -C "$PWD" -m <model> -o "$OUT" - < "$SPEC" > "$OUT.log" 2>&1`.
     The prompt goes on stdin; with an argument prompt and an open stdin, Codex waits forever.
   - Claude Code: only the `Read`, `Grep`, and `Glob` tools; no Bash, not even `git`
     (`git diff`, `git log`, and `git show` accept `--output=<file>` and can write files).
   - AGY CLI: `--mode plan`. The prompt requires the read-file tool only (150 lines per read);
     plan mode auto-denies shell.
   - OpenCode: never a reviewer (its plan agent still wrote a file in the probe).
   At the CODE stage, and for a workflow-docs review, the author writes the diff to
   `/tmp/<topic>/review-<sha>.diff` and passes that path. The reviewer reads the file and does
   not run `git`.
3. Code review always uses a new session. Design and plan review may resume the same reviewer
   session across rounds.
4. Bind each review to a commit. A review covers only the commit it names. A later change to
   the module docs, the plan, or the code makes it invalid. A later commit that only adds
   review records, only adds rows to the plan's ledger table, or a merge from `main` that leaves
   the PR diff unchanged, keeps it valid
   (`POLICY.md` → Merge rule, item 3).
5. Stop at the plan's `Review cap` (default 5; `until APPROVED` has no cap). If high or medium
   findings remain at the cap, report them to the user instead of forcing agreement.
6. Never run two agents that write in the same working tree. Run them in turns, or use
   separate `git worktree` checkouts.
7. Build the prompt with these limits:
   - Split the change into slices of at most 10 files (5 under Orca).
   - Give a Codex reviewer under Orca diffs under 600 lines, cut at a block end, with a split note.
   - Keep a Codex CODE slice under Orca under about 500 read lines, the plan and rule reads
     included: a `-U25` diff and the source files only; tests are read from the diff.
   - Name only the two or three reference files that slice needs.
   - Name every source file that a reviewed claim must match (a docs review: the code, config,
     and migrations the document describes). The reviewer reads each one to its last line.
   - Give each file its line count and every `sed -n` range to the last line, in 80-line
     windows. Tell the reviewer to read one file per command.
   - List each verdict on its own line; a REVISE needs one high or medium finding with evidence.
   - List deleted files apart from the files to open.
   - Name only records and diffs that exist at the reviewed commit.
   - Treat a `BLOCKED` reply as unread: fix the cause on the author side and run the slice again.
   - Bind each approval to its commit; a later change to its files needs a new round.
   - Build each prompt from a quoted heredoc template (`<<'EOF'`). Fill the SHA after that.
     Never derive a prompt with `sed` from the last round's prompt.
   - After every round, note a mistake that can repeat in the review record. `branch-finish` §3
     turns it into a rule of the owner skill.

## Prompt

Replace the bracketed values. Send it to the reviewing agent.

```text
You are an independent reviewer. Do not change, create, or delete any file. Do not run any
command that writes to the repository.

Review stage: [DESIGN | PLAN | DESIGN+PLAN | CODE]
Reviewed commit: [commit SHA]
Author or builder: [Claude Code | Codex CLI | OpenCode | AGY CLI]

Target:
- Module docs: [docs/modules/<module>/ (the delta on Standard), or "-" for a Fast or Bug change]
- Plan: [path (a plan mini for Fast and Bug); "-" at the DESIGN stage]
- Bug report (Bug tier only): [the `bug-fix` §8 report: symptom, repro, root cause, the failing
  test, and the `Security:` section; "-" otherwise]
- Diff (CODE, or DESIGN for a workflow-docs review): [path of the saved
  `git diff [base SHA]..[commit SHA]` output, for example /tmp/<topic>/review-<sha>.diff]
- Round: [number]; earlier findings and their dispositions: [path or "-"]
- Delta (round 2 and later): [path of the saved `git diff [last reviewed SHA]..[commit SHA]`, or "-"]

Round 2 and later: review the delta only. Check that each accepted finding of the previous
round is fixed and that the delta adds no defect. Do not re-read the whole target. Report a new
finding outside the delta only at high severity, marked `outside delta`.

Required:
1. Read `AGENTS.md`, `CLAUDE.md`, and `docs/product-context.md`.
2. Read the module docs. At the PLAN, DESIGN+PLAN, and CODE stages, read the full plan too (the
   DESIGN stage has no plan; do not answer BLOCKED for that reason). A Fast or Bug plan is a
   plan mini (`feature-plan/templates/plan-mini.md`). A Bug-tier CODE review reads the plan
   mini and its bug report, and checks that the failing test reproduces the symptom, the
   fix is at the root cause, and the `Security:` section covers the diff. Then read the relevant code. At the CODE
   stage, open every changed or new file, including tests.
3. Apply the rule catalogs for the layers that the change touches:
   - Backend (`apps/core-api`, `crates/`): `.agents/skills/backend-dev-flow/references/rules.md`
     (G, C, A, E, D, H, S, T, J) and its `references/rules/*.md` details.
   - Frontend (the web apps, `packages/ui`, `packages/web-core`, `packages/api-client`):
     `.agents/skills/frontend-dev-flow/references/rules.md` (FA, FT, FD, FF, FU, FS, FQ) and
     `references/architecture.md`.
   - UI (`apps/*/src/**/*.svelte`, `packages/ui/src/**/*.svelte`, `styles.css`): `docs/DESIGN.md` (`DS-xxx`), then
     `.agents/skills/sap-fiori/references/project-adapter.md` for the approved differences.
   - Tests: `docs/conventions/testing-policy.md`.
   Use the checklists of `backend-code-review`, `backend-security-review`, `backend-auth`, `rbac`, `live-updates`,
   `frontend-code-review`, `frontend-security-review`, and `frontend-auth` for the layers
   touched. Check the `SOP decisions` table in the module README against the catalogs.
4. DESIGN and PLAN: check `## Codebase findings` (module README, or the plan's design note).
   Each claim has `path:line` or a source. Flag a design that rebuilds a primitive the findings
   list as reusable, or that misses a caller the findings list as affected.
   DESIGN: look for unclear goals, requirements that can be read two ways, unclear scope
   limits, decisions that conflict between module doc files, missing statuses, acceptance
   criteria that cannot be tested, invented domain terms, and SOP decisions that are missing
   or wrong. With screens (`ui.md`), also flag: a breach of the Consumer rule
   (`module-documentation` rule 2). An `Elements` data name with no source in `data.md` or
   `api.md`. An empty permission matrix cell. A new or touched `ACn` without a screen or `-`.
   DESIGN for a workflow-docs review (no module docs): look for contradictions between files,
   references to a section, skill, file, or field that does not exist, steps that need an input
   nothing produces, loops with no exit, and commands the agent permissions would block.
   DESIGN+PLAN (Standard): apply the DESIGN and the PLAN checks to the docs delta and the plan.
   PLAN: look for gaps against the module docs, missing ownership or two tracks owning one
   file, an unclear API contract between backend and
   frontend, steps that cannot be verified, wrong dependency order (the frontend before the
   backend contract), tasks without `REQUIRED SKILL` or `Verification`, edge cases and
   security risks that are not handled, and SOP violations.
   CODE: look for bugs, regressions, violations of the module docs, the plan, or the rules, security
   and authorization gaps (missing `actor.require`, a `/bff/*` handler or form action without a session and permission check, IDOR),
   contract drift (`openapi.json` not regenerated, `satisfies` checks loosened), tests that
   only confirm the implementation, missing 401/403 tests, and changed files without tests.
   Always check the three integrity classes, with a scenario for each finding:
   - Idempotency (S11, T08, FS10): a money, quota, or status POST without `IdempotencyKey`, a
     replay that repeats the effect, a form without one key per instance. A route without the
     key is a finding unless the module README has an approved S11 exception row for it.
   - Race conditions (D12–D14, T07): a check-then-act outside one transaction or one
     conditional `UPDATE`, a state change without a DB constraint, no parallel test.
   - N+1 (D09, T09, FD06, FQ07): a query or an API call inside a loop or per row, a list without
     the statement-count or call-count test.
   Then check every row of `.agents/skills/backend-dev-flow/references/rules/owasp.md`
   (OWASP Top 10:2025 and API Top 10:2023). Report by exception (owasp.md → Report block). A
   found item is a finding. In Coverage, write one `Checked:` line with the item list. Add one
   short line per item you could not check, or that is n/a for a stated reason.
5. Every finding needs concrete evidence: `path:line`, a quote, or a scenario
   (input → result). Do not invent findings. Zero findings is a valid result.
6. Do not run tests or gates. The author runs the verification and supplies the evidence.

Reply in exactly this format:

Verdict: [one word from the three Answer lines below]
Summary: [1–3 sentences]

Findings:
- id: F1
  severity: high | medium | low
  rule: [rule ID, or "-"]
  path: [path:line]
  evidence: [evidence]
  fix: [suggested fix]

Coverage: [files, requirements, and sections that you actually checked]
Limitations: [what you could not check, and why]

Answer APPROVED only when no high or medium finding is open.
Answer REVISE only with at least one high or medium finding that has evidence.
Answer BLOCKED when evidence you need is not available.
```

## Workflow docs self-check

Before each DESIGN round of a workflow-docs job, run two checks on the diff. Fix every hit first.

1. Word count: list each added sentence over 20 words (procedural) or 25 words (descriptive).
   `git diff <base>..HEAD -U0 | grep '^+' | tr -s ' ' | awk -F'[.!?] ' '{for(i=1;i<=NF;i++) if (split($i,w," ")>20) print}'`
   is a rough first pass: it counts per diff line and the `+` prefix. Treat each hit as a
   candidate. Read every added sentence yourself and split the long ones.
2. Twin files: for each rule you changed, grep its key phrase in `.agents`, `AGENTS.md`,
   `docs/conventions`, and `docs/ai-development-flow.md`. Every hit must say the same
   thing, with one owner file and the others citing it.

## Author response contract

- Save the reviewer's full reply to
  `docs/reviews/YYYY-MM-DD-<topic>-<design|plan|design-plan|code-<track>|code-branch>-r<round>.md`.
  Put the reviewed commit, the reviewer CLI, the model, and the effort at the top.
- Decide on each finding after you check it against the code: accept it (fix it) or
  reject it (give the evidence-based reason). Write each disposition under its finding in the
  same file.
- Fix behavior test-first (failing test, then the fix). Fix presentation with visual evidence
  (`frontend-testing`). Rerun the affected gates, then ask for the next round with the new
  commit.
- `REVISE`, `BLOCKED`, a failed run, or an empty reply never counts as approval.
- The CODE review is the code review gate; the reviewer applies the `backend-code-review` and
  `frontend-code-review` checklists (flow §7). It does not replace the security gates,
  `backend-verify`, `frontend-verify`, or CI.
