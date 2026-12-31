# Portal auth — Data

Source of truth after migration: `apps/core-api/migrations/`. This file shows the model and the decisions. No table
is Tenant-owned: a Portal account lives above the Lembaga (ADR 0015).

## Model

```mermaid
erDiagram
    PORTAL_ACCOUNTS ||--o{ PORTAL_IDENTITIES : "signs in with"
    PORTAL_ACCOUNTS ||--o{ PORTAL_SESSIONS : owns
    PORTAL_ACCOUNTS ||--o| PORTAL_PASSWORD_RESETS : "may have"
    PORTAL_ACCOUNTS {
        uuid id PK
        text email UK "lower case"
        text name
        text password_hash "nullable, Argon2id"
        timestamptz password_changed_at "nullable"
        smallint failed_login_count
        timestamptz locked_until "nullable"
        timestamptz last_login_at "nullable"
    }
    PORTAL_IDENTITIES {
        text provider PK "google"
        text subject PK "the sub of the provider"
        uuid account_id FK
    }
    PORTAL_REGISTRATIONS {
        uuid id PK "new for every request"
        text email UK "lower case"
        text name
        timestamptz requested_at
        timestamptz expires_at
    }
    PORTAL_PASSWORD_RESETS {
        uuid account_id PK "FK"
        uuid id UK "new for every request"
        timestamptz requested_at
        timestamptz expires_at
    }
    PORTAL_MAIL_REQUESTS {
        text kind PK "registration or password_reset"
        bytea email_hash PK "SHA-256 of the lower-case email"
        timestamptz last_sent_at
        timestamptz window_started_at
        smallint sent_count
    }
    MAIL_DELIVERIES {
        uuid mail_id PK
        timestamptz claimed_at
    }
    PORTAL_SESSIONS {
        uuid id PK "the token sid"
        uuid account_id FK
        inet ip "nullable"
        text user_agent "nullable"
        timestamptz last_seen_at
        timestamptz expires_at
        timestamptz revoked_at "nullable"
    }
```

## Tables

| Table | Purpose | Key constraints | Indexes | Status |
|---|---|---|---|---|
| `portal_accounts` | Login identity. A row means a confirmed email | `UNIQUE (email)`; the CHECKs of `admin_accounts`; `password_hash` and `password_changed_at` are both null or both set | the unique key | implemented |
| `portal_identities` | A provider identity of an account | PK `(provider, subject)`; `UNIQUE (account_id, provider)`; `CHECK provider = 'google'`; subject 1 to 255 characters | the two keys | implemented |
| `portal_registrations` | An open registration. No account yet | `UNIQUE (email)`; `CHECK expires_at > requested_at` | `(requested_at)` for the purge | implemented |
| `portal_password_resets` | The one open reset of an account | PK `account_id`; `UNIQUE (id)`; `CHECK expires_at > requested_at` | `(expires_at)` for the purge | implemented |
| `portal_mail_requests` | Dedupe and hourly limit of mails (BR21, BR27). Also written for an unknown email, so both cases cost the same | PK `(kind, email_hash)`; `CHECK kind`; `CHECK sent_count >= 1` | `(last_sent_at)` for the purge | implemented |
| `mail_deliveries` | Platform table: one row per mail that left or may have left (J03). No address, no text | PK `mail_id` | `(claimed_at)` for the purge | implemented |
| `portal_sessions` | Revocable session | as `admin_sessions` | as `admin_sessions` | implemented |

## Normalization

| Table | Determinants | Check | Form |
|---|---|---|---|
| `portal_accounts` | `id`, `email` | lock and time fields depend on the account only | BCNF |
| `portal_identities` | `(provider, subject)`, `(account_id, provider)` | no email of Google is stored, so none goes stale | BCNF |
| `portal_registrations` | `id`, `email` | – | BCNF |
| `portal_password_resets` | `account_id`, `id` | – | BCNF |
| `portal_mail_requests` | `(kind, email_hash)` | – | BCNF |
| `mail_deliveries` | `mail_id` | – | BCNF |
| `portal_sessions` | `id` | `expires_at` is a stored limit, as in `admin_sessions` | 3NF |

## Delete strategy (D11)

| Table | Strategy | Archive / retention | Reason |
|---|---|---|---|
| `portal_accounts`, `portal_identities` | never in this module | – | The deletion of an account gets its own design before the launch |
| `portal_registrations` | hard | on confirmation, on a Google sign-up of that email, or 7 days after `requested_at` (BR24) | Personal data of a person without an account |
| `portal_password_resets` | hard | on use, or in the daily purge after `expires_at` | Short-lived |
| `portal_mail_requests` | hard | daily purge, 1 day after `last_sent_at`; longer than both windows | A counter, no history |
| `mail_deliveries` | hard | daily purge, 30 days after `claimed_at`; longer than any retry of the queue | A guard, no history |
| `portal_sessions` | hard | 30 days after the end | as `admin_sessions` |

## Data rules

- **No link token is stored.** A token is a PASETO of the row id with its own audience. The row decides: it exists, and
  `expires_at` is in the future. A new request writes a new id, so every older link is dead (BR4, BR12).
- A link is used by `DELETE … WHERE id = $1 AND expires_at > now() RETURNING …` in the transaction of its effect. Two
  parallel requests give one row (D12, AB4).
- One conditional upsert takes the mail slot: it changes the row only when `last_sent_at` is older than 60 seconds and the hour
  holds fewer than 3 mails. No returned row means: write nothing else, send nothing, answer 202. So a blocked request also
  leaves the older link alive (D12, AB14, AB15).
- The database clock decides every time limit. Lock order: mail slot, account, then identity, reset, and sessions.
- Two parallel first Google sign-ins race on `UNIQUE (email)` and the identity key. The loser reads the winner and signs in (AB8).
- The runtime role gets only the columns and verbs that the code writes, and no `TRUNCATE` (S17).
