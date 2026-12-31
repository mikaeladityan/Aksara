# L015 — FOR UPDATE on a parent row made every sign-in wait

Date: 2027-01-01 · Area: backend · Source: execution · Status: active
Keywords: postgres, lock, for update, foreign key, deadlock, sign-in

## Symptom

A sign-in waited for a slow write of a Lembaga, and a write that then changed the session could deadlock with it.

## Cause

The write held `SELECT ... FOR UPDATE` on the `tenants` row. The sign-in sets `active_tenant_id`, and its foreign key check needs `FOR KEY SHARE` on the same row. The two locks exclude each other.

## Rule

Lock a row that other tables point to with FOR NO KEY UPDATE, never with FOR UPDATE.

## Guard

`.agents/skills/backend-dev-flow/references/rules.md` → D14 and `.agents/skills/backend-database/references/schema-design.md` §3 cite L015. The race test `an_accept_and_a_sign_in_of_the_same_account_both_succeed`.

## Evidence

Plan `docs/plans/2026-12-31-lembaga.md`, note N3 and the fix after T3 (`6ffb8a0`).
