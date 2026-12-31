# Review — lembaga CODE, track be, r1

Reviewed commit: 52fe9d3 (base 5b2ffdb)
Reviewer: Codex CLI, `gpt-6-luna`, effort high, 24 slices, contained in an Orca worktree
Verdict: REVISE

| Slice | Content | Verdict |
|---|---|---|
| b1a | 2 files, first `src/permission.rs` | APPROVED |
| b1b | 3 files, first `crates/platform/src/audit.rs` | APPROVED |
| b2 | 3 files, first `apps/admin-web/src/lib/features/organization/permission-labels.ts` | REVISE |
| b3 | 3 files, first `migrations/20261231120000_create_portal_tenants.down.sql` | REVISE |
| b4 | 1 file, first `tests/it/tenant_schema.rs` | APPROVED |
| b5 | 4 files, first `tenants/access.rs` | APPROVED |
| b6 | 5 files, first `tenants/error.rs` | APPROVED |
| b7 | 4 files, first `tenants/dto.rs` | APPROVED |
| b8 | 2 files, first `tenants/repository/members.rs` | APPROVED |
| b9 | 2 files, first `tenants/service/invitations.rs` | REVISE |
| b10a | 2 files, first `tenants/handlers/invitations.rs` | APPROVED |
| b10b | 1 file, first `tenants/repository/invitations.rs` | APPROVED |
| b11 | 4 files, first `tenants/repository/closing.rs` | APPROVED |
| b12a | 7 files, first `src/app.rs` | APPROVED |
| b12b | 6 files, first `auth/repository.rs` | APPROVED |
| b12c | 3 files, first `tenants/mail.rs` | APPROVED |
| b13 | 1 file, first `tests/it/tenant_profile.rs` | REVISE |
| b14a | 1 file, first `tests/it/tenant_members.rs` | APPROVED |
| b14b | 1 file, first `tests/it/tenant_members.rs` | APPROVED |
| b15a | 1 file, first `tests/it/tenant_invitations.rs` | APPROVED |
| b15b | 1 file, first `tests/it/tenant_invitations.rs` | APPROVED |
| b16a | 2 files, first `tenants/tests.rs` | APPROVED |
| b16b | 2 files, first `tests/it/tenant_close.rs` | APPROVED |
| b17 | 4 files, first `tenants/handlers/closing.rs` | APPROVED |

## Findings

Every finding is accepted.

- b2-F1, medium, S09 ADR 0022, `scripts/check-migrations.ts:234`: a partial unique index passes as the seat key. The migration itself holds a full constraint, so no data is at risk.
- b3-F1, medium, D13 BR6, `migrations/20261231120000_create_portal_tenants.up.sql:123`: the trigger takes no lock, so two direct transactions can remove the last two Pemilik.
  The service locks the `tenants` row, so no route has the defect. The trigger now takes the same lock, in the same order.
- b9-F1, medium, S11 T08, `service/invitations.rs:83` and `:144`: the address limit counts before a replay is known, so a replay can get 429.
- b13-F1, medium, T08, `tests/it/tenant_profile.rs:82`: no test sends one key in parallel to the create route.
- b7-F1, low, S22, `dto.rs:134`: `city_code` of the create request has no length cap.
- b13-F2, low, T09, `tests/it/tenant_profile.rs:56`: no statement counts for the own list, the detail, the edit, the create, and the switch.
- b13-F3, low, AC3, `tests/it/tenant_profile.rs:188`: the isolation is tested in one direction.
- b14a-F1, low, BR23, `tests/it/tenant_members.rs:350`: a duplicate audit row passes.
- b15a-F1, low, AB8, `tests/it/tenant_invitations.rs:443`: the test compares the keys of two answers, not the values.
- b15a-F2, low, T07, `tests/it/tenant_invitations.rs:495`: the requests that lose are not checked for 429 `invitation_limit`.
- b15b-F1, low, T09, `tests/it/tenant_invitations.rs:1019`: the counts compare 1 and 10 rows. The rule says 1 and 20.
- b15b-F2, low, AB6, `tests/it/tenant_invitations.rs:862`: the accept that loses is not checked for 409.
- b16a-F1, low, AB16, `tenants/tests.rs:329`: the branch where the reopen wins uses SQL, not the service.

Coverage: each hand-written file of the diff is in one slice.
Limitations: the reviewers ran no test. Two reviewers noted that code outside their slice was not judged by them; another slice holds it.
