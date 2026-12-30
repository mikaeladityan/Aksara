---
name: feature-context-load
description: 'Load the module docs, plan tasks, contract, a neighbor module, and anti-patterns before coding a feature track. Use at the start of every track and for every fresh agent that takes a plan task. Needs a plan (Standard or Full); not for Fast tier.'
---

# Feature Context Load (Primer)

Load the real project artifacts before you write code for a feature. This reduces invented
patterns and SOP drift. It also gives every parallel agent the same starting context. It works
for the backend (BE) and the frontend (FE) track. The steps split where the artifact differs.

## Triggers

- Explicit request: "load context for feature `orders`" (BE) or "load context for frontend
  feature `orders`" (FE).
- Start of a feature track, before `backend-dev-flow` or `frontend-dev-flow`.
- A fresh agent or subagent receives a plan task.

## Input

`<feature>` is the module name, for example `orders`. The backend module and the frontend
feature folder use the same name. An optional `<neighbor>` names the reference module.

Find the track from the request or the path:
- `apps/core-api/src/modules/<feature>/` → BE
- `apps/<app>/src/lib/features/<feature>/` or the routes of the feature → FE
  (`<feature>` = the backend module name below `modules/<identity>/`, ADR 0007)

## Steps

1. **Find the module docs and the plan.**
   - Read `docs/modules/<feature>/` (README first, then the files the track needs: `data.md`
     and `api.md` for BE, `api.md` and `ui.md` for FE, `flow.md` for both). In the README, the
     `Business rules`, `Acceptance criteria`, and `Clarifications` are the user's decisions:
     build to them, and stop on a conflict (flow §5).
   - Read the matching plan in `docs/plans/`. Extract the tasks of this track,
     their `REQUIRED SKILL`, their `Verification`, and the `Execution Context`.
   - If the plan is missing, output: "No plan for this feature. Run feature-discovery,
     feature-design, then feature-plan. A Fast or Bug plan mini does not use this skill." Then stop.
   - Run `bun docs/lessons/lessons.mjs find <module> <layer>` and read each hit.
   - For domain work, read `docs/product-context.md`. If the work depends on a `PENDING`
     section, stop and ask the user.

2. **Extract the contract.**
   - **BE:** Read the migrations in `apps/core-api/migrations/` that create or change the tables of
     the feature. Quote the table definitions. If the module exists, quote
     `src/modules/<feature>/dto.rs` and the permission keys of the module.
   - **FE:** Read `apps/core-api/openapi.json`. Quote the paths of the feature (method, path,
     query, request body, responses, errors) and the names of the DTO schemas. If the paths are
     missing, output: "Contract not yet committed by the backend track. The backend contract
     comes first." Then stop. The frontend has nothing to type against yet.

3. **Pick a neighbor reference.**
   - List the existing modules: `ls apps/core-api/src/modules/ apps/core-api/src/modules/admin/ apps/core-api/src/modules/portal/`
     (BE, ADR 0006) or
     `ls apps/<app>/src/lib/features/` (FE).
   - Choose by shape, not by name: similar layers, similar lifecycle actions (CRUD, approve,
     archive, import).
   - If more than one fits: in a user session, offer 2–3 candidates and ask. A pipeline worker
     cannot ask: pick the closest by shape and write the choice and the reason in the output.
   - If no module exists yet, write "No neighbor — first module". Then use the templates of
     `backend-module` (BE) or the patterns in `frontend-dev-flow` (FE).

   Read from the neighbor and quote briefly (signatures and key patterns only):
   - **BE:** `mod.rs`, `service.rs`, `repository.rs`, `handlers.rs`, `routes.rs`.
   - **FE:** `<feature>.server.ts`, `<feature>.functions.ts`, `<feature>.queries.ts`,
     `<feature>.schema.ts` (in the feature folder or one sub-feature folder), one route under
     the routes and `/bff/*` endpoints of the feature, and one representative file under `components/`. Note the list loading mode recorded in the module's `ui.md`.

4. **Reuse and blast radius.** Read the `## Codebase findings` of the module README (or the
   plan's design note). For each symbol the track changes, run `codegraph callers <symbol>` (or
   `codegraph_callers` through MCP) when `.codegraph/` exists (`docs/conventions/discovery.md`
   §1). List the shared primitives the track must reuse, one line each.

5. **Rules.** List the rule IDs and the anti-patterns of the layer skills that this track touches,
   one line each.

6. **Anti-patterns.** List the headings and rule IDs of `backend-dev-flow/references/anti-patterns.md`
   (BE) or `frontend-dev-flow/references/anti-patterns.md` (FE), one line each. The agent reads the file
   when a rule applies to its task.

## Output format

One message:

```markdown
## Feature Context: `<feature>` (<BE|FE>)

### Module docs and plan
> Module docs: `docs/modules/<feature>/` — [quote purpose, business rules, SOP decisions, the track's files]
> Plan: `<path>` — tasks <N>–<M> of this track, each with REQUIRED SKILL and Verification
> Execution Context: mode <1|2|PENDING>, main executor <...>

### Contract
[BE: table definitions from migrations; dto.rs and permission keys if the module exists]
[FE: openapi.json paths and DTO schema names for this feature]

### Neighbor reference: `<neighbor>` (shape: <shape>)
[BE] **Service:** [signatures, transaction use] **Repository:** [functions] **Handlers:** [actor.require, status codes] **Routes:** [endpoints]
[FE] **Server ops / functions:** [signatures, middleware] **Queries:** [key factory, options] **Schema:** [satisfies target] **Route:** [validateSearch, loader, list mode] **Component:** [pattern]

### Rules that apply
[one line per rule ID]

### Anti-patterns (active)
[one line per anti-pattern: rule ID and heading]

---

Ready to invoke `<backend-dev-flow|frontend-dev-flow>`.
```

## Fallback behavior

| Situation | Action |
|---|---|
| Module docs and plan both missing | Stop; ask for feature-discovery, feature-design, or feature-plan first |
| Plan missing | Stop: "no plan — every tier needs one" (`AGENTS.md`). A Fast or Bug plan mini does not use this skill |
| BE: no migration for the feature | Note "Tables not yet defined — the database task creates them" |
| FE: paths missing in `openapi.json` | Stop; the backend contract comes first |
| Neighbor ambiguous | User session: list 2–3 candidates and ask. Worker: pick by shape, record the reason |
| Product context `PENDING` for this domain | Stop; ask the user |

## When not to use

- A fast-path change in one file.
- A pure rename.
- Documentation-only or skill-only changes.

## Cross-references

- `start-feature` — branch gate before design
- `backend-dev-flow` — BE entry, usually invoked after this primer
- `frontend-dev-flow` — FE entry, usually invoked after this primer
- `docs/product-context.md` — domain vocabulary and boundaries
