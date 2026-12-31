# L013 — A test pressed only the cancel button of a question

Date: 2026-12-31 · Area: test · Source: review · Status: active
Keywords: dialog, confirm, draft, back, playwright, uat

## Symptom

"Buang" on Back to the sign-in left the sheet and its draft open. 71 browser cases and two reviews had passed.

## Cause

The case pressed only "Batal". A signed-in person who goes back to the sign-in is sent to the page on screen, and SvelteKit keeps that component.

## Rule

A browser case of a confirm question presses both buttons and checks the address and the page after each one.

## Guard

`docs/testing/browser-ui.md` → 7a cites L013. The AC16 cases of `apps/admin-web/e2e/sign-in.spec.ts` press both buttons.

## Evidence

Finding X3 of `docs/uat/2026-12-31-admin-web-gaps.md`, fixed in `cfe4904` and `35c3a4d`.
