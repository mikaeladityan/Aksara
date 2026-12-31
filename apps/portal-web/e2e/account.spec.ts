import {
  ageSessions,
  createAccount,
  ENDED,
  expect,
  newPassword,
  newPerson,
  open,
  signIn,
  test,
} from "./support.ts";

test("AC6 a session without activity for 12 hours shows that it ended", async ({ page }) => {
  const person = await createAccount(page);
  await signIn(page, person);
  ageSessions(person.email, "13 hours");

  await open(page, "/account");
  await expect(page).toHaveURL("/login?reason=ended&redirect=%2Faccount");
  await expect(page.getByText(ENDED)).toBeVisible();
});

test("AC21 a password change in one session ends the other one", async ({ page, browser }) => {
  const person = await createAccount(page);
  const other = await newPerson(browser);
  await signIn(page, person, "/login?redirect=%2Faccount");
  await signIn(other, person, "/login?redirect=%2Faccount");
  await open(page, "/account");
  await expect(page.getByRole("button", { name: /^Akhiri sesi di/ })).toHaveCount(1);

  const password = newPassword();
  await page.getByRole("button", { name: "Ganti password" }).click();
  await page.getByRole("textbox", { name: "Password sekarang" }).fill(person.password);
  await page.getByRole("textbox", { name: "Password baru", exact: true }).fill(password);
  await page.getByRole("textbox", { name: "Ulangi password baru" }).fill(password);
  await page.getByRole("button", { name: "Simpan", exact: true }).click();
  await expect(page.getByText("Password diganti. Sesi lain sudah berakhir.")).toBeVisible();
  await expect(page.getByRole("button", { name: /^Akhiri sesi di/ })).toHaveCount(0);

  await open(other, "/account");
  await expect(other).toHaveURL("/login?reason=ended&redirect=%2Faccount");
  await other.context().close();
  await open(page, "/account");
  await expect(page.getByText("Sesi ini")).toBeVisible();
});

test('AC21 Back to the sign-in asks, and "Buang" drops the password draft', async ({ page }) => {
  const person = await createAccount(page);
  await signIn(page, person, "/login?redirect=%2Faccount");
  await page.getByRole("button", { name: "Ganti password" }).click();
  const sheet = page.getByRole("dialog", { name: "Ganti password" });
  const current = sheet.getByRole("textbox", { name: "Password sekarang" });
  await current.fill("isian yang belum disimpan");

  // The Portal sign-in has one step, so the sign-in is one entry back.
  const question = page.getByRole("alertdialog", { name: "Buang perubahan?" });
  await page.evaluate(() => history.back());
  await question.getByRole("button", { name: "Batal" }).click();
  await expect(page).toHaveURL("/account");
  await expect(current).toHaveValue("isian yang belum disimpan");

  await page.evaluate(() => history.back());
  const loaded = page.waitForEvent("load");
  await question.getByRole("button", { name: "Buang" }).click();
  await loaded;
  await page.waitForLoadState("networkidle");
  await expect(sheet).toHaveCount(0);
  await expect(page).toHaveURL("/account");
  await page.getByRole("button", { name: "Ganti password" }).click();
  await expect(current).toHaveValue("");
});
