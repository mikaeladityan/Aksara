# Code review: deadlock at the last-Super-Admin guard, round 1

Reviewed commit: `423c94f` · Reviewer: Codex CLI 0.180.0, `gpt-6-luna`, effort high, Orca worktree · Builder: claude:sonnet

Verdict: APPROVED

Summary of the reviewer: the reactivate takes the Super Admin lock before the row locks. A change of a temporary password takes it only when the
current password is right.

Findings: none.

Coverage: the writers of the guarded columns, the lock and row order, the reset races, the case without a hash, lock cycles, the race tests, `.sqlx`, and
the doc rows.
Limitations: static review; the reviewer ran no test and no git command.
Containment: the reviewer worktree stayed at the reviewed commit with no changed file.
