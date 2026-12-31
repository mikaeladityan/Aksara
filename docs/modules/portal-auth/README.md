# Portal auth

Status: implemented
Owner modules: backend module `portal/auth` of core-api (ADR 0006), frontend `apps/portal-web/src/lib/features/auth/`
Plans: [2026-12-31-portal-auth](../../plans/2026-12-31-portal-auth.md)

## Purpose

A person creates one Portal account, signs in with a password or with Google, and recovers a forgotten
password without help. Every later Portal module needs this account (`docs/prd/portal.md`, module 1).

## Problem and impact

- **Problem:** nobody outside the Aksara team can sign in. No Lembaga can start its own work.
- **Who:** every future Portal user: Pemilik, Admin Lembaga, Operator, Pengajar, Pengawas, and people who join open events.
- **Outcome:** a person goes from the registration form to a signed-in Portal page alone.
- **Success signal:** the acceptance criteria pass in the UAT, with mail read from a real SMTP inbox (Mailpit).
- **Non-goals:** see "Out of scope".
- **Affected:** `crates/platform` (mail), the worker, new `portal_` tables, and the new app `apps/portal-web`.

## Codebase findings

- **Exists:** Admin sign-in with sessions, lockout, and rate limits (`docs/modules/admin-auth/README.md` BR1–BR33).
- **Reuse:** `crates/platform/src/auth/` (Argon2id, common passwords, `TokenCodec` with an audience),
  `rate_limit.rs`, `client_ip.rs`, `audit.rs`, `outbox.rs`, `retention.rs`, `schedules.rs`;
  `packages/web-core` (`safe-redirect.ts`, `bff.ts`, `api-error.ts`); `packages/ui`.
- **Affected:** `apps/core-api/src/jobs.rs`: `AppDispatch` refuses every queue today. Mail is the first real job.
- **Not found:** a mail sender, an OAuth client, `modules/portal/`, `apps/portal-web`.
- **Limit of reuse:** auth, session, and routes stay in each app (ADR 0005). `/portal/*` accepts only its own audience (S20).
- Practice: the answer of a password reset is the same for a known and an unknown account. Tokens are random, single-use,
  and stored safely. A `GET` never uses up a token. The person signs in again after the reset, and gets a notice by mail.
  OWASP Forgot Password Cheat Sheet, <https://cheatsheetseries.owasp.org/cheatsheets/Forgot_Password_Cheat_Sheet.html>
- Practice: `sub` is the key of a Google identity, never the email. `state` and `nonce` protect the flow.
  Google, OpenID Connect, <https://developers.google.com/identity/openid-connect/openid-connect>
- Practice: Google is authoritative only for `@gmail.com`, or for `email_verified` with `hd`. For another address it recommends a
  password or another challenge. Google, <https://developers.google.com/identity/gsi/web/guides/verify-google-id-token>
- Practice: an unconfirmed email lets an attacker prepare an account for a victim ("pre-hijacking"). Confirm the email
  before any use. MSRC, <https://msrc.microsoft.com/blog/2022/05/pre-hijacking-attacks>
- Practice: PP 17/2025 Pasal 9 and 21 ask for the consent of a parent before a person under 18 has an account.
  Pasal 22 asks for an age check that fits the risk. Read on 2026-12-31 at
  <https://jdih.komdigi.go.id/produk_hukum/unduh/id/965/t/peraturan+pemerintah+nomor+17+tahun+2025>

## Actors and permissions

| Actor | Can | Permission key | References (`rbac` §2) | Scope (S05) | Status |
|---|---|---|---|---|---|
| Visitor | Register, confirm, sign in, ask for a reset | none (public) | – | – | implemented |
| Portal user | Read the own profile; change the own password; list and end own sessions; sign out | none (authenticated) | – | own account | implemented |

## Personal data

| Data | Purpose | Kept | Who receives it |
|---|---|---|---|
| Name and email of a Portal account | sign-in and contact | until the account is deleted | Aksara; the SMTP provider receives the email address, never the name |
| Name and email of an open registration | send the confirmation link | 7 days | the SMTP provider receives the email address, never the name |
| Hash of an email that asked for a mail | limit the mails (BR21, BR27) | 1 day | nobody |
| Google `sub` | recognize the Google identity | until the account is deleted | nobody |

