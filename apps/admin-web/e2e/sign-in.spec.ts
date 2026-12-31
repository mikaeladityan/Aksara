import type { Page } from "@playwright/test";
import {
  createAccount,
  expect,
  fillPasswordStep,
  fillSignIn,
  newPassword,
  newPerson,
  open,
  readAdmin,
  readyAccount,
  resetPassword,
  revokeSessions,
  showKey,
  signIn,
  signOut,
  submitCode,
  test,
} from "./support.ts";

const ENDED = "Sesi Anda berakhir. Silakan masuk lagi.";

test("AC10 the seeded admin signs in and sees the home page", async ({ page }, info) => {
  // Two projects with one TOTP secret would send one code twice.
  test.skip(info.project.name !== "desktop", "the seeded admin signs in once");
  const admin = readAdmin();
  await open(page, "/login");
  await fillSignIn(page, admin.email, admin.password);
  await submitCode(page, admin.secret, page.getByRole("button", { name: "Verifikasi" }));
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Selamat datang, UAT Admin");
});

test("AC1 an empty or wrong sign-in stays on the page with its text", async ({ page }) => {
  let posts = 0;
  page.on("request", (request) => {
    if (request.method() === "POST") posts += 1;
  });
  await open(page, "/login");
  await page.getByRole("button", { name: "Masuk" }).click();
  await expect(page.getByText("Isi email yang benar, contohnya nama@email.com.")).toBeVisible();
  await expect(page.getByText("Isi password.")).toBeVisible();
  expect(posts).toBe(0);

  const account = await createAccount();
  await fillSignIn(page, account.email, "salah salah salah");
  await expect(page.getByText("Email atau password salah.")).toBeVisible();
  await expect(page).toHaveURL("/login");
});

test("AC6 no session: a protected page leads to the sign-in and back", async ({
  page,
  browser,
}) => {
  const account = await readyAccount(browser);
  await open(page, "/");
  await expect(page).toHaveURL("/login");
  await open(page, "/account");
  await expect(page).toHaveURL("/login?redirect=%2Faccount");
  await signIn(page, account);
  await expect(page).toHaveURL("/account");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Akun saya");
});

test("AC14 a new account: password, QR, codes, and only then another page", async ({ page }) => {
  const account = await createAccount();
  await open(page, "/login");
  await fillSignIn(page, account.email, account.password);
  await expect(page).toHaveURL("/setup");
  await open(page, "/");
  await expect(page).toHaveURL("/setup");

  await fillPasswordStep(page, account.password, newPassword());
  const secret = await showKey(page);
  await open(page, "/");
  await expect(page).toHaveURL("/setup");

  const next = await showKey(page);
  expect(next).not.toBe(secret);
  await submitCode(page, next, page.getByRole("button", { name: "Aktifkan" }));
  await expect(page.getByRole("listitem")).toHaveCount(10);
  const first = await page.getByRole("listitem").first().innerText();

  page.on("dialog", (dialog) => void dialog.accept()); // the question of the browser before a reload
  await page.reload({ waitUntil: "networkidle" });
  await expect(page).toHaveURL("/");
  await expect(page.getByRole("heading", { level: 1 })).toContainText("Selamat datang");
  await expect(page.getByText(first)).toHaveCount(0);
});

test("AC14 a wrong code keeps the QR code and the key", async ({ page }) => {
  const account = await createAccount();
  await open(page, "/login");
  await fillSignIn(page, account.email, account.password);
  await fillPasswordStep(page, account.password, newPassword());
  const secret = await showKey(page);
  await page.getByRole("textbox", { name: "Kode 6 digit" }).fill("000000");
  await page.getByRole("button", { name: "Aktifkan" }).click();

  await expect(page.getByText("Kode salah atau sudah dipakai.")).toBeVisible();
  await expect(
    page.getByRole("img", { name: "Kode QR untuk aplikasi autentikator" }),
  ).toBeVisible();
  await expect(page.getByText(secret)).toBeVisible();
});

test("AC14 a recovery code signs in once", async ({ page, browser }) => {
  const account = await readyAccount(browser);
  const [code = ""] = account.codes;
  const useCode = async () => {
    await open(page, "/login");
    await fillSignIn(page, account.email, account.password);
    await page.getByRole("button", { name: "Pakai kode pemulihan" }).click();
    await page.getByRole("textbox", { name: "Kode pemulihan" }).fill(code);
    await page.getByRole("button", { name: "Verifikasi" }).click();
  };
  await useCode();
  await expect(page).toHaveURL("/");
  await signOut(page);
  await useCode();
  await expect(page.getByText("Kode salah atau sudah dipakai.")).toBeVisible();
  await expect(page).toHaveURL("/login/mfa");
});

