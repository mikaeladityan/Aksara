---
name: feature-design
description: 'Standard and Full design after the Ready stop: load the requirements, ask only the open design choices, pick an approach, write the module docs in docs/modules/. Use for "rancang fitur", "desain modul", or before feature-plan. Fast and Bug design inside the plan mini.'
---

# Feature Design

**Team mode position:** `SA` writes `README.md` and `ui.md`; `ARC` writes `api.md`, `data.md`, `flow.md`, and the ADRs (`docs/team.md` → Position boundary).

Turn the Ready requirements into module docs. The output is the folder `docs/modules/<module>/`
(`module-documentation`), not a separate spec file. `feature-discovery` owns the **what** and
the **why** (problem, rules, examples, coverage). The design says **how the system meets
them**: screens, API, data, and flows, in that order when the change has screens (step 3). The
plan says **who does what, checked how**. This skill writes no tasks.

**Gate:** an active job-type branch (`start-feature`, `docs/ai-development-flow.md` §2.0) and
a `Ready:` line from `feature-discovery` step 7. Without it, run `feature-discovery` first. A
`bugfix/` or `refactor/` branch escalated to Standard or Full keeps its prefix; its plan mini is
an input of `feature-discovery`.

| Tier | Output of this skill |
|---|---|
| Full | The complete `docs/modules/<module>/` folder for the change |
| Standard | The delta: only the touched files and sections of `docs/modules/<module>/`, items marked `planned`. A platform change writes an ADR in `docs/architecture/` instead |
| Fast, Bug | Not used. The plan mini holds the design (`feature-plan`) |

## Steps

### 1. Load context (no questions yet)

Read, in this order, and stop reading when the scope is clear:

1. The `Problem and impact`, `Business rules`, `Acceptance criteria`, `Coverage`, and
   `Clarifications` sections from `feature-discovery`. They are fixed inputs: do not ask them
   again and do not change them silently.
2. `docs/product-context.md` — vocabulary and domain limits. If the work needs a `PENDING`
   section, put it in the question batch.
3. `docs/modules/README.md` and the docs of every module the change touches.
4. The rule catalog of each touched track, once per session: `backend-dev-flow/references/rules.md`,
   `frontend-dev-flow/references/rules.md`. `docs/DESIGN.md` for UI scope.
5. The open decisions in `AGENTS.md`. If the change depends on one, it goes in the batch.

`feature-discovery` wrote the `## Codebase findings` and the research. Add only the findings
that a design choice needs (`docs/conventions/discovery.md` §1). Do not ask what the findings
already answer. End the findings with a recommendation and its reason. Lead the question batch
with that recommendation. When a layer admits a new actor kind, grep every service re-check of
the old identity and list it.

State the session scope in one line: `product` (several modules of one area, designed together
so their contracts agree) or `module` (one module). `docs/prd/README.md` → Design session
scope. A `product` scope writes one module folder per module in one pass. It asks one batch for
all modules, grouped by module, with at most 4 questions per dialog (L001).

### 2. Ask the design choices

The business questions are closed at Ready. Ask only the **design choices** that the
requirements leave open, in the format of `feature-discovery/references/coverage.md` §3. At most
5 per message (per module for a `product` scope). With no open choice, skip this step and say
so. Each question has a recommended default with its source. The user can answer "default".
Record each answer in `Clarifications`.

A design choice that changes a rule or an example reopens it. Go back to `feature-discovery`
step 6 for that item, and ask the Ready stop again.

Ask only what changes the design. Pick from these topics, in order of impact:

| Topic | Example |
|---|---|
| Outcome and acceptance | "What must the user see when the order is approved?" |
| Screen flow (C7) | "Approve from the list row, or only from the detail? Default: detail, one confirm dialog." — one flowchart card per option |
| Actors, permissions, scope (S05) | "Can an region manager see other regions? Default: no." |
| Data and delete strategy (D11) | "Restore deleted orders? Default: soft delete, 30-day purge." |
| States and transitions | "Can an approved order go back to draft? Default: no." |
| Background work (J01–J03) | "Email on approval? Default: outbox job." |
| List loading mode (FD04) | "Mode daftar untuk <screen>? 1 = paginasi (default), 2 = infinite scroll, 3 = infinite + virtualisasi" — one line per list screen |
| Contract compatibility (H06) | "Can the list response change shape? Default: additive only." |

If the answers open a new material choice, ask one more batch. Never more than two batches
without showing a draft.

When a question has a visual trade-off (screen flow, state machine, ERD, screen layout, list
mode), load
the `design-board` skill, write the option cards, and run its render script with `--board`.
Send the output path with the batch. The chat message still holds every question; the board
mirrors it.

### 3. Find the elements (a change with screens)

Skip this step when the change has no screen (a job, a platform change, an API-only module).

Write `ui.md` first (`module-documentation/templates/ui.md`), before any endpoint or table:

1. **Screen flow:** one Mermaid flowchart of places (screens, dialogs) and connection lines
   (the action that moves the user). Mark the entry point per role. Under 12 nodes; split by
   role when bigger.
