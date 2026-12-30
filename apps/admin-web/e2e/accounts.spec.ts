// The screens of /accounts (docs/modules/admin-accounts).
import type { Browser, Page } from "@playwright/test";
import {
  actorWith,
  admin,
  adminTest as test,
  confirmWithReason,
  createAccount,
  expect,
  fillSignIn,
  newPerson,
  newRole,
  open,
  openPermissions,
  pick,
  readyAccount,
  refusal,
  savePermissions,
  seed,
  setUp,
  signIn,
  toast,
  unique,
} from "./support.ts";

const HINT = "Ketik minimal 3 huruf atau angka";

const row = (page: Page, text: string) => page.getByRole("row").filter({ hasText: text });
const fact = (page: Page, term: string) =>
  page.locator("dt", { hasText: new RegExp(`^${term}$`) }).locator("xpath=following-sibling::dd");

async function choose(page: Page, action: string) {
  await page.getByRole("button", { name: "Lainnya", exact: true }).click();
  await page.getByRole("menuitem", { name: action, exact: true }).click();
  return page.getByRole("alertdialog");
}

/** Call it while the dialog is open. Gives each other title that the dialog had until it was gone. */
async function watchTitle(page: Page) {
  await page.evaluate(() => {
    const seen: string[] = [];
    Object.assign(window, { seen });
    const dialog = document.querySelector('[role="dialog"]')!;
    const title = () => document.getElementById(dialog.getAttribute("aria-labelledby")!);
    new MutationObserver(() => seen.push(title()?.textContent?.trim() ?? "")).observe(dialog, {
      subtree: true,
      childList: true,
      characterData: true,
      attributes: true,
    });
  });
  return async (expected: string) => {
    const seen = await page.evaluate(() => (window as unknown as { seen: string[] }).seen);
    return seen.filter((text) => text !== "" && text !== expected);
  };
}

/** The create sheet, filled up to the button. Gives the generated password. */
async function fillCreateSheet(page: Page, name: string, email: string) {
  await open(page, "/accounts");
  await page.getByRole("button", { name: "Akun baru" }).click();
  const sheet = page.getByRole("dialog", { name: "Akun baru" });
  await sheet.getByRole("textbox", { name: "Nama" }).fill(name);
  await sheet.getByRole("textbox", { name: "Email" }).fill(email);
  await pick(sheet.getByRole("combobox", { name: "Jabatan" }), seed().lastRole.position.name);
  await sheet.getByRole("button", { name: "Buat acak" }).click();
  const password = await sheet.getByRole("textbox", { name: "Password sementara" }).inputValue();
  return { sheet, password };
}