test("AC15 after a temporary password the owner needs the code and must change it", async ({
  page,
  browser,
}) => {
  const account = await readyAccount(browser);
  const temporary = await resetPassword(account);
  await open(page, "/login");
  await fillSignIn(page, account.email, temporary);
  await expect(page).toHaveURL("/login/mfa");
  await submitCode(page, account.secret, page.getByRole("button", { name: "Verifikasi" }));
  await expect(page).toHaveURL("/setup");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Ganti password sementara Anda");
  await open(page, "/account");
  await expect(page).toHaveURL("/setup?redirect=%2Faccount");
});

test("AC5 a new password works and the old one does not", async ({ page, browser }) => {
  const account = await readyAccount(browser);
  const next = newPassword();
  await open(page, "/login?redirect=%2Faccount");
  await signIn(page, account);
  await page.getByRole("button", { name: "Ganti password" }).click();
  const sheet = page.getByRole("dialog", { name: "Ganti password" });
  const current = sheet.getByRole("textbox", { name: "Password sekarang" });
  const fill = async (value: string) => {
    await current.fill(value);
    await sheet.getByRole("textbox", { name: "Password baru", exact: true }).fill(next);
    await sheet.getByRole("textbox", { name: "Ulangi password baru" }).fill(next);
    await sheet.getByRole("button", { name: "Simpan" }).click();
  };
  await fill("salah salah salah");
  await expect(sheet.getByText("Password sekarang salah.")).toBeVisible();
  await fill(account.password);
  await expect(page.getByText("Password diganti. Sesi lain sudah berakhir.")).toBeVisible();
  await expect(sheet).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Ganti password" })).toBeFocused();

  await signOut(page);
  await fillSignIn(page, account.email, account.password);
  await expect(page.getByText("Email atau password salah.")).toBeVisible();
  await signIn(page, { ...account, password: next });
});

test("AC14 new recovery codes show once and need the check mark", async ({ page, browser }) => {
  const account = await readyAccount(browser);
  await open(page, "/login?redirect=%2Faccount");
  await signIn(page, account);
  await page.getByRole("button", { name: "Buat kode baru" }).click();
  const sheet = page.getByRole("dialog", { name: "Buat kode baru" });
  await submitCode(page, account.secret, sheet.getByRole("button", { name: "Buat kode baru" }));
  await expect(sheet.getByRole("listitem")).toHaveCount(10);
  await expect(sheet.getByRole("listitem").filter({ hasText: account.codes[0] })).toHaveCount(0);

  await page.keyboard.press("Escape");
  await expect(sheet.getByText("Centang dulu setelah kode tersimpan.")).toBeVisible();
  await sheet.getByRole("checkbox", { name: "Saya sudah menyimpan kode ini" }).click();
  await sheet.getByRole("button", { name: "Selesai" }).click();
  await expect(sheet).toHaveCount(0);

  await page.getByRole("button", { name: "Buat kode baru" }).click();
  await expect(sheet.getByRole("textbox", { name: "Kode 6 digit" })).toHaveValue("");
  await expect(sheet.getByRole("listitem")).toHaveCount(0);
});

test("AC7 the session list marks the current one and ends another one", async ({
  page,
  browser,
}) => {
  const account = await readyAccount(browser); // its browser is gone, its session is not
  const other = await newPerson(browser);
  await open(other, "/login?redirect=%2Faccount");
  await signIn(other, account);
  await open(page, "/login?redirect=%2Faccount");
  await signIn(page, account);

  const rows = page.getByRole("table", { name: "Sesi aktif" }).getByRole("row");
  // A header, the setup, the other browser, and this one.
  await expect(rows).toHaveCount(4);
  const current = rows.filter({ hasText: "Sesi ini" });
  await expect(current).toHaveCount(1);
  await expect(current.getByRole("button")).toHaveCount(0);

  // The newest comes first: after the current row comes the other browser.
  for (const left of [3, 2]) {
    await page
      .getByRole("button", { name: /^Akhiri sesi di/ })
      .first()
      .click();
    const question = page.getByRole("alertdialog");
    await question.getByRole("button", { name: "Akhiri sesi" }).click();
    await expect(question).toHaveCount(0);
    await expect(rows).toHaveCount(left);
  }
  await expect(page.getByText("Sesi diakhiri.").first()).toBeVisible();

  await other.reload();
  await expect(other).toHaveURL("/login?reason=ended&redirect=%2Faccount");
  await expect(other.getByText(ENDED)).toBeVisible();
});

