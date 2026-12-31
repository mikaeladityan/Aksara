# Admin auth

Status: implemented (API, CLI, UAT seed, and the screens of [ui.md](ui.md)).
Owner modules: `apps/core-api/src/modules/admin/auth/`; `apps/admin-web/src/lib/features/auth/`
and the auth routes of `apps/admin-web` (ADR 0006, ADR 0007).

## Purpose

An Internal Admin signs in to Aksara Admin with an email, a password, and a TOTP code. The API
issues a revocable session. Permissions come from the `Role` of the `Account`. A `Role`
belongs to one `Division`. There is no registration and no OAuth: an operator or another admin
creates each `Account`. This module covers identity only. Account management:
[admin-accounts](../admin-accounts/README.md).

## Actors and permissions

| Actor | Can | Permission key | Scope (S05) | Status |
|---|---|---|---|---|
| Internal Admin | Sign in, sign out | none (public sign-in; sign-out needs a session) | own session | implemented |
| Internal Admin | Read own name, email, and permissions | none (authenticated) | own `Account` | implemented |
| Internal Admin | Change own password, list and revoke own sessions | none (authenticated) | own `Account` | implemented |
| Internal Admin | Enroll MFA, renew recovery codes | none (authenticated) | own `Account` | implemented |
| Operator (CLI) | Create the first `Account` | none (runs as `Actor::system()`) | host access | implemented |
| UAT agent (seed CLI) | Create the one UAT Internal Admin | none (runs as `Actor::system()`) | local `_uat_` database only (BR18) | implemented |

## Scope

In scope: sign-in, sign-out, own profile, own password, own sessions, MFA,
the create-admin CLI, the UAT seed, the sign-in limits, and the screens for them.

Out of scope: registration, password reset by email (another admin helps, ADR 0014), act-as (it comes
with the Portal), SSO, passkeys, and a remembered device.

## Business rules