## Scope

In scope:
- Registration with a confirmation link, sign-in, sign-out, and password reset.
- Sign-in and registration with Google, and the link to an existing account.
- Own account page: profile, password change, own sessions.
- Mail through SMTP, sent by the worker.
- The new app `apps/portal-web` with these screens and an empty signed-in home page.

Out of scope:
- An age question and the consent of a parent. The owner decided this on 2026-12-31. **It blocks the public launch.**
- MFA. It comes with the module `lembaga`, before real pupil data enters.
- Lembaga, membership, and roles (module 2).
- Change of the email, deletion of the account, removal of the Google link, and a suspend by the Aksara team.
  The deletion must exist before the public launch (UU 27/2022 Pasal 43).
- Microsoft, Apple, and other providers.

## Business rules

| ID | Rule | Enforced in | Status |
|---|---|---|---|
| BR1 | One email has at most one Portal account. Letter case does not matter. | DB constraint | implemented |
| BR2 | The registration form asks for a name and an email, never for a password. | form, service | implemented |
| BR3 | A registration sends a confirmation link that lives 24 hours. The page of the link asks for the new password. The account exists only after that step. | service | implemented |
| BR4 | A new registration of the same email makes the older confirmation link invalid. | service | implemented |
| BR5 | The registration of an email that has an account shows the same answer. The mail then says that the account exists and links to the sign-in and the reset. | service | implemented |
| BR6 | A password follows the rules of admin-auth BR1, BR2, and BR32. | `ValidatedJson`, service | implemented |
| BR7 | An unknown email, a wrong password, a locked account, and an account without a password give the same 401 with the same Argon2id cost. | service | implemented |
| BR8 | 5 wrong passwords in a row lock the password sign-in of an account for 15 minutes. | service | implemented |
| BR9 | A session ends after 12 hours without activity, and at the latest after 7 days. | session lookup | implemented |
| BR10 | An account has at most 10 active sessions. A new sign-in ends the oldest. | service | implemented |
| BR11 | "Lupa password" always shows the same answer. Only an existing account gets a mail. | service | implemented |
| BR12 | A reset link lives 30 minutes. A new reset request makes the older link invalid. | service | implemented |
| BR13 | A link works once. Opening its page does not use it; saving the password does. | service | implemented |
| BR14 | A finished reset ends every session, removes the lock, and sends a notice by mail. The person signs in again. | service | implemented |
| BR15 | An account that came from Google can get its first password through the reset. | service | implemented |
| BR16 | A Google identity is recognized by its `sub`. A changed Google email changes nothing in Aksara. | DB constraint, service | implemented |
| BR17 | Google with a new email creates a confirmed account at once, when Google owns the address: `@gmail.com`, or a verified email with the `hd` claim (Google Workspace). An open registration of that email is deleted. | service | implemented |
| BR28 | Google with a new email that it does not own creates nothing. The person goes to the registration by mail link, and can link Google later (BR19). | service, BFF | implemented |
| BR18 | Aksara refuses a Google identity whose email is not verified by Google. | service | implemented |
| BR19 | When the Google email already has an account with a password, the person enters that password once. Then the link stays. This step ends after 10 minutes, and wrong passwords count for BR8. | service | implemented |
| BR20 | The refusal of BR25 points to the sign-in with a password and to "Lupa password". An account without a password always has a Google identity, so BR25 covers it. | service | implemented |
| BR21 | One email gets at most 3 mails per kind and hour. A request above the limit shows the normal answer and sends nothing. | service | implemented |
| BR22 | One client address may make 100 sign-in attempts per 15 minutes and 60 mail requests per hour. The limit is higher than in Admin, because a school shares one address. | Redis counter | implemented |
| BR23 | A password change needs the current password and ends every other session. A wrong one counts for BR8. | service | implemented |
| BR24 | An open registration is deleted 7 days after its last request. | schedule | implemented |
| BR25 | An account has at most one Google identity. Another one with the same email is refused. | DB constraint, service | implemented |
| BR27 | A second request of the same kind for the same email within 60 seconds sends no second mail. The answer stays the same. | service, DB row | implemented |
| BR26 | A mail to an unconfirmed address holds no text that the visitor typed. The person can correct the name on the confirmation page. | mail text | implemented |

