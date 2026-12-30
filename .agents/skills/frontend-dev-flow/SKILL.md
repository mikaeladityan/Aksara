---
name: frontend-dev-flow
description: 'Entry point for ALL frontend work in apps/admin-web (later portal-web, exam-web) and packages/ (SvelteKit BFF, Svelte 5). Picks the path, runs the preflight, routes each layer to its frontend skill, and holds the frontend rule catalog. Use first for any page, route, form, table, BFF endpoint, test, or UI bug.'
---

# SvelteKit Frontend — Entry Point

**Team mode position:** `FE` (`docs/team.md` → Position boundary).

Each web app is a SvelteKit app that works as a **BFF (backend for frontend)**. Only its server code
calls the Rust API. The browser talks to its own origin and holds an httpOnly cookie, never a token.
One app serves one identity (ADR 0005). Layout and state owners: ADR 0007.

```
Browser ──(HTML, form actions, /bff/* JSON, same origin)──► SvelteKit server ──(Bearer)──► Rust API
```

**Start from the example.** The folder `templates/app` is a complete small app: hooks, session, errors, one list with URL state, one form in a sheet,
tabs, tests, and a browser run. `bun run check:template` proves it. Copy from the nearest feature of the app; when none shows the
layer yet, copy from the example. When a skill text and the example differ, the example is right: fix the text.

## 1. Choose the path

**Fast path**: a small, reversible change inside one feature (label, column, style, an optional field
that is already in the contract). It has none of these triggers: contract change, new route, new
`/bff/*` endpoint, new permission or auth change, new form or mutation, cross-feature behavior,
destructive action, unclear business rule, or a bug with an unknown root cause. Read only the affected
files, make the change, adjust its test, and run `frontend-verify`.

**Standard or Full path**: everything else (`docs/ai-development-flow.md` §2). Continue below.

## 2. Preflight

1. Read `docs/product-context.md` for domain work and `docs/DESIGN.md` for UI work. Run
   `bun docs/lessons/lessons.mjs find frontend <words>` and read each hit.
2. Read the closest feature in `src/lib/features/` and its routes. Copy its patterns.
3. Read the backend endpoints that you call in the committed `openapi.json`. When one is missing, stop:
   the backend change comes first (`backend-dev-flow`).
4. Read `references/rules.md` once per session. Other skills cite its rule IDs.
5. Run `feature-context-load`, or read `docs/modules/<module>/` and the plan.
6. A new list screen needs a loading mode in `ui.md`. When it is not there, ask the user exactly: "Mode
   daftar untuk <screen>? 1 = paginasi (default), 2 = infinite scroll, 3 = infinite scroll +
   virtualisasi". Record the answer.
7. State the plan in a few lines, each with a verify step.

## 3. Layer → skill map

| Step | Layer | Skill |
|---|---|---|
| A | Contract types, API client on the server, `/bff/*` endpoint, error mapping | `frontend-api-client` |
| B | Route: URL state, `+page.ts` prefetch, query options, invalidation | `frontend-route` |
| C | Form schema, form action, Superforms, error mapping | `frontend-forms` |
| D | Components, table, sheets, dialogs, tokens | `frontend-ui`, with `sap-fiori` for the UX |
| E | Hooks, session cookie, redirects | `frontend-auth` |
| E | Permission checks, choices from another module | `rbac` |
| E | Second tab, stale form banner, polling, SSE | `live-updates` |
| F | Tests, written with or before each logic layer | `frontend-testing` |
| gate | Security review | `frontend-security-review` |
| gate | Code review against `references/rules.md` | `frontend-code-review` |
| done | Quality gate, required before you say "done" | `frontend-verify` |

Typical orders: new screen A → B → C → D → E → F → gates. New filter: B → D → F. Bug: F first.

Before each task, write `Invoking <skill> for <T#> <layer>.` Mode and gates: flow §5 and §7.

## 4. Where a value lives

| Value | Owner |
|---|---|
| Server data | TanStack Query, through `/bff/*` |
| Filter, sort, tab, cursor | URL |
| Form values and errors | Superforms |
| UI state of one component | `$state`, `$derived` |
| UI state across components (sidebar, theme) | a rune class in context |
| Unsent exam answers (later, exam-web only) | IndexedDB with a resend queue |

One value has one owner. Do not copy it into a second one.

## References

| File | Read when |
|---|---|
| `references/rules.md` | Once per session, and before a review |
| `references/architecture.md` | First frontend task of a session, or when someone proposes another data layer |
| the folder `templates/app` | You write a layer for the first time in an app |
| `docs/conventions/svelte-guide.md` | You, or the owner, are new to Svelte |
| `references/anti-patterns.md` | Before you port a habit of another framework or an older Svelte version |
