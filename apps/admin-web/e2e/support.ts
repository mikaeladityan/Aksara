import { type Browser, expect, type Locator, type Page, test as base } from "@playwright/test";
import { type Account, createAccount, newRole, nextStep, seed, totp, unique } from "./api.ts";

export * from "./api.ts";
export { expect };

/** Its own address for each person, so the limit of 20 sign-ins per address does not stop the run (BR5). */
const address = () => `10.${[0, 0, 0].map(() => Math.floor(Math.random() * 250) + 1).join(".")}`;

export const test = base.extend({
  context: async ({ context }, use) => {
    await context.setExtraHTTPHeaders({ "x-forwarded-for": address() });
    await use(context);
  },
});

/** A second browser with its own cookies. */
export async function newPerson(browser: Browser): Promise<Page> {
  // Without this, a context takes the signed-in state of an `adminTest`.
  const context = await browser.newContext({ storageState: { cookies: [], origins: [] } });
  await context.setExtraHTTPHeaders({ "x-forwarded-for": address() });
  return context.newPage();
}

/** A button that needs the script does nothing before the page started. */
export const open = (page: Page, path: string) => page.goto(path, { waitUntil: "networkidle" });

export async function fillSignIn(page: Page, email: string, password: string) {
  await page.getByRole("textbox", { name: "Email" }).fill(email);
  await page.getByRole("textbox", { name: "Password", exact: true }).fill(password);
  await page.getByRole("button", { name: "Masuk" }).click();
}

/** Types a code of the app and submits it. A used code answers an error: the next one works. */
export async function submitCode(page: Page, secret: string, button: Locator, offset = 0) {
  for (const attempt of [0, 1]) {
    if (attempt > 0) await nextStep();
    await page
      .getByRole("textbox", { name: "Kode 6 digit" })
      .fill(await totp(secret, attempt > 0 ? 0 : offset));
    const answered = page.waitForResponse((response) => response.request().method() === "POST");
    await button.click();
    if ((await answered).ok()) return;
  }
  throw new Error("the code was refused twice");
}

export async function fillPasswordStep(page: Page, current: string, next: string) {
  await page.getByRole("textbox", { name: "Password sementara" }).fill(current);
  await page.getByRole("textbox", { name: "Password baru", exact: true }).fill(next);
  await page.getByRole("textbox", { name: "Ulangi password baru" }).fill(next);
  await page.getByRole("button", { name: "Simpan dan lanjut" }).click();
}

export const newPassword = () => `kopi tubruk ${crypto.randomUUID()}`;

/** Shows the QR code of step 2 and reads the key under it. */
export async function showKey(page: Page): Promise<string> {
  await page.getByRole("button", { name: "Tampilkan kode QR" }).click();
  await page.getByText("Tidak bisa memindai? Tampilkan kunci").click();
  return page
    .getByRole("group")
    .getByText(/^[A-Z2-7]{4}( [A-Z2-7]{1,4})+$/)
    .innerText();
}

export type Ready = Account & { secret: string; codes: string[] };

/** The first sign-in of a new account, on the screens, up to the home page. */
export async function setUp(page: Page, account: Account): Promise<Ready> {
  await open(page, "/login");
  await fillSignIn(page, account.email, account.password);
  const password = newPassword();
  await fillPasswordStep(page, account.password, password);
  const secret = await showKey(page);
  // The code of the step before stays unused for the next sign-in.
  await submitCode(page, secret, page.getByRole("button", { name: "Aktifkan" }), -1);
  await expect(page.getByRole("listitem")).toHaveCount(10);
  const codes = await page.getByRole("listitem").allInnerTexts();
  await page.getByRole("checkbox", { name: "Saya sudah menyimpan kode ini" }).click();
  await page.getByRole("button", { name: "Lanjut ke Aksara Admin" }).click();
  await page.waitForURL("/");
  return { ...account, password, secret, codes };
}

/** A new account that finished its setup, made in a browser of its own. */
export async function readyAccount(browser: Browser): Promise<Ready> {
  const page = await newPerson(browser);
  const account = await setUp(page, await createAccount());
  await page.context().close();
  return account;
}

