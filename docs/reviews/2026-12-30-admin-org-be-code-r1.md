# Code review: internal organization, backend, round 1

Date: 2026-12-30 · Reviewer: Codex `gpt-6-luna`, effort high, an Orca agent in its own worktree (no file changed) · Commit: `cc4e6e4`, base `74bb1f8`

| Finding | Disposition |
|---|---|
| High 1: raw SQL of `aksara_app` can insert a system Position and a Role on it | accepted, graded low. It needs free SQL as the app, and the same person could then move an Account onto the existing system Role. Fixed in `fc9410e`: no `INSERT` on `is_system`, and a trigger refuses a Role of a system Position from the app |
| High 2: an Account action does not lock the Role of the target, so a parallel key change can pass between the check and the write | rejected. The result equals a legal serial order: the action first, then the key change. The Account row is locked, so its Role cannot change. The comment now says it |
| Medium 3: 422 comes before 403, against `api.md` | accepted as a documentation error. The extractor runs before the handler in every route of the API. The answer names the fields of the request only |
| Medium 4: the audit row of a deleted Position leaves out the moved ranks | accepted, fixed in `fc9410e`: the order before and after |
| Coordinator: a log test failed once in a parallel run | fixed in `f1d52c7`; lesson L006 |

## Reviewer verdict

Checked without a finding: the last Super Admin, the structure lock, the sign-in, the options, the secrets in audit rows, the bounded queries, the foreign key indexes, the down files.

VERDICT: CHANGES REQUESTED
