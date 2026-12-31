# 0021 Portal sign-in, mail links, and Google

Status: Accepted 2026-12-31 (owner). Implemented.

## Context

The Portal is the first identity with self-registration, mail, and an outside identity provider. Mail is also the first
real job of the worker.

## Decision

- **An account exists only with a proven email.** The registration waits in its own table. The person sets the password
  behind the mail link, so nobody can prepare an account for another person.
- **Mail links hold a sealed row id.** The token is a PASETO with its own audience. The database stores no token and no
  hash of one. Deleting or renewing the row kills the link.
- **Mail goes out through SMTP from the worker** (`lettre` with rustls), in plain text. Any provider with SMTP works.
  Local development uses Mailpit. Production uses Resend (owner, 2026-12-31), without code of its own.
- **A mail leaves at most once.** The worker claims the mail id in `mail_deliveries` before the send. A lost mail is better than a
  double one here, because the person can ask again. A mail that must arrive needs another decision.
- **The API talks to Google, not the BFF.** Only the API holds the client secret. The flow uses the authorization code
  with PKCE, `state`, and `nonce`. The browser holds the flow only as a sealed cookie.
- **The ID token comes straight from the token endpoint over TLS.** The API then checks `iss`, `aud`, `exp`, and `nonce`, but
  not the signature. Google allows this for a token that comes directly from Google
  (<https://developers.google.com/identity/openid-connect/openid-connect>). So no JWT or RSA library is needed. An ID token
  from a browser is never accepted.
- **An identity is `(provider, sub)`.** The email only finds a possible account, and its password then proves the owner.
- **Google proves an address only where it is authoritative** (`@gmail.com`, or `hd`). Any other new address goes through our own mail link
  (owner, 2026-12-31).
- **Google is optional in development.** A release build refuses to start without the Google and SMTP settings, and
  refuses a Google address other than the real one. Tests and UAT use a local fake.

## Consequences

- New settings: `PORTAL_BFF_SECRET`, `PORTAL_ORIGIN`, `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET`, `SMTP_URL`, `MAIL_FROM`.
- New libraries: `lettre` and `reqwest`.
- A new `TOKEN_KEY` also kills every open mail link. They live at most 24 hours.
- A proxy in front of the Portal must not log the query of the two mail pages.

## Revisit when

- A provider sends ID tokens through the browser, or a second provider joins.
- Mail needs a design, attachments, or bounce handling.
