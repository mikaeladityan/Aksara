# Product Requirements Index

The feature list at product level. Vocabulary and invariants: `docs/product-context.md`. Each row
links to the module folder with the detailed PRD-lite, data model, flows, API, and UI.

`feature-discovery` and `feature-design` keep this table current, in the commit of the module docs.
One writer: the session that talks to the user. Workers and track subagents never write this file
(`docs/ai-development-flow.md` §6.3).

## Status values

| Status | Meaning | Set by |
|---|---|---|
| `idea` | Named, no module docs yet, or discovery in progress | the user, or `feature-discovery` |
| `ready` | Discovery done: the user answered the Ready stop with `ya` | `feature-discovery` |
| `designed` | Module docs written, no approved plan | `feature-design` |
| `planned` | Start bundle approved: design and plan | `feature-plan` |
| `in progress` | Plan running | `feature-execute` |
| `implemented` | Plan finished; the module docs say `implemented` | `branch-finish` |

## Features

| Area | Feature | Module | Status |
|---|---|---|---|
| Admin | Sign-in, sessions, own account, MFA | [admin-auth](../modules/admin-auth/README.md) | implemented |
| Admin | Accounts | [admin-accounts](../modules/admin-accounts/README.md) | implemented |
| Admin | Division tree, Positions, Roles with permission keys | [admin-organization](../modules/admin-organization/README.md) | implemented |
| Portal | Registration, sign-in, password reset, Google | [portal-auth](../modules/portal-auth/README.md), [plan](../plans/2026-12-31-portal-auth.md) | implemented |
| Portal | Lembaga: create, members, roles, invitations (stage 1), MFA (2), logo (3) | [lembaga](../modules/lembaga/README.md), [plan](../plans/2026-12-31-lembaga.md) | implemented: stage 1 |
| Portal | [Requirements](portal.md): event, questions, results, retention, billing, payment gateway | – | idea |
| Exam | [Requirements](exam.md): sign-in, answering, lost connection, proctor view, submit | – | idea |
