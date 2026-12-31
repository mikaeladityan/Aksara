## Security Review — lembaga, backend track

Target: `5b2ffdb..0cc0551` over `apps/core-api`, `crates`, `scripts`, `packages`, `.sqlx`. Reviewer: a worker with a fresh session
(`backend-security-review`). Findings only; the dispositions were added later.

Routes reviewed: 20 operations, all under `/portal`: `tenants` (create), `me/tenants`, `me/active-tenant`, `me/tenants/{id}/reopen`,
`tenant` (get, patch), `tenant/close`, `tenant/leave`, `tenant/members`, `tenant/members/{id}/roles`, `tenant/members/{id}/remove`,
`tenant/invitations` (list, invite), `tenant/invitations/{id}/resend`, `tenant/invitations/{id}/withdraw`, `me/invitations`,
`me/invitations/{id}`, `me/invitations/{id}/accept`, `me/invitations/{id}/decline`, `regions/options`. Also reviewed: the two mail
jobs, `retention.portal_tenants`, the outbox dispatch, the changes in `portal/auth`, `platform::db`, `platform::audit`, and the
migration.

### 🔴 Must fix

None found.

### 🟡 Should fix

1. **F1, low. `apps/core-api/src/modules/portal/tenants/dto.rs:78` (`validate_name`) and `:87` (`validate_reason`): a NUL
   character gives 500 (H02, A10).**
   Scenario (probe): `POST /portal/tenants` with the name `abc\u0000def` answers 500. `POST /portal/tenant/close` with the reason
   `alasan\u0000x` answers 500. PostgreSQL refuses the byte in `text` and in `jsonb`. The transaction rolls back, so no data
   changes, but any signed-in person can fill the error log. By code, not probed: the reason of a role change and of a removal,
   `PATCH /portal/tenant`, and the text value of a member-list cursor (`crates/platform/src/pagination.rs:246`, older code) behave
   the same.
   The same two checks also accept other control characters inside a name, such as a line break. The name shows on the invitation
   page.
   Fix: refuse `char::is_control` in both functions with 422. Check the cursor text in `Cursor::decode`.
   Disposition: accepted, fixed in ca33554.
2. **F2, low. `service/members.rs:108` and `:169`, `service/closing.rs:65`: the free-text reason goes into `audit_logs` as typed
   (BR23, S28).**
   Scenario (probe): a close with the reason `diminta siti@example.test` stores the address in the audit row. The row stays for
   2 years, also after the person leaves and after the Lembaga is deleted. BR23 says that an audit row holds no email and no name.
   Fix (the owner decides, BR25 keeps the reason): refuse an `@` in a reason, or say on the screen not to type a name or an email.
   In both cases, add the reason to README → Personal data with its 2 years.
   Disposition: accepted, fixed in 8fdb1d9.
3. **F3, low. An invited email stays longer, and in one more place, than README → Personal data says.**
   - `repository/retention.rs:73` (`expire_invitations`) and `repository/invitations.rs:59` (`expire_invitation_of`) set
     `ended_at` to the time of the run, not to `expires_at`. The row is deleted 7 days after `ended_at`: up to 8 days after the
     invitation ended with a daily job, and longer when the job fails.
   - `service/invitations.rs:128` stores the whole `TenantInvitationDto` in `idempotency_keys.response_body`: the invited email and
     the name of the inviter. The key purge is daily and takes keys older than 24 hours, so they stay up to 48 hours (probe: one row
     holds the email). This survives a withdrawal.
   Fix: set `ended_at = expires_at` in both statements. List the idempotency store (48 hours) in README → Personal data, or store
   the invitation id only and read the row again on a replay.
   Disposition: accepted, fixed in ca33554 (first part, `ended_at = expires_at`).
4. **F4, low. Abuse case AB1 and T10: no cross-Tenant test for `resend` and `withdraw`.**
   `apps/core-api/tests/it/tenant_members.rs:416` covers role change and removal with an id of another Lembaga. The invitation tests
   use a random id or a closed Lembaga, never a live id of another Lembaga. The test name that README gives for AB1,
   `another_tenant_is_404_and_invisible`, does not exist.
   Behaviour is right (probe: 404 for both, the invitation stays `open`, the list of the other Lembaga is empty).
   Fix: add the two-Tenant test under the AB1 name.
   Disposition: accepted, fixed in ca33554.