## Acceptance criteria

`e2e` means the case with the same `ACn` tag in `apps/portal-web/e2e/`.

| ID | Given / when / then | Screen | Covered by |
|---|---|---|---|
| AC1 | Given a new email, when Budi registers and saves a password from the link, then he can sign in and sees the home page (BR2, BR3, BR6) | `/register` | `a_registration_becomes_an_account_when_the_password_is_saved`, e2e |
| AC2 | Given a link of 25 hours ago, when it is opened, then the page says that it ended and offers a new registration (BR3) | `/register/confirm` | `an_ended_or_forged_link_is_refused`, e2e |
| AC3 | Given two registrations of one email, when the first link is used, then it is refused, and the second one works (BR4) | `/register/confirm` | `a_new_registration_kills_the_older_link`, e2e |
| AC4 | Given `budi@example.test` has an account, when `BUDI@example.test` registers, then the screen shows the normal answer, no second account exists, and the mail says that the account exists (BR1, BR5) | `/register` | `a_known_email_gets_the_normal_answer_and_the_account_exists_mail`, e2e |
| AC5 | Given 5 wrong passwords, when the right one comes 14 minutes later, then the answer is still the general error; after 15 minutes it works (BR7, BR8) | `/login` | `five_wrong_passwords_lock_the_account_for_fifteen_minutes` |
| AC6 | Given a session without activity for 12 hours, when a page opens, then the sign-in shows "Sesi Anda berakhir" (BR9) | `/login` | `a_session_ends_after_twelve_hours_without_activity`, e2e |
| AC7 | Given an active session of 7 days, when the next page opens, then the sign-in opens (BR9) | `/login` | `a_new_session_ends_after_seven_days` |
| AC8 | Given 10 active sessions, when an eleventh starts, then the oldest one ends (BR10) | – | `the_eleventh_session_ends_the_oldest` |
| AC9 | Given a known and an unknown email, when both ask for a reset, then both see the same text, and only the known one gets a mail (BR11) | `/forgot-password` | `a_reset_answers_the_same_for_a_known_and_an_unknown_email`, e2e |
| AC10 | Given two reset requests, when the first link is used, then it is refused; the second one works for 30 minutes (BR12) | `/reset-password` | `only_the_newest_reset_link_works`, e2e |
| AC11 | Given a mail scanner opened the link, when the person saves a password, then it works; a second save is refused (BR13) | `/reset-password` | `opening_a_link_does_not_use_it_and_saving_does`, e2e |
| AC12 | Given two open sessions, when a reset finishes, then both end, a notice arrives, and the sign-in page opens (BR14) | `/reset-password` | `a_finished_reset_ends_every_session_removes_the_lock_and_sends_a_notice`, e2e |
| AC13 | Given an account from Google, when its person finishes "Lupa password", then both ways of sign-in work (BR15) | `/reset-password` | `an_account_from_google_gets_its_first_password_by_reset`, e2e |
| AC14 | Given a new email, when a person continues with Google, then the home page opens without a confirmation mail (BR17) | `/login` | `a_new_email_gets_an_account_and_a_session_without_a_mail`, e2e |
| AC15 | Given a linked Google identity that changed its email, when it signs in, then the same Aksara account opens with its old email (BR16) | `/login` | `a_known_sub_opens_its_account_whatever_email_google_names`, e2e |
| AC16 | Given Google says `email_verified: false`, when the person returns, then no account and no session exist (BR18) | `/login` | `an_email_that_google_did_not_verify_is_refused`, e2e |
| AC17 | Given an account with a password, when Google returns with its email, then the password page opens; after the right password, the next Google sign-in asks nothing (BR19) | `/login/link` | `an_account_with_a_password_is_linked_only_after_that_password`, e2e |
| AC18 | Given an account from Google without a password, when another Google identity returns with its email, then the link is refused (BR20) | `/login` | `another_google_identity_of_the_same_email_is_refused`, e2e |
| AC19 | Given 3 reset mails in one hour, when a fourth is asked, then the screen shows the normal answer and no mail leaves (BR21) | `/forgot-password` | `one_email_gets_at_most_three_mails_per_hour`, e2e |
| AC20 | Given 100 sign-in attempts of one address in 15 minutes, when the next one comes, then the answer is 429 with a waiting time (BR22) | `/login` | `the_101st_attempt_of_one_address_waits` |
| AC21 | Given two sessions, when the password changes in one, then the other one ends (BR23) | `/account` | `a_password_change_ends_every_other_session`, e2e |
| AC22 | Given an open registration whose last request is 8 days old, when the schedule runs, then the row is gone (BR24) | – | `portal_auth_purge_tick_deletes_only_the_rows_past_their_limit` |
| AC24 | Given an account with a linked Google identity, when another Google identity returns with its email, then the link is refused (BR25) | `/login` | `another_google_identity_of_the_same_email_is_refused`, e2e |
| AC27 | Given a new email that is neither Gmail nor Workspace, when the person returns from Google, then no account exists and `/register` explains the mail step; after the registration, Google links with the password (BR28, BR19) | `/register` | `a_new_address_that_google_does_not_own_creates_nothing`, e2e |
| AC26 | Given a double click on "Kirim tautan", when both requests arrive, then one mail arrives; a request 61 seconds later sends a new one (BR27) | `/forgot-password` | `a_second_request_within_a_minute_sends_nothing`, e2e |
| AC25 | Given a registration with the name "Menang hadiah", when the mail arrives, then it does not hold that name (BR26) | – | `the_confirmation_mail_links_to_the_configured_portal_with_the_row_id` |
| AC23 | Given the person cancels at Google, when they return, then the sign-in page opens with a short notice | `/login` | e2e |