| ID | Rule | Enforced in | Status |
|---|---|---|---|
| BR1 | A password has 12 to 128 characters. No composition rule. | `ValidatedJson` | implemented |
| BR2 | The password hash is Argon2id (19 MiB, 2 iterations, 1 lane), run in `spawn_blocking`. After a successful login, a hash made with weaker parameters than the current ones is replaced in the same transaction. | service | implemented |
| BR3 | Unknown email, wrong password, suspended account, and locked account give the same 401 `invalid_credentials`. Every failure path runs exactly one Argon2id verify: the real hash for a known active `Account`, a dummy hash for an unknown, locked, or suspended one. The result of a dummy verify is ignored. | service | implemented |
| BR4 | 5 consecutive failures lock the `Account` for 15 minutes. A success resets the counter. | service, `admin_accounts` | implemented |
| BR5 | One client IP may make 20 login attempts per 15 minutes (IPv6 counted by /64). Over the limit gives 429 with `Retry-After`. The per-account limit is BR4. The three routes that take an MFA code share a second counter with the same limit. | Redis counter | implemented |
| BR6 | A session has an idle timeout of 30 minutes and an absolute limit of 8 hours. | session lookup | implemented |
| BR7 | One `Account` has at most 10 active sessions. A new login revokes the oldest. The trim stamps and compares with `clock_timestamp()`, not the transaction start (ADR 0010; `the_session_trim_stamps_the_time_it_runs`). | service | implemented |
| BR8 | A password change needs the current password and a new one that differs from it. It revokes every other session of the `Account`, in one transaction. | service | implemented |
| BR9 | Logout revokes the current session. A revoked, expired, or idle session gives 401. | session lookup | implemented |
| BR10 | A suspended `Account` fails every request with 401, also with a valid token. | session lookup | implemented |
| BR11 | The permission set loads from the database on every request. A system Role gets `Permission::ALL`. `is_system` is never `true` for an `Account` (`product-context.md`). | `authenticate_admin` | implemented |
| BR12 | The encrypted payload holds `sid`, `iat`, and `exp`, nothing else. The audience `admin` is the PASETO implicit assertion: it is authenticated but not sent. A token made for another audience fails to decrypt, so it is 401. `exp` equals the absolute session limit. | `TokenCodec` | implemented |
| BR13 | The API trusts `X-Client-IP` only when the request also carries the BFF service secret (`ADMIN_BFF_SECRET`, constant-time compare). Without a valid secret, the API uses the socket address. The BFF never copies a client header: it takes the address of `event.getClientAddress()`. Behind a proxy, the server settings `ADDRESS_HEADER` and `XFF_DEPTH` select the entry (`docs/conventions/operations.md`). | `ClientIp` extractor (login and password-change handlers), BFF `readBffContext` | implemented |
| BR14 | A login, code, or password-change request body is at most 8 KiB (413 above). Lockout, session trim, and the 10-session cap run in one transaction that locks the `Account` row, so parallel logins keep at most 10 active sessions. | route body limit, service | implemented |
| BR15 | A wrong current password on `/admin/me/password` adds to the same failure counter as login (BR4). At the lock, the answer is 429 with `Retry-After` (the caller is authenticated, so no enumeration risk), and login is locked too. The per-IP bucket of BR5 also counts these attempts. | service, Redis counter | implemented |
| BR17 | Only the create-admin CLI and the UAT seed on a local `_uat_` database (BR18) make a system Role. Every other change of a grant goes through the admin-accounts module (its BR8). | CLI, seed binary, admin-accounts | implemented |
| BR18 | The UAT seed command runs only when `DATABASE_URL` itself names a database containing `_uat_` and a host of `localhost`, `127.0.0.1`, or `::1`. The check reads the parsed options, after every query parameter. A socket path, a `hostaddr` parameter, or a part taken from `PGHOST` or `PGDATABASE`, fails it. A failure exits non-zero before any connection. | seed binary | implemented |
| BR19 | The seed makes the `Account` `uat-admin@example.test` (name `UAT Admin`) on the system Role "System · Super Admin" through `create_admin()`. Its password is 32 random bytes in base64url (43 characters, BR1). Its MFA is on, with a random secret. | seed binary | implemented |
| BR20 | The seed writes the email, the password, and the TOTP secret to `.uat/<UAT_TOPIC>/admin.env` as a new file with mode `0600`. `.uat/` and `.uat/<UAT_TOPIC>/` are real directories, not symlinks; the seed creates a missing one with mode `0700`. It never prints or logs the password, the TOTP secret, or the raw `DATABASE_URL`. `UAT_TOPIC` is kebab-case. | seed binary | implemented |
| BR21 | A second run fails and changes neither the file nor any `Account`. Any entry at the `admin.env` path, a dangling symlink included, stops it before the database. An existing email stops it with "an account with this email exists". A file made by another process after that check stops the write. | seed binary, `create_admin_with_source()` | implemented |
| BR22 | The audit row of a seeded `Account` is `admin_auth.account_create` with `"source": "uat_seed"` in its payload. | `create_admin_with_source()` | implemented |
| BR23 | The admin smoke spec reads the email and the password from `.uat/<UAT_TOPIC>/admin.env` through a helper that checks that `UAT_TOPIC` is kebab-case. It reads no password from the environment. | Playwright helper | implemented |
| BR24 | A BFF call that meets a missing or dead session leads to `/login?reason=ended&redirect=<page>`. `<page>` is the path and query on screen, read through `safeRedirect` (FS04); an unsafe value is dropped. `/login` shows "Sesi Anda berakhir. Silakan masuk lagi." After sign-in it opens `<page>`. | `apps/admin-web` | implemented |
| BR25 | A signed-in admin who opens `/login` goes to the safe `redirect` target, else `/`. The check reads the session on the server, never a client cache. UX only: the API checks each call. | login route | implemented |
| BR26 | MFA is mandatory for every `Account`. Without a confirmed TOTP secret, only `/admin/me`, password change, enrollment, confirm, and logout answer; other routes give 403 `mfa_enrollment_required`. The password change comes first. | `authenticate_admin` | implemented |
| BR27 | With MFA, a right password returns a challenge and no session. The challenge is a PASETO with the audience `admin-mfa`. It lives 5 minutes and dies when the password changes. | service, `TokenCodec` | implemented |
| BR28 | TOTP uses SHA-1, 6 digits, 30 seconds, and one step of tolerance. One code works once: a conditional `UPDATE` moves `last_used_step`. | service | implemented |
| BR29 | A wrong code adds to the counter of BR4. A right password alone does not reset the counter while a code is still due. | service | implemented |
| BR30 | The TOTP secret is encrypted with `MFA_KEY` and bound to the `Account` id. Ten recovery codes of 80 random bits are stored as SHA-256, shown once, and work once. New codes replace all old ones. | service | implemented |
| BR31 | An admin with `admin_accounts:write` resets the MFA of another `Account` with a reason. All its sessions end. Only a Super Admin resets a Super Admin. When no other Super Admin can sign in, the operator makes one with `create-admin`. | admin-accounts | implemented |
| BR32 | A new password is refused when it is a common password, or when it is only the email, the email name, the person's name, or `aksara` with digits and symbols around it. The check ignores letter case. It covers the password change, a new `Account`, a temporary password, and `create-admin`; not a sign-in. The answer is 422 `password_too_common` on the password field. The list is part of the binary: no password or hash leaves the server. | service, `platform` | implemented |
| BR33 | Each stored TOTP secret names the key that encrypted it. The API encrypts with `MFA_KEY` and also reads secrets of the optional `MFA_KEY_PREVIOUS`. The next sign-in with a code moves the secret to the current key. An unknown key id is a 500 that logs the id, never the secret. | service, `SecretSealer` | implemented |

