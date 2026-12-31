# Design review: lembaga stage 1, round 2

Reviewed commit: `e9061e6` (delta since `4fa2e9b`) · Reviewer: Codex CLI 0.180.0, `gpt-6-luna`, effort high, Orca worktree · Doc author: claude:opus-5.6

Verdict: REVISE

The five findings of round 1 are fixed.

- r2-F1, medium, D14, `data.md:86`: the rule "every write locks the Lembaga first" does not say what create, switch, and reopen do. A reopen can check day 30 before the
  deletion job takes the lock. **Accepted.** `data.md` names the protocol of the three writes. A reopen checks the state, the 30 days, and the right again under the lock.

Limitations: static review of the docs.
Containment: the reviewer worktree stayed at the reviewed commit with no changed file.
