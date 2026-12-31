# Code review: admin-web gaps, round 1

Reviewed commit: `305a118` · Reviewer: Codex CLI 0.180.0, `gpt-6-luna`, effort high, Orca worktrees · Builder: claude:sonnet

| Slice | Files | Verdict |
|---|---|---|
| s1 | the draft guard of both apps (6 files) | APPROVED, no finding |
| s2 | the hooks, the error pages, the preferences handler, `packages/web-core/src/api-error.ts` (11 files) | REVISE |

Containment: both reviewer worktrees stayed at the reviewed commit with no changed file.
Note: the saved diffs were wrong when the reviewers started. The author corrected them and asked for a new read. The Coverage of s1 names the
corrected diff.

## Findings

- s2-F1, medium, package boundary, `packages/web-core/src/api-error.ts:5`: `frameworkText` names SvelteKit in a package that knows no Svelte.
  Fix of the reviewer: keep the mapping in each app, or make the shared function neutral.
  **Accepted, second option.** The function gets a neutral name and comment. It stays shared: it maps a status number to a text, imports
  nothing, and has two users.

## Coverage and limitations

The reviewers read each file of their slice, the plan, the rules, and the security evidence. They ran no test and saw no running app.