## Acceptance criteria

| ID | Given / when / then | Covered by |
|---|---|---|
| AC1 | Given an active `Account`, when it signs in with the right password, then it gets a token and an expiry | `login_returns_a_token_that_opens_me` |
| AC2 | Given a session, when `GET /admin/me` runs, then the answer lists the permission keys of the Role | `login_returns_a_token_that_opens_me` |
| AC3 | Given a removed Role permission row, when the next request runs, then the permission is gone | `a_removed_permission_row_is_gone_on_the_next_load` |
| AC4 | Given a signed-out token, when it is replayed, then the answer is 401 | `logout_ends_the_session_at_once` |
| AC5 | Given a password change, when it succeeds, then every other session answers 401 and the current one stays valid | `a_password_change_keeps_this_session_and_ends_the_others` |
| AC6 | Given no session, when a protected page opens, then the browser goes to `/login`, with `redirect` when the page is not `/` | `AC6 no session: a protected page leads to the sign-in and back` |
| AC7 | Given the account page, when the session list opens, then it shows at most 10 rows and marks the current one | `AC7 the session list marks the current one and ends another one` |
| AC8 | Given a local database `aksara_uat_x` and `UAT_TOPIC=x`, when the seed runs, then one Super Admin exists, `.uat/x/admin.env` has mode `0600`, and the output names no password | `admin::auth::uat_seed` tests |
| AC9 | Given a database without `_uat_`, when the seed runs, then it exits non-zero with no row and no file | `admin::auth::uat_seed` tests |
| AC10 | Given a seeded UAT stack, when the smoke spec runs with `UAT_TOPIC` only, then it signs in and shows the home page | `AC10 the seeded admin signs in and sees the home page` |
| AC11 | Given a seeded UAT database, when the seed runs again, then it fails and the file and the `Account` stay unchanged | `admin::auth::uat_seed` tests |
| AC12 | Given `/account` and a session that ends, when the page calls the BFF, then the browser shows the notice on `/login` and returns to `/account` after sign-in | `AC12 an ended session shows the notice and returns after the sign-in` |
| AC13 | Given a signed-in admin, when they open `/login?redirect=%2Faccount`, then the browser goes to `/account` | `AC13 a signed-in admin who opens the sign-in goes to a safe target` |
| AC14 | Given a new `Account`, when it signs in first, then it changes the password, enrolls MFA, sees the recovery codes once, and only then opens another page | API: `an_account_without_mfa_opens_only_the_enrollment`, `the_password_change_comes_before_the_enrollment`; browser: `AC14 a new account: password, QR, codes, and only then another page` |
| AC15 | Given a forgotten password, when another admin sets a temporary one, then the owner still needs the MFA code and must change the password | `a_temporary_password_does_not_skip_the_code` |
| AC16 | Given a sheet with a draft on `/account`, when the browser goes back to `/login`, then the page asks "Buang perubahan?" first. A session end and a sign-out ask nothing | `AC16 Back to the sign-in asks before it drops a draft`, `leaveStep` tests |
| AC17 | Given an address without a page, when it opens, then the error page shows Indonesian text only | `AC17 an unknown page shows Indonesian text only` |

