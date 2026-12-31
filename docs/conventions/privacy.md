# Privacy

How this product treats personal data. **It is not legal advice. A lawyer confirms each row marked [L] before the first real
participant.** Checked 2026-12-30.

## 1. Law

| Source | What it asks | State of our check |
|---|---|---|
| UU 27/2022, Pasal 4 | Data of a child is *specific* personal data, like health and finance | read at <https://pasal.id/peraturan/uu/uu-no-27-tahun-2022/pasal-4> |
| Pasal 25 | A child's data needs the consent of a parent or guardian | read, same site |
| Pasal 30, 32 | Correct data, and give access to it, within 3 × 24 hours after the request | read |
| Pasal 40 | Stop the processing within 3 × 24 hours after a withdrawal of consent | read |
| Pasal 43 | Delete data that the purpose no longer needs, on withdrawal, or on request | read |
| Pasal 46 | Report a failure of the protection within 3 × 24 hours to the persons and to the agency: which data, when and how, and what is done. In some cases also to the public | read |
| PP 33/2026 | Implements UU 27/2022. In force on 2027-01-16 | date confirmed by two law firms; **articles not read at an official source** [L] |
| PP 17/2025 | Protection of children in electronic systems. Pasal 9: consent of a parent before the use. Pasal 21: age steps for an account. Pasal 22: an age check that fits the risk | read on 2026-12-31 at <https://jdih.komdigi.go.id/produk_hukum/unduh/id/965/t/peraturan+pemerintah+nomor+17+tahun+2025>; the meaning for us [L] |

Read a law at an official source (`jdih.*.go.id`, `peraturan.bpk.go.id`) before a design depends on one article.

## 2. Classes

| Class | Examples | Rules |
|---|---|---|
| Child and exam data | name, participant number, school, answers, scores of a participant | the strictest rules here. Treat every participant as a child, because we do not ask the age |
| Account data | name and email of a Portal user or an Internal Admin | no URL, no log (FS11, S03) |
| Secret | password hash, PIN hash, MFA secret, key | never in an answer, a log, or an export |
| Operational | ids, counts, times, status | free inside the team |

## 3. Register

Each module README names its rows; this table collects them. A table with personal data without a row here fails the design review.

| Data | Purpose | Kept | Who receives it |
|---|---|---|---|
| Admin Account | operate the platform | while the person works here; the audit history 2 years | Internal Admins |
| Participant, answers, scores | run and score the exam | 1 year after the event ends (PO13), then a recap without names | the Lembaga; the participant after publishing (PO10) |
| Import file and wrong rows | load participants | 7 days | the uploader's Lembaga |
| Consent record | prove the consent | as long as the participant data, plus the time a lawyer names [L] | the Lembaga |
| Portal account: name, email, Google `sub` | sign-in and contact | until the account is deleted (no screen for it yet) | Resend gets the email address and the text of the mail |
| Open Portal registration: name, email | send the confirmation link | 7 days | Resend gets the email address and the text of the mail |
| Hash of an email that asked for a mail | limit the mails | 1 day | nobody |
| Membership of a Lembaga: account, roles, date | work in a Lembaga | until the person leaves, or 30 days after the Lembaga closes | the Pemilik and the Admin Lembaga see name and email |
| Email of an invited person | send and match the invitation | 7 days after the invitation ends, up to a day longer; up to 48 hours in the store of the idempotency keys | the Pemilik and the Admin Lembaga; Resend gets the email address and the text of the mail |
| Reason of a change of rights, which can hold a name | explain an audit row | 2 years | nobody |
| Request log | find errors and attacks | 90 days [L] | the operations team |

## 4. Consent for imported pupils (owner, 2026-12-30) [L]

The Lembaga collects the consent of the parents. At the import, a person of the Lembaga confirms a text such as "Kami sudah
memiliki persetujuan orang tua atau wali untuk setiap peserta di file ini." Aksara stores who confirmed, when, the version of the text,
and the import. Without the confirmation, "Proses" stays off. A person who registers alone in the Portal is not asked for the age. PP 17/2025 Pasal 9 and 21 ask for the consent of a parent below 18 years, so this
blocks the public launch (`docs/prd/portal.md`).

A withdrawal stops the processing of that participant within 3 × 24 hours: no new session, no new score, hidden from lists, then
deleted. The Lembaga does this itself on the participant page.

## 5. Requests of a person

The Lembaga answers, because it knows the person. Aksara gives it the tools; the retention module builds them:
find one person in all events, export the data of that person, correct it, delete it. Each step writes an audit row without the values (S28).
A request that reaches Aksara goes to the Lembaga on the same day. The clock of 3 × 24 hours is already running.

## 6. When data leaks

A leak is also a loss of access or a wrong change. Start when somebody suspects it, not when it is proven.

1. **Hour 0.** Write down the time and who found it. One person leads. Tell the owner.
2. **Stop it.** Revoke the sessions, the key, or the access. Do not delete a log, and do not reinstall a server.
3. **Keep the evidence.** Copy the request log, the audit rows, and the database log to another place.
4. **Measure.** Which Tenants, which persons, which fields, since when. `request_id` joins the logs and the audit.
5. **Before hour 72.** Tell each affected Lembaga, the persons, and the agency (Pasal 46): which data, when and how, what we do, what the
   person can do, and one contact. A lawyer reads it first; a late lawyer does not stop the clock.
6. **After.** Write the cause and the fix. The rule goes to `docs/lessons/`.

Before the first customer, the owner fills in: the lead, the deputy, the lawyer, the address of the agency, and the text of the notice.

## 7. Open, for the owner and a lawyer

- Is the Lembaga the controller and Aksara the processor? The contract with a Lembaga depends on it.
- Who is the data protection officer, and in which country is the data hosted?
- Does the self-assessment of risks for children (Permen Komdigi 9/2026) apply, and by which date?
- May deleted data stay in the backups for up to 30 days?
- Resend sends our mails. It stores the account data and the mail logs in the United States, also for the region Tokyo
  (<https://resend.com/docs/dashboard/domains/regions>), and keeps the mails for 30 days. The address can belong to a child. Which basis does
  UU 27/2022 ask for this transfer, and which contract with Resend? [L]
- A deleted account stays in the mail log of Resend for up to 30 days. Does this fit Pasal 43? [L]
