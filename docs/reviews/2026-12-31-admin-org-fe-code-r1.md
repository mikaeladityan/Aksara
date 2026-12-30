# Code review: organization screens, round 1

Date: 2026-12-31 · Reviewer: Codex `gpt-6-luna`, effort high, an Orca agent in its own worktree (no file changed) · Commit: `4d2a582`, base `8ed5e3c`

| Finding | Disposition |
|---|---|
| Medium 1: browser Back closes the permission dialog without the question, and the draft is lost | accepted. A browser test failed first; then one guard (`draft-guard.svelte.ts`) replaced the two present ones and covers the dialog |
| Medium 2: the sheet of a Role that another person deleted closes and leaves a banner on the page | rejected. `ui.md` → Stale data asks for this: a record that is gone closes to "Data ini sudah dihapus." The banner is in view, because nothing covers the page |
| Medium 3: `mode: "default"` does not run the Posisi tests one after the other | rejected. Playwright 1.66 names this mode as the way to override `fullyParallel`: "Tests in this file run in order" (`playwright/types/test.d.ts`) |
| Low 4: a system Jabatan sorts first | rejected. The contract says so: "the roles by rank, a system one first". A system Role never shares a Division with a normal one (OR8) |
| Browser tests: the sheet Jabatan stayed on its skeleton for a reader | fixed in `8cab83f`; lesson L007 |
| Browser tests: one sign-in answered 503 in the full run | no defect. Redis passed its 500 ms limit on a machine with a load of 70, and the sign-in fails closed by design. Six repeats passed |

## Reviewer verdict

Checked without a finding: the operation checks of the BFF, the permission levels and prerequisites, the Account search in a POST body, the draft on a stale order.

VERDICT: CHANGES REQUESTED
