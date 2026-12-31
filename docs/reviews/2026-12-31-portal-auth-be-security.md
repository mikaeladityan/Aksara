## Security Review — portal-auth, backend track

Target: `e9c38ca..8754e67` (T1 to T8). Reviewer: the building session (`backend-security-review`).
Every finding was accepted on 2026-12-31. The disposition stands under each one.

Routes reviewed: 15, all under `/portal`: registrations (+ `open`, `confirm`), login, logout,
password-resets (+ `open`, `confirm`), google (`start`, `finish`, `link`), me, me/password,
me/sessions, me/sessions/{id}. Also reviewed: four mail jobs, the daily purge, and `uat_google`.

### 🔴 Must fix

None found.

### 🟡 Should fix

1. **F1, medium. `apps/core-api/src/modules/portal/auth/service/google.rs` (`sign_in_identity`, new
   account) and `google.rs` (`identity`): a verified email that Google does not own creates an account
   (S23, BR17).**
   Google is authoritative only for `@gmail.com`, or for `email_verified` with the `hd` claim. For another
   address the verification can be old, and the mailbox can have a new owner
   (<https://developers.google.com/identity/gsi/web/guides/verify-google-id-token>).
   Risk: a former owner of `name@company.example` creates the account first. The new owner later uses
   "Lupa password". The reset keeps the Google identity, so the former owner still signs in.
   Fix (the owner decides, it changes BR17): read `hd`. When Google is not authoritative, do not create the
   account from Google; send the person to the registration by mail link. Smaller option: a finished reset
   of an account without a password also deletes its Google identity.
   **Disposition: accepted.** Fixed in `58236b7` by rule BR28, decided by the owner on 2026-12-31: a new account needs a `@gmail.com`
   address, or `email_verified` with `hd`; else 409 `google_confirm_email` and nothing is written. A known `sub` still
   signs in, and an email with an account still gets the link challenge. Tests: AC27, AB18, Gmail and Workspace.
2. **F2, low. `portal/auth/jobs.rs` (`classify`): a short mail outage loses mails (J05).**
   A refused mail retries at most 5 times with the short delay of apalis-redis, then goes to the dead set.
   The delay was not measured. Risk: the notice after a password reset (BR14) never arrives, so the owner of
   the account is not warned. A person can ask for a link again; nobody can ask for the notice again.
   Fix: measure the delay. Then give the mail queues a backoff that covers about one hour, or re-enqueue a
   refused mail through the outbox with `run_after`.
   **Disposition: accepted.** Fixed in `005f938`. Measured before the fix, with the worker against a closed SMTP port:
   4 sends in 8 seconds (pauses 2 s, 2 s, 4 s), then the dead set. Now a refused mail goes back to the outbox with
   `run_after`: pauses 30 s, 1, 2, 4, 8, 16, and 30 minutes (8 sends in about 61 minutes), then the dead set. Seen with
   the real worker: 30 s, 60 s, 120 s. The claim rule of J03 is unchanged. A link mail stops when its link ends.
   A database error keeps the retry of the queue.
3. **F3, low. `portal/auth/handlers*.rs` (`ClientIp`): the BFF routes do not require the BFF secret
   (S15, S24).** `docs/modules/portal-auth/api.md` says that a BFF route needs `x-bff-secret`. The code only
   ignores `x-client-ip` without it, as the Admin sign-in does. Risk: a direct caller of a public API can
   use the routes, limited by the socket address. Fix: either require the secret on the public `/portal/*`
   routes, or correct the sentence in `api.md`. The first one changes the contract.
   **Disposition: accepted.** No code. The orchestrator corrected `api.md`: the routes ignore `x-client-ip` without the secret.
4. **F4, low. Abuse case AB9 is only partly proven (T11, S03).** Tests cover the logs of the mail jobs and
   the `Debug` of a new session. No test reads `audit_logs` and `outbox_jobs` after the HTTP flows for an
   email, a token, or a Google code. The code review of the payloads found ids and counts only.
   Fix: one HTTP test that runs each flow and searches both tables for the email, the tokens, and the code.
   **Disposition: accepted.** Fixed in `0f7a4f7`: `tests/it/portal_secrets.rs` runs each flow and searches `audit_logs` and
   `outbox_jobs` for the emails, names, passwords, tokens, and Google codes. A planted leak made it fail.
5. **F5, low. `portal/auth/tests.rs` (`one_of_two_parallel_password_changes_wins`): T07 asks for at least
   10 parallel calls.** The guard is the row lock with the password revision. Fix: run the test with 10 calls.
   **Disposition: accepted.** Fixed in `06ac592`: 10 parallel calls, one success, one audit row. Without the revision check the test
   fails with 10 successes.
6. **F6, low. `portal/auth/google.rs` (`identity`): the email of Google is checked only for its length and an
   `@` (S23).** It is stored and later used as a mail recipient. Risk: low, the token comes from Google over
   TLS. Fix: validate it with the same email check as the request DTOs, and answer `google_flow_invalid`.

   **Disposition: accepted.** Fixed in `58236b7`: the Google email passes `validate_email`, the check of the request DTOs, else
   `google_flow_invalid`.

### Coverage (owasp.md)

- Idempotency: checked. The three S11 exception routes have their approved rows and replay and parallel
  tests (AB14, AB15, AB16). Each mail job claims its id first (AB17). No route moves money or quota.
- Race conditions: checked. Link use is one conditional `DELETE`, the mail slot one conditional upsert,
  accounts and identities have unique keys, and sign-in, reset, and link re-check under the account lock.
  Test depth gap: finding F5.
- N+1: checked. No query per row; session check and list have the statement-count test (T09). The purge is
  five set statements.
- Checked, not found: A01, A02, A04, A05, A06, A08, A09, A10, API1, API2, API3, API5, API7, API8, API9.
  (A01/API1: own sessions filter by account, AB13. A04: Argon2id in `spawn_blocking`, sealed tokens with one
  audience each, no stored link token, TLS required for SMTP in release. A05: `query!` only; no typed text in
  a mail. A09: audit rows hold no email or name; `lettre` has its log features off. API7: the Google address
  is a setting, fixed to Google in release, and the client follows no redirect.)
- A03: checked. `cargo deny check` passes. One new license exception, `0BSD` for `quoted_printable`.
- A07 / API4 / API6: found F2 (notice can be lost) and F3 (secret not required). Limits per address and per
  email, the lock, body 8 KiB, and timeouts are in place.
- API10: found F1 and F6.

### ✅ Checked, no issue

- A token of another audience is 401 in both directions (AB7). A Google flow is bound to its cookie token by
  `state`, `nonce`, and PKCE (AB5).
- Known and unknown emails get the same status, body, and Argon2id cost; mail requests answer after a minimum
  time (AB2).
- Mail links start with `PORTAL_ORIGIN`, never with a request header (AB10). Mails hold no typed text (AB12).
- Release build: HTTPS origin, encrypted SMTP, real Google issuer. `.env.example` and the CI env hold no
  real secret.
- `uat_google` needs `UAT=1`, listens on 127.0.0.1, redirects only to a loopback address, and is not in the
  release build script. It is no route of the API (S24).

### Abuse-case walk

Columns 4 to 7 are n/a for every route: no Tenant data, no amount, no posted record, no file.

| Endpoint | 1 tamper | 2 repeat | 3 low-priv |
|---|---|---|---|
| POST /portal/auth/registrations | ok (no server field accepted) | ok (mail slot, AB14) | public |
| POST /portal/auth/registrations/confirm | ok (email comes from the row) | ok (one `DELETE`) | token holder |
| POST /portal/auth/login | ok | ok (lock and limit; at most 10 sessions) | public |
| POST /portal/auth/logout | ok | ok (one audit row) | own session |
| POST /portal/auth/password-resets | ok | ok (mail slot, AB15) | public |
| POST /portal/auth/password-resets/confirm | ok | ok (AB16) | token holder |
| POST /portal/auth/google/start | ok | ok (writes nothing) | public |
| POST /portal/auth/google/finish | ok (claims checked) | ok (AB8; Google uses a code once) | public |
| POST /portal/auth/google/link | ok (account from the sealed challenge) | ok (one identity) | password holder |
| POST /portal/me/password | ok | ok (F5: test depth) | own account |
| DELETE /portal/me/sessions/{id} | ok (scoped by account) | ok (404) | own account |

The `open` routes and the `GET` routes change nothing. The one exception is the throttled `last_seen_at`.

### Outside this target

The T4 notes say that Admin revoke statements can still stamp `now()`, the race that `15e2803` fixed in the
Portal. This review did not check it. Admin code is not part of this diff.
