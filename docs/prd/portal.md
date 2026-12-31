# Portal — Product requirements

Status: `idea`. The owner answered the product questions on 2026-12-30. This page is the input of
`feature-discovery`; each module still needs its own Ready stop. Rows marked **[proposal]** come from the
agent and need the owner's word in that stop.

## Goal

A Lembaga prepares an exam, collects its participants, watches the exam, and publishes checked results,
without help from the Aksara team when it does not want help.

## Who

| Person | Account | Does |
|---|---|---|
| Portal user | One Portal account by email | Joins open events, creates a Lembaga, belongs to several Lembaga |
| Pemilik (owner) | Portal account with this role in a Lembaga | Everything in the Lembaga, also roles, billing, and closing it |
| Admin Lembaga | Portal account with this role | Helps the Pemilik to set up: profile, logo, members, events |
| Operator | Portal account with this role | Participants, registration, sessions, participant cards |
| Pengajar (teacher) | Portal account with this role | Questions, answer key, essay grading, publishing results |
| Pengawas (proctor) | Portal account with this role | Watches a running session, gives extra time |

## Two scopes

One account, two scopes. The same person can use both (ADR 0015).

| Scope | Shows | Access comes from |
|---|---|---|
| Global | Own profile, open events, own registrations and results, "Buat Lembaga" | the Portal account |
| Lembaga | Everything of one Lembaga that the roles allow | the membership in that Lembaga |

## Rules

| ID | Rule | Source |
|---|---|---|
| PO1 | Anyone with a Portal account can create a Lembaga and prepare an event as a draft | owner |
| PO2 | Opening a public registration, or running a paid exam, waits for an approval of the Aksara team. The approval happens in Aksara Admin, with a reason for a refusal | owner |
| PO3 | A Lembaga has five fixed roles: Pemilik, Admin Lembaga, Operator, Pengajar, Pengawas. One member can hold several | owner |
| PO4 | Only a Pemilik gives or removes the roles Pemilik and Admin Lembaga. A Lembaga always keeps one Pemilik | [proposal] |
| PO5 | A participant comes in by one of two paths. **Open event:** a Portal user registers. **Internal exam:** an Operator imports a list; each person gets a participant number and a PIN, and needs no account | owner |
| PO6 | One event uses one path or both. A person counts once per event, also with two paths | [proposal] |
| PO7 | An event has a payment mode for its registration fee: free, manual, or through Aksara. Through Aksara costs a service fee, which the page shows before the organizer picks it | owner |
| PO8 | The first version builds free and manual. In the manual mode the Lembaga receives the money itself, and an Operator marks a participant as paid. The mode "through Aksara" is a later feature with its own design (gateway, refund, payout, tax) | owner |
| PO9 | Question types: one right answer, several right answers or true/false per statement, short answer, and essay. A teacher grades an essay. Questions and options can hold an image | owner |
| PO10 | A participant sees a result only after a Pengajar publishes it. Publishing needs every essay graded | owner |
| PO11 | A correction of a key keeps its history and recalculates every score. After a publish, the participant sees that the score changed | plan, [proposal] for the note |
| PO12 | The logo cascades: event, then Lembaga, then Aksara. A logo never changes a color with a meaning | owner |
| PO13 | Answers, scores, and personal data of an event are deleted one year after the event ends. A recap without names stays | owner |
| PO14 | Before the deletion, the Portal warns and offers a backup file as JSON, CSV, XLSX, or PDF | owner |
| PO15 | The warning shows on the event page from the day the event ends. Mail goes to every Pemilik and Admin Lembaga 30 days and 7 days before the deletion | [proposal] |
| PO16 | A backup holds personal data. Only a Pemilik or Admin Lembaga makes one; it is audited; the worker builds it; the link works for a short time | [proposal] |

## Modules, in build order

| # | Module | Holds | Needs |
|---|---|---|---|
| 1 | [portal-auth](../modules/portal-auth/README.md) | registration, email confirmation, sign-in, password reset, Google, mail | mail |
| 2 | lembaga | Lembaga, members, roles, invitation, profile, logo | 1, object storage |
| 3 | event | event, sessions, participants, import, cards, manual payment, approval in Admin | 2 |
| 4 | question-bank | questions, images, key, packages, import | 2 |
| 5 | results | scoring, essay grading, key correction, publish, report per topic, export | 3, 4, exam |
| 6 | retention | warning, backup file, deletion | 3, 5 |
| 7 | billing | active participants, quota, invoice of the Lembaga | 3, exam |
| 8 | payment-gateway | registration fee through Aksara | 3, own design |

## Before the public launch

The owner decided on 2026-12-31 to build the sign-in without these. Each one blocks real users:

- The consent of a parent before a person under 18 has an account (PP 17/2025 Pasal 9, 21, 22). A lawyer names the way.
- The deletion of an own account (UU 27/2022 Pasal 43).
- The contract with Resend, its plan for the number of mails, and the domain that sends the mail (SPF, DKIM, DMARC). The owner chose Resend on
  2026-12-31; a lawyer checks the transfer to the United States (`docs/conventions/privacy.md` §7).
- The OAuth client of Google with its verified consent page.
- MFA for the roles that see pupil data. It comes with the module `lembaga`.

## Open, for the discovery of the module

- What the Aksara team checks before it approves an event (2, 3).
- Partial scores for a question with several right answers, and the match rule of a short answer (4).
- Decided 2026-12-30: for imported pupils the Lembaga collects the consent (`docs/conventions/privacy.md` §4).
- Consent of a parent for a child who registers alone (1, 3). A lawyer checks this before the launch.
- Domain name of the product, and the reserved names of a subdomain (2).
