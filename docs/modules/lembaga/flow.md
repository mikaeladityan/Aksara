# Lembaga — Flows

Status of every flow: implemented (stage 1).

## Lembaga

```mermaid
stateDiagram-v2
    [*] --> open: create
    open --> closed: close
    closed --> open: reopen, up to 30 days
    closed --> [*]: deletion job after 30 days
```

| Transition | Who | Guard | Side effects |
|---|---|---|---|
| create | Portal user | a free `owner_slot` | member with Pemilik, active Lembaga of the session, audit |
| close | Pemilik | the typed name equals the name | open invitations end, no session and no account points to the Lembaga any more, one mail per Pemilik through the outbox, audit with the reason |
| reopen | Pemilik | closed for at most 30 days, checked again under the lock | audit; ended invitations stay ended |
| delete | worker | closed for more than 30 days, checked again under the lock | invitations, sends, members, then the Lembaga; audit |

## Invitation

```mermaid
stateDiagram-v2
    [*] --> open: invite
    open --> open: send again, new 7 days
    open --> accepted: accept
    open --> declined: decline
    open --> withdrawn: withdraw, close, or the inviter lost the right
    open --> expired: 7 days
    accepted --> [*]
    declined --> [*]
    withdrawn --> [*]
    expired --> [*]
```

An accept by a person who is a member already ends the invitation as withdrawn, and gives 409 `invitation_ended`.

The time decides at once: an invitation past `expires_at` gives no access, also before the daily job sets `expired`.

## Invite and accept

```mermaid
sequenceDiagram
    actor P as Pemilik
    actor S as Sari
    participant W as apps/portal-web (BFF)
    participant A as apps/core-api
    participant Q as worker
    P->>W: email and roles
    W->>A: POST /portal/tenant/invitations with the expected Lembaga
    A->>A: membership, key, rights for each role
    A->>A: lock the Lembaga, count the sends, invitation, audit, outbox (one transaction)
    A-->>W: 201
    Q->>Q: load the invitation, stop when it is not open
    Q->>S: neutral mail with the address of the invitation page
    S->>W: sign in, or register with that email first
    W->>A: GET /portal/me/invitations (own rows, ADR 0022)
    S->>W: Terima undangan
    W->>A: POST /portal/me/invitations/{id}/accept
    A->>A: find the own invitation, then in its Lembaga: end it, insert the member, audit
    A-->>W: 204, the Lembaga is active
```

The mail links to `/invitations/<id>`, so a person who already works in another Lembaga lands on the invitation after the sign-in, and not on the last Lembaga. The id is
no token. The right comes from the confirmed email of the account, so a forwarded mail gives nothing (AB4). A person who registers first finds the invitation on `/`.

## Each request to a tenant route

1. The session gives the account and `active_tenant_id`. No value gives 409 `no_active_tenant`.
2. `X-Expected-Tenant` differs from it: 409 `tenant_changed`.
3. One transaction with `begin_tenant` reads the membership and the state of the Lembaga. No row or a closed Lembaga gives 404 `not_a_member`. A write reads both
   again after it holds the lock of the Lembaga ([data.md](data.md#data-rules)).
4. The roles become permission keys. The handler checks its key, and the service works in the same Lembaga.

A sign-in copies `last_tenant_id` of the account into the new session, without a check. Step 3 checks it at the first use, so a stale value gives no access, and
`GET /portal/me/tenants` then names no active Lembaga.

## Jobs and cross-module calls

The calls go one way: `tenants` calls portal-auth, and portal-auth never calls `tenants`.

| Name | Trigger | Idempotency key | Retry |
|---|---|---|---|
| `portal_tenants.invitation_mail` | outbox after an invite or a new send | mail id in `mail_deliveries` | as the mails of portal-auth; stops when the invitation is not open |
| `portal_tenants.closed_mail` | outbox after a close, one per Pemilik | mail id in `mail_deliveries` | as the mails of portal-auth |
| `retention.portal_tenants` | daily schedule | none, the state decides | next run; one transaction per Lembaga |

| Call | From | To |
|---|---|---|
| session, account, active Lembaga | the module `tenants` | the service of portal-auth. Only that module writes `portal_sessions` and `portal_accounts` |
| the slot of one address, the claim of a mail | the module `tenants` | the mail service of portal-auth |

The closing mail is neutral too: "Salah satu Lembaga Anda di Aksara ditutup." The Pemilik signs in to see which one (BR10, portal-auth BR26).
