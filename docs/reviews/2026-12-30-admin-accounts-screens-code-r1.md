# Code review: accounts and organization screens, round 1

Date: 2026-12-30 · Reviewer: Codex `gpt-6-luna`, effort high, an Orca agent in its own worktree (no file changed) · Commit: `5cf0862`, base `71a6da3`

| Finding | Disposition |
|---|---|
| Medium 1: `permission-editor.svelte` drops a stored key that the registry no longer has | rejected. `checked_key_set()` answers 422 `unknown_key` for a set with such a key (BR9, AB6), so a form that kept it could never be saved. `Permission::admin_from_key()` gives `None`: the key grants nothing. The comment now says this |
| Low 2: the test "AC24 the focus returns after a status change of a Division" does not prove where the focus goes | accepted in `8ed5e3c`: the test asserts the region "Daftar divisi" |

## Reviewer text

Medium — `permission-editor.svelte:55`: when a stored key disappears from the registry, `known()` drops it from the form. A Super Admin then saves another key and the replacement PUT
silently removes the legacy permission. Preserve hidden keys in the payload or block the save with an explicit resolution.

Low — `organization.spec.ts:343`: `not.toBeFocused()` passes when the focus is lost to the body, so the AC24 focus test does not prove the focus return. Assert that the table region
receives the focus after the row leaves.

Authorization, password exposure, stale versions, form and API errors, list cursor and search, and the remaining accessibility paths showed no confirmed defect.

VERDICT: CHANGES REQUESTED
