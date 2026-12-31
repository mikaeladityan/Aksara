import {
  ageMailSlot,
  ageReset,
  askReset,
  CHECK_EMAIL,
  createAccount,
  DEAD_LINK,
  ENDED,
  expect,
  fillReset,
  linkIn,
  mailsTo,
  newEmail,
  newPassword,
  newPerson,
  open,
  signIn,
  SUBJECTS,
  test,
  waitForMail,
} from "./support.ts";

const resetLink = async (email: string, count = 1) =>
  linkIn(await waitForMail(email, SUBJECTS.reset, count), "/reset-password");

test("AC9 a known and an unknown email read the same text, and only the known one gets a mail", async ({
  page,
}) => {
  const person = await createAccount(page);
  const unknown = newEmail();
  // The unknown one first: the mail of the known one then shows that the work is done.
  await askReset(page, unknown);
  const text = await page.getByRole("status").innerText();
  await askReset(page, person.email);
  await expect(page.getByRole("status")).toHaveText(text);
  expect(text).toBe(CHECK_EMAIL);

  await waitForMail(person.email, SUBJECTS.reset);
  expect(await mailsTo(unknown)).toHaveLength(0);
});

test("AC10 the first of two reset links is refused, the second works, and ends after 30 minutes", async ({
  page,
}) => {
  const person = await createAccount(page);
  await askReset(page, person.email);
  const first = await resetLink(person.email);
  ageMailSlot(person.email);
  await askReset(page, person.email);
  const second = await resetLink(person.email, 2);

  await open(page, first);
  await expect(page.getByText(DEAD_LINK)).toBeVisible();
  ageReset(person.email, "29 minutes");
  await open(page, second);
  await expect(page.getByRole("button", { name: "Simpan password" })).toBeEnabled();
  ageReset(person.email, "2 minutes");
  await open(page, second);
  await expect(page.getByText(DEAD_LINK)).toBeVisible();
});

test("AC11 a scanned link still works, and a second save is refused", async ({ page }) => {
  const person = await createAccount(page);
  await askReset(page, person.email);
  const link = await resetLink(person.email);
  // A mail scanner reads the page and runs no script.
  expect((await page.request.get(link)).ok()).toBe(true);

  const late = await page.context().newPage();
  await open(late, link);
  await open(page, link);
  await fillReset(page, newPassword());
  await expect(page).toHaveURL("/login?reason=reset");

  await fillReset(late, newPassword());
  await expect(late.getByText(DEAD_LINK)).toBeVisible();
});

test("AC12 a finished reset ends both sessions, sends a notice, and opens the sign-in", async ({
  page,
  browser,
}) => {
  const person = await createAccount(page);
  const first = await newPerson(browser);
  const second = await newPerson(browser);
  await signIn(first, person);
  await signIn(second, person);

  await askReset(page, person.email);
  await open(page, await resetLink(person.email));
  const password = newPassword();
  await fillReset(page, password);
  await expect(page).toHaveURL("/login?reason=reset");
  await expect(page.getByText("Password sudah diganti. Silakan masuk lagi.")).toBeVisible();
  await waitForMail(person.email, SUBJECTS.changed);

  for (const other of [first, second]) {
    await open(other, "/account");
    await expect(other).toHaveURL("/login?reason=ended&redirect=%2Faccount");
    await expect(other.getByText(ENDED)).toBeVisible();
    await other.context().close();
  }
  await signIn(page, { ...person, password });
});

test("AC19 the fourth reset request of an hour shows the same answer and sends nothing", async ({
  page,
}) => {
  const person = await createAccount(page);
  for (const count of [1, 2, 3]) {
    await askReset(page, person.email);
    await waitForMail(person.email, SUBJECTS.reset, count);
    ageMailSlot(person.email);
  }
  await askReset(page, person.email);

  // A later mail of another person shows that the worker passed this point.
  const other = await createAccount(page);
  await askReset(page, other.email);
  await waitForMail(other.email, SUBJECTS.reset);
  expect(await mailsTo(person.email, SUBJECTS.reset)).toHaveLength(3);
});

test("AC26 a double click sends one mail, and a request 61 seconds later a new one", async ({
  page,
}) => {
  const person = await createAccount(page);
  await open(page, "/forgot-password");
  await page.getByRole("textbox", { name: "Email" }).fill(person.email);
  await page.getByRole("button", { name: "Kirim tautan" }).dblclick();
  await expect(page.getByText(CHECK_EMAIL)).toBeVisible();
  await waitForMail(person.email, SUBJECTS.reset);

  ageMailSlot(person.email);
  await askReset(page, person.email);
  // Exactly two: a second mail of the double click makes three.
  await waitForMail(person.email, SUBJECTS.reset, 2);
});
