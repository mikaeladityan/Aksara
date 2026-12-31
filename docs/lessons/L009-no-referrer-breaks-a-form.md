# L009 — The Google button answered 403 after a page with no-referrer

Date: 2026-12-31 · Area: frontend · Source: review · Status: active
Keywords: referrer, origin, csrf, form, sveltekit, 403

## Symptom

After a person set a password from a mail link, the button "Lanjutkan dengan Google" answered 403.

## Cause

A document with `no-referrer` sends `Origin: null` with a native form post, also after a client-side navigation. SvelteKit refuses that origin.

## Rule

A page with a form, or one that leads to a form without a reload, uses strict-origin, never no-referrer.

## Guard

Rule FS08 in `.agents/skills/frontend-dev-flow/references/rules.md` cites L009. `hooks.server.test.ts` checks the header, and an e2e case presses the button right after a confirmation.

## Evidence

Commit `badf548`. A script in Chromium proved the null origin before the fix and the right one after it.
