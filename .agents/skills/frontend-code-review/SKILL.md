---
name: frontend-code-review
description: 'Review frontend code (web apps in apps/, packages) against the F* rule IDs; report findings by severity with file:line and a fix. Use for "review kode frontend", a diff, branch, or snippet, and as the frontend code review gate. Not for Rust code (use backend-code-review).'
---

# Frontend Code Review (Gate)

This **fixed gate** ends a frontend feature. Another model family runs it (flow §7). An `APPROVED`
verdict closes the gate; it does not wait for the user. A self-review never closes it. If you review
your own code, say so.

## Modes

- **Pending change**: `git diff` and `git diff --staged`, or `git diff <base>...HEAD`.
- **Files**: the named files, plus the route and feature files they depend on.
- **Snippet**: the pasted code only. Say which rules need more context.

## Severity

- 🔴 **Critical**: a MUST or MUST NOT rule is broken, or a gate was skipped.
- 🟡 **Should fix**: a SHOULD rule without a reason, or a real maintenance risk.
- 🟢 **Nit**: style or naming that no rule covers.

## Procedure

1. Read `frontend-dev-flow/references/rules.md`, and `docs/DESIGN.md` for a UI change.
2. Confirm the earlier gates ran: `frontend-security-review` for an endpoint, action, route, auth, or
   rendering change; tests for server code and schemas (FQ01, FQ04, FQ07).
3. For a list screen, compare the code with the list mode in `ui.md`.
4. Check the diff with the table below, then the rest of the catalog.
5. Run `bun run lint:web`, `bun run --cwd apps/<app> check`, and `bun .agents/skills/frontend-verify/scripts/verify-greps.ts`. A
   read-only reviewer of another family does not run them: the author puts the output in the review
   request (`.agents/prompt-review.md` rule 6).
6. Write the report. Cite a rule ID in every finding.

## High-miss checks

| Rule | 🔴 when |
|---|---|
| FS01 | A `/bff/*` handler or form action without a session and permission check; a layout guard as the only check |
| FS12 | A permission key as text, except the labels of the permission editor |
| FD10, FD11 | A mutation that tells no other tab; an edit form without the DS-M09 banner; a refetch that overwrites a draft |
| FD12 | SSE on a screen that `ui.md` does not name; an event that carries data; no polling fallback |
| FA02, FA04 | A component imports server code; the browser calls the Rust API |
| FD13, FD05 | A form without `invalidateAll: false`; a client made inside a load; a retry after an answer of our server |
| FU09 | A page without its title; a filter `goto` without `reset: false` |
| FA07 | A module-level `QueryClient`, `$state`, `Map`, or `let` with request data |
| FD02 | A spread or raw API answer goes to the browser |
| FD03 | An API `error` that nobody maps; a `data!` assertion |
| FD04 | A filter in `$state` that never reaches the URL; a URL schema without `.catch()`; a mode that differs from `ui.md` |
| FD05 | A mutation without invalidation; `invalidateAll()` in place of a key; sign-out without `queryClient.clear()` |
| FA06 | A key outside the factory; a key without a value that `queryFn` reads; a destructured query |
| FT04, FT05 | Legacy syntax; `$effect` that derives, copies, or fetches |
| FT08 | A data `{#each}` without a key, or keyed by index |
| FF01, FF02 | `$state` per field; a schema without `satisfies` |
| FF05, FF06 | An action without server validation; a server error that is lost or only in a toast |
| FF08 | A destructive action without `AlertDialog` |
| FS10 | A key per click, or no key, for an S11 mutation |
| FS11 | A name, email, or exam answer in a URL or a log |
| FU01, FU02 | A native control; a palette class or a color literal |
| FU04 | A data view without loading, empty, error, or no-permission state |
| FU06 | `.sort()` or `.filter()` on API page data |
| FQ04, FQ07 | No test for no session, no key, or the number of API calls |

## Also check

- UX: the floorplan of `ui.md`, one primary action, "Batal" left of it, no error in a toast.
- Reuse: a pattern used twice moves to `packages/ui` or `packages/web-core`. Session, navigation, shell, and
  routes stay in each app. New code that rebuilds a package export is a finding.
- Names use the terms of `docs/product-context.md`. No dead code, no `TODO`, no comment that repeats the
  code.
- Server and browser render the same text (FD08).

## Report format

```markdown
# Frontend Code Review — <scope> (<mode>, self-review: yes/no)

## 🔴 Critical
### 1. <title> (<rule ID>)
`apps/<app>/src/lib/features/accounts/components/account-table.svelte:42`
Problem: <what is wrong and its consequence>.
Fix: <corrected code>

## 🟡 Should fix
## 🟢 Nits
## ✅ Good (at most 3)

Gates: security review <ran / not applicable / MISSING>, tests <present / MISSING>,
list mode <recorded / not applicable / MISSING>, check <clean / N errors>, lint <clean / N issues>, greps <clean / N hits>.
```

No findings: write "No issues found", the rules that you checked, and the gate line.
