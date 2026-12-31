import {
  ageMailSlot,
  ageRegistration,
  countAccounts,
  createAccount,
  DEAD_LINK,
  draft,
  expect,
  fillConfirm,
  heading,
  linkIn,
  mailsTo,
  open,
  register,
  signIn,
  SUBJECTS,
  test,
  waitForMail,
} from "./support.ts";

test("AC1 a new person registers, sets a password from the link, and signs in", async ({
  page,
}) => {
  const person = await createAccount(page);
  await expect(page.getByText("Akun Anda aktif. Silakan masuk.")).toBeVisible();
  await signIn(page, person);
  await expect(heading(page)).toHaveText(`Selamat datang, ${person.name}`);
});

test("AC2 a link of 25 hours ago says that it ended and offers a new registration", async ({
  page,
}) => {
  const person = draft();
  await register(page, person);
  const link = await linkIn(await waitForMail(person.email, SUBJECTS.confirm), "/register/confirm");
  ageRegistration(person.email, "25 hours");

  await open(page, link);
  await expect(page.getByText(DEAD_LINK)).toBeVisible();
  await page.getByRole("link", { name: "Daftar lagi" }).click();
  await expect(page).toHaveURL("/register");
});

test("AC3 the first of two registration links is refused and the second works", async ({
  page,
}) => {
  const person = draft();
  await register(page, person);
  const first = await linkIn(
    await waitForMail(person.email, SUBJECTS.confirm),
    "/register/confirm",
  );
  ageMailSlot(person.email);
  await register(page, person);
  const second = await linkIn(
    await waitForMail(person.email, SUBJECTS.confirm, 2),
    "/register/confirm",
  );
  expect(second).not.toBe(first);

  await open(page, first);
  await expect(page.getByText(DEAD_LINK)).toBeVisible();
  await open(page, second);
  await fillConfirm(page, person.password);
  await expect(page).toHaveURL("/login?reason=confirmed");
});

test("AC4 a known email in capitals gets the same answer, no second account, and a notice mail", async ({
  page,
}) => {
  const person = await createAccount(page);
  ageMailSlot(person.email);

  // `register` expects the answer of a new email.
  await register(page, { name: "Orang Lain", email: person.email.toUpperCase() });
  await waitForMail(person.email, SUBJECTS.exists);
  expect(await mailsTo(person.email)).toHaveLength(2);
  expect(countAccounts(person.email)).toBe(1);

  await signIn(page, person);
  await expect(heading(page)).toHaveText(`Selamat datang, ${person.name}`);
});
