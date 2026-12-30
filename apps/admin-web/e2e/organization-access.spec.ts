// The keys of a Jabatan: the permission dialog and who may see what (docs/modules/admin-organization).
import type { Page } from "@playwright/test";
import {
  actorWith,
  admin,
  adminTest as test,
  answerAfter,
  asAccount,
  chart,
  expect,
  newRole,
  open,
  openPermissions,
  revokeSessions,
  savePermissions,
  seed,
  toast,
  toastCount,
} from "./support.ts";

const STALE = "Data ini sudah diubah orang lain. Muat ulang untuk melihat data terbaru.";

const box = (dialog: ReturnType<Page["getByRole"]>, name: string) =>
  dialog.getByRole("checkbox", { name, exact: true });
const keysOf = async (id: string): Promise<string[]> =>
  (await admin(`/admin/roles/${id}`)).permissions;

test("AC8 organization: a key that the actor lacks is off, and the API refuses it", async ({
  browser,
}) => {
  const actor = await actorWith(browser, [
    "admin_org:read",
    "admin_org:write",
    "admin_accounts:read",
  ]);
  const target = await newRole("Target terbatas");
  const dialog = await openPermissions(actor.page, target);
  const write = box(dialog, "Kelola akun");
  await expect(write).toBeDisabled();
  await expect(write).toHaveAccessibleDescription(/Anda tidak memegang izin ini/);
  await expect(
    dialog.getByRole("radiogroup", { name: "Level Akun admin" }).getByRole("radio", {
      name: "Penuh",
    }),
  ).toBeDisabled();

  const { status, json } = await asAccount(actor.account, `/admin/roles/${target.id}/permissions`, {
    permissions: ["admin_accounts:read", "admin_accounts:write"],
    reason: "UAT",
    version: 1,
  });
  expect([status, json.code]).toEqual([403, "permission_not_held"]);
  expect(await keysOf(target.id)).toEqual([]);
});

test("AC9 organization: the next request of the Account uses the new keys", async ({
  page,
  browser,
}) => {
  const holder = await actorWith(browser, []);
  await open(holder.page, "/accounts");
  await expect(holder.page.getByRole("heading", { level: 1 })).toHaveText("Anda tidak punya akses");

  const dialog = await openPermissions(page, holder.role);
  await box(dialog, "Lihat akun").click();
  await savePermissions(dialog);
  await expect(toast(page, "Hak akses disimpan.")).toBeVisible();

  await holder.page.reload();
  await expect(holder.page.getByRole("heading", { level: 1 })).toHaveText("Akun admin");
});

test("AC10 organization: the second save keeps its draft and shows Muat ulang", async ({
  page,
}) => {
  const target = await newRole("Dua tab");
  const second = await page.context().newPage();
  const late = await openPermissions(second, target);
  const first = await openPermissions(page, target);
  await box(late, "Lihat organisasi").click();
  await late.getByRole("textbox", { name: "Alasan" }).fill("Draf kedua");

  await box(first, "Lihat akun").click();
  await savePermissions(first);
  await expect(toast(page, "Hak akses disimpan.")).toBeVisible();

  await late.getByRole("button", { name: "Simpan hak akses" }).click();
  await expect(late.getByText(STALE)).toBeVisible();
  await expect(box(late, "Lihat organisasi")).toBeChecked();
  await expect(box(late, "Lihat akun")).not.toBeChecked();
  expect(await keysOf(target.id)).toEqual(["admin_accounts:read"]);

  await late.getByRole("button", { name: "Muat ulang" }).click();
  await second
    .getByRole("alertdialog", { name: "Buang perubahan?" })
    .getByRole("button", { name: "Buang" })
    .click();
  await expect(box(late, "Lihat akun")).toBeChecked();
  await expect(box(late, "Lihat organisasi")).not.toBeChecked();
});

