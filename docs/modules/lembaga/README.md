# Lembaga

Status: stage 1 implemented ([2026-12-31-lembaga](../../plans/2026-12-31-lembaga.md))
Owner modules: backend `apps/core-api/src/modules/portal/` with the new module `tenants` (ADR 0006), frontend `apps/portal-web` with the new feature `tenants`
Docs: [ui](ui.md), [api](api.md), [data](data.md), [flow](flow.md), [ADR 0022](../../architecture/0022-own-rows-across-tenants.md)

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
- **Conflict:** no mail holds text that a visitor typed (portal-auth BR25). An invitation wants to name the Lembaga, and its Pemilik typed that name.
- **Open before this module:** the domain of the product, so also the subdomain of a Lembaga (ADR 0016, `docs/prd/portal.md`).
- Practice: an invitation to an organization ends after 7 days. An organization can require a second factor before a person joins. GitHub Docs,
  <https://docs.github.com/en/organizations/managing-membership-in-your-organization/inviting-users-to-join-your-organization>
- Practice: MFA for all users, and at least for accounts with high rights. OWASP,
  <https://cheatsheetseries.owasp.org/cheatsheets/Multifactor_Authentication_Cheat_Sheet.html>
- Practice: the address of a workspace can change, and another group can then take the old one. Slack,
  <https://slack.com/help/articles/201663443-Change-your-workspace-or-org-name-and-URL>. For an exam address this is a risk of phishing.
- Practice: a deleted organization stays recoverable for 28 days, by its owner only. Azure DevOps,
  <https://learn.microsoft.com/en-us/azure/devops/organizations/accounts/recover-your-organization?view=azure-devops>

- **Recommendation:** a module `portal/tenants` that owns the Lembaga, the members, and the invitations. It reuses the mail, the sessions, and the audit. The one
  new idea is a read policy for own rows (ADR 0022), because ADR 0019 shows one Lembaga only.

## Weak points of the request

1. Module 2 of the PRD holds four separate risks: Tenant isolation, MFA, object storage, and a public address. One plan would review all of them at once.
2. Object storage has no provider and no code. A logo is the only use of it in this module.
3. Anyone can create a Lembaga with the name of a real school (PO1). Nobody checks it before the first event.
4. Three of the five roles (Operator, Pengajar, Pengawas) have nothing to do before the modules event and question bank exist.
5. The free plan of Resend sends 100 mails a day. Invitations share it with registrations.

## Actors and permissions

The API checks a key, never the name of a role (ADR 0015). The registry gets a list of Portal keys next to the Admin keys. An Admin Role never
holds a Portal key, and the other way round (S20). The code maps the roles to these keys:

| Key | Pemilik | Admin Lembaga | Operator, Pengajar, Pengawas |
|---|---|---|---|
| `tenants:write` | yes | yes | no |
| `tenants:close` | yes | no | no |
| `members:read` | yes | yes | no |
| `members:write` | yes | yes | no |
| `members:admin` | yes | no | no |

No key has a reference to another module. The choice of a city is open to every signed-in Portal user: it holds no private data.

| Actor | Can | Scope (S05) | Status |
|---|---|---|---|
| Portal user | Create a Lembaga; see, accept, and decline own invitations; switch between own Lembaga; leave a Lembaga | own account | implemented |
| Pemilik | Everything of an Admin Lembaga; give and take every role; close and reopen the Lembaga | own Lembaga | implemented |
| Admin Lembaga | Edit the profile; see the members; invite, change, and remove Operator, Pengajar, and Pengawas | own Lembaga | implemented |
| Operator, Pengajar, Pengawas | Open the Lembaga; see its name and the own roles | own Lembaga | implemented |

## Personal data

| Data | Purpose | Kept | Who receives it |
|---|---|---|---|
| Membership: account, roles, date | work in a Lembaga | until the person leaves, or the Lembaga is deleted | the Pemilik and the Admin Lembaga see name and email |
| Email of an invited person | send and match the invitation | until 7 days after the invitation ends, up to a day longer by the daily job; up to 48 hours in the store of the idempotency keys | the Pemilik and the Admin Lembaga; Resend gets the address and the text of the mail |
| A reason that a person typed, which can hold a name | explain a change of rights in the audit row | 2 years | nobody in stage 1; the screen asks not to type a name or an email |

## Known limits

