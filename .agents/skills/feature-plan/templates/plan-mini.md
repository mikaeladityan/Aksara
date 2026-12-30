# Plan: <topic>

Date: YYYY-MM-DD · Branch: `<prefix>/<name>` (flow §2.0) · Tier: Fast | Bug · Job: <job type>
Modules: [<module>](../modules/<module>/README.md), or `-`

## Brief

- Goal: <one sentence: the problem>
- Expected result: <what the user or the system sees when it is done>
- Non-goals: <what stays out>

## Design

<At most 10 lines. Fast: the approach, the files, and the reason. Bug: the symptom, the trigger,
the expected result with its source (doc, test, or the user's confirmation), the root cause with
`path:line`, and the fix. Link the module doc section the change follows.>

Coverage: <the categories of `feature-discovery/references/coverage.md` §1 that the change
touches, each Clear (with its source), N/A, or Missing → asked; for example "C4 Clear (BR3),
C8 Clear (AB2), C10 N/A (no personal data)">

## Tasks

<!-- 1–3 tasks. A gate or a verify step is not a task: put it in Record. -->

| # | Track | Layer | Files | REQUIRED SKILL | Verification | Depends |
|---|---|---|---|---|---|---|
| T1 | be | <layer> | `<path>` | `<skill>` | `<scoped test command>` (fails first) | – |

## Execution Context

- Plan approved: <PENDING | user, YYYY-MM-DD (Plan stop, flow §5)>
- Execution mode: 1 (after the Plan stop; flow §5)
- Session environment: <`Env: <local-dev | vps> · Harness: <orca x.y | cli> · Session: <agent:model>`, flow §2.0a>
- Main executor: <PENDING | agent:model, chosen by the user at the Plan stop>
- Code reviewer: <agent:model effort | none>
- Review cap: <from the roster rule; Bug: 5, hotfix: 2>
- Finish: <stop before push (default) | push + draft PR + CI check, when the user said so>

## Record

Bug only: the `bug-fix` §8 report goes here at the end. Fast: the verify output goes here.

UAT: <`docs/uat/<date>-<topic>.md` + sign-off | n/a — <reason> | skipped — user said no>

Lessons: <L0NN | none — reason>
