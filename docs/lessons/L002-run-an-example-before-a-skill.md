# L002 — Run an example before teaching it

Date: 2026-12-30 · Area: docs · Source: verify · Status: active
Keywords: example, skill, library, version, svelte, axum, probe, template

## Symptom

The frontend skills passed two reviews. Their first run in a real app then showed deprecated forms, wrong import paths, and two
query caches after a save.

## Cause

The examples came from memory and from the docs of an older version. No step ran them, because no frontend code existed yet.

## Rule

Run a code example at the installed versions before you write it into a skill or a rule.

## Guard

`bun run check:template` runs the frontend example in Chromium, in CI too. For other code, `docs/conventions/discovery.md` §2 cites L002.

## Evidence

`docs/plans/2026-12-30-standards-hardening.md`, findings F8 to F10 and R15 to R21.