- A Pemilik can make a member a Pemilik without asking, and then leave. The member then cannot leave, and one of the three seats stays taken until 30 days after a close. The
  owner accepted this on 2027-01-01. Look again when it happens: ask the new Pemilik first, or send a mail.

## Scope

In scope (stage 1):
- Create, edit, switch, close, and reopen a Lembaga.
- Members with the five fixed roles, and invitations by mail.
- The first Tenant tables with row level security.

Release order: no module stores pupil data in a Lembaga before stage 2 (MFA) is live.

Out of scope:
- MFA for the Portal: stage 2. Object storage and the logo: stage 3.
- The exam address, NPSN, address, and contact: module event.
- A list of Lembaga and a freeze in Aksara Admin: with the approval of events.
- Custom roles (ADR 0015).

## Business rules

| ID | Rule | Enforced in | Status |
|---|---|---|---|
| BR1 | A signed-in Portal user creates a Lembaga with a name (3 to 100 characters), a type, and a city. The creator becomes its Pemilik | service, DB | implemented |
| BR2 | One account is Pemilik of at most 3 Lembaga. A closed Lembaga counts until it is deleted. The rule also holds when a role or an invitation gives Pemilik | service | implemented |
| BR3 | Two Lembaga can have the same name | – | implemented |
| BR4 | A member holds one or more of the five roles: Pemilik, Admin Lembaga, Operator, Pengajar, Pengawas | DB | implemented |
| BR5 | A Pemilik manages every member. An Admin Lembaga manages only members and invitations without the role Pemilik or Admin Lembaga, and never gives those two roles | service | implemented |
| BR6 | A Lembaga always keeps at least one Pemilik | service, DB | implemented |
| BR7 | An invitation names one email and one or more roles that the inviter may give | service | implemented |
| BR8 | One Lembaga sends at most 20 invitation mails in 24 hours. A repeated mail counts | service | implemented |
| BR9 | An email has at most one open invitation per Lembaga. An email of a member is refused. The answer never tells whether the email has a Portal account | service, DB | implemented |
| BR10 | The invitation mail is neutral: it names neither the Lembaga nor the inviter | service | implemented |
| BR11 | Only an account with the invited email sees, accepts, or declines the invitation. For every other account it does not exist | service | implemented |
| BR12 | An invitation ends after 7 days, at an accept, at a decline, or at a withdrawal. An ended one gives no access | service | implemented |
| BR13 | The invitation shows the name, the type, the city, the inviter, the roles, and "Belum diperiksa Tim Aksara" | screen | implemented |
| BR14 | When the inviter leaves, is removed, or loses the right to give the roles, the open invitations of that person end | service | implemented |
| BR15 | The session holds the active Lembaga. A new sign-in opens the Lembaga that the person opened last, when the membership still exists | service | implemented |
| BR16 | Each request reads the membership and the roles again. A removal or a change of a role applies to the next request | service | implemented |
| BR17 | Only a Pemilik and an Admin Lembaga read the member list | service | implemented |
| BR18 | A member can leave a Lembaga. BR6 also holds here | service | implemented |
| BR19 | A Pemilik and an Admin Lembaga edit the name, the type, and the city | service | implemented |
| BR20 | Only a Pemilik closes a Lembaga, and types its name first. Every Pemilik gets a mail. Its open invitations end, and nobody can open the Lembaga | service | implemented |
| BR21 | A Pemilik can reopen a closed Lembaga for 30 days. After that the worker deletes it with its memberships and invitations | service, job | implemented |
| BR22 | Nobody reads or changes data of a Lembaga without a membership in it. The answer is 404 | service, RLS | implemented |
| BR23 | Each change of a Lembaga, a member, or an invitation writes an audit row without an email or a name | service | implemented |
| BR24 | An edit of the profile or of the roles sends the `version` that the person read. An old one is refused | service | implemented |
| BR25 | A change of roles, a removal of a member, and a close need a reason of 5 to 500 characters without an `@`. The audit row keeps it | service | implemented |

## Acceptance criteria

