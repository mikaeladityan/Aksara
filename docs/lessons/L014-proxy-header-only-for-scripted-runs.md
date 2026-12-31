# L014 — The UAT server needed a proxy header that a normal browser does not send

Date: 2026-12-31 · Area: test · Source: execution · Status: active
Keywords: uat, ADDRESS_HEADER, x-forwarded-for, sign-in, 500, orca

## Symptom

Every sign-in of the exploratory run answered 500, while the scripted run passed.

## Cause

The server ran with `ADDRESS_HEADER=x-forwarded-for`. Playwright sends that header, and the Orca browser does not. The server then refuses to read the client address.

## Rule

Set ADDRESS_HEADER on a UAT server only for the scripted run. Start it without the setting for a run in a normal browser.

## Guard

`docs/testing/browser-ui.md` → UAT phase, Environment step 3 cites L014.

## Evidence

Finding X1 of `docs/uat/2026-12-31-admin-web-gaps.md`. The server log named the missing header.