test("AC12 an ended session shows the notice and returns after the sign-in", async ({
  page,
  browser,
}) => {
  const account = await readyAccount(browser);
  await open(page, "/login?redirect=%2Faccount");
  await signIn(page, account);
  await page.getByRole("button", { name: "Ganti password" }).click();
  await revokeSessions(account);

  const sheet = page.getByRole("dialog", { name: "Ganti password" });
  await sheet.getByRole("textbox", { name: "Password sekarang" }).fill(account.password);
  const next = newPassword();
  await sheet.getByRole("textbox", { name: "Password baru", exact: true }).fill(next);
  await sheet.getByRole("textbox", { name: "Ulangi password baru" }).fill(next);
  await sheet.getByRole("button", { name: "Simpan" }).click();

  await expect(page).toHaveURL("/login?reason=ended&redirect=%2Faccount");
  await expect(page.getByText(ENDED)).toBeVisible();
  await signIn(page, account);
  await expect(page).toHaveURL("/account");
});

test("AC13 a signed-in admin who opens the sign-in goes to a safe target", async ({
  page,
  browser,
}) => {
  const account = await readyAccount(browser);
  await open(page, "/login");
  await signIn(page, account);
  await open(page, "/login?redirect=%2Faccount");
  await expect(page).toHaveURL("/account");
  for (const evil of ["https%3A%2F%2Fevil.test%2F", "%2F%2Fevil.test", "%2F%5Cevil.test"]) {
    await open(page, `/login?redirect=${evil}`);
    await expect(page).toHaveURL("/");
  }
});

test("AC4 the sign-out in one tab signs out the other tab", async ({ page, browser }) => {
  const account = await readyAccount(browser);
  await open(page, "/login");
  await signIn(page, account);
  const second = await page.context().newPage();
  await open(second, "/account");
  await expect(second.getByRole("heading", { level: 1 })).toHaveText("Akun saya");

  await signOut(page);
  await expect(second).toHaveURL(/\/login\?/);
});

const UNSAVED = "Centang dulu setelah kode tersimpan.";

test("AC14 Back in the setup keeps the codes until the check mark", async ({ page }) => {
  const account = await createAccount();
  await open(page, "/login");
  await fillSignIn(page, account.email, account.password);
  await fillPasswordStep(page, account.password, newPassword());
  const secret = await showKey(page);
  await submitCode(page, secret, page.getByRole("button", { name: "Aktifkan" }));
  await expect(page.getByRole("listitem")).toHaveCount(10);

  await page.evaluate(() => history.back());
  await expect(page.getByText(UNSAVED)).toBeVisible();
  await expect(page.getByRole("checkbox", { name: "Saya sudah menyimpan kode ini" })).toBeFocused();
  await expect(page.getByRole("listitem")).toHaveCount(10);
  await expect(page).toHaveURL("/setup");

  await page.getByRole("checkbox", { name: "Saya sudah menyimpan kode ini" }).click();
  await page.getByRole("button", { name: "Lanjut ke Aksara Admin" }).click();
  await expect(page).toHaveURL("/");
});

test("AC14 Back on the account page keeps the new codes until the check mark", async ({
  page,
  browser,
}) => {
  const account = await readyAccount(browser);
  await open(page, "/login?redirect=%2Faccount");
  await signIn(page, account);
  await page.getByRole("button", { name: "Buat kode baru" }).click();
  const sheet = page.getByRole("dialog", { name: "Buat kode baru" });
  await submitCode(page, account.secret, sheet.getByRole("button", { name: "Buat kode baru" }));
  await expect(sheet.getByRole("listitem")).toHaveCount(10);

  await page.evaluate(() => history.back());
  await expect(sheet.getByText(UNSAVED)).toBeVisible();
  await expect(sheet.getByRole("listitem")).toHaveCount(10);
  await expect(page).toHaveURL("/account");
});

const DRAFT = "isian yang belum disimpan";

/** Opens "Ganti password" on the account page and types into it. */
async function draftPassword(page: Page) {
  await page.getByRole("button", { name: "Ganti password" }).click();
  const sheet = page.getByRole("dialog", { name: "Ganti password" });
  const current = sheet.getByRole("textbox", { name: "Password sekarang" });
  await current.fill(DRAFT);
  return { sheet, current, question: page.getByRole("alertdialog", { name: "Buang perubahan?" }) };
}

