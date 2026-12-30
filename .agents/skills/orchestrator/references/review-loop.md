# Review loop

One procedure for every stage: DESIGN (O1, Full), PLAN (O2, Full), DESIGN+PLAN (O2, Standard),
CODE per track (O6), CODE whole branch (O7). Inline runs use it too. The reviewer runs read-only
with a `cli` reviewer row from `transports.md`.

| Stage | Reviewer | Target | Saved as |
|---|---|---|---|
| DESIGN | doc reviewer | `docs/modules/<module>/` at the commit; for a workflow-docs job (flow §7) the saved `git diff <base>..<head>`, scripts included | `docs/reviews/<date>-<topic>-design-r<n>.md` |
| PLAN | doc reviewer | the plan + module docs at the commit | `docs/reviews/<date>-<topic>-plan-r<n>.md` |
| DESIGN+PLAN | doc reviewer | the module docs delta (or ADR) + the plan at the commit (Standard) | `docs/reviews/<date>-<topic>-design-plan-r<n>.md` |
| CODE track | code reviewer | `git diff <fork-sha>..<track-head>`, saved to `/tmp/<topic>/review-<sha>.diff` (fork SHA: orchestrator O5) | `docs/reviews/<date>-<topic>-code-<track>-r<n>.md` |
| CODE branch | code reviewer | `git diff <base>..HEAD`, saved to `/tmp/<topic>/review-<sha>.diff` | `docs/reviews/<date>-<topic>-code-branch-r<n>.md` |

## Procedure

1. **Bind.** Start only when the target is complete (flow §7). Complete means: all module
   docs, the whole plan, a settled track, the merged branch, or the whole workflow-docs diff.
   Commit the target. Record the SHA. A review covers
   only that SHA.
2. **Send.** Fill `.agents/prompt-review.md` (stage, SHA, author, module docs path, plan path,
   saved diff file path, round, previous review file). Launch the reviewer. Save the full reply with the
   reviewed SHA, the reviewer agent, and the model at the top.
   - Round 1 sends the whole target.
   - Round 2 and later send the **delta**: `git diff <last reviewed SHA>..<new SHA>`, saved to
     `/tmp/<topic>/review-<sha>.diff`, plus the previous review file with the dispositions. The
     reviewer checks that each accepted finding is fixed and that the delta adds no defect. It
     does not re-read the whole target. A new finding outside the delta is valid only at high
     severity; the reviewer marks it `outside delta`.
3. **Read the verdict.** The `Verdict:` line decides.
   - `APPROVED` → before you accept it, compare its Coverage list and its Limitations with the diff
     files; review each missing or excluded file in its own slice. Then leave the loop at once. Never send another round on an approved SHA. A later
     edit to the target starts a delta round on the new SHA.
   - `BLOCKED` → stop and report to the user. Agents cannot create missing evidence.
   - `REVISE` → step 4.
   - No verdict, empty reply, or non-zero exit → not an approval. Retry the round once. If it
     fails again, stop and report the raw output path.
4. **Disposition.** For each finding, check it against the code or docs. Accept it, or reject it
   with evidence (a `path:line`, a test, or a rule). Write the disposition under the finding in
   the saved file. A rejection without evidence is not allowed.
5. **Fix.**
   - DESIGN or PLAN: the doc author fixes. If the doc author is the orchestrator, it edits.
   - CODE: send a fix dispatch (`worker-spec.md`) to the track owner. The orchestrator never
     edits worker code. The owner reruns its track checks and commits.
6. **Next round** starts at step 1 with the new SHA and the previous review file. Start it
   only after every accepted finding of the round is fixed. One round per batch of fixes.
   Doc rounds may reuse the reviewer session. CODE rounds always use a new session; the delta
   and the previous review file give it the context.
7. **Low findings** never start a new round. Fix the cheap ones with the next batch, or record
   them under "Accepted risks". A round with only low findings open is `APPROVED`.
8. **Cap** (the plan's `Review cap`; the roster default is 5, a value `until APPROVED` has no
   cap). At the cap:
   - any open high or medium finding → stop and list them for the user (a flow §5 blocker);
   - only low findings open → leave the loop and record them under "Accepted risks".

## What a passing loop closes

Inline and in a pipeline, the gates do not wait for the user (`docs/ai-development-flow.md` §5):

| Event | Closes |
|---|---|
| Accepted or rejected disposition of every security finding, fixes committed | The track's security gate |
| `APPROVED` CODE track verdict (or only low findings at the cap) | The track's code review gate |
| `APPROVED` CODE branch verdict | Integration; move to the finish (O8) |

Doc loops never replace the user's approval. The user approves the design and the plan in the
start bundle, after the doc loop is `APPROVED`.

## Ledger row per loop

One row in the plan's ledger when the loop ends (`docs/ai-development-flow.md` §7): `Stage` =
`review-<STAGE>`, `Agent:model` = the reviewer, `Exit` = the round range, the final verdict, and
the approved SHA (`r1–r3 APPROVED a1b2c3d`), `Evidence` = the review files
(`docs/reviews/<date>-<topic>-<stage>-r{1..3}.md`).