/** Password and code, from the sign-in page on screen. */
export async function signIn(page: Page, account: Ready) {
  await fillSignIn(page, account.email, account.password);
  await page.waitForURL(/\/login\/mfa/);
  await submitCode(page, account.secret, page.getByRole("button", { name: "Verifikasi" }));
  await page.waitForURL((url) => !url.pathname.startsWith("/login"));
}

export async function signOut(page: Page) {
  await page.getByRole("button", { name: "Menu akun" }).click();
  await page.getByRole("menuitem", { name: "Keluar" }).click();
  await page.waitForURL("/login");
}

type StorageState = Awaited<ReturnType<ReturnType<Page["context"]>["storageState"]>>;
export type SuperActor = Ready & { state: StorageState };

/**
 * A test that is signed in as a Super Admin of its own worker. The seeded admin stays untouched: its TOTP code
 * works once, and a test can change the account that acts.
 */
export const adminTest = test.extend<object, { superActor: SuperActor }>({
  superActor: [
    async ({ browser }, use, worker) => {
      const context = await browser.newContext({
        baseURL: worker.project.use.baseURL,
        locale: "id-ID",
        extraHTTPHeaders: { "x-forwarded-for": address() },
      });
      const account = await setUp(
        await context.newPage(),
        await createAccount({ role: seed().system.id, name: unique("Super") }),
      );
      const state = await context.storageState();
      await context.close();
      await use({ ...account, state });
    },
    { scope: "worker", timeout: 90_000 },
  ],
  storageState: ({ superActor }, use) => use(superActor.state),
});

/** A signed-in person on a new Jabatan with exactly these keys. */
export async function actorWith(browser: Browser, keys: string[]) {
  const role = await newRole("Divisi aktor", keys);
  const page = await newPerson(browser);
  const account = await setUp(page, await createAccount({ role: role.id, name: unique("Aktor") }));
  return { page, account, role };
}

export const toast = (page: Page, text: string) =>
  page.locator("[data-sonner-toast]").filter({ hasText: text });

/**
 * For "no toast": reads once. A retrying assertion waits until a wrong toast leaves by itself, and
 * then passes. Call it after a step that comes later than the toast.
 */
export const toastCount = (page: Page, text: string) => toast(page, text).count();

/** Answers the reads below `held` only after the read below `first` was answered. */
export async function answerAfter(page: Page, held: string, first: string) {
  const done = page.waitForResponse((response) => response.url().includes(first), { timeout: 0 });
  await page.route(
    (url) => url.pathname.startsWith(held),
    async (route) => {
      await done;
      await route.continue();
    },
  );
}

export const chart = (page: Page) => page.getByRole("region", { name: "Bagan organisasi" });

/** The permission dialog of a Jabatan, opened from its sheet. */
export async function openPermissions(page: Page, role: { id: string }) {
  await open(page, `/organization?role=${role.id}`);
  await page.getByRole("button", { name: "Atur hak akses" }).click();
  const dialog = page.getByRole("dialog", { name: /^Hak akses · / });
  await expect(dialog.getByRole("checkbox", { name: "Lihat akun" })).toBeVisible();
  return dialog;
}

export async function savePermissions(dialog: Locator) {
  await dialog.getByRole("textbox", { name: "Alasan" }).fill("Alasan uji UAT");
  await dialog.getByRole("button", { name: "Simpan hak akses" }).click();
}

/** A dialog with a reason: fill it and press its button. */
export async function confirmWithReason(dialog: Locator, verb: string) {
  await dialog.getByRole("textbox", { name: "Alasan" }).fill("Alasan uji UAT");
  await dialog.getByRole("button", { name: verb, exact: true }).click();
}

/** Opens a combobox, searches, and picks the option with this text. */
export async function pick(combobox: Locator, text: string) {
  const page = combobox.page();
  await combobox.click();
  await page.getByRole("combobox", { name: "Cari" }).fill(text);
  await page.getByRole("option", { name: text }).click();
  await expect(combobox).toContainText(text);
}

/** The answer of a form action that refuses with `code`, in the shape that superforms reads. */
export function refusal(id: string, status: number, code: string, text: string) {
  const data = [
    { form: 1 },
    { id: 2, valid: 3, posted: 3, errors: 4, data: 5, message: 7 },
    id,
    true,
    {},
    { reason: 6 },
    "",
    { type: 8, text: 9, code: 10 },
    "error",
    text,
    code,
  ];
  return { type: "failure", status, data: JSON.stringify(data) };
}
