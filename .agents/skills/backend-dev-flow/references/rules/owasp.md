# OWASP coverage

Every security review (`backend-security-review`, `frontend-security-review`) and every CODE
review (`.agents/prompt-review.md`) reports each row below as **found** (with findings),
**not found** (with what you checked), or **n/a** (with the reason, for example "no endpoint
of this kind yet"). Never drop a row. This file owns the mapping; the review skills link here.

Sources: [OWASP Top 10:2025](https://owasp.org/Top10/2025/) and
[OWASP API Security Top 10:2023](https://owasp.org/API-Security/editions/2023/en/0x11-t10/).

## Integrity classes (always first)

| Class | Rules | Check |
|---|---|---|
| Idempotency | S11, T08, FS10 | Money, quota, financial-document, and external-effect POSTs take `IdempotencyKey`; replay, reused-key, and parallel tests exist; forms send one key per instance; a route without a key has an approved S11 exception row and its guard tests (`security.md` → S11 exceptions) |
| Race conditions | D12–D14, T07 | One conditional `UPDATE` or a locked check-then-act in one transaction, backed by a DB constraint; a test with N ≥ 10 parallel calls |
| N+1 | D09, T09, FD06, FQ07 | No query or API call per row or in a loop; statement-count and call-count tests |

## OWASP Top 10:2025 (web application)

| OWASP | Rules in this repo | Check |
|---|---|---|
| A01 Broken Access Control (includes SSRF) | S01, S05, S09, S14, S20, S21, FS01, FS04 | Every route gated; scope and Tenant checks; one identity per route group; no fetch of a user URL |
| A02 Security Misconfiguration | S06, S07, S24, FS07, FS08 | Body limits, explicit CORS, headers and CSP, no debug or docs route in production |
| A03 Software Supply Chain Failures | S08, G15; `frontend-verify` step 7 (`bun audit`) | `cargo deny`, `bun audit`, no git dependency, CI actions pinned |
| A04 Cryptographic Failures | S04, S25, FS02 | Secrets from env as `SecretString`; `argon2id`; hashed tokens; `__Host-` Secure cookies; TLS at the proxy |
| A05 Injection | D04, D05, S18, S26, FS03 | Bound SQL only; sort from an enum; CSV formula escape; no CR/LF in headers; Debug log fields; no raw HTML |
| A06 Insecure Design | Abuse cases (T11), S10, S12–S14 | Abuse-case walk done; server-computed money; invariants; separation of duties |
| A07 Authentication Failures | S15, S20, S25, FS02 | Rate limit and lockout; audience per identity; revocable sessions; equal responses for unknown accounts |
| A08 Software or Data Integrity Failures | S02, S13, S16, S17, J02 | Audit in the same transaction; append-only audit; posted records immutable; verified webhooks; outbox |
| A09 Security Logging and Alerting Failures | S02, S03, S26 (logging); alerting: `docs/conventions/operations.md` | Audit for every mutation; no secrets in logs; request id. Alerts start with the first server |
| A10 Mishandling of Exceptional Conditions | G01, E01–E04, FS06 | No panic outside tests; `CatchPanicLayer`; fail closed; generic error bodies |

## OWASP API Security Top 10:2023

| OWASP | Rules in this repo | Check |
|---|---|---|
| API1 Broken Object Level Authorization | S05, S09, T10 | Another Tenant's or owner's id → 404 |
| API2 Broken Authentication | S15, S20, S25 | As A07 |
| API3 Broken Object Property Level Authorization | H02, H04, S10, FD02, FS09 | `deny_unknown_fields`; response DTOs without internal fields; no client-set owner or price |
| API4 Unrestricted Resource Consumption | S06, S15, S18, S22, D10 | Body, page, array, and string caps; DB `statement_timeout` and pool `acquire_timeout` from `platform::db`; request timeout; rate limits on costly calls |
| API5 Broken Function Level Authorization | S01, S14, S20 | Permission per action; admin functions only on `/admin/*` |
| API6 Unrestricted Access to Sensitive Business Flows | S15, S14, Abuse cases | Rate limit or step-up on flows a script can abuse (bookings, messages, exports) |
| API7 Server Side Request Forgery | S21 | Allowlist, private-address block after DNS, no unchecked redirect |
| API8 Security Misconfiguration | As A02 | As A02 |
| API9 Improper Inventory Management | S24, H07 | Every route in `openapi.json`; no hidden route |
| API10 Unsafe Consumption of APIs | S23, S16, C04 | Typed, validated, size-capped, timed-out third-party responses |

## Report block

Check every row above on every review. Report by exception. The three integrity classes always
get their own line. The OWASP rows share one `Checked, not found:` line. Add a line only for an
item that is found or n/a. A found item is also a finding with its severity.

```markdown
### Coverage (owasp.md)
- Idempotency: <found: … | not found: checked … | n/a: …>
- Race conditions: <…>
- N+1: <…>
- Checked, not found: A01–A10, API1–API10 <list any item that is not in this group>
- <item>: <found: finding F<n> | n/a: reason>   (one line per exception; none when all clear)
```
