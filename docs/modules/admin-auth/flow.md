# Admin auth — Flows

## Session lifecycle

```mermaid
stateDiagram-v2
    [*] --> active: login
    active --> active: request (last_seen_at moves)
    active --> revoked: logout, revoke, password change, 11th session
    active --> expired: idle 30 min or absolute 8 h
    revoked --> [*]: purge after 30 days
    expired --> [*]: purge after 30 days
```

| Transition | Who | Guard | Side effects | Status |
|---|---|---|---|---|
| login → active | any caller with valid credentials | not locked, not over the IP limit, `Account` active | audit; oldest session revoked above 10 | implemented |
| active → revoked (logout) | session owner | valid session | audit | implemented |
| active → revoked (revoke other) | session owner | session belongs to the caller (S05) | audit | implemented |
| active → revoked (password change) | session owner | current password correct | audit; all other sessions revoked | implemented |

`last_seen_at` is written at most once per minute for a session, so a request does not always write.

## Login flow

```mermaid
sequenceDiagram
    actor U as Internal Admin
    participant W as apps/admin-web (BFF)
    participant A as apps/core-api
    participant R as Redis
    participant D as Postgres
    U->>W: submit email and password
    W->>A: POST /admin/auth/login (X-Client-IP + BFF secret)
    A->>R: count attempts for the IP
    alt over the limit
        A-->>W: 429 Retry-After
    else allowed
        A->>D: load Account by lower(email), no lock
        A->>A: verify Argon2id, no transaction or connection held (dummy hash when unknown)
        A->>D: begin, lock the Account row, check it again (status, lock, password_changed_at)
        alt wrong, locked, or suspended
            A->>D: count failure, lock at 5 (known Account, wrong password only)
            A-->>W: 401 invalid_credentials
        else right
            A->>D: one transaction: reset counter, create session, trim above 10, audit
            A-->>W: 200 token, expires_at
            W->>U: Set-Cookie __Host-admin-session (httpOnly)
        end
    end
```

## Request flow

```mermaid
sequenceDiagram
    participant W as apps/admin-web (BFF)
    participant A as apps/core-api
    participant D as Postgres
    W->>A: any /admin/* call with Bearer token
    A->>A: decrypt PASETO, check audience and exp
    A->>D: one query: session, Account, Role, permission keys
    A->>A: reject revoked, idle, expired, or suspended
    A->>A: build Actor (is_system = false), run handler
```

The 401 from the API makes the BFF clear the cookie and redirect to `/login` (BR24).

## Create-admin CLI

Command: `bun run --cwd apps/core-api create-admin` (binary `create_admin`). It asks for the email and
the name as arguments, and reads the password from the terminal without echo (S03). It makes the
system Division, Position, and Role when missing, and the first normal Positions on an empty database, creates the `Account` in one transaction, and writes an audit entry as
`Actor::system()`. It stops with an error when the email exists. It connects as the owner of the tables: `aksara_app` may not write `is_system`. Besides the UAT seed below, it
is the only way to create an `Account` in this module.

## UAT seed command

Status: implemented.

Command: `env DATABASE_URL=… MFA_KEY=… UAT_TOPIC=<topic> bun run --cwd apps/core-api uat-seed-admin` (binary
`uat_seed_admin`). It takes no argument. The logic lives in `admin::auth::uat_seed`; the binary
only reads the environment and calls it. The order is fixed, so a refusal leaves no row and no
file:

1. Read `UAT_TOPIC`. Refuse an empty or a non-kebab-case value (BR20, AB19).
2. Read `DATABASE_URL` as a URL. Refuse it when it has no host or no database path, so
   `PGHOST` and `PGDATABASE` cannot fill them (BR18).
3. Parse it into `PgConnectOptions`. Refuse a socket path (`get_socket()` is set). Refuse a host
   other than `localhost`, `127.0.0.1`, or `::1`. Refuse a database name without `_uat_`.
   These checks read the parsed options, so a `?host=` or `?dbname=` parameter is covered, and `?hostaddr=` is refused (BR18,
   AB17, AB18). An error message never holds the raw URL (S03).
4. Check `.uat/` and `.uat/<topic>/`: each is missing or a real directory, never a symlink.
   Refuse any entry at `admin.env`, a dangling symlink included (BR20, BR21, AB19, AB21).
5. Make the password: 32 bytes from the operating-system random source, base64url without
   padding (BR19). Keep it in a `SecretString` only.
6. Connect with the checked options, one connection. Call `create_admin_with_source()` with
   `uat-admin@example.test`, `UAT Admin`, the password, and the source `uat_seed` (BR19, BR22).
   An existing email stops here with `EmailTaken` (BR21).
   Then store a random TOTP secret as confirmed MFA. `MFA_KEY` must be the key of the API under test.
7. Create each missing directory with mode `0700`.
8. Open `admin.env` with `create_new` and mode `0600` in one call. A file made since step 4
   stops the open with an error (AB21).
9. Write the three lines to the open file: email, password, and TOTP secret.
10. Print the account id, the email, and the file path. Never print the password or the TOTP secret (BR20, AB20).

A failure at step 7, 8, or 9 after step 6 leaves an `Account` whose password nobody has. The cleanup drops
the UAT database, so the run starts again on a new one.

`uat_seed_admin` never ships to a server. The admin smoke spec reads the file itself (BR23).

## First sign-in and MFA

Status: implemented.

```mermaid
stateDiagram-v2
    [*] --> password_ok: right password
    password_ok --> must_change_password: password_reset_required
    password_ok --> must_enroll: no confirmed MFA
    password_ok --> challenge: MFA confirmed
    must_change_password --> must_enroll: new password saved
    must_enroll --> active: code confirmed, recovery codes shown once
    challenge --> active: right TOTP or recovery code
    challenge --> [*]: 5 minutes, password change, or lock
```

`must_change_password` and `must_enroll` hold a real session that opens only the routes of BR26.
`challenge` holds no session.

## Jobs and cross-module calls

| Name | Trigger | Idempotency key | Retry | Status |
|---|---|---|---|---|
| `purge_admin_sessions` | daily schedule (J09), registered with the existing schedules | none; `DELETE` by predicate is repeatable (J03) | next run | implemented |

No other module calls the service of this module. Other modules take the `Actor` from the
extractor and call `actor.require(Permission::X)?`.
