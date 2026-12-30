import { AxeBuilder } from "@axe-core/playwright";
import type { Locator, Page } from "@playwright/test";
import {
  adminTest,
  chart,
  createAccount,
  expect,
  fillPasswordStep,
  fillSignIn,
  newPassword,
  newRole,
  open,
  openPermissions,
  readyAccount,
  showKey,
  signIn,
  signOut,
  submitCode,
  test,
  unique,
} from "./support.ts";

test.use({ contextOptions: { reducedMotion: "reduce" } });

/** A refused form is an expected answer; the browser writes a line for it. */
const EXPECTED = /Failed to load resource: the server responded with a status of 4\d\d/;

function watchConsole(page: Page) {
  const errors: string[] = [];
  page.on("console", (message) => {
    if (["error", "warning"].includes(message.type()) && !EXPECTED.test(message.text())) {
      errors.push(message.text());
    }
  });
  page.on("pageerror", (error) => errors.push(error.message));
  return errors;
}

/** WCAG 2.2 AA and no sideways scroll, in both themes (FU10, DS-L05). */
async function check(page: Page, screen: string) {
  for (const colorScheme of ["light", "dark"] as const) {
    await page.emulateMedia({ colorScheme });
    const { violations } = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag21aa", "wcag22aa"])
      .analyze();
    const found = violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(" ")}`);
    expect.soft(found, `${screen}, ${colorScheme}`).toEqual([]);
    const wider = await page.evaluate(() =>
      [document.documentElement, document.querySelector("main")].some(
        (node) => node !== null && node.scrollWidth > node.clientWidth,
      ),
    );
    expect.soft(wider, `${screen}, ${colorScheme}: sideways scroll`).toBe(false);
  }
  await page.emulateMedia({ colorScheme: "light" });
}

test("AC14 every screen passes the accessibility check in both themes", async ({
  page,
  browser,
}) => {
  const errors = watchConsole(page);
  const account = await createAccount();

  await open(page, "/login");
  await check(page, "sign-in");
  await fillSignIn(page, account.email, account.password);
  await expect(page.getByRole("button", { name: "Simpan dan lanjut" })).toBeVisible();
  await check(page, "password step");
  const password = newPassword();
  await fillPasswordStep(page, account.password, password);
  await expect(page.getByRole("button", { name: "Tampilkan kode QR" })).toBeVisible();
  await check(page, "authenticator step");
  const secret = await showKey(page);
  await check(page, "QR code");
  await submitCode(page, secret, page.getByRole("button", { name: "Aktifkan" }), -1);
  await expect(page.getByRole("listitem")).toHaveCount(10);
  await check(page, "recovery codes");
  await page.getByRole("checkbox", { name: "Saya sudah menyimpan kode ini" }).click();
  await page.getByRole("button", { name: "Lanjut ke Aksara Admin" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toContainText("Selamat datang");
  await check(page, "home");
  await page.getByRole("button", { name: "Menu akun" }).click();
  await expect(page.getByRole("menuitem", { name: "Keluar" })).toBeVisible();
  await check(page, "account menu");
  await page.keyboard.press("Escape");

  await open(page, "/account");
  await expect(page.getByText("Sesi ini")).toBeVisible();
  await check(page, "account");
  await page.getByRole("button", { name: "Ganti password" }).click();
  await check(page, "password sheet");
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: "Buat kode baru" }).click();
  await check(page, "recovery sheet");
  await page.keyboard.press("Escape");
  await signOut(page);

  const other = await readyAccount(browser);
  await fillSignIn(page, other.email, other.password);
  await expect(page.getByRole("button", { name: "Verifikasi" })).toBeVisible();
  await check(page, "code step");
  await submitCode(page, other.secret, page.getByRole("button", { name: "Verifikasi" }));
  await open(page, "/account");
  await page.getByRole("button", { name: /^Akhiri sesi di/ }).click();
  await check(page, "end session question");

  expect(errors).toEqual([]);
});

test("AC14 the keyboard reaches the sign-in controls and shows the focus", async ({ page }) => {
  await open(page, "/login");
  const controls: Locator[] = [
    page.getByRole("textbox", { name: "Email" }),
    page.getByRole("textbox", { name: "Password", exact: true }),
    page.getByRole("button", { name: "Tampilkan password" }),
    page.getByRole("button", { name: "Masuk" }),
  ];
  for (const control of controls) {
    await page.keyboard.press("Tab");
    await expect(control).toBeFocused();
    // The focus ring is a shadow. A control without one has none.
    await expect(control).not.toHaveCSS("box-shadow", "none");
  }
});

test("AC14 a signed-in account page has no console error", async ({ page, browser }) => {
  const account = await readyAccount(browser);
  const errors = watchConsole(page);
  await open(page, "/login?redirect=%2Faccount");
  await signIn(page, account);
  await expect(page.getByText("Sesi ini")).toBeVisible();
  expect(errors).toEqual([]);
});

adminTest("FU10 the account screens pass the accessibility check", async ({ page }) => {
  const errors = watchConsole(page);
  const account = await createAccount({ name: unique("Akses") });

  await open(page, "/accounts");
  await expect(page.getByRole("table", { name: "Akun admin" })).toContainText("@");
  await check(page, "accounts list");
  await page.getByRole("button", { name: "Akun baru", exact: true }).click();
  await expect(page.getByRole("dialog", { name: "Akun baru" })).toBeVisible();
  await check(page, "create sheet");

  await open(page, `/accounts/${account.id}`);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(account.name);
  await check(page, "account detail");
  await page.getByRole("button", { name: "Lainnya", exact: true }).click();
  await check(page, "account menu of actions");
  await page.getByRole("menuitem", { name: "Pindah Jabatan" }).click();
  await check(page, "move dialog");
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: "Ubah", exact: true }).click();
  await check(page, "edit sheet");

  expect(errors).toEqual([]);
});

adminTest("FU10 the organization screens pass the accessibility check", async ({ page }) => {
  const errors = watchConsole(page);
  const role = await newRole("Akses divisi", ["admin_accounts:read"]);

  await open(page, "/organization");
  await expect(chart(page)).toBeVisible();
  await check(page, "chart");
  await chart(page).getByRole("button", { name: role.division.name, exact: true }).click();
  const division = page.getByRole("dialog", { name: role.division.name, exact: true });
  await expect(division.getByRole("textbox", { name: "Nama" })).toBeVisible();
  await check(page, "division sheet");

  await open(page, `/organization?role=${role.id}`);
  await expect(page.getByText("1 izin aktif")).toBeVisible();
  await check(page, "role sheet");

  const dialog = await openPermissions(page, role);
  await dialog.getByRole("checkbox", { name: "Kelola akun" }).click();
  await check(page, "permission dialog with a draft");

  await open(page, "/organization?tab=positions");
  await expect(page.getByRole("heading", { name: "Urutan pangkat" })).toBeVisible();
  await check(page, "positions");

  expect(errors).toEqual([]);
});
