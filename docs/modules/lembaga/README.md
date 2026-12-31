# Lembaga

Status: discovery

## Purpose

A Portal user creates a Lembaga, invites the people who work in it, and gives them roles. Every later Portal module (event, question bank,
results) belongs to one Lembaga and uses these roles (`docs/prd/portal.md`, module 2).

## Problem and impact

- **Problem:** a Portal account can only sign in. Nobody can form an organization, so no exam data has an owner.
- **Who:** a Pemilik who starts a Lembaga, and the Admin Lembaga, Operator, Pengajar, and Pengawas who join it.
- **Outcome:** a Pemilik has a working team in the Portal without help of the Aksara team.
- **Success signal:** the acceptance criteria pass in the UAT: a Lembaga with members in two roles, and no way into another Lembaga.
- **Non-goals:** events, questions, participants, results, and billing. They are later modules. MFA and the logo are stages 2 and 3 of this module.
- **Affected:** the Portal session (it holds the active Lembaga), the Portal shell, the permission registry, and the mail jobs.

## Codebase findings

- **Exists:** Portal accounts and sessions (`apps/core-api/src/modules/portal/auth/`). The session has no Lembaga yet.
- **Reuse:** `platform::db::begin_tenant` for the row level security (ADR 0019), `outbox`, `audit`, `idempotency`, `rate_limit`, the at-most-once mail of
  `portal/auth/mail.rs`, the sealed link of `TokenCodec`, and the TOTP code of `apps/core-api/src/modules/admin/auth/mfa.rs`.
- **Affected:** `apps/core-api/src/permission.rs` holds Admin keys only. The Portal needs its own registry and a role map (ADR 0015).
- **Affected:** the first table with a `tenant_id`. `apps/core-api/tests/it/schema_security.rs` checks its policy.
- **Not found:** a Tenant table, object storage in code (ADR 0013 is a decision only), a screen to switch the scope, MFA for the Portal.
- **Conflict:** no mail holds text that a visitor typed (portal-auth BR26). An invitation wants to name the Lembaga, and its Pemilik typed that name.
- **Open before this module:** the domain of the product, so also the subdomain of a Lembaga (ADR 0016, `docs/prd/portal.md`).
- Practice: an invitation to an organization ends after 7 days. An organization can require a second factor before a person joins. GitHub Docs,
  <https://docs.github.com/en/organizations/managing-membership-in-your-organization/inviting-users-to-join-your-organization>
- Practice: MFA for all users, and at least for accounts with high rights. OWASP,
  <https://cheatsheetseries.owasp.org/cheatsheets/Multifactor_Authentication_Cheat_Sheet.html>
- Practice: the address of a workspace can change, and another group can then take the old one. Slack,
  <https://slack.com/help/articles/201663443-Change-your-workspace-or-org-name-and-URL>. For an exam address this is a risk of phishing.
- Practice: a deleted organization stays recoverable for 28 days, by its owner only. Azure DevOps,
  <https://learn.microsoft.com/en-us/azure/devops/organizations/accounts/recover-your-organization?view=azure-devops>

## Weak points of the request

1. Module 2 of the PRD holds four separate risks: Tenant isolation, MFA, object storage, and a public address. One plan would review all of them at once.
2. Object storage has no provider and no code. A logo is the only use of it in this module.
3. Anyone can create a Lembaga with the name of a real school (PO1). Nobody checks it before the first event.
4. Three of the five roles (Operator, Pengajar, Pengawas) have nothing to do before the modules event and question bank exist.
5. The free plan of Resend sends 100 mails a day. Invitations share it with registrations.

## Clarifications

### Session 2026-12-31

- PO1 to PO4 of `docs/prd/portal.md` are the start. PO4 is a proposal that needs the word of the owner.
- Q: Who builds and reviews? → A: the roster of portal-auth: transport Orca; doc author this session; contract, be, and fe `claude:sonnet`; doc and code
  reviewer `codex:gpt-6-luna` high; review cap 5; push and draft PR; no GitHub tracking (user)
- Q: How is the module split? → A: three stages, each with its own plan and PR. Stage 1: create, members, roles, invitation, switch. Stage 2: MFA for the
  Portal. Stage 3: object storage and the logo (user)
- Q: Who must use MFA? → A: every member of a Lembaga, before the data of the Lembaga opens. A participant of an open event does not (user). Built in stage 2
- Q: When does a Lembaga choose its exam address? → A: in the module event, when the domain is known (user)
- Q: Who manages the members? → A: a Pemilik manages every role. An Admin Lembaga manages Operator, Pengajar, and Pengawas only. A Lembaga always keeps one
  Pemilik. This confirms PO4 (user)
- Q: What does the invitation mail say? → A: a neutral text without the name of the Lembaga. The name and the inviter show after the sign-in. BR26 of
  portal-auth stays without an exception (user)
- Q: Who can accept an invitation? → A: only an account with the invited email. A person without an account registers first with that email. The invitation also
  shows on the home page, lives 7 days, can be declined, and can be withdrawn (user)
- Q: Which limits? → A: one account is Pemilik of at most 3 Lembaga. One Lembaga sends at most 20 invitations a day (user; the numbers have no source)
- Q: Which data does a new Lembaga need? → A: name, type (school, campus, course, company, committee, other), and city. NPSN, address, and contact come with the
  request of an event (user)
- Q: Two Lembaga with one name? → A: allowed. The invitation page shows the city, the inviter, and "Belum diperiksa Tim Aksara" (user)
- Q: What happens at a close? → A: only a Pemilik closes, by typing the name. Every Pemilik gets a mail. A Pemilik can reopen it for 30 days. Then it is
  deleted (user)
- Q: A list of Lembaga in Aksara Admin? → A: later, with the approval of events (user)