test("AC11 organization: a read-only actor opens every sheet and sees no change button", async ({
  browser,
}) => {
  const reader = await actorWith(browser, ["admin_org:read"]);
  const page = reader.page;
  await open(page, "/organization");
  await expect(
    page.getByText("Mode lihat. Anda bisa membuka divisi dan jabatan, tetapi tidak bisa", {
      exact: false,
    }),
  ).toBeVisible();
  await expect(page.getByRole("button", { name: "Divisi puncak" })).toHaveCount(0);

  const home = seed().home.name;
  await chart(page).getByRole("button", { name: home, exact: true }).click();
  const division = page.getByRole("dialog", { name: home, exact: true });
  await expect(division.getByRole("button", { name: seed().staff.position.name })).toBeVisible();
  await expect(
    division.getByRole("button", { name: /^(Simpan|Tambah sub-divisi|Sembunyikan|Hapus)$/ }),
  ).toHaveCount(0);
  await expect(division.getByRole("combobox")).toHaveCount(0);

  // The other order of these two reads is the test below.
  await answerAfter(page, "/bff/roles/", "/bff/permissions");
  await open(page, `/organization?role=${seed().staff.id}`);
  const role = page.getByRole("dialog", { name: seed().staff.name, exact: true });
  await expect(role.getByText("Belum ada izin.", { exact: false })).toBeVisible();
  await expect(
    role.getByRole("button", { name: /^(Atur hak akses|Salin dari Jabatan…|Hapus jabatan)$/ }),
  ).toHaveCount(0);

  await open(page, "/organization?tab=positions");
  await expect(page.getByRole("heading", { name: "Urutan pangkat" })).toBeVisible();
  await expect(
    page.getByRole("button", { name: /^(Posisi baru|Naikkan|Turunkan|Ubah|Hapus)/ }),
  ).toHaveCount(0);

  const stranger = await actorWith(browser, []);
  await open(stranger.page, "/organization");
  await expect(stranger.page.getByRole("heading", { level: 1 })).toHaveText(
    "Anda tidak punya akses",
  );
});

test("AC11 organization: a read-only sheet shows the keys when the registry answers last", async ({
  browser,
}) => {
  const { page } = await actorWith(browser, ["admin_org:read"]);
  await answerAfter(page, "/bff/permissions", "/bff/roles/");
  await page.goto(`/organization?role=${seed().staff.id}`);
  const role = page.getByRole("dialog", { name: seed().staff.name, exact: true });
  await expect(role.getByText("Belum ada izin.", { exact: false })).toBeVisible();
});

test("AC12 organization: the system Jabatan shows full access and only the move of a Super Admin", async ({
  page,
  browser,
}) => {
  const system = seed().system;
  const sheetOf = async (person: Page) => {
    await open(person, `/organization?role=${system.id}`);
    const dialog = person.getByRole("dialog", { name: system.name, exact: true });
    await expect(
      dialog.getByText("Akses penuh. Jabatan sistem memegang semua izin."),
    ).toBeVisible();
    await expect(
      dialog.getByRole("button", { name: /^(Atur hak akses|Salin dari Jabatan…|Hapus jabatan)$/ }),
    ).toHaveCount(0);
    // The Accounts are listed, so the move field has had its chance to show.
    await expect(dialog.getByRole("link", { name: /^Detail / }).first()).toBeVisible();
    return dialog;
  };
  const move = { name: "Pindahkan akun ke sini" };
  await expect((await sheetOf(page)).getByRole("combobox", move)).toBeVisible();

  const actor = await actorWith(browser, [
    "admin_org:read",
    "admin_org:write",
    "admin_accounts:read",
    "admin_accounts:write",
  ]);
  await expect((await sheetOf(actor.page)).getByRole("combobox", move)).toHaveCount(0);

  await open(page, "/organization");
  await expect(
    chart(page)
      .getByRole("list", { name: `Jabatan ${system.division.name}` })
      .getByLabel("Jabatan sistem"),
  ).toBeVisible();
});

test("AC14 organization: a copy fills the draft and saves nothing before the save", async ({
  page,
}) => {
  const source = await newRole("Sumber salin", ["admin_accounts:read", "admin_org:read"]);
  const target = await newRole("Tujuan salin");
  const posts: string[] = [];
  page.on("request", (request) => {
    if (request.url().includes("setPermissions")) posts.push(request.url());
  });
  await open(page, `/organization?role=${target.id}`);
  await page.getByRole("button", { name: "Salin dari Jabatan…" }).click();
  await page.getByRole("combobox", { name: "Cari", exact: true }).fill(source.division.name);
  await page.getByRole("option", { name: source.name }).click();

  const dialog = page.getByRole("dialog", { name: /^Hak akses · / });
  await expect(box(dialog, "Lihat akun")).toBeChecked();
  await expect(box(dialog, "Lihat organisasi")).toBeChecked();
  await expect(
    dialog.getByText(`Pilihan diganti dengan hak akses ${source.name}.`, { exact: false }),
  ).toBeVisible();
  expect(posts).toEqual([]);
  expect(await keysOf(target.id)).toEqual([]);

  await savePermissions(dialog);
  await expect(toast(page, "Hak akses disimpan.")).toBeVisible();
  expect((await keysOf(target.id)).sort()).toEqual(["admin_accounts:read", "admin_org:read"]);
});

