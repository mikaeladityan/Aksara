# <Module name>

Status: planned (<plan path>) | implemented
Owner modules: backend `apps/core-api/src/modules/<module>/`, frontend `apps/<app>/src/lib/features/<module>/`
Plans: [YYYY-MM-DD-<topic>](../../plans/YYYY-MM-DD-<topic>.md)

## Purpose

<2–4 sentences: the problem this module solves and for whom. Use the terms from
docs/product-context.md.>

## Problem and impact

<From `feature-discovery` step 1: the problem, who has it, the outcome, the success signal,
the non-goals, and the affected modules and data.>

## Codebase findings

<From discovery (`docs/conventions/discovery.md` §5): exists, reuse, affected, not found,
practice with sources, recommendation. Evidence as `path:line`.>

## Actors and permissions

| Actor | Can | Permission key | References (`rbac` §2) | Scope (S05) | Status |
|---|---|---|---|---|---|
| <role> | <action> | `<module>:<action>` | <choices from other modules, or –> | own region / all | planned |

## Personal data

<One row per kind: data, purpose, how long, who receives it. Copy it to `docs/conventions/privacy.md` §3. "None" when
the module holds none.>

## Scope

In scope:
- <capability>

Out of scope:
- <capability and why>

## Business rules

| ID | Rule | Enforced in | Status |
|---|---|---|---|
| BR1 | <rule, one sentence> | service / DB constraint / form | planned |

## Acceptance criteria

| ID | Given / when / then | Screen | Covered by |
|---|---|---|---|
| AC1 | Given <state>, when <action>, then <result> | `/<module>` or `-` | <test name or "visual"> |

## Abuse cases

Required when the module touches money, quota, participant data, permissions, exports, or
Tenant-owned data (AB4 is then mandatory). Delete this section otherwise. Each row becomes one
test (T11).

| ID | Case | Attack | Expected result | Rule | Test | Status |
|---|---|---|---|---|---|---|
| AB1 | Tampered price | Client sends `price` or `total` in the body | 400 `bad_request`; server computes the total | S10 | <test name> | planned |
| AB2 | Double submit | Same `Idempotency-Key` sent twice, or in parallel | One effect; replayed response | S11 | <test name> | planned |
| AB3 | Oversell race | 20 parallel sales of the last unit | One success, others 409; quota never negative | D12–D14 | <test name> | planned |
| AB4 | Cross-Tenant read | Tenant B actor requests a Tenant A id | 404 `not_found`; not in the list | S09 | <test name> | planned |

## SOP decisions

Only rules where the design makes a choice.

| Rule | Decision | Reason |
|---|---|---|
| D11 | Soft delete with archive table | Records must be restorable for 30 days |

## Coverage

From `feature-discovery` step 5 (`feature-discovery/references/coverage.md` §1).

| # | Category | Status | Source |
|---|---|---|---|
| C1 | Problem and outcome | Clear / Partial / Missing / N/A | <user, `path:line`, URL, or the N/A reason> |

## Clarifications

### Session YYYY-MM-DD

- Q: <question> → A: <answer> (user | default)
- ASSUMPTION: <open item> → <default that applies>; the start bundle shows it

## Ready

Ready: <YYYY-MM-DD, user> — the Definition of Ready holds (`feature-discovery` step 7).

## Open questions

- <question> — owner: <user | agent>, blocks: <what>
