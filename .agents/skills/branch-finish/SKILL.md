---
name: branch-finish
description: 'Close a branch after every task and gate, or after bug-fix: fresh verify, docs and ledger check, readiness level, then the local merge or push and PR; the user approves the merge. Use for "tutup branch", "bikin PR", "siap merge".'
---

# Branch Finish

**Team mode position:** `QA` for the final gate and the QA report; the track position for a track PR (`docs/team.md` → Position boundary).

"Done" needs evidence from this session on the final code. `<base>` is `origin/main` when that ref
exists, else the local `main`.

## 1. Gate

- [ ] Every plan task has a ledger row with a commit (or the bug report exists).
- [ ] The security and code review gates of every touched track are closed, with dispositions.
- Fast tier (plan mini): skip the two items above; the verify output goes in the plan mini's
  `## Record` and the PR body. A `docs` job with a reviewer (flow §2.0) still needs its review
  record in `docs/reviews/` at the final commit.
- Bug tier (`bugfix`, `hotfix`, plan mini): the bug report in the plan mini's `## Record`
  replaces the ledger. Its `Security:` section closes the security gate. The code review gate closes with the `bug-fix` §7 review
  file at the final commit, `Review: none (user decision)`, or the user's hotfix decision.
- [ ] The QA report exists with `Result: PASS` when `docs/qa/README.md` requires one.
- [ ] `git status --short` is clean, or shows only files you will commit now.
- [ ] `bun scripts/check-protected-branch.ts --branch "$(git branch --show-current)"` exits 0
      (job-type prefix from `docs/ai-development-flow.md` §2.0, never `main`).
- [ ] `bun scripts/check-commit-msg.ts --range <base>..HEAD` exits 0 (Conventional
      Commits). The repo has no Git hooks (flow §8.2), so this step is the check.
- [ ] Before a merge of `<base>` into the branch, compare both sides for a repeated migration version or module
      rule id (BR, AC, AB, Q). Renumber the later branch first, then merge.
- [ ] `bun run check:plan-gate` exits 0: no commit changed another path before the plan approval.
- [ ] A changed migration: `bun run check:migrations`. A changed frontend example or library: `bun run check:template`.
- [ ] `bun run check:refs`, `bun run check:workflow`, `bun run check:lessons`, and `bun scripts/check-skill-descriptions.ts`
      exit 0. CI skips them on a PR that changes only docs or skills.

A failed item stops here. Go back to `feature-execute` or `bug-fix`.

## 2. Verify fresh

Run the full gate for each touched track once on the final commit. Reuse a run that already
covers that commit. Never run the same gate twice on one commit:

- Under the `orchestrator`, O7 ran it on the approved commit: reuse it when no commit followed.
- Rerun only when the final code changed since, or the evidence became invalid
  (`docs/conventions/testing-policy.md` → Bounded).

- `apps/core-api`, `crates/` → `backend-verify`
- the web apps, `packages/ui`, `packages/web-core`, `packages/api-client` → `frontend-verify`
- Both when the contract changed (`openapi.json`).
- Both for a change of root config. Run
  `bun install --frozen-lockfile` first: a stale `node_modules` fails the browser tests.

Output from before the last code change does not count. A step that cannot run (no cargo,
Postgres down) limits the readiness to `Implementation complete`; name the step.

When tracking is on, tick the gate boxes of each track issue now: `issue tick --number <n>
--task G1` (security) and `--task G2` (code review). Report a failed tick; do not retry it.

## 3. Docs and records

The status edits come before the last CODE review round (`feature-execute` §4 step 3,
`orchestrator` O7), so the approved commit contains them. Check:

- `docs/modules/<module>/`: items of this change are `implemented`; the plan link is there.
- `docs/prd/README.md`: the module rows are `implemented` (only rows that exist).
- The plan: every ledger row filled; the review records in `docs/reviews/` are linked.
- Every PRD row and module status line that names the slice: `grep -rn "<slice>" docs/prd docs/modules`.
- Module docs: set each merged earlier slice to merged, and close each follow-up this branch fixed.
- UAT (`docs/testing/browser-ui.md` → UAT phase): the plan's `## Record` has one `UAT:` line.
  It names the report `docs/uat/<date>-<topic>.md`, or says `n/a — <reason>`, or
  `skipped — user said no` (the user stopped the run). A run needs the user's sign-off line.

After the approval, add only ledger rows and `docs/reviews/` files, committed as
`docs(<module>): finish <topic>`. A status edit missing now is a change after the approval:
make it, then send the new head to the reviewer (`POLICY.md` → Merge rule, item 3).

Lessons (once per job, also for a docs job without a code track):
- Read the ledger rows with a failed command, a retry, an accepted review finding, or a user
  correction. For a mistake that can repeat, record a lesson (`lessons-learned`). Put its rule with the
  lesson id in the skill or catalog that owns the topic. Prefer a lint, a test, or a script check.
- A one-step slip or a product decision needs no lesson.
- When `check:lessons` prints `fold: due`, report it. Do not fold in this branch.
- The finish report ends with `Lessons: L0NN | none — <reason>`. A Bug job wrote this line in
  `bug-fix` §8: reuse it.

## 4. Readiness

State exactly one level with its evidence. Never claim a higher level than the evidence shows.
A build does not prove UI behavior.

| Level | Needs |
|---|---|
| Implementation complete | Tasks done; some verification missing — name it |
| Ready for PR | Fresh full verify green; gates closed; docs current |
| Ready to merge | Ready for PR + CI green on the PR + no open blocking review |
| Ready to deploy | Ready to merge + migration, rollback, configuration, and observability checks |

## 5. Hand over

