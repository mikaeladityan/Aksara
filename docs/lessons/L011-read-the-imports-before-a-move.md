# L011 — A plan moved a SvelteKit helper into the package without a framework

Date: 2026-12-31 · Area: process · Source: review · Status: active
Keywords: plan, web-core, move, shared, import

## Symptom

A worker added SvelteKit, Svelte, Vite, and Superforms to `packages/web-core`, because the plan told it to move `form.ts` there.

## Cause

The plan named the file by its job and nobody read its imports. ADR 0005 says that `packages/web-core` knows no framework.

## Rule

Before a plan moves a file into a shared package, compare its imports with the rule of that package.

## Guard

`feature-plan` → Task rules, rule 7 cites L011.

## Evidence

`docs/plans/2026-12-31-portal-auth.md`, note N3. The orchestrator saw it in a permission request, before the commit.