## Abuse cases

No table here is Tenant-owned, so the cross-Tenant case of the template does not apply.

| ID | Case | Attack | Expected result | Rule | Test | Status |
|---|---|---|---|---|---|---|
| AB1 | Brute force | 6 wrong passwords for one email | 6th attempt and later: 401, one dummy verify (same cost as a wrong password), locked 15 min | S15 | `five_wrong_passwords_lock_the_account_even_against_the_right_one` | implemented |
| AB2 | Enumeration | Compare unknown email, wrong password, locked, and suspended `Account` | Same status, same body; each path runs one Argon2id verify (the test counts verify calls, not wall time) | S15 | `every_failure_path_is_invalid_credentials_and_costs_one_verify`, `unknown_email_and_wrong_password_get_the_same_401` | implemented |
| AB3 | Wrong audience or forged token | Token of another key, audience, or an edited token | 401 | S20 | `a_token_of_another_audience_key_or_age_is_401` | implemented |
| AB4 | Replay after logout | Reuse a token after `logout` | 401 | S25 | `a_revoked_session_is_401_at_once`, `logout_ends_the_session_at_once` | implemented |
| AB5 | Stale permission | Remove a permission, call with the old session | The permission is gone on the next request | S01 | `a_removed_permission_row_shows_on_the_next_request` | implemented |
| AB6 | IP limit bypass | Send a spoofed `X-Client-IP` without the BFF secret, or with a wrong one | Header ignored; the socket address counts | S15 | `a_client_ip_header_without_the_bff_secret_is_ignored` | implemented |
| AB7 | Password DoS | Send a 1 MiB body, or a 129-character password | 413 for the body; 422 for the length; no hash run | S22, S06, BR1, BR14 | `login_validates_the_body_and_bounds_its_size`, `the_password_route_also_has_the_8_kib_body_limit` | implemented |
| AB8 | Stale sessions after change | Keep a second session after a password change | Second session 401 | S25 | `a_password_change_revokes_every_other_session_and_keeps_the_current_one` | implemented |
| AB9 | Suspended account | Use a valid token after the `Account` is suspended | 401 | S25 | `a_suspended_account_is_401_with_a_valid_token` | implemented |
| AB10 | Idle timeout | Request after 30 minutes without activity | 401 | BR6 | `an_idle_session_expires_and_an_active_one_is_touched` | implemented |
| AB11 | Secrets in logs | Fail a login and read logs and audit | No password, token, or hash appears | S03 | `a_failed_login_writes_no_secret_to_the_log_or_the_audit_payload` | implemented |
| AB11a | Secrets in `Debug` | Print the login, login answer, and password-change DTOs with `{:?}` | `Name { *** }`; no field value (`shared` `redacted_debug!`, ADR 0010) | S03 | `debug_hides_passwords_and_tokens` (admin/auth dto) | implemented |
| AB12 | Parallel logins | 20 parallel logins of one `Account` | At most 10 active sessions; no deadlock | D12–D14 | `twenty_parallel_logins_keep_the_session_cap_and_do_not_deadlock` | implemented |
| AB13 | Parallel failures | 20 parallel wrong passwords | Counter reaches the lock exactly; lock holds | D12 | `parallel_wrong_passwords_lock_once_and_lose_no_count` | implemented |
| AB14 | Current-password guessing | A stolen session guesses the current password 6 times | 429 after the 5th failure; no password change; lock holds 15 min | S15 | `password_change_failures_lock_the_account_with_the_login_counter` | implemented |
| AB15 | Spoofed IP at the BFF | The browser sends its own `X-Client-IP` or `X-Forwarded-For` to `apps/admin-web` | The BFF ignores both beyond the configured trusted hops; the limit uses the real peer | S15 | `the API call carries the headers of this server and not those of the browser` | implemented |
| AB16 | Privilege escalation | Grant a key or a Role that the actor does not hold | Owned by admin-accounts | S14, S01 | admin-accounts AB1, AB2, AB15 | implemented |
| AB17 | Seed on a real database | Run the seed with `DATABASE_URL` of the dev or a production database | Exit non-zero before connect; no `Account`, no file | BR18, S14 | `refuses_a_database_without_uat_in_its_name` | implemented |
| AB18 | Remote `_uat_` name | Run the seed against a `hostaddr` parameter or `db.example.com/aksara_uat_x` | Exit non-zero before connect | BR18 | `refuses_a_remote_host_and_a_socket_path` | implemented |
| AB19 | Path escape | `UAT_TOPIC=../../tmp/x` or an empty topic | Exit non-zero; no file outside `.uat/` | BR20, S06 | `refuses_an_empty_or_unsafe_topic` | implemented |
| AB20 | Secret in output | Run the seed and read its stdout, stderr, and the log | The password appears in no stream; only in the `0600` file | BR20, S03 | `the_password_and_the_totp_secret_reach_only_the_file` | implemented |
| AB21 | Overwrite | A second run while `admin.env` exists, or another process made the file first | No overwrite; exit non-zero | BR21 | `an_existing_file_stops_the_run_before_the_database`, `the_writer_refuses_a_file_made_after_the_check` | implemented |
| AB22 | MFA skip | Use the challenge token as a session, or call a route before enrollment | 401; 403 `mfa_enrollment_required` | S20 | `login_with_mfa_creates_no_session_before_the_code`, `an_account_without_mfa_opens_only_the_enrollment` | implemented |
| AB23 | Code replay | Send one TOTP code in two parallel requests | One session only | D12 | `one_code_works_once_also_in_two_parallel_requests` | implemented |
| AB24 | Code guessing | Repeat password sign-in to reset the counter between wrong codes | The lock still comes at 5 failures | S15 | `wrong_codes_count_toward_the_lock_and_a_new_password_login_does_not_reset_them` | implemented |
| AB25 | Common password | Set `password1234` or `Aksara2026!!` through each of the four paths | 422 `password_too_common`; no hash, no change | BR32 | `a_common_password_is_a_field_error_on_every_route`, `a_common_password_is_refused_and_writes_nothing` | implemented |
| AB26 | Moved secret | Copy an encrypted secret to the row of another `Account` | The value does not open; no session | BR30 | `a_secret_copied_to_another_account_does_not_open` | implemented |
| AB27 | Sign-in during a password change | A sign-in commits a session while the change waits for the `Account` row | 204; only the caller's session stays live | BR8, D07 | `a_password_change_also_ends_a_session_made_while_it_waited` | implemented |
| AB28 | Deadlock with an account action | An `Account` changes a temporary password while an operator creates on the same Role or acts on the `Account` | 204 and the other action commits; the change takes the Super Admin lock before the rows | D14, admin-accounts BR6 | `a_temporary_password_change_survives_a_create_on_the_same_role`, `a_temporary_password_change_survives_an_operator_action_on_the_account` | implemented |

