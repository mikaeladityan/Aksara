# Review: platform SOP, round 1

Reviewer: Codex CLI, `gpt-6-luna`, effort high, read-only, two slices · Author: Claude Code
Commit: `77e4109` (diff from `c53da15`) · Verdict: REVISE (both slices)

| # | Severity | Finding | Disposition |
|---|---|---|---|
| 1 | medium | The options endpoint returns inactive rows for `ids`, against BR2 | Accepted. Active rows only; the label of a stored choice comes from its record |
| 2 | medium | H08 passes a file that documents no key | Deferred, known. No handler documents a key yet. Step 4 of "After this plan" removes the condition |
| 3 | medium | H08 does not compare the value of `x-reference` | Accepted, test first |
| 4 | low | Grep 6p misses a key with a new action word | Accepted, test first. It reads the backend registry too |
| 5 | medium | Two workers can write one import chunk twice | Accepted. The chunk locks its start position. Shown with two parallel sessions on PostgreSQL 18 |
| 6 | medium | `try_recv` returns `None` for an idle channel | Rejected. sqlx 0.9.1 `listener.rs`: "If the connection to PostgreSQL is lost, `None` is returned". The example used `recv`; it now uses `try_recv` |
| 7 | medium | The limit of 4 streams has no mechanism | Accepted, and changed: the fifth stream is refused. Ending the oldest one would make its browser connect again and push out the next |

The hub example was compiled and run again: limit, freed place, killed listener, shutdown.