| ID | Given / when / then | Rules | Screen | Covered by |
|---|---|---|---|---|
| AC1 | Given Budi without a Lembaga, when Budi creates "Bimbel Cerdas" (Bimbel, Kota Surabaya), then it opens and Budi is its Pemilik | BR1, BR15 | `/` | HTTP test, UAT |
| AC2 | Given Budi is Pemilik of 3 Lembaga, one of them closed, when Budi creates another, then it is refused with the limit | BR2 | `/` | HTTP test, UAT |
| AC3 | Given "SMAN 5 Surabaya" exists, when another account creates the same name, then both exist, and neither account sees the other Lembaga | BR3, BR22 | `/` | HTTP test, UAT |
| AC4 | Given a Pemilik, when they invite sari@example.test as Pengajar, then Sari gets a mail without the name of the Lembaga | BR7, BR10 | `/lembaga/members` | HTTP test, UAT |
| AC5 | Given Sari has no account, when Sari registers with the invited email and signs in, then the invitation shows on the home page | BR11 | `/` | HTTP test, UAT |
| AC6 | Given the invitation, when Sari opens it, then the page shows name, type, city, inviter, roles, and "Belum diperiksa Tim Aksara" | BR13 | `/invitations/[id]` | HTTP test, UAT |
| AC7 | Given the invitation, when Sari accepts, then Sari is a member with the role Pengajar and sees no page "Anggota" | BR4, BR17 | `/invitations/[id]` | HTTP test, UAT |
| AC8 | Given an invitation of 8 days ago, when Sari accepts, then it is refused and Sari is no member | BR12 | `/invitations/[id]` | HTTP test, UAT |
| AC9 | Given an Admin Lembaga, when they try to give the role Admin Lembaga or to remove a Pemilik, then it is refused | BR5 | `/lembaga/members` | HTTP test, UAT |
| AC10 | Given one Pemilik, when that person leaves or gives up the role, then it is refused | BR6, BR18 | `/lembaga` | HTTP test, UAT |
| AC11 | Given 20 invitation mails in the last 24 hours, when a Pemilik sends one more, then it is refused with the time to wait | BR8 | `/lembaga/members` | HTTP test, UAT |
| AC12 | Given Sari has the Lembaga open, when a Pemilik removes Sari, then the next request of Sari shows no data of the Lembaga | BR16 | `/lembaga` | HTTP test, UAT |
| AC13 | Given a member of two Lembaga, when they switch, then only data of the chosen one shows, also after the next sign-in | BR15 | `/` | HTTP test, UAT |
| AC14 | Given a Pemilik, when they close the Lembaga with the right name, then every Pemilik gets a mail and no member can open it | BR20 | `/lembaga` | HTTP test, UAT |
| AC15 | Given a Lembaga closed 29 days ago, when a Pemilik reopens it, then the members can work again. The old invitations stay ended | BR20, BR21 | `/` | HTTP test, UAT |
| AC16 | Given a Lembaga closed 31 days ago, when the job has run, then the Lembaga, its memberships, and its invitations are gone | BR21 | - | HTTP test |
| AC17 | Given two people edit the profile from the same read, when both save, then the second one is asked to load again | BR19, BR24 | `/lembaga` | HTTP test, UAT |
| AC18 | Given an open invitation, when a Pemilik withdraws it or Sari declines it, then an accept is refused | BR12 | `/invitations/[id]` | HTTP test, UAT |
| AC19 | Given an Admin Lembaga with an open invitation, when a Pemilik removes that person, then the invitation gives no access | BR14 | `/invitations/[id]` | HTTP test, UAT |
| AC20 | Given sari@example.test is a member or has an open invitation, when somebody invites that email again, then it is refused | BR9 | `/lembaga/members` | HTTP test, UAT |
| AC21 | Given a Pemilik, when they remove Sari without a reason, then it is refused and Sari stays a member | BR25 | `/lembaga/members` | HTTP test, UAT |
| AC22 | Given Budi changes a role in "Bimbel Cerdas", when the change is saved, then one audit row holds the ids, the roles before and after, and no email | BR23 | - | HTTP test |

## Abuse cases

