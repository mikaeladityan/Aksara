# Review: standards hardening, round 1

Reviewer: Codex CLI, `gpt-6-luna`, effort high, read-only, three slices · Author: Claude Code
Commit: `cd3ac93` (diff from `63ec308`) · Verdict: REVISE (three slices)

| # | Severity | Finding | Disposition |
|---|---|---|---|
| 1 | medium | The strict login check misses a role that is a member of the table owner | Accepted, test added. Membership counts now |
| 2 | medium | "Batal" in the form drops a draft without a question | Accepted, browser check red first. The sheet gives its own `close` |
| 3 | medium | `indexing_slicing` fails test code | Rejected. `clippy.toml` has `allow-indexing-slicing-in-tests`; `cargo clippy --workspace --all-targets --all-features -- -D warnings` exits 0 |
| 4 | medium | S28 allows "the result", which can be read as a score | Accepted: the outcome of the action, never a score or an answer |
| 5 | low | `style-src 'unsafe-inline'` | Accepted. Only `style-src-attr` stays open; the console is clean in the browser run |
| 6 | low | The log check passes without any line | Accepted: count, route, and one known 404 line |

From the automated security review of the commits, all accepted with a test: privileges and policies that the text parser misses (now read from
the catalog, `schema_security.rs`), an open redirect through `/.//evil.test`, the cache of the last account in the same tab, and an open tab that
still shows the last account.

Security gate (author): authorization, Tenant scope, SQL, secrets, logs, and limits were walked through for the changed Rust files. No open finding.