5. **F5, low. T07: the seat limit and the state changes have few parallel calls.**
   `apps/core-api/tests/it/tenant_profile.rs:120` (AB7) runs 4 parallel creates. `tenant_members.rs:669` and `:691` run 2 calls.
   No test runs parallel calls of a promotion to Pemilik against the fourth seat, neither alone nor against an accept or a create.
   T07 asks for at least 10. The guards are the unique key `portal_members_seat_uq`, the lock of the Lembaga, and conditional
   `UPDATE`s (probe: 10 parallel declines give one 204, nine 409, and one audit row).
   Fix: run the seat race with 10 calls across two Lembaga, with a promotion in it.
   Disposition: accepted, fixed in ca33554.
6. **F6, low. `service/members.rs:65` (`change_roles`): a Pemilik gives the role Pemilik without the consent of the member (BR2,
   BR6). A product decision for the owner, not a code fault.**
   Scenario (by code): a person accepts invitations as Pengajar from three Lembaga of one stranger. The stranger makes the person
   Pemilik in each, then leaves each one. The person is now the only Pemilik of three Lembaga: the person cannot leave (BR6), cannot
   create an own Lembaga (BR2), and gets the seats back only 30 days after closing all three. No mail tells about the promotion.
   Fix (changes BR2 or BR5): the new Pemilik confirms the role, or the last other Pemilik cannot leave within some days of the
   promotion, or at least a mail to the new Pemilik.
   Disposition: accepted as a known limit by the owner, 2027-01-01 (README, Known limits).

### Coverage (owasp.md)

- Idempotency: checked. Create, invite, and resend take `IdempotencyKey`; the hash of invite and resend holds the Lembaga, so one
  key in another Lembaga is 422 and replays nothing of the first. A tenant route checks the membership and the key of the caller
  before a replay. Accept, decline, leave, close, and reopen have the S11 exception row in README → SOP decisions. No route moves
  money.
- Race conditions: checked. Every write of a Lembaga locks its row (`FOR NO KEY UPDATE`) and reads the state and the rights again in
  a new statement. Seats and open invitations have unique keys; BR6 has the deferred trigger. Lock order read per write (below).
  Test depth: finding F5.
- N+1: checked. No query in a loop on a request path; lists, detail, and writes have statement-count tests (T09). The daily job runs
  one transaction per Lembaga, by design.
- Checked, not found: A01, A02, A04, A05, A06, A07, A09, API1, API2, API3, API5, API6, API7, API8, API9, API10.
- A03: checked. No dependency changed; `cargo deny check` passes (duplicate and unused-license warnings only).
- A08 / S02: checked. Each change has one audit row with `tenant_id` in the same transaction. Content of the reason: finding F2.
- A10: finding F1.
- API4: checked. Body 8 KiB, bounded strings, page 1 to 100, own lists 100, invitations 20 a day per Lembaga, mail requests limited
  per address. One note, no finding: `PUT /portal/me/active-tenant` writes an audit row on each call, also without a change, and has
  no limit. The same holds for other signed-in writes of this API.

### ✅ Checked, no issue

- **Tenant isolation.** Each query on a Tenant table filters by `tenant_id`, or by the own account or email. Read without its filter,
  the policies still hide other rows (`tenant_schema.rs`: both own-row policies and the Tenant policy). The own-row policies are
  `SELECT` only; a write needs `begin_tenant`. No route takes a Lembaga from the request except switch and reopen, and both find the
  own membership first. `X-Expected-Tenant` only refuses; no route has it as its only guard.
- **`begin_account` for another member** (`service/members.rs:124`): the account and email come from a member row of the own
  Lembaga; the transaction reads seat numbers only. An Admin Lembaga who asks for the role Pemilik gets 403 before any seat answer.
- **Deferred trigger under row level security:** it runs with `app.tenant_id` of the writing transaction. With another or no
  Tenant it would see no Pemilik and fail closed. It passes the deletion job, because the `tenants` row is gone.