test("AC1 accounts: a new account shows its password once and its owner signs in", async ({
  page,
  browser,
}) => {
  const urls: string[] = [];
  page.context().on("request", (request) => urls.push(request.url()));
  const name = unique("Akun layar");
  const email = `uat-${crypto.randomUUID()}@example.test`;
  const { sheet, password } = await fillCreateSheet(page, name, email);
  expect(password.length).toBeGreaterThanOrEqual(12);
  await sheet.getByRole("button", { name: "Tambah akun" }).click();

  const secret = page.getByRole("dialog", { name: `Password sementara untuk ${name}` });
  await expect(secret.getByText(password, { exact: true })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(secret).toBeVisible();
  await secret.getByRole("button", { name: "Tutup" }).click();

  await expect(page).toHaveURL(/\/accounts\/[0-9a-f-]{36}$/);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(name);
  await expect(secret).toHaveCount(0);
  expect(await page.content()).not.toContain(password);
  for (const url of [...urls, page.url()]) {
    expect(decodeURIComponent(url.replaceAll("+", " "))).not.toContain(password);
  }

  const owner = await newPerson(browser);
  await open(owner, "/login");
  await fillSignIn(owner, email, password);
  await expect(owner).toHaveURL("/setup");
  await open(owner, "/account");
  await expect(owner).toHaveURL(/\/setup/);
});

test("AC1 accounts: the password dialog keeps its title while it closes", async ({ page }) => {
  const name = unique("Akun judul");
  const { sheet } = await fillCreateSheet(page, name, `uat-${crypto.randomUUID()}@example.test`);
  await sheet.getByRole("button", { name: "Tambah akun" }).click();
  const secret = page.getByRole("dialog", { name: `Password sementara untuk ${name}` });
  await expect(secret).toBeVisible();

  const titles = await watchTitle(page);
  await secret.getByRole("button", { name: "Tutup" }).click();
  await expect(secret).toHaveCount(0);
  expect(await titles(`Password sementara untuk ${name}`)).toEqual([]);
});

test("AC3 (mocked 409 answer) the last Super Admin refusal keeps the account", async ({ page }) => {
  const account = await createAccount({ name: unique("Super terakhir") });
  await page.route(
    (url) => url.search === "?/suspend",
    (route) =>
      route.fulfill({
        json: refusal(
          "suspend",
          409,
          "last_super_admin",
          "Harus ada minimal satu Super Admin aktif.",
        ),
      }),
  );
  await open(page, `/accounts/${account.id}`);
  const dialog = await choose(page, "Tangguhkan");
  await confirmWithReason(dialog, "Tangguhkan");

  await expect(dialog.getByText("Harus ada minimal satu Super Admin aktif.")).toBeVisible();
  await expect(dialog.getByRole("button", { name: "Muat ulang" })).toHaveCount(0);
  await expect(fact(page, "Status")).toHaveText("Aktif");
});

test("AC4 accounts: a new key set applies on the next request of the holder", async ({
  page,
  browser,
}) => {
  const holder = await actorWith(browser, ["admin_accounts:read"]);
  await open(holder.page, "/accounts");
  await expect(holder.page.getByRole("heading", { level: 1 })).toHaveText("Akun admin");

  const dialog = await openPermissions(page, holder.role);
  await dialog.getByRole("checkbox", { name: "Lihat akun" }).click();
  await savePermissions(dialog);
  await expect(toast(page, "Hak akses disimpan.")).toBeVisible();
  await expect(dialog).toHaveCount(0);

  await holder.page.reload();
  await expect(holder.page.getByRole("heading", { level: 1 })).toHaveText("Anda tidak punya akses");
});

/** An enrolled account with two live sessions, each in a browser of its own. */
async function twoSessions(browser: Browser) {
  const first = await newPerson(browser);
  const account = await setUp(first, await createAccount({ name: unique("Dua sesi") }));
  const second = await newPerson(browser);
  await open(second, "/login");
  await signIn(second, account);
  return { account, first, second };
}

test("AC5 accounts: a suspend ends both sessions, and a reactivate lets the owner in", async ({
  page,
  browser,
}) => {
  const { account, first, second } = await twoSessions(browser);
  await open(page, `/accounts/${account.id}`);
  await expect(fact(page, "Sesi aktif")).toHaveText("2");

  await confirmWithReason(await choose(page, "Tangguhkan"), "Tangguhkan");
  await expect(fact(page, "Status")).toHaveText("Ditangguhkan");
  await expect(fact(page, "Sesi aktif")).toHaveText("0");
  for (const person of [first, second]) {
    await person.reload();
    await expect(person).toHaveURL(/\/login\?/);
  }

  await confirmWithReason(await choose(page, "Aktifkan kembali"), "Aktifkan kembali");
  await expect(fact(page, "Status")).toHaveText("Aktif");
  await open(first, "/login");
  await signIn(first, account);
});

test("AC5 accounts: the focus returns to the menu after a suspend", async ({ page }) => {
  const account = await createAccount({ name: unique("Fokus") });
  await open(page, `/accounts/${account.id}`);
  await confirmWithReason(await choose(page, "Tangguhkan"), "Tangguhkan");
  await expect(fact(page, "Status")).toHaveText("Ditangguhkan");
  await expect(page.getByRole("button", { name: "Lainnya", exact: true })).toBeFocused();
});

test("BR4 end sessions signs the owner out", async ({ page, browser }) => {
  const owner = await newPerson(browser);
  const account = await setUp(owner, await createAccount({ name: unique("Akhiri") }));
  await open(page, `/accounts/${account.id}`);
  await confirmWithReason(await choose(page, "Akhiri semua sesi"), "Akhiri semua sesi");
  await expect(fact(page, "Sesi aktif")).toHaveText("0");
  await owner.reload();
  await expect(owner).toHaveURL(/\/login\?/);
});

test("BR24 a move changes the Jabatan, found by its Divisi", async ({ page }) => {
  const account = await createAccount({ name: unique("Pindah") });
  const role = await newRole("Divisi tujuan");
  await open(page, `/accounts/${account.id}`);
  const dialog = await choose(page, "Pindah Jabatan");
  await pick(dialog.getByRole("combobox", { name: "Jabatan" }), role.division.name);
  await confirmWithReason(dialog, "Pindah Jabatan");
  await expect(dialog).toHaveCount(0);
  await expect(fact(page, "Jabatan")).toHaveText(role.name);
});

test("BR4 unlock removes the lock of five wrong passwords", async ({ page, browser }) => {
  const account = await createAccount({ name: unique("Terkunci") });
  const stranger = await newPerson(browser);
  await open(stranger, "/login");
  for (let attempt = 0; attempt < 5; attempt++) {
    const answered = stranger.waitForResponse((r) => r.request().method() === "POST");
    await fillSignIn(stranger, account.email, `salah salah ${attempt}`);
    await answered;
  }
  await open(page, `/accounts/${account.id}`);
  await expect(fact(page, "Kunci")).toHaveText("Terkunci");
  await confirmWithReason(await choose(page, "Buka kunci"), "Buka kunci");
  await expect(fact(page, "Kunci")).toHaveText("Tidak terkunci");
});

test("BR3 a password reset shows the new password once", async ({ page, browser }) => {
  const account = await createAccount({ name: unique("Reset") });
  await open(page, `/accounts/${account.id}`);
  const dialog = await choose(page, "Reset password");
  await dialog.getByRole("button", { name: "Buat acak" }).click();
  const password = await dialog.getByRole("textbox", { name: "Password sementara" }).inputValue();
  await confirmWithReason(dialog, "Reset password");

  const secret = page.getByRole("dialog", { name: `Password sementara untuk ${account.name}` });
  await expect(secret.getByText(password, { exact: true })).toBeVisible();
  const titles = await watchTitle(page);
  await secret.getByRole("button", { name: "Tutup" }).click();
  await expect(secret).toHaveCount(0);
  expect(await page.content()).not.toContain(password);
  expect.soft(await titles(`Password sementara untuk ${account.name}`)).toEqual([]);

  const owner = await newPerson(browser);
  await open(owner, "/login");
  await fillSignIn(owner, account.email, password);
  await expect(owner).toHaveURL("/setup");
});

test("BR31 after a reset of the MFA the owner enrolls again", async ({ page, browser }) => {
  const account = await readyAccount(browser);
  await open(page, `/accounts/${account.id}`);
  await expect(fact(page, "MFA")).toHaveText("Aktif");
  await confirmWithReason(await choose(page, "Reset MFA"), "Reset MFA");
  await expect(fact(page, "MFA")).toHaveText("Belum aktif");

  const owner = await newPerson(browser);
  await open(owner, "/login");
  await fillSignIn(owner, account.email, account.password);
  await expect(owner).toHaveURL("/setup");
  await expect(owner.getByRole("button", { name: "Tampilkan kode QR" })).toBeVisible();
});

test("BR5 the own account shows its text and no action", async ({ page, superActor }) => {
  await open(page, `/accounts/${superActor.id}`);
  await expect(page.getByText("Ini akun Anda sendiri. Ubah lewat Akun saya.")).toBeVisible();
  await expect(page.getByRole("button", { name: "Ubah" })).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Lainnya" })).toHaveCount(0);
});

test("AC2 a read-only actor sees no write button, and no key means the 403 page", async ({
  browser,
}) => {
  const reader = await actorWith(browser, ["admin_accounts:read"]);
  const account = await createAccount({ name: unique("Dibaca") });
  await open(reader.page, "/accounts");
  await expect(reader.page.getByRole("table", { name: "Akun admin" })).toBeVisible();
  await expect(reader.page.getByRole("button", { name: "Akun baru" })).toHaveCount(0);
  await open(reader.page, `/accounts/${account.id}`);
  await expect(reader.page.getByRole("heading", { level: 1 })).toHaveText(account.name);
  await expect(reader.page.getByRole("button", { name: "Ubah" })).toHaveCount(0);
  await expect(reader.page.getByRole("button", { name: "Lainnya" })).toHaveCount(0);

  const stranger = await actorWith(browser, []);
  await open(stranger.page, "/accounts");
  await expect(stranger.page.getByRole("heading", { level: 1 })).toHaveText(
    "Anda tidak punya akses",
  );
});

test("AC6 accounts: the search reloads the table and stays out of the URL", async ({ page }) => {
  const name = unique("Dicari");
  await createAccount({ name });
  const urls: string[] = [];
  page.on("request", (request) => urls.push(request.url()));
  await open(page, "/accounts");
  await page.getByRole("searchbox", { name: "Cari nama atau email" }).fill(name);

  await expect(page.getByText("1 akun di halaman ini")).toBeVisible();
  await expect(row(page, name)).toBeVisible();
  const suffix = name.split(" ")[1]!;
  expect(page.url()).not.toContain(suffix);
  expect(urls.filter((url) => url.includes(suffix))).toEqual([]);
});

test("AC8 accounts: a limited actor finds a far Jabatan and no system Jabatan", async ({
  browser,
}) => {
  const actor = await actorWith(browser, ["admin_accounts:read", "admin_accounts:write"]);
  await open(actor.page, "/accounts");
  await actor.page.getByRole("button", { name: "Akun baru" }).click();
  const sheet = actor.page.getByRole("dialog", { name: "Akun baru" });
  const combobox = sheet.getByRole("combobox", { name: "Jabatan" });
  await pick(combobox, seed().lastRole.position.name);

  await combobox.click();
  await actor.page.getByRole("combobox", { name: "Cari" }).fill(seed().system.position.name);
  await expect(actor.page.getByText("Tidak ada yang cocok.")).toBeVisible();
  await expect(actor.page.getByRole("option")).toHaveCount(0);
});

test("AC8 accounts: a Super Admin finds the system Jabatan", async ({ page }) => {
  await open(page, "/accounts");
  await pick(page.getByRole("combobox", { name: "Jabatan" }), seed().system.position.name);
});

test("AC11 a short text sends no search and shows the hint", async ({ page }) => {
  const bodies: string[] = [];
  const options: string[] = [];
  page.on("request", (request) => {
    const url = new URL(request.url());
    if (url.pathname === "/bff/accounts") bodies.push(request.postDataJSON().q ?? "");
    if (url.pathname === "/bff/options/role") options.push(url.searchParams.get("q") ?? "");
  });
  await page.clock.install();
  await open(page, "/accounts");
  const box = page.getByRole("searchbox", { name: "Cari nama atau email" });
  await box.fill("ab");
  await box.press("Enter");
  await page.clock.runFor(1000);
  await expect(page.getByText(HINT)).toBeVisible();

  await page.getByRole("combobox", { name: "Jabatan" }).click();
  const command = page.getByRole("combobox", { name: "Cari", exact: true });
  await command.fill("ab");
  await page.clock.runFor(1000);
  await expect(page.getByText(HINT)).toHaveCount(2);

  // A text that is long enough is sent, so the two lists above did record.
  await command.fill("abc");
  await page.clock.runFor(1000);
  await expect.poll(() => options).toContain("abc");
  expect(options).not.toContain("ab");
  await page.keyboard.press("Escape");
  await box.fill("abc");
  await box.press("Enter");
  await expect.poll(() => bodies).toContain("abc");
  expect(bodies).not.toContain("ab");
});

test("FD04 the pager goes forward, back, and to the first page after a reload", async ({
  page,
}) => {
  await open(page, `/accounts?role_id=${seed().crowded.id}`);
  const rows = page.getByRole("table", { name: "Akun admin" }).getByRole("row");
  await expect(rows).toHaveCount(21);
  await page.getByRole("button", { name: "Berikutnya" }).click();
  await expect(rows).toHaveCount(6);
  await page.getByRole("button", { name: "Sebelumnya" }).click();
  await expect(rows).toHaveCount(21);
  await page.getByRole("button", { name: "Berikutnya" }).click();
  await expect(rows).toHaveCount(6);
  await page.reload({ waitUntil: "networkidle" });
  await page.getByRole("button", { name: "Halaman pertama" }).click();
  await expect(rows).toHaveCount(21);
});

test("AC24 a move with an old version shows the reload", async ({ page }) => {
  const account = await createAccount({ name: unique("Versi lama") });
  const role = await newRole("Divisi versi");
  await open(page, `/accounts/${account.id}`);
  const dialog = await choose(page, "Pindah Jabatan");
  await admin(
    `/admin/accounts/${account.id}`,
    { name: `${account.name} baru`, email: account.email, version: 1 },
    "PATCH",
  );
  await pick(dialog.getByRole("combobox", { name: "Jabatan" }), role.division.name);
  await confirmWithReason(dialog, "Pindah Jabatan");

  await expect(
    dialog.getByText("Data ini sudah diubah orang lain. Muat ulang untuk melihat data terbaru."),
  ).toBeVisible();
  await dialog.getByRole("button", { name: "Muat ulang" }).click();
  await expect(dialog).toHaveCount(0);
});

test("AC25 a server error in a reason dialog shows text and no reload", async ({ page }) => {
  const account = await createAccount({ name: unique("Galat") });
  await open(page, `/accounts/${account.id}`);
  let reads = 0;
  page.on("request", (request) => {
    if (request.url().includes(`/bff/accounts/${account.id}`)) reads += 1;
  });
  for (const [status, code, text] of [
    [409, "own_account", "Ini akun Anda sendiri. Ubah lewat Akun saya."],
    [409, "inactive", "Jabatan atau Divisinya sudah nonaktif. Pilih yang lain."],
    [422, "validation", "Isian ditolak."],
    [500, "internal", "Terjadi kesalahan."],
  ] as const) {
    await page.unrouteAll();
    await page.route(
      (url) => url.search === "?/suspend",
      (route) => route.fulfill({ json: refusal("suspend", status, code, text) }),
    );
    const dialog = await choose(page, "Tangguhkan");
    await confirmWithReason(dialog, "Tangguhkan");
    await expect(dialog.getByText(text)).toBeVisible();
    await expect(dialog.getByRole("button", { name: "Muat ulang" })).toHaveCount(0);
    await dialog.getByRole("button", { name: "Batal" }).click();
    await expect(dialog).toHaveCount(0);
  }
  expect(reads).toBe(0);
});
