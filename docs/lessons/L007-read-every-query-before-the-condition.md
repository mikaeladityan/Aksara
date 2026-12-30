# L007 — A dialog stayed on its skeleton although both answers had arrived

Date: 2026-12-31 · Area: frontend · Source: browser · Status: active
Keywords: tanstack, query, skeleton, svelte, derived, loading, frontend

## Symptom

The permission dialog stayed on its skeleton in 10 of 12 opens in the running app. Both requests had answered.

## Cause

The template tested `role.data && registry.data`. While the first value was empty, the second was never read. TanStack Query tells a component only about the fields that it has read.

## Rule

Read the data of all queries that a condition joins in one $derived.by, each time and before the condition.

## Guard

Browser tests of the dialog and of the sheet Jabatan let either answer arrive last. `frontend-route` cites L007.

## Evidence

Commit `5d52e9d`. A first fix of `role-access.svelte` used one `$derived` per query and failed: a derived is lazy, so the skipped one never ran. A Playwright test found it.
