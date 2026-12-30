# Antigravity and Gemini Agent Guidelines (GEMINI.md)

Entry point for Google Antigravity (`agy`), the Antigravity IDE, and Gemini agents in
**Aksara**. Read it with the other files in the `guidelines` list of
`.gemini/settings.json`: `AGENTS.md` and `CLAUDE.md`. This file holds only what is specific to
Gemini and Antigravity. Do not restate policy from those files here; point to it instead.

## 1. Source of truth

`AGENTS.md` owns the project overview, communication rules, writing standard, stack, workflow
(fast path and full path), backend and frontend rules, testing policy, and definition of done.
If this file and `AGENTS.md` disagree, `AGENTS.md` wins. Update `AGENTS.md` first.

## 2. Workflow entry

1. Use `start-feature` for the branch gate before any design or plan.
2. Use `feature-context-load` at the start of each track.
3. Before a design or plan, run discovery with the CodeGraph CLI (`docs/conventions/discovery.md`).
   On Standard and Full, run `feature-discovery` with the user until the Ready stop.
4. Use `backend-dev-flow` for `apps/core-api` or `crates/`. Use `frontend-dev-flow` for a web app or `packages/`.

Skills live in `.agents/skills/` (`.gemini/settings.json` → `skills.paths`). Load the full
`SKILL.md` and follow it. This file does not restate skill content.

`docs/ai-development-flow.md` owns the lifecycle. Its §4 names the skill for each phase. Do not use a workflow skill of a personal plugin (`<plugin>:<skill>`) in this repo.

## 3. Parallel dispatch

`docs/ai-development-flow.md` §6 defines the parallel rules. Follow them as written. Antigravity
dispatches subagents with `invoke_subagent`. Treat each `Agent tool` or `Task tool` reference
in `CLAUDE.md` as that tool. `CLAUDE.md` names the Claude `Skill` tool; load the same skill from
`.agents/skills/` instead.

## 4. Permissions

AGY does not read `permissions` from the repo `.gemini/settings.json` (seen in an earlier version; check again after an update). In
headless `agy --print`, any tool that needs a prompt is denied. The `ask` list in
`.gemini/settings.json` documents the intended policy only. Report a denied tool to the user. Do
not retry with broader permission flags.
