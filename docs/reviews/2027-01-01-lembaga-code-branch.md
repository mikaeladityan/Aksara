# Review — lembaga, final review of the branch

Reviewed commit: caed6a4 (delta from edd7423 for the code; the docs from 5b2ffdb)
Reviewer: Codex CLI, `gpt-6-luna`, effort high, 3 slices, contained in an Orca worktree
Verdict: APPROVED

| Slice | Content | Verdict |
|---|---|---|
| h1 | the wrap of long names in `packages/ui`, the e2e helpers, the cases of the tabs and the profile | APPROVED |
| h2 | the e2e cases of the invitations, the members, the close, and the accessibility | r1 REVISE, finding rejected; r2 APPROVED |
| h3 | the docs, the rules, the lessons, the privacy register | APPROVED |

## Findings

- h2-F1, medium, L013, `apps/portal-web/e2e/invitations.spec.ts:206` and three more places: a case presses only one button of a question.
  **Rejected**, and the reviewer agreed in round 2. Each question has a case that presses both buttons: withdraw, decline, removal, leave, close, reopen, and the discard of a
  draft. The named cases use a question as a step of another rule.

Limitations: the reviewers ran no test. The 61 cases ran green on this product code.

## Round 3 — the fixes after the exploratory UAT run

Reviewed commit: 4dec8ab (delta from caed6a4)
Verdict: APPROVED, no finding, 1 slice of 1209 lines: the fixes X1, X4, X5, X6, X8, `ui.md`, and the UAT and QA reports.