## Abuse cases

No table here is Tenant-owned, so the cross-Tenant case does not apply.

| ID | Case | Attack | Expected result | Rule | Test | Status |
|---|---|---|---|---|---|---|
| AB1 | Prepared account | Register the email of a victim and wait until the victim confirms | The victim sets the password; the attacker holds nothing | BR2, BR3 | `a_new_registration_kills_the_older_link` | implemented |
| AB2 | Account search | Compare the answers of sign-in, registration, and reset for known and unknown emails | Same status, body, and Argon2id cost | S15 | `every_refused_sign_in_gets_the_same_answer`, `a_registration_answers_the_same_for_a_known_and_an_unknown_email`, `registration_and_reset_answer_after_the_same_minimum_time` | implemented |
| AB3 | Mail flood | Ask for 100 resets of one email | At most 3 mails per hour | S15, BR21 | `one_email_gets_at_most_three_mails_per_hour` | implemented |
| AB4 | Link race | Send one reset token in two parallel requests | One success | D12, BR13 | `one_registration_link_makes_one_account`, `a_replayed_reset_save_changes_the_password_once` | implemented |
| AB5 | Forged Google return | Wrong or repeated `state`, wrong `nonce`, or a code of another browser | No session, no account | S20 | `a_forged_return_opens_nothing`, `claims_that_do_not_fit_are_refused` | implemented |
| AB6 | Takeover by Google email | A Google identity with the email of an existing account | No session before the password of that account | BR19 | `an_account_with_a_password_is_linked_only_after_that_password` | implemented |
| AB7 | Wrong audience | An Admin token on `/portal/*`, or a Portal token on `/admin/*` | 401 | S20 | `a_token_of_the_other_identity_is_refused` | implemented |
| AB8 | Parallel Google sign-ups | Two first sign-ins of one `sub` at the same time | One account | D12, D13 | `parallel_first_sign_ins_of_one_sub_give_one_account` | implemented |
| AB9 | Secret in a log | Read logs, audit, outbox, and `Debug` after each flow | No password, token, link, email, or Google code | S03, J04 | `no_log_line_audit_row_or_outbox_row_holds_a_secret_or_personal_data`, `no_log_and_no_job_error_holds_an_address_a_name_or_a_link` | implemented |
| AB10 | Poisoned link | Send a wrong `Host` header with a reset request | The link uses the configured address | S15 | `the_confirmation_mail_links_to_the_configured_portal_with_the_row_id` | implemented |
| AB12 | Advertisement by mail | Register foreign emails with a web address as the name | The mail holds no typed text | BR26 | `the_confirmation_mail_links_to_the_configured_portal_with_the_row_id` | implemented |
| AB14 | Replayed registration | Send `POST /portal/auth/registrations` twice in a row, then 10 times in parallel, for a new and for a known email | One mail each; the first link still works | S11, T08, BR27 | `a_replayed_registration_sends_one_mail` | implemented |
| AB15 | Replayed reset request | The same for `POST /portal/auth/password-resets` | One mail; the first link still works | S11, T08, BR27 | `a_replayed_reset_request_sends_one_mail` | implemented |
| AB16 | Replayed reset save | Send `POST /portal/auth/password-resets/confirm` twice, then 10 times in parallel | One change and one notice; the others get 404 `link_invalid` | S11, T08, BR13 | `a_replayed_reset_save_changes_the_password_once` | implemented |
| AB17 | Repeated mail job | Run one mail job twice, 10 times in parallel, and after a crash behind the SMTP answer | One mail; after a clear refusal the retry sends one | J03, S11, T08 | `a_repeated_job_sends_one_mail`, `ten_parallel_first_runs_send_one_mail`, `after_a_clear_refusal_the_retry_sends_one_mail` | implemented |
| AB18 | Old owner of an address | A person who lost a company address signs up through an old Google identity of it | No account and no session | S23, BR28 | `an_old_google_identity_of_a_lost_company_address_opens_nothing` | implemented |
| AB13 | Foreign session | End or read a session of another account | 404; not in the list | S05 | `a_person_sees_and_ends_only_the_own_sessions` | implemented |
| AB11 | Open redirect | A foreign address in `redirect`, also through the Google flow | The home page opens | FS04 | `(AB11)` cases of `login.test.ts`, `google.test.ts`, `link.test.ts` | implemented |

