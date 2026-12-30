# L001 — Ask with the question dialog

Date: 2026-12-30 · Area: process · Source: user · Status: active
Keywords: ask, question, AskUserQuestion, dialog, approval, start-bundle, notification

## Symptom

Two question rounds and one start bundle went to the user as numbered lists in chat. The user had to type
answers such as `1,1,1,1,1` and got no notification.

## Cause

`feature-discovery` and the flow said "in one message". Only the executor question named the question tool.

## Rule

Ask the user every question through the selectable question tool, never as a list in chat.

## Guard

`AGENTS.md` → Communication rules, item 8 (L001), and the question format in
`.agents/skills/feature-discovery/references/coverage.md` §3.

## Evidence

User correction on 2026-12-30, during the platform SOP plan.
