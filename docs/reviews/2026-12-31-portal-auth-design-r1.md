# Review — portal-auth DESIGN r1

Reviewed commit: 7d8c3e46defe2e7c6c07b33648d389ff81a4c2c2
Reviewer: Codex CLI 0.180.0, `gpt-6-luna`, effort high, two slices, contained in an Orca worktree
Verdict: REVISE (slice A), REVISE (slice B)

## Slice A — README, data, ADR 0021

- A-F1, medium, S11 T08 J03, `docs/modules/portal-auth/README.md:160-164`: the S11 exception for public mail routes names no
  route, approval date, dedupe row, or replay and parallel test. J03 allows a second mail.
  **Accepted.** `security.md` → S11 exceptions asks for exactly this. Added BR27, the table `portal_mail_requests`, two S11 rows
  with their routes, AB14–AB16, and AC26. The approval date stays PENDING until the start bundle. The rest risk of SMTP is
  written in the J03 row for the owner.

Coverage: README, data, ADR 0021, Admin migrations, `token.rs`; race, idempotency, and N+1 classes; A01–A10, API1–API10.
Limitations: no implementation exists at this stage.

## Slice B — ui, api, flow

- B-F1, medium, module-documentation rule 2, `docs/modules/portal-auth/ui.md:58,168,171,189`: shown values have no source.
  **Accepted.** `api.md` → Source of the shown values; `ui.md` maps each API answer to one `reason`.
- B-F2, medium, module-documentation rule 2, `docs/modules/portal-auth/api.md:20`: `google_other_identity` and `google_other`
  do not match, and two cases share one advice.
  **Accepted, solved by merging.** An account without a password always has a Google identity, so the two cases are one. The
  code `google_no_password` is gone. The advice holds: a password from the reset opens the account without Google.
- B-F3, low, module-documentation rule 5: no S05 row. **Accepted.** Row added.

Coverage: all portal-auth docs, `docs/DESIGN.md`, admin-auth `ui.md`; Consumer rule, matrix, error codes, flows, jobs.
Limitations: no generated contract and no tests exist at this stage.

Containment: `git status --short --ignored` of the reviewer worktree was empty and its HEAD unchanged.
