# Review — lembaga CODE, track be, r2

Reviewed commit: 78cbb80 (delta from 52fe9d3)
Reviewer: Codex CLI, `gpt-6-luna`, effort high, 2 slices, contained in an Orca worktree
Verdict: APPROVED

| Slice | Content | Closed | Verdict |
|---|---|---|---|
| c1 | migration, service, DTO, `check-migrations`, schema tests | b2-F1, b3-F1, b7-F1, b9-F1 | APPROVED |
| c2 | tests of the profile, the members, the invitations, the deletion job | b13-F1 to F3, b14a-F1, b15a-F1, b15a-F2, b15b-F1, b15b-F2, b16a-F1 | APPROVED |

Findings: none. The 13 findings of r1 are closed.

Notes:
- b13-F1: the new test passed on the old code, so the create route had no defect.
- b7-F1: the old code refused a long code too, with a lookup first.
- The database `aksara_dev_lembaga_be` holds the old trigger and the old checksum. A `migrate` run on it fails. No later step uses it.

Limitations: the reviewers ran no test. The builder ran the HTTP suite twice, 321 tests, exit 0.
