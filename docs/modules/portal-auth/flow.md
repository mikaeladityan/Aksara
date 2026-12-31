# Portal auth — Flows

Status of every flow: implemented. The decisions behind them: ADR 0021.

## Account lifecycle

```mermaid
stateDiagram-v2
    [*] --> open_registration: register
    open_registration --> open_registration: register again, new link
    open_registration --> account: link used, password saved
    open_registration --> [*]: 7 days
    [*] --> account: first Google sign-in
    open_registration --> account: Google sign-in with that email
    account --> locked: 5 wrong passwords
    locked --> account: 15 minutes, or a finished reset
```

| Transition | Who | Guard | Side effects | Status |
|---|---|---|---|---|
| register | visitor | limits BR21, BR22 | outbox: confirmation mail, or the "account exists" mail | implemented |
| link used | holder of the link | row exists and is in time | account, audit; the registration is deleted | implemented |
| Google sign-up | Google identity | `email_verified`, Google owns the address (BR17), no account with the email | account, identity, session, audit; the registration is deleted | implemented |
| reset finished | holder of the link | row exists and is in time | new hash, lock removed, every session ended, audit, outbox: notice | implemented |
| Google link | holder of the challenge | right password, not locked, password not changed since | identity, session, audit | implemented |

## Mail link

```mermaid
sequenceDiagram
    actor U as Person
    participant W as apps/portal-web (BFF)
    participant A as apps/core-api
    participant Q as worker
    U->>W: ask for a link
    W->>A: POST registrations or password-resets
    A->>A: count the address limit in Redis
    A->>A: take the mail slot, write the row with a new id, outbox (one transaction)
    A-->>W: 202, always the same
    Q->>Q: load the row by id, stop when it is gone
    Q->>Q: claim the mail id, stop when it is taken
    Q->>Q: seal the id into a token, build the link from PORTAL_ORIGIN
    Q->>U: mail over SMTP
    U->>W: open the link (GET)
    W->>A: POST .../open, changes nothing
    U->>W: save the password
    W->>A: POST .../confirm
    A->>A: hash first, then one transaction: delete the row, write the effect, audit
```

- Registration and reset answer after the same minimum time (300 ms), so a known email is not faster or slower (AB2).
- The mail never holds the typed name: a stranger could write an advertisement into it (AB12).
- A blocked mail slot (BR21, BR27) writes nothing else, so the older link stays alive.
- Each mail has an id in its job payload. The worker claims it in `mail_deliveries` in its own short transaction, then sends. A clear
  refusal frees the claim and puts the job back into the outbox with `run_after`: pauses of 30 seconds, then 1, 2, 4, 8, 16, and 30 minutes, 8 sends
  in about 61 minutes, then the dead set. A link mail stops when its link ends. A database error keeps the retry of the queue. A crash or an unclear answer keeps the claim: no second mail (J03, AB17).

## Google

```mermaid
sequenceDiagram
    actor U as Person
    participant W as apps/portal-web (BFF)
    participant A as apps/core-api
    participant G as Google
    U->>W: Lanjutkan dengan Google
    W->>A: POST google/start
    A-->>W: address, flow token (state, nonce, PKCE verifier, 10 minutes)
    W->>U: flow cookie, redirect to Google
    U->>G: choose the account
    G->>W: GET callback with code and state
    W->>W: delete the flow cookie
    W->>A: POST google/finish (code, state, flow token)
    A->>A: compare state in constant time
    A->>G: trade the code with the secret and the verifier (TLS, 5 seconds)
    A->>A: check iss, aud, exp, nonce, email_verified
    alt sub is known
        A-->>W: session
    else email is new and Google owns it
        A-->>W: account, identity, session
    else email is new and Google does not own it
        A-->>W: 409 google_confirm_email
    else email has an account with a password
        A-->>W: link challenge (10 minutes)
        U->>W: password
        W->>A: POST google/link
        A-->>W: identity, session
    else account has another Google identity
        A-->>W: 409 google_other_identity
    end
```

No transaction is open during the call to Google (C04). Aksara keeps no Google token and asks for `openid email profile` only.
The name comes from Google, cut to 120 characters. Without a name, the part before `@` is used.

## Jobs and cross-module calls

| Name | Trigger | Idempotency key | Retry | Status |
|---|---|---|---|---|
| `portal_auth.confirmation_mail` | outbox after a registration | mail id in `mail_deliveries` | refused: outbox, about 61 minutes; other errors: platform default; stops when the row is gone | implemented |
| `portal_auth.account_exists_mail` | outbox after a registration of a known email | mail id in `mail_deliveries` | refused: outbox, about 61 minutes; other errors: platform default | implemented |
| `portal_auth.reset_mail` | outbox after a reset request | mail id in `mail_deliveries` | refused: outbox, about 61 minutes; other errors: platform default; stops when the row is gone | implemented |
| `portal_auth.password_changed_mail` | outbox after a finished reset | mail id in `mail_deliveries` | refused: outbox, about 61 minutes; other errors: platform default | implemented |
| `retention.portal_auth` | daily schedule | none, `DELETE` by predicate | next run | implemented |

No other module calls this module. Later modules take the Portal actor from the extractor.