A Fast or Bug job that changes a screen runs the UAT phase first, without a question (FQ06,
`docs/testing/browser-ui.md` → Browser runs). Ask the UAT sign-off on the result in the same message
as the readiness report.

Run `git remote`. The output decides the path.

### Local path (no remote)

1. Report the readiness level and every item of `POLICY.md` → Merge rule, local path, with its
   evidence. List the open findings.
2. Ask: `Merge ke main lokal? ya / belum`. Only `ya` for this branch counts.
3. On `ya`: `git switch main && git merge --no-ff <branch>`. Report the merge SHA. Then §7.

Do not add a remote, push, or run the `github-tracking` scripts on this path.

### Pull request path (a remote exists)

Push and open the PR only when the user says so in this session, or the plan's `Finish` says
`push + draft PR`. Otherwise ask before the push. Push once per batch: commit the review records, the
ledger rows, and the rule edits first.

Before the push, run `bun scripts/check-rust-stable.ts`. On "update available", run
`rustup update stable`, rerun `backend-verify`, then push. No hook runs this check (flow §8.2).

```bash
git push -u origin <branch>
bun .agents/skills/github-tracking/scripts/gh.ts pr create --draft --head <branch> \
  --title "<type>(<module>): <summary>" --body-file <file>      # prints the PR url
# team mode, track PR: add --base <feature branch>
bun .agents/skills/github-tracking/scripts/gh.ts pr checks --sha <head sha>   # once; no loop
```

The script uses the REST API with the git credential token (no `gh` install). Report `no check
runs` or `in_progress` as "CI pending", never as green. `Ready to merge` needs a completed
`ci-ok: success`. A docs-only PR starts no run: use the `POLICY.md` item 2a checks.

PR body (with `GitHub tracking: yes`, end it with `Closes #<issue>` per track issue the PR
completes and `Milestone: #<n>`; `github-tracking` → PR opened):

```markdown
## Summary
<what changed and why, 3–5 lines>

## Scope
- Tier: <Standard | Full | Bug>
- Team mode: <solo | team>; positions: SA=<name>; ARC=<name>; BE=<name>; FE=<name>; QA=<name>
- QA report: docs/qa/<file>.md (<PASS>), or n/a — <reason>
- Module docs: docs/modules/<module>/
- Plan: docs/plans/<file>.md
- Reviews: docs/reviews/<files>

## Verification
<backend-verify and/or frontend-verify report, as it came out>

## Risks and follow-ups
- <accepted low findings, unverified steps, open questions>
```

End the body with the attribution line that the session's commit and PR instructions require.

## 6. Merge a pull request

The user merges. Before you call a PR ready to merge, report each item of `POLICY.md` → Merge rule,
pull request path, with its evidence. Give the approved review file and SHA, plus the diff
comparison when the head moved after the approval. List the open findings.

Branch cleanup: with `GitHub tracking: yes`, ask once, with the §4 readiness report and before
the push (`github-tracking` → Branch cleanup). A `keep` answer adds a ledger `cleanup` row.

```text
Branch cleanup setelah merge? 1 = hapus otomatis (default repo), 2 = simpan branch
```

After the user reports the merge:
1. Run `pr view --number <n>` for the merge SHA. On `2`, restore the branch at the head SHA.
2. If the repo auto-delete is off, ask `hapus branch?`. Run `git push origin --delete <branch>` only
   on `ya`.
3. When tracking is on, close the open track issues, then the milestone when every issue is
   closed (`github-tracking` → PR merged).

Team mode (`docs/team.md`): a track PR targets `<branch>`, not `main`, and the peer position
reviews it. Only the final PR from `<branch>` to `main` runs this section in full.

## 7. Cleanup

Run this after the user reports the merge, or when the user closes the branch. Verify each
target before the delete (flow §8.1). Ask once for the worktrees; the other steps need no
cleanup go-ahead. A harness approval prompt for `rm` or `git worktree remove` is separate:
answer it as the harness asks.

1. Worktrees of this branch and its tracks: run `git worktree list`. Ask for the go-ahead.
   Then run `git worktree remove <path>`, one worktree per command. Never remove the main
   checkout.
2. Scratch: delete `/tmp/<topic>/` and `.design-board/<topic>.html` (both outside the package).
3. Rust artifacts: run `du -sh target`. Run `cargo clean` when the size passed 5 GB or when
   the toolchain changed. A clean debug test build is about 1.1 GB (`AGENTS.md` → Local
   setup).
4. UAT: run `dropdb <aksara_dev_uat_topic>` and delete `.uat/<topic>/` (gitignored, outside
   the package). `dropdb` is on the `ask` list of `.claude/settings.json`: the harness asks the user. For a closed, unmerged PR, also run
   `bun .agents/skills/github-tracking/scripts/gh.ts release delete-asset --topic <topic>`.
5. Harness caches outside the product paths: `.turbo/` and `node_modules/.cache/` at the
   root. Each must be gitignored: check with `git check-ignore -q <path>` before the delete.
   Delete one path per command, never with a wildcard.
6. Build output under `apps/` (`build/`, `.svelte-kit/`) is a product path: the deny rules refuse
   `rm -r` there (flow §8.1). Report its size with `du -sh`; the user deletes it. The next
   `bun run build` overwrites it.
7. Report the sizes freed and the paths removed in one line.

## Never

- Push to `main`, force-push a shared branch, or merge into `main` without the user's `ya`.
- Call a branch or a PR ready to merge while one item of the `POLICY.md` merge rule fails.
- Mark the PR ready for review below `Ready for PR`.
- Delete a product path, `target/` of another worktree, or a cache that is not gitignored (§7).
- Delete a branch or worktree without the user's go-ahead. The one exception is the repo
  auto-delete on merge (§6).