## SOP decisions

| Rule | Decision | Reason |
|---|---|---|
| S01 | Public and "authenticated-only" handlers, no permission key | They touch only the caller's own account |
| S02 | Audit: account created, sign-in, failed sign-in of a known account, lock, sign-out, session end, password change, reset asked and finished, Google linked. No email or name in the row | Each changes auth state (S28 in spirit) |
| S11 | Exception, guard "server-side dedupe row": `POST /portal/auth/registrations` and `POST /portal/auth/password-resets`. The row is in `portal_mail_requests` (BR27). Tests: AB14, AB15. Approved: 2026-12-31, user | A public caller has no actor for the key scope |
| S11 | Exception, guard "state guard": `POST /portal/auth/password-resets/confirm`. The used link is gone (BR13). Test: AB16. Approved: 2026-12-31, user | The state change cannot repeat |
| S05 | Own account only: every `/portal/me*` read and write filters by the account of the session; a foreign session id is 404 (AB13) | No permission key fits a self-service route |
| S15 | Lock per account (BR8), mails per email (BR21, BR27) in `portal_mail_requests`, and a Redis counter per address (BR22). The row holds a hash of the email | A school shares one address, so the address limit is high |
| S20 | Audience of its own for the session, both mail links, the Google flow, and the link challenge | A token of one step never opens another |
| S25 | No link token in the database; the row id is sealed (ADR 0021) | A stolen database opens no account |
| J03, S11 | Each mail leaves at most once. The worker inserts the mail id into `mail_deliveries` before it talks to SMTP. An existing row stops the job. A clear refusal of the server deletes the row, so the retry sends. A crash or an unclear answer keeps it. Tests: AB17 | SMTP has no idempotency key, and the provider is still open. A lost mail costs one more click after 60 seconds, and the notice of a reset can be lost in a crash |
| J05 | Exception for a mail that the server clearly refused: the job writes itself back to the outbox with a growing `run_after` and ends. Every other error keeps the retry of apalis-redis. One layer retries each case, never both | The queue gives up after 4 sends in 8 seconds (measured). A mail server can be away for longer, and nobody can ask again for the notice of a reset (BR14) |
| D11 | See `data.md` | – |
| H06 | Additive contract | New route group |

