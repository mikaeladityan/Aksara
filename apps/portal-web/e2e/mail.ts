// The mails of the run, from the HTTP API of Mailpit. Reads only: tests run in parallel, so no test
// clears the inbox.
import { expect } from "@playwright/test";

const MAILPIT = process.env.E2E_MAILPIT_URL ?? "http://127.0.0.1:8025";

export const SUBJECTS = {
  confirm: "Konfirmasi akun Aksara",
  exists: "Akun Aksara Anda sudah ada",
  reset: "Buat password baru Aksara",
  changed: "Password Aksara Anda sudah diganti",
  invitation: "Anda diundang ke sebuah Lembaga di Aksara",
  closed: "Lembaga Anda di Aksara ditutup",
} as const;

type Summary = { ID: string; Subject: string; Created: string };

async function read<T>(path: string): Promise<T> {
  const response = await fetch(`${MAILPIT}/api/v1/${path}`);
  if (!response.ok) throw new Error(`Mailpit answered ${response.status}`);
  return (await response.json()) as T; // reason: the two shapes of the Mailpit API
}

export const checkMailpit = () => read<unknown>("info");

/** The mails of one recipient, newest first. `since` leaves out the earlier ones. */
export async function mailsTo(email: string, subject?: string, since = 0): Promise<Summary[]> {
  const query = encodeURIComponent(`to:"${email}"`);
  const { messages } = await read<{ messages: Summary[] }>(`search?query=${query}&limit=50`);
  return messages.filter(
    (mail) => (!subject || mail.Subject === subject) && Date.parse(mail.Created) >= since,
  );
}

/** Waits until exactly `count` mails of this subject arrived, and returns the newest. */
export async function waitForMail(email: string, subject: string, count = 1, since = 0) {
  await expect
    .poll(async () => (await mailsTo(email, subject, since)).length, {
      message: `mails "${subject}"`,
      timeout: 40_000,
    })
    .toBe(count);
  const [newest] = await mailsTo(email, subject, since);
  return newest!;
}

/** The text of a mail. It can hold a token: never put it into a message of a failure. */
export async function textOf(mail: Summary): Promise<string> {
  return (await read<{ Text: string }>(`message/${mail.ID}`)).Text;
}

/** The link of a mail to one invitation. */
export async function invitationLink(mail: Summary): Promise<string> {
  const link = (await textOf(mail))
    .split(/\s+/)
    .find((word) => URL.parse(word)?.pathname.startsWith("/invitations/"));
  if (!link) throw new Error("the mail has no link to an invitation");
  return link;
}

/** The link of a mail whose path is `path`. */
export async function linkIn(mail: Summary, path: string): Promise<string> {
  const link = (await textOf(mail)).split(/\s+/).find((word) => URL.parse(word)?.pathname === path);
  // The text of a mail holds a token, so the error does not quote it.
  if (!link) throw new Error(`the mail has no link to ${path}`);
  return link;
}
