import { AxeBuilder } from "@axe-core/playwright";
import { type Browser, expect, type Page, test as base } from "@playwright/test";
import { linkIn, SUBJECTS, waitForMail } from "./mail.ts";

export * from "./db.ts";
export * from "./mail.ts";
export { expect };

/** Its own client address for each person, so the limits of BR22 stay out of the way. */
const address = () => `10.${[0, 0, 0].map(() => Math.floor(Math.random() * 250) + 1).join(".")}`;

export const test = base.extend({
  context: async ({ context }, use) => {
    await context.setExtraHTTPHeaders({ "x-forwarded-for": address() });
    await use(context);
  },
});

/** A second browser with its own cookies. */
export async function newPerson(browser: Browser): Promise<Page> {
  const context = await browser.newContext();
  await context.setExtraHTTPHeaders({ "x-forwarded-for": address() });
  return context.newPage();
}

export type Person = { name: string; email: string; password: string };

export const newEmail = () => `uat-${crypto.randomUUID().slice(0, 18)}@example.test`;
export const newPassword = () => `kopi tubruk ${crypto.randomUUID()}`;
export const draft = (email = newEmail()): Person => ({
  name: "Budi Santoso",
  email,
  password: newPassword(),
});

export const CHECK_EMAIL = "Cek email Anda. Belum masuk? Coba lagi setelah 1 menit.";
export const DEAD_LINK = "Tautan ini sudah tidak berlaku.";
export const ENDED = "Sesi Anda berakhir. Silakan masuk lagi.";

/** A button that needs the script does nothing before the page started. */
export const open = (page: Page, path: string) => page.goto(path, { waitUntil: "networkidle" });

export async function register(page: Page, person: Pick<Person, "name" | "email">) {
  await open(page, "/register");
  await page.getByRole("textbox", { name: "Nama" }).fill(person.name);
  await page.getByRole("textbox", { name: "Email" }).fill(person.email);
  await page.getByRole("button", { name: "Daftar" }).click();
  await expect(page.getByText(CHECK_EMAIL)).toBeVisible();
}

export async function fillConfirm(page: Page, password: string) {
  await page.getByRole("textbox", { name: "Password", exact: true }).fill(password);
  await page.getByRole("textbox", { name: "Ulangi password" }).fill(password);
  await page.getByRole("button", { name: "Simpan dan aktifkan akun" }).click();
}

/** An account made on the screens: the form, the mail, the link, and the password. */
export async function createAccount(page: Page, person = draft()): Promise<Person> {
  await register(page, person);
  const mail = await waitForMail(person.email.toLowerCase(), SUBJECTS.confirm, 1, startOfRun);
  await open(page, await linkIn(mail, "/register/confirm"));
  await fillConfirm(page, person.password);
  await page.waitForURL("/login?reason=confirmed");
  return person;
}

/** Mails of an earlier run stay in the inbox, and the fixed Google addresses have some. */
export const startOfRun = Date.now() - 60_000;

export async function fillSignIn(page: Page, email: string, password: string) {
  await page.getByRole("textbox", { name: "Email" }).fill(email);
  await page.getByRole("textbox", { name: "Password", exact: true }).fill(password);
  await page.getByRole("button", { name: "Masuk", exact: true }).click();
}

export const heading = (page: Page) => page.getByRole("heading", { level: 1 });

export async function signIn(page: Page, person: Person, path = "/login") {
  await open(page, path);
  await fillSignIn(page, person.email, person.password);
  await page.waitForURL((url) => !url.pathname.startsWith("/login"));
  // The account menu needs the script.
  await page.waitForLoadState("networkidle");
}

export async function signOut(page: Page) {
  await page.getByRole("button", { name: /^Menu akun/ }).click();
  await page.getByRole("menuitem", { name: "Keluar" }).click();
  await page.waitForURL("/login");
}

export async function askReset(page: Page, email: string) {
  await open(page, "/forgot-password");
  await page.getByRole("textbox", { name: "Email" }).fill(email);
  await page.getByRole("button", { name: "Kirim tautan" }).click();
  await expect(page.getByText(CHECK_EMAIL)).toBeVisible();
}

export async function fillReset(page: Page, password: string) {
  await page.getByRole("textbox", { name: "Password baru", exact: true }).fill(password);
  await page.getByRole("textbox", { name: "Ulangi password baru" }).fill(password);
  await page.getByRole("button", { name: "Simpan password" }).click();
}

export const sessionCookie = async (page: Page) =>
  (await page.context().cookies()).find((cookie) => cookie.name === "__Host-portal-session");

/** The labels of the page of `uat_google`. */
export const GOOGLE = {
  verified: "Akun terverifikasi",
  unverified: "Email belum terverifikasi",
  second: "Akun kedua dengan email yang sama",
  changed: "Akun terverifikasi dengan email baru",
  outsider: "Alamat yang bukan milik Google",
  cancel: "Batal",
} as const;

export const GOOGLE_EMAILS = {
  verified: "uat.google@example.test",
  unverified: "uat.unverified@example.test",
  changed: "uat.changed@example.test",
  outsider: "uat.outsider@example.test",
} as const;

/** From a page with the Google button, over the fake Google, and back. */
export async function withGoogle(page: Page, label: string) {
  await page.getByRole("button", { name: "Lanjutkan dengan Google" }).click();
  await page.getByRole("link", { name: label, exact: true }).click();
  const back = new URL(test.info().project.use.baseURL!).origin;
  await page.waitForURL((url) => url.origin === back && url.pathname !== "/login/google/callback");
  await page.waitForLoadState("networkidle");
}

/** WCAG 2.2 AA and no sideways scroll, in both themes (FU10, DS-L05). */
export async function checkAxe(page: Page, screen: string) {
  // A half-faded sheet fails the contrast rule.
  await page.emulateMedia({ reducedMotion: "reduce" });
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