2. **Floorplan per screen:** read `docs/DESIGN.md` and the `sap-fiori` project adapter first.
   Choose the floorplan with `frontend-ui/references/ux-decisions.md` §1–§2
   (List, Worklist, Object page, Sheet, Wizard, Overview, Sign-in; DS-F01). Write it
   in the `Floorplan` column of `ui.md` → Screens. A choice with a real trade-off is a design
   question for the user, with the table rows as options.
3. **Elements per screen:** one wireframe from the floorplan and one `Elements` table. Each row
   names the data shown, the action, its endpoint (method and path), its permission, and its
   `ACn`. Place the actions with `ux-decisions.md` §3 (DS-B01–B05).
4. **Permission matrix:** role × action, every cell `allow` or `deny`.
5. **Screen per AC:** add the `Screen` of each acceptance criterion in `README.md`.

Then derive, in this order:

- `api.md`: the union of the endpoint cells. The Consumer rule of `module-documentation`
  rule 2 applies. A read may serve one screen; a write stays on the resource that owns the
  invariant (D12–D14, S10, S11).
- `data.md`: the fields the screens show, plus the invariants and the delete strategy (D11).
  Normalize as `backend-database` says; a screen does not dictate a table.
- `flow.md`: the state machine behind the actions, the jobs, the cross-module calls.

The reason: a contract derived from the screens is stable before the contract lock (flow
§6.2). A contract derived from the ERD changes when the frontend starts.

### 4. Choose the approach

- One clear approach: state it and the reason in one or two lines.
- A real trade-off: show 2 approaches in a small table (cost, risk, reversibility) with one
  recommendation. Do not invent a third option to fill a table.

### 5. Write the module docs

Load `module-documentation`. Create or update only the module docs that the change needs.
With screens, follow the order of step 3. Mark new items `planned (<plan path>)`; write the plan path when `feature-plan` creates it. Add the module to
`docs/modules/README.md` if it is new. The PRD row (`docs/prd/README.md`) belongs to the
session that talks to the user: the inline session or the orchestrator writes it, a docs
worker never does.

A change that touches two modules updates both folders. Cross-module calls go in `flow.md` of
the calling module.

A platform change has no module folder. Describe its delta to `docs/DESIGN.md`, an ADR, or a
skill in the plan's design section; the plan's docs task writes it after the approval (plan gate).

### 6. Check before you show it

- [ ] Every user answer appears in the docs, and every `Clarifications` entry still holds.
- [ ] No business rule or term is invented. Each assumption is an `ASSUMPTION` row in
      `Clarifications`.
- [ ] Each acceptance criterion can be tested or checked visually.
- [ ] Permission keys, delete strategy, and contract compatibility are decided.
- [ ] With screens: the Consumer rule (`module-documentation` rule 2) holds. Every
      `Elements` data name has a source in `data.md` or `api.md`. No permission matrix cell
      is empty.
- [ ] `SOP decisions` lists every choice with its rule ID.
- [ ] The `module-documentation` checklist passes.
- [ ] Each "existing behavior" that the design relies on cites its `path:line`; a behavior that
      no file implements is work for the plan.
- [ ] A dedupe on a stored slot keeps that slot longer than the dedupe window.
- [ ] Identity checks run in the identity module service, which then calls the domain service (A03).

### 7. Commit and review

Commit the docs (`docs(<module>): design <topic>`). Then:

- **Full:** run the DESIGN review now. In a pipeline, the orchestrator runs the loop. Inline,
  run `.agents/prompt-review.md` stage DESIGN when the roster names a doc reviewer.
- **Standard:** no review here. `feature-plan` sends the design delta and the plan as one
  DESIGN+PLAN review.

Do not ask the user to approve the design alone. The user approves the design and the plan
together, in the start bundle (`docs/ai-development-flow.md` §5, `feature-plan` step 7). An
answer from the question batch that changes the design is folded in before the review.
After the commit and the Full DESIGN review, the inline session or the orchestrator sets the
module's row in `docs/prd/README.md` to `designed`. `feature-discovery` added the row; add it
now only if it is missing. Then continue with `feature-plan`.

## Anti-patterns

| Do not | Do instead |
|---|---|
| One question per message | One dialog, at most 4, with defaults |
| Ask a business rule again, or change one silently | Use the Ready sections; reopen `feature-discovery` for a change |
| Ask what the code answers | Put it in `## Codebase findings` |
| Approve section by section, or the design apart from the plan | One start bundle: design and plan together |
| Write tasks, file lists, or code | Those belong to `feature-plan` |
| Copy DTO fields or column types | Name them; the code is the source |
| Fill every template "for completeness" | Only the files the change needs |
| Describe a state machine or layout choice in prose | One card per option on the `design-board` |
| Write `data.md` or `api.md` before `ui.md` on a change with screens | Step 3: elements first, then the endpoints, then the tables |
| One `GET /<screen>-page` per screen for writes too | Reads may be per screen; writes stay on the owning resource (D12–D14) |
