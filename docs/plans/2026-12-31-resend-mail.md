# Plan: Resend as the mail provider

Date: 2026-12-31 · Branch: `resend-provider` with the prefix `docs/` (flow §2.0) · Tier: Fast · Job: docs
Modules: [portal-auth](../modules/portal-auth/README.md)

## Brief

- Goal: the docs call the mail provider of production open, and the owner chose Resend.
- Expected result: the settings, the data register, and the launch list name Resend with its limits.
- Non-goals: code, an account at Resend, and the legal answer.

## Design

- The worker sends through SMTP (ADR 0021), and Resend offers SMTP, so no code changes.
- `docs/conventions/operations.md` owns the settings and the limits. `docs/conventions/privacy.md` owns the register and the open legal questions.
- Every fact about Resend comes from its docs, read on 2026-12-31.
- Not confirmed: a way to turn off the storage of the mail text.

Coverage: C9 Clear (owner), C10 Missing → for the lawyer (transfer to the United States)

## Tasks

| # | Track | Layer | Files | REQUIRED SKILL | Verification | Depends |
|---|---|---|---|---|---|---|
| T1 | docs | docs | `docs/conventions/operations.md`, `docs/conventions/privacy.md`, `docs/prd/portal.md`, `docs/architecture/0021-portal-sign-in-and-mail.md`, `docs/modules/portal-auth/README.md`, `.env.example` | `module-documentation` | `bun run check:refs` | – |

## Execution Context

- Plan approved: user, 2026-12-31 (the question about the docs of Resend)
- Execution mode: 1
- Session environment: Env: local-dev · Harness: orca 1.4.329 · Session: claude:opus-5.6
- Main executor: claude:opus-5.6
- Code reviewer: none (docs without agent files, flow §2.0)
- Review cap: –
- Finish: push + draft PR

## Record

Verification: `check:refs`, `check:workflow`, and `check:lessons` exit 0; the script tests pass: 289.

UAT: n/a — docs only

Lessons: none — a decision of the owner, no mistake
