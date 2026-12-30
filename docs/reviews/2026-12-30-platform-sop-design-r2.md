# Review: platform SOP, round 2

Reviewer: Codex CLI, `gpt-6-luna`, effort high, read-only · Author: Claude Code
Commit: `7d4a60e` (delta from `77e4109`) · Verdict: REVISE

The fixes of round 1 and the rejection of finding 6 stand.

| # | Severity | Finding | Disposition |
|---|---|---|---|
| 1 | medium | The limit of 4 streams counts per process, the plan reads as per session | Accepted as a wording defect. The limit per process is the design: it protects the sockets of that process. ADR 0018 and AB4 now say so, with the reason and a trigger to look again |