## SOP decisions

| Rule | Decision | Reason |
|---|---|---|
| S01 | Exception "authenticated-only": a self-service handler extracts `Actor`, has no `actor.require`, and reads or writes only rows of `actor.user_id()` (S05). Login is public. Test checklist per endpoint: 401 without a token, own-row scope (404 for another `Account`), no 403 test | They touch only the caller's own `Account`; no permission key fits |
| S02 | Audit: login success, login failure of a known `Account`, lockout, logout, session revoke, password change, MFA enrollment, recovery code use and renewal, wrong code, account create (CLI) | Each changes auth state |
| S15 | Per-account lockout in `admin_accounts` (BR4), per-IP counter in Redis with IPv6 by /64 (BR5), same 401 for every login failure, client IP trusted only with the BFF secret (BR13) | Durable account lock; fast IP limit; no network assumption |
| D12 | Failure counter by one conditional `UPDATE`; session cap under a row lock on the `Account` (BR14) | Parallel logins must not break the cap or the lock |
| S20 | `/admin/*` accepts only a PASETO with audience `admin`. Login lives at `/admin/auth/login` | ADR 0005 |
| S25 | Argon2id; the database stores no token, only the session id; sessions revoke server-side | A stolen database cannot mint tokens |
| Normalization | Every table is in BCNF or 3NF (`data.md`). Permissions are rows, not an array. The only derived value is `expires_at`, by design | One fact in one place; a permission can be queried and counted |
| D07 | UUID v7 ids, `TIMESTAMPTZ`, session time compared with the database clock | Ordered inserts; no clock skew between instances |
| D13 | `CHECK` for email case, lengths, key format, session time order; permission keys are text from the code enum | The database rejects a writer that forgets a rule |
| D11 | `admin_sessions`: hard delete after expiry plus 30 days, by a scheduled purge | Short-lived rows; the audit log keeps history |
| H06 | Additive contract. `Claims` and `TokenCodec` change is internal, not an OpenAPI change | No external consumer yet |
| C01 | Argon2 verify and hash run in `spawn_blocking` | Do not block the async runtime |
| S22 | A process-wide semaphore (8 permits) bounds concurrent Argon2 work, plus the per-IP limit | Many source addresses must not exhaust memory |
| S04 | `Config` refuses equal values among `TOKEN_KEY`, `MFA_KEY`, `MFA_KEY_PREVIOUS`, and `ADMIN_BFF_SECRET` | One leaked value must not open both |
| S14 | The UAT seed is a second path to a system Role (BR17). It is a separate binary, refuses a non-local or non-`_uat_` database before it connects (BR18), and audits with `"source": "uat_seed"` (BR22) | A UAT run needs an Internal Admin without a terminal |
| S03 | The seed password exists in memory as a `SecretString` and in one `0600` file. No argument, environment variable, stdout, or log holds it (BR20) | `ps`, shell history, and agent command text all leak an argument or a variable |
| A01 | `create_admin()` keeps its signature and delegates to `create_admin_with_source(db, input, None)`. The seed calls it with `Some("uat_seed")` | One place for validation, the system Role, and the transaction (BR17). The CLI binary and its audit rows stay unchanged |
| C01 | The seed does its file work with `tokio::fs` or inside `spawn_blocking` | No blocking call on the async runtime |

## Known limits

- Migrations run as the owner role. The runtime role `aksara_app` owns no table (`data.md` →
  Production rules).
- A new `TOKEN_KEY` signs everybody out. Sessions last at most 8 hours, so this is acceptable.
- The common-password list is fixed at build time (29,951 entries). It does not know a password that leaked later.
- Anyone who knows an email can trigger the lock (S15). An admin unlocks with
  `POST /admin/accounts/{id}/unlock`.
- A known `Account` costs one more `UPDATE` and one audit insert than an unknown email. Equal work
  is claimed for Argon2 verify calls, not for time.
- A reset `Account` gets 403 `password_change_required` on every authenticated route except
  `/admin/me`, `/admin/me/password`, and `/admin/auth/logout` (admin-accounts BR2).
- A password change, an MFA confirmation, and a renewal of the recovery codes do not check their own session again under the `Account` lock.
  A request that waits while an operator ends all sessions still finishes. It needs the current password or a TOTP code. This waits for a follow-up.
- A Playwright trace records typed values, so it also holds the seeded password. It stays under
  `.uat/<topic>/` with mode `0700` and is never uploaded (ADR 0009).
