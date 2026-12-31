import {
  askReset,
  checkAxe,
  countAccounts,
  createAccount,
  draft,
  expect,
  fillReset,
  forget,
  fillSignIn,
  GOOGLE,
  GOOGLE_EMAILS,
  heading,
  linkIn,
  mailsTo,
  newPassword,
  open,
  sessionCookie,
  signIn,
  signOut,
  SUBJECTS,
  test,
  waitForMail,
  withGoogle,
} from "./support.ts";
import type { Page } from "@playwright/test";

// The identities of `uat_google` are fixed, so these tests run one after another, each from a clean
// database. A second run against these addresses at the same time would break them.
test.describe.configure({ mode: "default" });
test.beforeEach(() => Object.values(GOOGLE_EMAILS).forEach(forget));

const GOOGLE_NAME = "Uji Google";
const HOME = `Selamat datang, ${GOOGLE_NAME}`;
const OTHER =
  "Email ini terhubung ke akun Google lain. Masuk dengan password, atau buat password lewat Lupa password.";

const signUpWithGoogle = async (page: Page) => {
  await open(page, "/login");
  await withGoogle(page, GOOGLE.verified);
  await expect(heading(page)).toHaveText(HOME);
};

/** A password account that has the address of the identity `verified`. */
const passwordAccount = (page: Page, email: string = GOOGLE_EMAILS.verified) =>
  createAccount(page, draft(email));

async function linkWithPassword(page: Page, password: string) {
  await expect(page).toHaveURL(/\/login\/link/);
  await page.getByRole("textbox", { name: "Password" }).fill(password);
  await page.getByRole("button", { name: "Hubungkan dan masuk" }).click();
}

/** A sign-in that is refused: the notice, and no session. */
async function refused(page: Page, label: string, reason: string, text: string) {
  await open(page, "/login");
  await withGoogle(page, label);
  await expect(page).toHaveURL(`/login?reason=${reason}`);
  await expect(page.getByText(text)).toBeVisible();
  expect(await sessionCookie(page)).toBeUndefined();
}

test("AC14 a new email continues with Google to the home page without a mail", async ({ page }) => {
  const started = Date.now();
  await signUpWithGoogle(page);

  // A later mail shows that the worker passed this point.
  await signOut(page);
  await createAccount(page);
  expect(await mailsTo(GOOGLE_EMAILS.verified, undefined, started)).toHaveLength(0);
});

// No `goto` between the two: the sign-in page is still the document of the mail page.
test("AC14, AC17 the Google button works right after a confirmation", async ({ page }) => {
  await createAccount(page);
  await expect(page).toHaveURL("/login?reason=confirmed");
  await withGoogle(page, GOOGLE.verified);
  await expect(heading(page)).toHaveText(HOME);
});

test("AC15 a linked identity with a changed email opens the same account with its old email", async ({
  page,
}) => {
  await signUpWithGoogle(page);
  await signOut(page);

  await withGoogle(page, GOOGLE.changed);
  await expect(heading(page)).toHaveText(HOME);
  await open(page, "/account");
  await expect(
    page.getByRole("definition").filter({ hasText: GOOGLE_EMAILS.verified }),
  ).toBeVisible();
  expect(countAccounts(GOOGLE_EMAILS.changed)).toBe(0);
});

test("AC16 an unverified Google email makes no account and no session", async ({ page }) => {
  await refused(
    page,
    GOOGLE.unverified,
    "google_unverified",
    "Email akun Google ini belum terverifikasi.",
  );
  expect(countAccounts(GOOGLE_EMAILS.unverified)).toBe(0);
});

test("AC17, FU10 an account with a password links after it, and then asks nothing", async ({
  page,
}) => {
  const person = await passwordAccount(page);
  await withGoogle(page, GOOGLE.verified);
  await expect(page).toHaveURL("/login/link");
  await checkAxe(page, "link page");
  await linkWithPassword(page, "salah salah salah");
  await expect(
    page.getByText("Password salah. Setelah 5 kali salah, tunggu 15 menit"),
  ).toBeVisible();
  await linkWithPassword(page, person.password);
  await expect(heading(page)).toHaveText(`Selamat datang, ${person.name}`);

  await signOut(page);
  await withGoogle(page, GOOGLE.verified);
  await expect(heading(page)).toHaveText(`Selamat datang, ${person.name}`);
});

test("AC18 another identity with the email of a Google account without a password is refused", async ({
  page,
}) => {
  await signUpWithGoogle(page);
  await signOut(page);
  await refused(page, GOOGLE.second, "google_other", OTHER);
});

test("AC24 another identity with the email of a linked account is refused", async ({ page }) => {
  const person = await passwordAccount(page);
  await withGoogle(page, GOOGLE.verified);
  await linkWithPassword(page, person.password);
  await signOut(page);
  await refused(page, GOOGLE.second, "google_other", OTHER);
});

test("AC13 an account from Google gets a password, and both ways of sign-in work", async ({
  page,
}) => {
  await signUpWithGoogle(page);
  await signOut(page);
  const asked = Date.now();
  await askReset(page, GOOGLE_EMAILS.verified);
  const mail = await waitForMail(GOOGLE_EMAILS.verified, SUBJECTS.reset, 1, asked);
  await open(page, await linkIn(mail, "/reset-password"));
  const password = newPassword();
  await fillReset(page, password);
  await expect(page).toHaveURL("/login?reason=reset");

  await fillSignIn(page, GOOGLE_EMAILS.verified, password);
  await expect(heading(page)).toHaveText(HOME);
  await signOut(page);
  await withGoogle(page, GOOGLE.verified);
  await expect(heading(page)).toHaveText(HOME);
});

test("AC23 a cancel at Google comes back to the sign-in with a notice", async ({ page }) => {
  await refused(page, GOOGLE.cancel, "google_cancelled", "Masuk dengan Google dibatalkan.");
});

test("AC23 a used Google return opened again says that the time ran out", async ({ page }) => {
  const returned = page.waitForRequest((request) =>
    request.url().includes("/login/google/callback"),
  );
  await signUpWithGoogle(page);
  const callback = (await returned).url();
  await signOut(page);

  // The flow cookie is gone, as after Back in the browser.
  await open(page, callback);
  await expect(page).toHaveURL("/login?reason=link_expired");
  await expect(page.getByText("Waktu habis. Masuk lagi dengan Google.")).toBeVisible();
  expect(await sessionCookie(page)).toBeUndefined();
});

test("AC27 an address that Google does not own registers by mail first, then links", async ({
  page,
}) => {
  const email = GOOGLE_EMAILS.outsider;
  await open(page, "/login");
  await withGoogle(page, GOOGLE.outsider);
  await expect(page).toHaveURL("/register?reason=google_confirm");
  await expect(page.getByText("Email akun Google Anda perlu dikonfirmasi.")).toBeVisible();
  expect(await sessionCookie(page)).toBeUndefined();
  expect(countAccounts(email)).toBe(0);

  const person = await createAccount(page, draft(email));
  await withGoogle(page, GOOGLE.outsider);
  await linkWithPassword(page, person.password);
  await expect(heading(page)).toHaveText(`Selamat datang, ${person.name}`);
  await signOut(page);
  await signIn(page, person);
});
