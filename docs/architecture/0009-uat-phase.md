# 0009 UAT phase and its evidence

Status: Accepted 2026-12-30

## Context

A code review does not show that a screen works for a person. Evidence in `/tmp/` gets lost.

## Decision

1. **Phase.** UAT runs after the CODE review is `APPROVED` and before the merge. It applies to a job that
   changes a route, screen, form, or user flow. Every other job records `UAT: n/a — <reason>`.
2. **Three layers.** 7a: scripted Playwright cases, each title starts with its `ACn` tag. 7b: an
   exploratory run by a new subagent that never sees the diff. 7c: the user's sign-off, part of the end stop.
3. **Environment.** One throwaway database with `_uat_` in its name and one Redis index. The Internal
   Admin comes from `uat-seed-admin`, which refuses any other database.
4. **Evidence.** The report and PNG screenshots are committed in `docs/uat/`. Traces, HTML reports, and
   JSON stay in `.uat/`: a trace holds cookies and typed values. With a remote, videos go to one release.
5. **Failures.** A failed case or an accepted finding goes back to the builder through `bug-fix`. Only
   the affected cases run again.

The recipe is `docs/testing/browser-ui.md` → UAT phase.

## Consequences

- A UI job takes longer: one UAT run plus the reruns.
- Without a remote, videos stay local and the report says so.

## Revisit when

- A staging environment exists. UAT then checks a release build there.
