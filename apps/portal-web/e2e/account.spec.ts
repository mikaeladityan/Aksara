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
