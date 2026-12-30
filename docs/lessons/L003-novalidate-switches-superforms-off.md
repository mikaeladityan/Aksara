# L003 — `novalidate` switches Superforms off

Date: 2026-12-30 · Area: frontend · Source: verify · Status: active
Keywords: superforms, form, novalidate, validation, frontend

## Symptom

An empty sign-in form sent a request. Every form had the schema in `validators`, and every unit test was green.

## Cause

Superforms reads `noValidate` of the form element and then skips its own check. The attribute was meant for the browser bubbles only.

## Rule

Leave `novalidate` off a Superforms form. Avoid the browser bubble with the input type instead.

## Guard

The browser tests of `apps/admin-web` submit an empty form and expect the text and no request. `frontend-forms` §3 cites L003.

## Evidence

`sveltekit-superforms` 3.1.0, `dist/client/superForm.js`. Found by the first Playwright run of `docs/plans/2026-12-30-admin-sign-in.md`.