test("AC9 organization: a dead session on a save goes to the sign-in with no success toast", async ({
  browser,
}) => {
  const actor = await actorWith(browser, ["admin_org:read", "admin_org:write"]);
  const target = await newRole("Sesi mati");
  const dialog = await openPermissions(actor.page, target);
  await box(dialog, "Lihat organisasi").click();
  await revokeSessions(actor.account);
  await savePermissions(dialog);

  await expect(actor.page).toHaveURL(/\/login\?reason=ended/);
  expect(await toastCount(actor.page, "disimpan")).toBe(0);
});

test("AC14 organization: removing Lihat with Kelola checked asks first", async ({ page }) => {
  const target = await newRole("Prasyarat", ["admin_accounts:read", "admin_accounts:write"]);
  const dialog = await openPermissions(page, target);
  const question = page.getByRole("alertdialog", { name: "Hapus izin Lihat akun?" });
  await box(dialog, "Lihat akun").click();
  await expect(question).toContainText("Kelola akun ikut dihapus karena memerlukan izin ini.");
  await question.getByRole("button", { name: "Batal" }).click();
  await expect(box(dialog, "Lihat akun")).toBeChecked();
  await expect(box(dialog, "Kelola akun")).toBeChecked();

  await box(dialog, "Lihat akun").click();
  await question.getByRole("button", { name: "Hapus" }).click();
  await expect(box(dialog, "Lihat akun")).not.toBeChecked();
  await expect(box(dialog, "Kelola akun")).not.toBeChecked();
});

test("AC14 organization: a draft asks before it is lost, and the focus returns", async ({
  page,
}) => {
  const target = await newRole("Draf hak");
  const dialog = await openPermissions(page, target);
  await box(dialog, "Lihat akun").click();
  const question = page.getByRole("alertdialog", { name: "Buang perubahan?" });
  await page.keyboard.press("Escape");
  await question.getByRole("button", { name: "Batal" }).click();
  await expect(box(dialog, "Lihat akun")).toBeChecked();

  await dialog.getByRole("button", { name: "Batal", exact: true }).click();
  await question.getByRole("button", { name: "Buang" }).click();
  await expect(dialog).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Atur hak akses" })).toBeFocused();
  expect(await keysOf(target.id)).toEqual([]);
});

test("AC14 organization: Back asks before a permission draft is lost", async ({ page }) => {
  const target = await newRole("Draf kembali");
  await open(page, "/organization?tab=positions");
  await page.getByRole("tab", { name: "Bagan" }).click();
  await page.locator(`[data-node="${target.id}"]`).click();
  await page.getByRole("button", { name: "Atur hak akses" }).click();
  const dialog = page.getByRole("dialog", { name: /^Hak akses · / });
  await box(dialog, "Lihat akun").click();
  const question = page.getByRole("alertdialog", { name: "Buang perubahan?" });

  await page.evaluate(() => history.back());
  await question.getByRole("button", { name: "Batal" }).click();
  await expect(box(dialog, "Lihat akun")).toBeChecked();

  await page.evaluate(() => history.back());
  await question.getByRole("button", { name: "Buang" }).click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  expect(await keysOf(target.id)).toEqual([]);
});

test("AC14 organization: Back asks before the draft of a new Divisi is lost", async ({ page }) => {
  await open(page, "/organization?tab=positions");
  await page.getByRole("tab", { name: "Bagan" }).click();
  await page.getByRole("button", { name: "Divisi puncak" }).click();
  const name = page.getByRole("dialog").getByRole("textbox", { name: "Nama" });
  await name.fill("Draf divisi");
  const question = page.getByRole("alertdialog", { name: "Buang perubahan?" });

  await page.evaluate(() => history.back());
  await question.getByRole("button", { name: "Batal" }).click();
  await expect(name).toHaveValue("Draf divisi");

  await page.evaluate(() => history.back());
  await question.getByRole("button", { name: "Buang" }).click();
  await expect(page).toHaveURL(/tab=positions/);
});

test("AC14 organization: two drafts of one Divisi get one question", async ({ page }) => {
  const target = await newRole("Dua draf");
  await open(page, "/organization?tab=positions");
  await page.getByRole("tab", { name: "Bagan" }).click();
  await page.locator(`[data-node="${target.division.id}"]`).click();
  const sheet = page.getByRole("dialog", { name: target.division.name });
  await sheet.getByRole("textbox", { name: "Nama" }).fill("Draf nama");
  await sheet.getByRole("button", { name: "Tambah sub-divisi" }).click();
  const below = page.getByRole("dialog", { name: "Tambah sub-divisi" });
  await below.getByRole("textbox", { name: "Nama" }).fill("Draf sub");

  await page.evaluate(() => history.back());
  const question = page.getByRole("alertdialog", { name: "Buang perubahan?" });
  await expect(question).toHaveCount(1);
  await question.getByRole("button", { name: "Buang" }).click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(question).toHaveCount(0);
});