| ID | Case | Attack | Expected result | Rule | Test | Status |
|---|---|---|---|---|---|---|
| AB1 | Cross-Tenant read | A member of Lembaga B calls an id of Lembaga A | 404; row level security also hides the row | BR22, S09, D16 | `another_tenant_is_404_and_invisible` | implemented |
| AB2 | Tenant in the request | A client sends a Lembaga id in a header, a body, or a query to read another one | It is ignored or refused; the session decides | S09 | `a_tenant_in_the_request_never_selects_one` | implemented |
| AB3 | Own promotion | An Admin Lembaga gives itself the role Pemilik, or invites a second own email as Pemilik | 403; nothing changes | BR5, S14 | `an_admin_cannot_give_or_reach_a_high_role` | implemented |
| AB4 | Forwarded invitation | Another account opens the link of an invitation | 404 | BR11 | `an_invitation_of_another_email_is_404` | implemented |
| AB5 | Last Pemilik race | Two Pemilik remove each other, or both leave, at the same moment | One succeeds; one Pemilik stays | BR6, D14 | `two_owners_cannot_leave_together` | implemented |
| AB6 | Double accept | Ten parallel accepts, or an accept against a withdrawal | One membership, or none; never both states | BR12, D12 | `parallel_accepts_make_one_member` | implemented |
| AB7 | Limit race | Parallel creates at 2 Lembaga, and parallel invitations at 19 mails | At most 3 and 20 | BR2, BR8 | `parallel_requests_keep_both_limits` | implemented |
| AB8 | Account search | Somebody invites many emails to learn who has an account | The same answer for each email; the daily limit holds | BR9 | `an_invite_answers_the_same_for_every_email` | implemented |
| AB9 | Text in a mail | A Lembaga is named "Hadiah: evil.example" | The mail does not hold the name | BR10 | `the_invitation_mail_holds_no_typed_text` | implemented |
| AB10 | Old rights | A removed member uses an open tab or an old session | 409 `no_active_tenant`, 404, or 403 at the next request | BR16 | `a_removed_member_loses_access_at_once` | implemented |
| AB11 | Hijacked Pemilik | A thief closes the Lembaga | Every Pemilik gets a mail; the data stays 30 days | BR20, BR21 | `a_close_mails_every_owner_and_keeps_the_data` | implemented |
| AB12 | Second tab | A person switches to Lembaga B in one tab, and sends the open form of Lembaga A in the other | 409 `tenant_changed`; nothing changes in B | S09 | `a_request_for_another_active_tenant_is_refused` | implemented |
| AB13 | Mail flood | Many Lembaga invite the same address again and again | At most 3 mails an hour reach one address; the answers do not change | S15 | `one_address_gets_a_bounded_number_of_mails` | implemented |
| AB14 | Own rows only | An account reads members or invitations of others through the policy of ADR 0022 | No row, also without the filter in the query | D16 | `the_account_policy_shows_own_rows_only` | implemented |
| AB15 | Close against work | A close runs while an invitation, an accept, or a change of roles waits | The late one gets 404 and changes nothing | D14 | `a_close_beats_every_waiting_write` | implemented |
| AB16 | Deletion against a reopen | The job and a reopen run at the same moment on day 30 | Either open with all members, or gone; never half | D14, J03 | `a_reopen_and_the_deletion_never_mix` | implemented |
| AB17 | Repeated close | A close is sent twice, one after the other and in parallel | The first gives 204. A later one gives 409 `no_active_tenant`, because the close cleared the session. A parallel one that waited gives 404 `not_a_member`. Each Pemilik gets one mail, and one audit row exists | S11, J03 | `a_repeated_close_sends_one_mail_per_owner` | implemented |

## SOP decisions

