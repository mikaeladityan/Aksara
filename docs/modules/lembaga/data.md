# Lembaga — Data

Source of truth after migration: `apps/core-api/migrations/`. Status of every item: implemented (stage 1). In code a Lembaga is a `Tenant`.

## Model

```mermaid
erDiagram
    TENANTS ||--|{ PORTAL_MEMBERS : has
    TENANTS ||--o{ PORTAL_INVITATIONS : offers
    TENANTS ||--o{ PORTAL_INVITATION_SENDS : counts
    PORTAL_ACCOUNTS ||--o{ PORTAL_MEMBERS : "belongs with"
    PORTAL_ACCOUNTS ||--o{ PORTAL_INVITATIONS : invites
    TENANTS ||--o{ PORTAL_SESSIONS : "active in"
    TENANTS {
        uuid id PK
        text name
        text kind
        text city_code
        int version
        timestamptz closed_at "nullable"
    }
    PORTAL_MEMBERS {
        uuid tenant_id PK
        uuid id PK
        uuid account_id FK
        text_array roles
        smallint owner_slot "nullable, 1 to 3"
        int version
    }
    PORTAL_INVITATIONS {
        uuid tenant_id PK
        uuid id PK
        text email "lower case"
        text_array roles
        uuid invited_by FK
        text status
        timestamptz expires_at
        timestamptz ended_at "nullable"
    }
    PORTAL_INVITATION_SENDS {
        uuid tenant_id PK
        uuid id PK
        timestamptz sent_at
    }
```

## Tables

| Table | Purpose | Key constraints | Indexes |
|---|---|---|---|
| `tenants` | One Lembaga. No `tenant_id`, so no policy (ADR 0022) | CHECK on name length, `kind`, and the form of `city_code` | `(closed_at)` where closed |
| `portal_members` | A right of one account in one Lembaga | `UNIQUE (tenant_id, account_id)`; `roles` not empty, only the five values, no double; `UNIQUE (account_id, owner_slot)`; `owner_slot` is set exactly when `roles` holds the Pemilik | `(tenant_id, created_at, id)`; `(account_id)` |
| `portal_invitations` | An offer to one email | partial `UNIQUE (tenant_id, email)` where `status = 'open'`; CHECK on `status`; `ended_at` is set exactly when the status is not `open` | `(email)` where open; `(tenant_id, expires_at, id)` where open; `(ended_at)` |
| `portal_invitation_sends` | One row per invitation mail, for BR8 | – | `(tenant_id, sent_at)` |
| `portal_sessions` | New column `active_tenant_id`, nullable | FK to `tenants`, `ON DELETE SET NULL` | `(active_tenant_id)` where set |
| `portal_accounts` | New column `last_tenant_id`, nullable (BR15) | FK to `tenants`, `ON DELETE SET NULL` | `(last_tenant_id)` where set |
| `portal_mail_requests` | The new kind `invitation` | the CHECK on `kind` grows | – |

The three tables with a `tenant_id` have row level security, enabled and forced. `portal_members` and `portal_invitations` also have the read policy of ADR 0022.

## Normalization

| Table | Determinants | Check | Form |
|---|---|---|---|
| `tenants` | `id` | the name of the city is not stored | BCNF |
| `portal_members` | `(tenant_id, id)`, `(tenant_id, account_id)`, `(account_id, owner_slot)` | `owner_slot` is a stored seat, not a copy of `roles`: it lets the database refuse a fourth Lembaga | BCNF |
| `portal_invitations` | `(tenant_id, id)` | `expires_at` is a stored limit | BCNF |
| `portal_invitation_sends` | `(tenant_id, id)` | – | BCNF |

`roles` is an array of a closed list. No query joins on one role, and the filter by role reads one Lembaga only.

## Delete strategy (D11)

| Table | Strategy | Retention | Reason |
|---|---|---|---|
| `tenants` | hard, after a waiting time | 30 days after `closed_at` (BR21) | `closed_at` is a state of the Lembaga, not a soft delete |
| `portal_members` | hard | at a leave or a removal | the history is in `audit_logs` |
| `portal_invitations` | hard | 7 days after `ended_at`; an expired one gets its `ended_at` from the daily job | email of a person without an account |
| `portal_invitation_sends` | hard | 2 days after `sent_at`, longer than the window of BR8 | a counter, no history |

A later module with a table of a Lembaga joins the deletion of BR21, with its test.

## Data rules

- **Every write locks the Lembaga first.** A write of the profile, a member, or an invitation, an accept, and a decline start with `SELECT … FROM tenants … FOR NO KEY UPDATE`.
  Two writes still wait for each other. A sign-in does not wait: its new session points to the last Lembaga, and that foreign key takes only a key lock. With
  `FOR UPDATE`, an accept and a sign-in of the same account would deadlock.
  Then, in the same transaction, they read `closed_at` and the own membership again. A closed Lembaga or a lost right refuses the write (AB10, AB15). The check
  before the lock is not enough.
- **Three writes differ:**
  - *Reopen* takes the same lock. After it, the transaction checks three things again: the Lembaga is closed, `closed_at` is at most 30 days before
    `clock_timestamp()`, and the caller is its Pemilik. A row that the deletion job removed first gives 404 (AB16).
  - *Create* has no row to lock. It inserts the Lembaga and its first member in one transaction, and the seat key decides a race (BR2).
  - *Switch* writes only the session and the account of the caller. It reads the membership and the state without a lock: when a close or a removal wins later, the next
    request gets 404 `not_a_member`.
- **One Pemilik stays (BR6).** A deferred trigger on `portal_members` refuses a commit that leaves an existing Lembaga without a Pemilik. The trigger
  first locks the `tenants` row with `FOR NO KEY UPDATE`, so two commits decide one after the other. Every write of the service holds this lock already, so the lock order
  stays. It accepts the commit when the `tenants` row is gone.
- **A close clears every pointer to the Lembaga** in `portal_sessions` and `portal_accounts`, in its transaction. So no sign-in points to a Lembaga that the deletion
  job removes.
- **The deletion is one transaction per Lembaga:** `begin_tenant`, lock the row, check again that it is closed for more than 30 days, then delete the sends, the
  invitations, the members, and the `tenants` row. Every foreign key to `tenants` in these tables is `RESTRICT`, so a forgotten table stops the deletion.
- **At most 3 as Pemilik (BR2).** The service picks a free `owner_slot`. In a race the unique key refuses the loser, who gets `owner_limit` or one more try.
  This key does not start with `tenant_id`: it is a limit of the account across Lembaga. Its error becomes `owner_limit` and names no Lembaga.
- **Lock order:** `tenants`, `portal_members` by id, `portal_invitations`, session.
- An accept changes the invitation with one conditional `UPDATE … WHERE status = 'open' AND expires_at > clock_timestamp()`, and inserts the member in the same transaction (D12).
- BR8 counts the sends of the last 24 hours after the lock of the `tenants` row.
- A new invitation first ends an expired one of the same email, so the partial unique key does not block it.
- `city_code` names a regency or a city of the list in `apps/core-api`. The source is Kepmendagri 300.2.2-2138 of 2025 with its change 300.2.2-2430
  (<https://peraturan.bpk.go.id/Download/384720/Kepmendagri%20Nomor%20300.2.2-2430%20Tahun%202025.pdf>). A code that a later decree removes stays valid for its Lembaga.
