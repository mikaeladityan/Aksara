# Operations

Status: applies from the first server on. No deploy target exists yet (2026-12-30). The deploy plan must
close each row of the two tables before real users sign in. Owner decisions: `docs/plans/2026-12-30-platform-sop.md` Q10 and
`docs/plans/2026-12-30-standards-hardening.md`.

## Alerts

An alert goes to a person, through a channel outside the server that it watches. It says what broke, since when,
and where to look. It holds no name, email, token, or request body (S03).

| Signal | Alert when | Source |
|---|---|---|
| The API or the worker is down | `/health/ready` fails for 2 minutes | a monitor outside the server |
| A burst of errors | 5xx above 2% of the requests for 5 minutes, with at least 20 errors | request log (`request finished`, `status`) |
| A failed job | a job reaches `give_up_after`; one alert per queue and hour | worker log |
| A stuck outbox | the oldest unsent row is older than 10 minutes | PostgreSQL |
| An attack on the sign-in | locked accounts or 429 answers far above the normal day | request log, audit |
| Space and connections | disk above 80%, or no free pool connection for 1 minute | host, API log |
| A missed backup | no good backup in the last 26 hours | backup job |

The numbers are defaults. Change one after a false alert, not before. An alert that nobody acts on is removed or
fixed.

## Backup and restore

| Point | Rule |
|---|---|
| What | each database, the object storage, and the encryption keys, each in its own safe place |
| How | a daily full backup plus continuous WAL archiving, encrypted, in another location than the server |
| Kept | 30 days. A deleted event leaves the backups after that time (UU 27/2022; `docs/prd/portal.md` PO13) |
| Proof | a restore into an empty server once a month: the newest backup starts, the migrations match, and the row counts of the main tables are plausible |
| Record | date, duration, size, and result of each test restore. No record means no backup |

**Target (owner, 2026-12-30):** lose at most 1 minute of data, be back within 1 hour. So `archive_timeout = 60s`, an alert when the
archive is older than 5 minutes, and a restore drill with a clock. A load balancer keeps the API up when one API server fails. It
does nothing for the database: only the backup, or later a standby, does. Look again before the first exam with real
participants: within that hour, no exam runs.

**Deletions come back with a backup.** Each deletion of a person or an event writes its id and time to a list that lives with the
backups. After a restore, run the list again before anybody signs in.

## Change of `MFA_KEY`

`MFA_KEY` encrypts the TOTP secrets of the Internal Admins. Change it when it may have leaked. Nobody enrolls again.

1. Make the new key. Set it as `MFA_KEY_PREVIOUS` on every API server, next to the old `MFA_KEY`, and restart. Now
   every server can read both. With one server, skip this step.
2. Swap the two values on every server and restart. Each sign-in with a code moves its secret to the new key.
3. Wait until `SELECT key_id, count(*) FROM admin_mfa_credentials GROUP BY key_id` shows one row. Reset the MFA of an
   Account that does not sign in.
4. Empty `MFA_KEY_PREVIOUS` and restart. Keep the old key as long as a backup that needs it (30 days).

## Database server

| Point | Rule |
|---|---|
| Text order | Create the database with `--template=template0 --locale-provider=builtin --builtin-locale=C.UTF-8`. The order of the operating system changes with an upgrade and breaks text indexes. A name that a user sorts gets `COLLATE "id-x-icu"` in its column; after an upgrade of ICU, run `REINDEX` where `pg_collation_actual_version` differs |
| Login | the API and the worker log in as `aksara_app`. Migrations run as the owner role (ADR 0019) |
| Slow queries | `pg_stat_statements` on; `log_min_duration_statement = 500ms` with `log_parameter_max_length = 0`, because the values are personal data. Read the top 10 once a month |
| Connections | pool size × processes stays below 80% of `max_connections`. The listener of ADR 0018 takes one more per API process |
| Several servers | an API process keeps no state that another one needs. A limit in memory (Argon2, previews, streams) protects one process. A shared limit lives in Redis |

## Web app server

adapter-node reads these variables (<https://svelte.dev/docs/kit/adapter-node>):

| Variable | Value |
|---|---|
| `ORIGIN` | the public address, for example `https://admin.<domain>`. A wrong one breaks every form |
| `HOST` | `127.0.0.1` behind a proxy on the same server. The default listens on every address |
| `ADDRESS_HEADER`, `XFF_DEPTH` | `x-forwarded-for` and the number of our own proxies. Without them every user has the address of the proxy |
| `BODY_SIZE_LIMIT` | default 512 KB. Set `6M` for an app with an upload or an import |
| `SHUTDOWN_TIMEOUT` | 30 seconds |
| `GOOGLE_ORIGIN` (Portal only) | leave it unset. The build writes it into the CSP and the server reads it again, so both must see one value. Only a UAT run sets it |

The proxy in front of the Portal MUST NOT log the query of `/register/confirm` and `/reset-password`: it holds the token of a mail link.

## Mail and Google

| Setting of the API and the worker | Rule |
|---|---|
| `SMTP_URL` | `smtps://…`, or `smtp://…?tls=required`. A release build refuses anything else |
| `MAIL_FROM` | an address of our own domain with SPF, DKIM, and DMARC. Quote it in `.env`: the value holds spaces |
| `PORTAL_ORIGIN` | the public `https://` address. Every link in a mail starts with it |
| `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET` | the OAuth client with the return address `<PORTAL_ORIGIN>/login/google/callback` |
| `PORTAL_BFF_SECRET` | its own value, the same in the API and in the Portal web app |

### Resend

Production sends through Resend (owner, 2026-12-31). Local development and UAT keep Mailpit. Checked on 2026-12-31 in the Resend docs.

| Topic | Rule |
|---|---|
| Address | `smtps://resend:<API key>@smtp.resend.com:465` (<https://resend.com/docs/send-with-smtp>) |
| API key | permission `sending_access`, limited to the one mail domain. It lives only in the settings of the server |
| Domain | a verified subdomain, such as `mail.<domain>`, for transactional mail only |
| Tracking | click and open tracking stay off, which is the default. Click tracking rewrites links, and our links hold a token |
| Free plan | 100 mails a day and 3,000 a month (<https://resend.com/docs/knowledge-base/account-quotas-and-limits>). Resend does not queue a mail over the quota |
| Rate | 10 requests per second for the whole team, SMTP included |

Our retries end after about 61 minutes, so a mail over the daily quota is lost. The person can ask again. Choose the plan by the largest
number of registrations on one day, and alert before the quota is used up. Send one real mail from staging before the launch.

A refused mail is tried 8 times in about 61 minutes. Alert when a job of a `portal_auth.*_mail` queue reaches the dead set. A new `TOKEN_KEY` ends every
session and every open mail link.

## Logs

Logs hold no name, email, answer, token, or body. They leave the server within a minute to a store that the server can only
append to, and stay 90 days. Audit rows stay 2 years in the database, with a copy in the same store.

## Release

1. The migration runs first, as its own step. The running release must work with it (D15).
2. The new API and worker start. `/health/ready` is green before the old ones stop.
3. The web apps follow the API, because the contract is additive (H06).
4. The supervisor waits 45 seconds after the stop signal before it kills an API process (`STOP_LIMIT` is 40).
5. A rollback starts the old release on the new schema. It never reverts a migration on a live database.