| Rule | Decision | Reason |
|---|---|---|
| S09, D16 | The session holds the Lembaga. `PUT /portal/me/active-tenant` is the one request that names one, and it checks the membership | ADR 0015, ADR 0022 |
| S09 | `X-Expected-Tenant` can refuse a request, never choose a Lembaga | All tabs share one session (AB12) |
| D11 | `tenants` hard after 30 days closed; members hard; invitations hard after 7 days | [data.md](data.md#delete-strategy-d11) |
| D13 | A deferred trigger for BR6, a unique seat for BR2 | A service check alone loses a race |
| D10, FD04 | Members and invitations are `paged`, 20 rows, without a search | user; a search on names comes when a Lembaga needs it |
| S11 | `Idempotency-Key` on create, invite, and send again. Accept, decline, leave, and close need none: each changes a state once under the lock of the Lembaga, and a replay gets 404 or 409 without a second effect (AB6, AB17) | Two Lembaga may share a name, and a mail is an external effect |
| S11 | The stored request hash holds the active Lembaga. The same key in another Lembaga is refused, and never answers with the data of the first one | The key belongs to one account across Lembaga |
| S14 | A reason for a change of roles, a removal, and a close. Nobody removes the own membership with this action | user (BR25) |
| S15 | The slot of one address (60 seconds, 3 an hour) and a limit per client address on invite and send again | AB13; the numbers of portal-auth BR21 |
| S22 | At most 100 rows for the two lists of an account | A person with more needs another screen |
| A03 | `tenants` calls portal-auth, never the other way | No circle between two modules |
| J02, J03 | Both mails go through the outbox and leave at most once | as portal-auth |

## Coverage

| # | Category | Status | Source |
|---|---|---|---|
| C1 | Problem and outcome | Clear | `docs/prd/portal.md`, module 2 |
| C2 | Actors, permissions, Tenant scope | Clear | ADR 0015, ADR 0019, user |
| C3 | Scope and non-goals | Clear | user (three stages) |
| C4 | Rules and examples | Clear | BR1–BR25, AC1–AC22 |
| C5 | Data, lifecycle, delete strategy | Clear | BR12, BR20, BR21; the strategy per table comes with `data.md` |
| C6 | States and transitions | Clear | Lembaga: open, closed, deleted. Invitation: open, then accepted, declined, withdrawn, or expired |
| C7 | UX flow and list mode | Clear | user: last Lembaga first, member list `paged` |
| C8 | Edge, failure, and abuse cases | Clear | AB1–AB17 |
| C9 | Integrations and background work | Clear | mail through the outbox (portal-auth); the deletion job |
| C10 | Non-functional, privacy, compliance | Clear | Personal data; no pupil data in this module |
| C11 | Impact on modules and the contract | Clear | Portal session, shell, permission registry, mail jobs |
| C12 | Terminology | Clear | "Anggota" and "Undangan", accepted by the user |
| C13 | Completion signal | Clear | AC1–AC22 in the UAT |

## Clarifications

### Session 2026-12-31

- Design: no question was open. The design adds AB12 to AB17 and the guard against a second tab. The start bundle shows them.
- PO1 to PO4 of `docs/prd/portal.md` are the start. PO4 is a proposal that needs the word of the owner.
- Q: Who builds and reviews? → A: the roster of portal-auth: transport Orca; doc author this session; contract, be, and fe `claude:sonnet`; doc and code
  reviewer `codex:gpt-6-luna` high; review cap 5; push and draft PR; no GitHub tracking (user)
- Q: How is the module split? → A: three stages, each with its own plan and PR. Stage 1: create, members, roles, invitation, switch. Stage 2: MFA for the
  Portal. Stage 3: object storage and the logo (user)
- Q: Who must use MFA? → A: every member of a Lembaga, before the data of the Lembaga opens. A participant of an open event does not (user). Built in stage 2
- Q: When does a Lembaga choose its exam address? → A: in the module event, when the domain is known (user)
- Q: Who manages the members? → A: a Pemilik manages every role. An Admin Lembaga manages Operator, Pengajar, and Pengawas only. A Lembaga always keeps one
  Pemilik. This confirms PO4 (user)
- Q: What does the invitation mail say? → A: a neutral text without the name of the Lembaga. The name and the inviter show after the sign-in. BR25 of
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
- Q: Which page opens after the sign-in? → A: the Lembaga that the person opened last. A person without one sees the home page with invitations and "Buat
  Lembaga" (user)
- Q: Who sees the members and their emails? → A: a Pemilik and an Admin Lembaga only (user)
- Q: List mode of the members? → A: `paged` (user)
- Q: How is the city filled in? → A: a choice from the list of regencies and cities. The design names the official source (user)
- Q, 2027-01-01: May a Pemilik give the role Pemilik without the consent of the member (security finding F6)? → A: yes for now, as a known limit (user)
- Q, 2027-01-01: What about an email in a reason (security finding F2)? → A: refuse an `@`, and ask on the screen not to type a name or an email (user)
- ASSUMPTION: The number of a Pemilik counts closed Lembaga too, until they are deleted → BR2.
- ASSUMPTION: The removal of a member, or the loss of the right to invite, withdraws the open invitations of that person → BR14.
- ASSUMPTION: An ended invitation is deleted 7 days after its end → Personal data.
- ASSUMPTION: Every member can leave. The last Pemilik cannot → BR18.
- ASSUMPTION: The deletion after a close removes the Lembaga, its memberships, and its invitations. The audit rows stay 2 years → BR21.
- ASSUMPTION: A change of roles, a removal, and a close need a reason, as rule S14 asks → BR25.
- ASSUMPTION: Stage 1 and stage 2 are both done before the first module with pupil data → Scope.

## Ready

Ready: 2026-12-31, user — the Definition of Ready holds. The user accepted the seven ASSUMPTION rows and the terms "Anggota" and "Undangan".
