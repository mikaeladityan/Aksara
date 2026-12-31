# Design review: lembaga stage 1, round 1

Reviewed commit: `837ae1d` · Reviewer: Codex CLI 0.180.0, `gpt-6-luna`, effort high, Orca worktrees · Doc author: claude:opus-5.6

| Slice | Files | Verdict |
|---|---|---|
| d1 | README, data, ADR 0022 | REVISE |
| d2 | ui, api, flow | REVISE |

Containment: both reviewer worktrees stayed at the reviewed commit with no changed file.

## Findings

- d1-F1, medium, D14, `data.md:86`: a write that waited for a close can go on, because nothing asks for a second check of `closed_at` after the lock.
  **Accepted.** Every write locks the Lembaga first, then reads the state and the own membership again.
- d1-F2, medium, D11, `data.md:77`: the trigger of BR6 would refuse the deletion of a closed Lembaga.
  **Accepted.** The trigger accepts a commit without the `tenants` row. The deletion is one transaction with a fixed order.
- d2-F1, medium, DS-M08, `ui.md:176`: loading, empty, error, and no-permission states are missing.
  **Accepted.** `ui.md` has a table with the states of every screen.
- d2-F2, medium, S11 T08, `README.md:181`: the result of a repeated close is not named.
  **Accepted.** AB17 names it: 404, one mail per Pemilik, one audit row.
- d2-F3, low, Consumer rule, `ui.md:52`: `tenant_name` has no source. **Accepted.** `api.md` names it.

Limitations: static review of the docs. `schema_security.rs` still accepts only the Tenant policy; the plan changes it with ADR 0022.

The commits got new ids on 2026-12-31, before the first push: `docs/product-context.md` moved behind the approval of the plan. The reviewed files did not change.
