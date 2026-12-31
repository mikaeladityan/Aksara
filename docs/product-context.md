# Product Context

The canonical product and domain context. Read it before you design, plan, or change anything that
touches the product domain. `AGENTS.md` and the skills own the implementation details.

> **Status (2026-12-30):** written from the owner's business plan (edition 2026-12-29) and the
> approved foundation design. Change it only with the owner's approval.

## Product identity

Aksara is a multi-tenant SaaS for computer-based tests (CBT) and exam events. Customers are
faculties, schools, tutoring centers (bimbel), courses, training institutions, companies, and event
committees. The first market is Surabaya, then East Java.

One workflow joins question preparation, exam monitoring, and the discussion of the results.
"Aksara" may appear in UI text, page titles, and docs. Token and class names stay brand-free (DS-C03).

A capability in this document is not implemented until "Implementation status" says so.

### Two services for customers

| Service | Who operates the exam | Price hypothesis |
|---|---|---|
| Aksara Mandiri | The Lembaga manages participants and runs the sessions | Rp6.500 per active participant |
| Aksara Event | The Aksara team helps with registration, rehearsal, and the exam day | From Rp2.750.000 per event, up to 250 active participants |

**Prices, targets, capacity, and margins are hypotheses.** Never write one as a constant in code,
a test, or UI text. They become configuration or data with an approved design.

## Vocabulary

| Term | UI (Indonesian) | Code | Meaning |
|---|---|---|---|
| Internal Admin | Tim Aksara | `admin`, `Account` | A person of the Aksara team |
| Division | Divisi | `Division` | A unit of the Aksara team, in a tree. It structures the team and never separates customer data |
| Position | Posisi | `Position` | A level of the Aksara team with a rank, for example Manager. It holds no key (ADR 0020) |
| Role | Jabatan | `Role` | One Division with one Position, for example "Keuangan · Manager". It holds the permission keys |
| Account | Akun | `Account` | The login of one Internal Admin. It holds exactly one Role |
| Tenant | Lembaga | `Tenant` | One customer organization and its isolated data |
| Portal user | Pengguna Portal | `portal` | A person who signs in to the Portal |
| Lembaga owner | Pemilik | role | A Portal user with every right in one Lembaga |
| Lembaga admin | Admin Lembaga | role | A Portal user who helps the Pemilik to set up the Lembaga. Never an Internal Admin |
| Operator | Operator | role | A Portal user who manages participants, registration, and sessions |
| Teacher | Pengajar | role | A Portal user who prepares questions, grades essays, and publishes results |
| Proctor | Pengawas | role | A Portal user who watches a running session and gives extra time |
| Member | Anggota | `Member` | A Portal user with one or more roles in a Lembaga |
| Invitation | Undangan | `Invitation` | An open offer to one email to become a Member |
| Participant | Peserta | `Participant` | A person who takes an exam, with a Portal account or with a participant number and a PIN |
| Event | Kegiatan | `Event` | One exam activity with a participant list and a schedule |
| Session | Sesi | `ExamSession` | One time slot of an Event. Never call a login session only "session" in exam code |
| Active participant | Peserta aktif | – | A Participant who started the exam at least once in an Event |
| Answer key | Kunci jawaban | `AnswerKey` | The right answers of a question set |

Never use "Divisi", "Posisi", or "Jabatan" for a part or a user of a Lembaga.

## Identity boundaries

Three identities. Tokens, middleware, permissions, cookies, and tables never mix.

| Domain | Who | Web app | API | Table prefix | Status |
|---|---|---|---|---|---|
| Admin (Aksara Admin) | The Aksara team | `apps/admin-web` | `apps/core-api`, `/admin/*` | `admin_` | API implemented; web planned |
| Portal (Aksara Portal) | Operators, teachers, proctors, committees | `apps/portal-web` | `apps/core-api`, `/portal/*` | `portal_` | Sign-in implemented; the rest has requirements (`docs/prd/portal.md`) |
| Exam (Aksara Ujian) | Participants | `apps/exam-web` | `apps/exam-api`, own database | `exam_` | Requirements written (`docs/prd/exam.md`) |

- An app never imports another app. Each app owns its cookie, session, and navigation.
- An Internal Admin is never a Portal user with extra rights. "Act as" is a later Portal feature: it
  needs its own permission, a reason, a time limit, and an audit of both identities. It never changes a Participant's answer.

## Invariants

These hold in every design. A plan that breaks one needs the owner's written approval.

1. **Tenant isolation.** A Tenant-owned query filters by the Tenant of the session, never of the
   request. Access to another Tenant answers 404 (S09). A subdomain or a URL never grants access.
2. **A confirmed answer is never lost.** The API confirms an answer only after the database commit.
   A resend creates no duplicate.
3. **The server owns the time.** Exam start, remaining time, and end come from the server clock.
4. **A key correction keeps its history** (who, when, before, after) and starts a recalculation of the scores.
5. **One charge per Participant and Event**, from the first start of the exam, repeat sessions included.
6. **Minimum participant data.** Use a participant code when the full name is not needed. An export
   needs its own permission.
7. **Children.** Data of a child is specific personal data and needs the consent of a parent or guardian (UU 27/2022
   Pasal 4 and 25, PP 17/2025, and PP 33/2026 from 2027-01-16). The Lembaga collects the consent for the pupils that it
   imports. `docs/conventions/privacy.md` holds the rules and the open legal questions.
8. **Retention is explicit.** Answers, scores, and personal data of an event are deleted one year after the
   event ends, after a warning and the offer of a backup file (JSON, CSV, XLSX, PDF). A recap without names
   stays. Every table with participant data states its delete path. Audit rows stay 2 years and hold no value of
   participant data (S28).
9. **The exam service runs alone.** During an exam, `exam-api` does not depend on `core-api`. The
   exam package that it receives holds no answer key.
10. **Capacity is proven before it is sold.** A load test comes before each capacity promise.

## Exam lifecycle (target)

```mermaid
flowchart LR
  P[Prepare questions, key, participants] --> L[Publish a locked, versioned package without the key]
  L --> E[exam-api: sign in, answer, submit]
  E --> R[Answers and events return through the outbox]
  R --> S[core-api: score, review, publish results]
  S --> C[Key correction and recalculation]
  C --> S
```

## Later, not now

Automatic essay scoring, video proctoring, and custom integrations wait for a paid request and a
risk review. SSO, a landing page, and server deployment have no plan yet.

## Implementation status

| Capability | Status |
|---|---|
| Internal Admin sign-in, sessions, own password (API) | implemented |
| Division tree, Positions, Roles with permission keys, Accounts (API) | implemented |
| MFA for Internal Admins | planned (foundation) |
| Portal: registration by mail link, sign-in, password reset, Google, own account | implemented. The public launch waits for its blockers (`docs/prd/portal.md`) |
| Object storage | planned (foundation) |
| `apps/admin-web` screens | planned (foundation) |
| The rest of the Portal, Exam, billing | requirements written, design open (`docs/prd/`) |
