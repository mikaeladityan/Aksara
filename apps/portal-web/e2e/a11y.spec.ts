// Axe on every screen in both themes (FU10). The link page needs a fixed Google identity, so its
// check is in google.spec.ts.
import {
  askReset,
  checkAxe,
  createAccount,
  draft,
  expect,
  linkIn,
  newPerson,
  open,
  register,
  signIn,
  SUBJECTS,
  test,
  waitForMail,
} from "./support.ts";

test("AC1, AC6, AC9, AC27 the public screens pass the accessibility check", async ({ page }) => {
  await open(page, "/login");
  await checkAxe(page, "sign-in");
  await page.getByRole("button", { name: "Masuk", exact: true }).click();
  await expect(page.getByText("Isi password.")).toBeVisible();
  await checkAxe(page, "sign-in with field errors");
  await open(page, "/login?reason=ended");
  await checkAxe(page, "sign-in with a notice");
  await open(page, "/register?reason=google_confirm");
  await checkAxe(page, "registration after Google");

  const person = draft();
  await register(page, person);
  await checkAxe(page, "registration sent");
  await open(page, "/forgot-password");
  await checkAxe(page, "forgot password");
  await askReset(page, person.email);
  await checkAxe(page, "reset asked");

  const mail = await waitForMail(person.email, SUBJECTS.confirm);
  await open(page, await linkIn(mail, "/register/confirm"));
  await checkAxe(page, "confirm registration");
  await open(page, "/register/confirm?token=dead");
  await checkAxe(page, "dead registration link");
  await open(page, "/reset-password?token=dead");
  await checkAxe(page, "dead reset link");
  await open(page, "/no-such-page");
  await checkAxe(page, "error page");
});

test("AC11, AC12 the reset screen passes the accessibility check", async ({ page }) => {
  const person = await createAccount(page);
  await checkAxe(page, "sign-in after the confirmation");
  await askReset(page, person.email);
  const mail = await waitForMail(person.email, SUBJECTS.reset);
  await open(page, await linkIn(mail, "/reset-password"));
  await expect(page.getByRole("button", { name: "Simpan password" })).toBeEnabled();
  await checkAxe(page, "new password");
});

test("AC1, AC21 the signed-in screens pass the accessibility check", async ({ page, browser }) => {
  const person = await createAccount(page);
  await signIn(page, person);
  await checkAxe(page, "home");
  await page.getByRole("button", { name: /^Menu akun/ }).click();
  await expect(page.getByRole("menuitem", { name: "Keluar" })).toBeVisible();
  await checkAxe(page, "account menu");
  await page.keyboard.press("Escape");

  // A second session gives the table a row to end.
  const other = await newPerson(browser);
  await signIn(other, person);
  await other.context().close();
  await open(page, "/account");
  await expect(page.getByText("Sesi ini")).toBeVisible();
  await checkAxe(page, "account");
  await page.getByRole("button", { name: "Ganti password" }).click();
  await expect(page.getByRole("dialog", { name: "Ganti password" })).toBeVisible();
  await checkAxe(page, "password sheet");
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: /^Akhiri sesi di/ }).click();
  await expect(page.getByRole("alertdialog")).toBeVisible();
  await checkAxe(page, "end session question");
});