- **Errors:** the seat key becomes `owner_limit` and names no Lembaga. No error answer and no log line of the diff holds an email or
  a database message.
- **Rights (BR5).** Role change, removal, invite, resend, and withdraw ask `members:write`, then `members:admin` for a high role held
  or given, under the lock. An own promotion is refused. A removal of the own membership is refused. A right lost while the request
  waited gives 403 or 404.
- **Lock order, sign-in included.** Sign-in: account `FOR UPDATE`, new session (key lock on the last Lembaga), older sessions.
  Create and accept: Lembaga, invitation, member (key lock on the account), account, session. Removal and leave: Lembaga, member,
  invitations, account, sessions. Close: Lembaga, invitations, accounts, sessions. Switch: account, session. Deletion: Lembaga,
  sends, invitations, members, Lembaga row. No write that holds a session row then asks for an account row. The lock of a Lembaga is
  `FOR NO KEY UPDATE`, so the key lock of a sign-in never waits for it. A seat wait across two Lembaga has no cycle: each transaction
  takes one seat. The relay and the mail jobs take no lock of this order. Probe: 12 rounds of promotion, sign-in, accept, close,
  switch, and invite in parallel gave no 5xx.
- **Personal data elsewhere:** outbox payloads and Redis jobs, dead ones included, hold ids only (probe: no `@` in `outbox_jobs` or
  `audit_logs` after an invite). `mail_deliveries` holds ids. `portal_mail_requests` holds a hash of the email and is purged after
  1 day. Both mails are neutral. The close deletes nothing early; the deletion job removes members, invitations, and sends.
- **S15:** invite and resend count per client address; BR8 holds under the lock of the Lembaga; one address gets at most 3 mails an
  hour, and the answer does not change (AB13). No answer tells whether an email has an account.
- **SQL:** `query!` and `QueryBuilder` with `push_bind`; sort columns come from enums.
- **Grants (S17):** the app role gets the verbs and columns that the code writes; no `TRUNCATE`.

### Abuse-case walk

Columns 5 to 7 are n/a for every route: no amount, no posted record, no file.

| Endpoint | 1 tamper | 2 repeat | 3 low-priv | 4 other Tenant |
|---|---|---|---|---|
| POST /portal/tenants | ok (server sets id, owner, seat) | ok (key; seat key) | any account | n/a (new) |
| PUT /portal/me/active-tenant | ok (membership read) | ok (same pointer) | member only | ok (404) |
| PATCH /portal/tenant | ok | ok (`version`) | ok (`tenants:write`) | ok (session) |
| POST /portal/tenant/close | ok | ok (409 or 404, AB17) | ok (`tenants:close`) | ok (session) |
| POST /portal/me/tenants/{id}/reopen | ok | ok (`invalid_state`) | ok (Pemilik only) | ok (404) |
| PUT /portal/tenant/members/{id}/roles | ok | ok (`version`; F5) | ok (BR5) | ok (404, tested) |
| POST /portal/tenant/members/{id}/remove | ok | ok (404) | ok (BR5) | ok (404, tested) |
| POST /portal/tenant/leave | ok | ok (404) | own membership | ok (session) |
| POST /portal/tenant/invitations | ok (status, inviter, end from server) | ok (key; unique open email) | ok (BR5) | ok (session) |
| POST /portal/tenant/invitations/{id}/resend | ok | ok (key) | ok (BR5) | ok (404, probe; F4) |
| POST /portal/tenant/invitations/{id}/withdraw | ok | ok (409) | ok (BR5) | ok (404, probe; F4) |
| POST /portal/me/invitations/{id}/accept | ok (roles from the row) | ok (10 calls, AB6) | invited email only | ok (404) |
| POST /portal/me/invitations/{id}/decline | ok | ok (10 calls, probe) | invited email only | ok (404) |

### Method and limits

Probes ran as temporary tests in `apps/core-api/tests/it/tenant_invitations.rs`; the file was restored from a copy and none is
committed. The full test suite, clippy, and the `.sqlx` check did not run in this review. Not audited: whether each BR1 to BR25 has
its own test. The frontend (`packages`, the Portal app) is outside this review; the range has no change in `packages`.