## Coverage

| # | Category | Status | Source |
|---|---|---|---|
| C1 | Problem and outcome | Clear | user request; `docs/prd/portal.md` |
| C2 | Actors, permissions, Tenant scope | Clear | ADR 0015; no Tenant data here |
| C3 | Scope and non-goals | Clear | user, 2026-12-31 |
| C4 | Rules and examples | Clear | BR1–BR28, AC1–AC27 |
| C5 | Data, lifecycle, delete strategy | Clear | Personal data; BR24 |
| C6 | States and transitions | Clear | BR3, BR8, BR12, BR13 |
| C7 | UX flow and list mode | Clear | the only list is own sessions, at most 10 (BR10) |
| C8 | Edge, failure, and abuse cases | Clear | AB1–AB18 |
| C9 | Integrations and background work | Partial | the SMTP provider of production is an ASSUMPTION |
| C10 | Non-functional, privacy, compliance | Partial | the consent of a parent is an ASSUMPTION |
| C11 | Impact on modules and the contract | Clear | additive `/portal/*`; Codebase findings |
| C12 | Terminology | Clear | "Pengguna Portal" in `docs/product-context.md` |
| C13 | Completion signal | Clear | AC1–AC27 |

## Clarifications

### Session 2026-12-31

- Q: Who may create an account? → A: everybody for now, no age limit (user)
- Q: Which OAuth provider? → A: Google only (user)
- Q: Google returns with the email of an existing account? → A: ask for the password once (user)
- Q: MFA for Portal accounts? → A: later, in the module `lembaga` (user)
- Q: Confirmation and reset? → A: a link in a mail; 24 hours and 30 minutes (user)
- Q: Session time? → A: 12 hours idle, 7 days at most (user)
- Q: Local mail? → A: Mailpit, installed with Homebrew (user)
- Design, 2026-12-31: BR25, BR26, and BR27 joined after Ready, and BR20 got a clearer text. They close gaps that the design and its review found; the start bundle shows them.
- Q: Google returns with a new email that it does not own (security finding F1)? → A: the person confirms the email by mail link first (user)
- ASSUMPTION: The password is set after the confirmation, not in the registration form → BR2, BR3.
- ASSUMPTION: The consent of a parent is not built → a lawyer and the owner close it before the public launch.
- ASSUMPTION: The SMTP provider of production is open → the code uses plain SMTP settings; the owner picks before the launch.
- ASSUMPTION: The limits of BR21, BR22, and the 7 days of BR24 have no source → configuration-free constants, checked again after real use.

## Known limits

- Anyone who knows an email can lock its password sign-in (BR8) or replace an open registration link, at most 3 times an hour.
  Google sign-in and the reset still work during a lock.
- An own account cannot be deleted, and its email cannot be changed (Out of scope).
- A session that ends in one tab clears another open tab on its next call or reload. A sign-out reaches every tab at once.
- After the end of a session in the table, the keyboard focus returns to the start of the page. The page `/forgot-password` leads to the sign-in,
  also for a person who is signed in. Both came up in the exploratory run and wait for a follow-up.
- The Admin app and API share three older weak points that this work found and did not touch: the revoke statements stamp `now()` (L008),
  `leave.ts` drops a draft on Back to `/login`, and `/bff/preferences` checks no `Origin`.
- The minimum answer time hides small differences, not a slow database.

## Ready

Ready: 2026-12-31, user — the Definition of Ready holds. The user accepted the four ASSUMPTION rows.