/** "Buang" on a Back to a page before the sign-in: a full load leads here again, without the draft. */
async function discardAndReturn(page: Page, draft: Awaited<ReturnType<typeof draftPassword>>) {
  const loaded = page.waitForEvent("load");
  await draft.question.getByRole("button", { name: "Buang" }).click();
  await loaded;
  await page.waitForLoadState("networkidle");
  await expect(draft.sheet).toHaveCount(0);
  await expect(page).toHaveURL("/account");
  await page.getByRole("button", { name: "Ganti password" }).click();
  await expect(draft.current).toHaveValue("");
}

test('AC16 Back to the sign-in asks, and "Buang" drops the draft', async ({ page, browser }) => {
  const account = await readyAccount(browser);
  await open(page, "/login?redirect=%2Faccount");
  await signIn(page, account);
  const draft = await draftPassword(page);

  // The code step lies between the two pages, so this is a jump of two in the history list.
  await page.evaluate(() => history.go(-2));
  await draft.question.getByRole("button", { name: "Batal" }).click();
  await expect(page).toHaveURL("/account");
  await expect(draft.current).toHaveValue(DRAFT);

  await page.evaluate(() => history.go(-2));
  await discardAndReturn(page, draft);
});

test('AC16 one Back to the code step asks, and "Buang" drops the draft', async ({
  page,
  browser,
}) => {
  const account = await readyAccount(browser);
  await open(page, "/login?redirect=%2Faccount");
  await signIn(page, account);
  const draft = await draftPassword(page);

  await page.evaluate(() => history.back());
  await expect(draft.question).toBeVisible();
  await discardAndReturn(page, draft);
});

test('AC16 Back to the sign-in without a target leads home after "Buang"', async ({
  page,
  browser,
}) => {
  const account = await readyAccount(browser);
  await open(page, "/login");
  await signIn(page, account);
  await page.getByRole("button", { name: "Menu akun" }).click();
  await page.getByRole("menuitem", { name: "Akun saya" }).click();
  await expect(page).toHaveURL("/account");
  const { sheet, question } = await draftPassword(page);

  // The sign-in, the code step, and the home page lie before this page.
  await page.evaluate(() => history.go(-3));
  await question.getByRole("button", { name: "Buang" }).click();
  await expect(page).toHaveURL("/");
  await expect(page.getByRole("heading", { level: 1 })).toContainText("Selamat datang");
  await expect(sheet).toHaveCount(0);
});

test("AC17 an unknown page shows Indonesian text only", async ({ page }) => {
  const response = await page.goto("/halaman-yang-tidak-ada");
  expect(response?.status()).toBe(404);
  await expect(page.getByRole("heading", { name: "Halaman tidak ditemukan" })).toBeVisible();
  await expect(page.getByText("Periksa alamatnya, atau kembali ke beranda.")).toBeVisible();
  await expect(page.getByText("Not Found")).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Coba lagi" })).toHaveCount(0);
  await expect(page.getByRole("link", { name: "Ke beranda" })).toBeVisible();
});

test("AC6 a cross-site post is refused", async ({ page, browser, baseURL }) => {
  const account = await readyAccount(browser);
  await open(page, "/login");
  await signIn(page, account);
  // With the cookie of a real session: only the origin decides.
  const post = (origin: string) =>
    page.request.post("/bff/preferences", {
      headers: { origin, "content-type": "text/plain" },
      data: '{"theme":"dark"}',
    });
  expect((await post("https://evil.test")).status()).toBe(403);
  expect((await post(new URL(baseURL ?? "").origin)).status()).toBe(204);
});

test("AC14 another account that needs the setup takes over the first tab", async ({
  page,
  browser,
}) => {
  const first = await readyAccount(browser);
  const next = await createAccount();
  await open(page, "/login?redirect=%2Faccount");
  await signIn(page, first);
  await expect(page.getByText(first.email)).toBeVisible();

  const second = await page.context().newPage();
  // The session of the first account ends without a message to the tabs: only /setup can tell them.
  await revokeSessions(first);
  await open(second, "/login");
  await fillSignIn(second, next.email, next.password);
  await expect(second).toHaveURL("/setup");

  await expect(page.getByText(first.email)).toHaveCount(0);
});

test("AC4 the sign-out of the setup signs out the other setup tab", async ({ page }) => {
  const account = await createAccount();
  await open(page, "/login");
  await fillSignIn(page, account.email, account.password);
  await expect(page).toHaveURL("/setup");
  const second = await page.context().newPage();
  await open(second, "/setup");

  await page.getByRole("button", { name: "Keluar" }).click();
  await expect(page).toHaveURL("/login");
  await expect(second).toHaveURL("/login");
});
