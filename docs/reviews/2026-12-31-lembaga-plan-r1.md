# Design review round 3 and plan review round 1: lembaga stage 1

Reviewed commit: `be984a9` · Reviewer: Codex CLI 0.180.0, `gpt-6-luna`, effort high, Orca worktree · Author: claude:opus-5.6

Verdict DESIGN: REVISE · Verdict PLAN: REVISE. Finding r2-F1 of the design is fixed.

- p1-F1, design, medium, `api.md:6`: the required header gives 400, but the common error list does not name it. **Accepted.** The list names it.
- p1-F2, plan, medium, T1: no test for the unique key that ADR 0022 allows. **Accepted.** N1 names one green and two red cases.
- p1-F3, plan, medium, T3: no test for a missing `X-Expected-Tenant`. **Accepted.** T3 names it.
- p1-F4, plan, low, N2: the migration changes three tables that exist, not two. **Accepted.** N2 names them.

Limitations: static review. Containment: the reviewer worktree stayed at the reviewed commit with no changed file.

The commits got new ids on 2026-12-31, before the first push: `docs/product-context.md` moved behind the approval of the plan. The reviewed files did not change.
