import { AxeBuilder } from "@axe-core/playwright";
import { type Browser, expect, type Page, test as base } from "@playwright/test";
import { addMember, tenantId } from "./db.ts";
import { invitationLink, linkIn, SUBJECTS, waitForMail } from "./mail.ts";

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
  // Mails of an earlier case stay in the inbox, and the fixed Google addresses have some.
  const since = Date.now();
  await register(page, person);
  const mail = await waitForMail(person.email.toLowerCase(), SUBJECTS.confirm, 1, since);
  await open(page, await linkIn(mail, "/register/confirm"));
  await fillConfirm(page, person.password);
  await page.waitForURL("/login?reason=confirmed");
  return person;
}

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

/** A name of a Lembaga that no other case uses. */
export const newTenantName = (label = "Bimbel Cerdas") =>
  `${label} ${crypto.randomUUID().slice(0, 8)}`;

export const createSheet = (page: Page) => page.getByRole("dialog", { name: "Buat Lembaga" });

/** Fills the sheet "Buat Lembaga" that is open: a Bimbel in Kota Surabaya. */
export async function fillTenant(page: Page, name: string) {
  const sheet = createSheet(page);
  await sheet.getByRole("textbox", { name: "Nama Lembaga" }).fill(name);
  await sheet.getByRole("combobox", { name: "Jenis" }).click();
  await page.getByRole("option", { name: "Bimbel atau kursus" }).click();
  await sheet.getByRole("combobox", { name: "Kota" }).click();
  await page.getByRole("combobox", { name: "Cari" }).fill("Surabaya");
  await page.getByRole("option", { name: /Kota Surabaya/ }).click();
}

/** From the home page, over the screens. Gives the id. The signed-in person becomes Pemilik. */
export async function createTenant(page: Page, name = newTenantName()) {
  await open(page, "/");
  await page.getByRole("button", { name: "Buat Lembaga" }).first().click();
  await fillTenant(page, name);
  await createSheet(page).getByRole("button", { name: "Buat", exact: true }).click();
  await page.waitForURL("/lembaga");
  await expect(heading(page)).toHaveText(name);
  return { name, id: tenantId(name) };
}

export type Tenant = Awaited<ReturnType<typeof createTenant>>;

/** A new account that is signed in on `page`. */
export async function signedIn(page: Page, name = "Budi Santoso"): Promise<Person> {
  const person = await createAccount(page, { ...draft(), name });
  await signIn(page, person);
  return person;
}

/** A second person with an account, in a browser of their own. Not signed in. */
export async function account(browser: Browser, name: string) {
  const page = await newPerson(browser);
  const person = await createAccount(page, { ...draft(), name });
  return { page, person };
}

/** Makes a Lembaga the active one, from the home page. */
export async function openTenant(page: Page, name: string) {
  await open(page, "/");
  await page.getByRole("button", { name: `Buka ${name}`, exact: true }).click();
  await page.waitForURL("/lembaga");
  await expect(heading(page)).toHaveText(name);
}

/** A second person who is signed in, with the Lembaga open, as a member with these roles. */
export async function member(browser: Browser, tenant: Tenant, name: string, roles: string) {
  const other = await account(browser, name);
  addMember(tenant.id, other.person.email, roles);
  await signIn(other.page, other.person);
  await openTenant(other.page, tenant.name);
  return other;
}

/** A signed-in Pemilik with a new Lembaga. */
export async function owner(page: Page, name?: string) {
  const person = await signedIn(page);
  return { person, tenant: await createTenant(page, name) };
}

export const switcher = (page: Page) =>
  page.getByRole("button", { name: /^(Lembaga: |Pilih Lembaga)/ });

export async function switchTo(page: Page, name: string) {
  await switcher(page).click();
  await page.getByRole("menuitemradio", { name }).click();
}

/** Waits for the toast, and moves the pointer away: a toast that it rests on covers the buttons. */
export async function done(page: Page, text: string) {
  await expect(page.locator("[data-sonner-toast]").filter({ hasText: text })).toBeVisible();
  await page.mouse.move(0, 0);
}

export const GONE = "Lembaga ini sudah tidak bisa Anda buka.";
export const ENDED_INVITATION = "Undangan ini sudah tidak berlaku.";
export const LAST_OWNER =
  "Lembaga harus punya minimal satu Pemilik. Beri peran Pemilik ke anggota lain dulu.";
export const REASON = "Tidak lagi mengajar di sini";

/** The sheet "Ubah peran" of one row: the roles to add and to drop, and a reason. Does not save. */
export async function editRoles(page: Page, name: string, add: string[], drop: string[]) {
  await page.getByRole("button", { name: `Ubah peran ${name}`, exact: true }).click();
  const form = page.getByRole("dialog", { name: "Ubah peran" });
  for (const role of add) await form.getByRole("checkbox", { name: role }).check();
  for (const role of drop) await form.getByRole("checkbox", { name: role }).uncheck();
  await form.getByRole("textbox", { name: "Alasan" }).fill(REASON);
  return form;
}

export const question = (page: Page, title: string | RegExp) =>
  page.getByRole("alertdialog", { name: title });

export const sheet = (page: Page, title: string) => page.getByRole("dialog", { name: title });

/** The row of a table that holds `text`. */
export const row = (page: Page, table: "Anggota" | "Undangan", text: string) =>
  page.getByRole("table", { name: table }).getByRole("row").filter({ hasText: text });

export const openMembers = async (page: Page, query = "") => {
  await open(page, `/lembaga/members${query}`);
  await expect(heading(page)).toHaveText("Anggota");
};

/** Opens the sheet "Undang anggota", fills it, and sends it. */
export async function invite(page: Page, email: string, roles: string[] = ["Pengajar"]) {
  await page.getByRole("button", { name: "Undang anggota" }).first().click();
  const form = sheet(page, "Undang anggota");
  await form.getByRole("textbox", { name: "Email" }).fill(email);
  for (const role of roles) await form.getByRole("checkbox", { name: role }).check();
  await form.getByRole("button", { name: "Kirim undangan" }).click();
}

/** The invitation mail of an address, as a link. */
export const mailedInvitation = async (email: string, count = 1) =>
  invitationLink(await waitForMail(email, SUBJECTS.invitation, count));
