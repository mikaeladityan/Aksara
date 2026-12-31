// The ranked list is one for the whole database. Every test that makes or orders a Posisi is here,
// one after the other, so no other test changes the list under it.
import type { Page } from "@playwright/test";
import {
  actorWith,
  admin,
  adminTest as test,
  createDivision,
  expect,
  open,
  signOut,
  toast,
  toastCount,
  unique,
} from "./support.ts";

test.describe.configure({ mode: "default" });

const TAB = "/organization?tab=positions";
const STALE = "Daftar posisi sudah berubah. Muat ulang lalu susun lagi.";

type Position = { id: string; name: string; rank: number; version: number; is_system: boolean };
const positions = async (): Promise<Position[]> => {
  const { items } = await admin("/admin/positions");
  return (items as Position[]).filter((row) => !row.is_system).sort((a, b) => a.rank - b.rank);
};
const names = async () => (await positions()).map((row) => row.name);

/** Puts the order of the start back, with the versions of now. */
async function restore(ids: string[]) {
  const now = new Map((await positions()).map((row) => [row.id, row.version]));
  const body = { positions: ids.map((id) => ({ id, version: now.get(id) })) };
  await admin("/admin/positions/order", body, "PUT");
}

const up = (page: Page, name: string) =>
  page.getByRole("button", { name: `Naikkan ${name}`, exact: true });
const save = (page: Page) => page.getByRole("button", { name: "Simpan urutan" });

test("AC6 organization: the third Posisi moves up and the ranks stay 1 to n", async ({ page }) => {
  const before = await positions();
  const third = before[2]!;
  try {
    await open(page, TAB);
    await up(page, third.name).click();
    await expect(page.getByRole("status").filter({ hasText: third.name })).toHaveText(
      `${third.name} sekarang pangkat 2`,
    );
    await expect(up(page, third.name)).toBeFocused();
    await save(page).click();
    await expect(toast(page, "Urutan disimpan.")).toBeVisible();

    const after = await positions();
    expect(after.map((row) => row.rank)).toEqual(before.map((_, at) => at + 1));
    expect(after[1]!.id).toBe(third.id);
  } finally {
    await restore(before.map((row) => row.id));
  }
});

test("AC6 organization: a save from an old list is refused", async ({ page, browser }) => {
  const before = await positions();
  try {
    const other = await actorWith(browser, ["admin_org:read", "admin_org:write"]);
    await open(other.page, TAB);
    await open(page, TAB);
    await up(other.page, before[1]!.name).click();

    await up(page, before[2]!.name).click();
    await save(page).click();
    await expect(toast(page, "Urutan disimpan.")).toBeVisible();
    const saved = await names();

    await save(other.page).click();
    await expect(other.page.getByText(STALE)).toBeVisible();
    expect(await names()).toEqual(saved);
    // After the read above, a toast of this save would be on screen.
    expect(await toastCount(other.page, "Urutan disimpan.")).toBe(0);

    await other.page.getByRole("button", { name: "Muat ulang" }).first().click();
    await expect(save(other.page)).toHaveCount(0);
  } finally {
    await restore(before.map((row) => row.id));
  }
});

test("AC6 organization: a draft order asks before it is lost", async ({ page }) => {
  const before = await names();
  await open(page, TAB);
  await up(page, before[2]!).click();
  const question = page.getByRole("alertdialog", { name: "Buang perubahan?" });
  const away = page.getByRole("link", { name: "Akun admin" });
  await away.click();
  await question.getByRole("button", { name: "Batal" }).click();
  await expect(page).toHaveURL(TAB);
  await expect(save(page)).toBeVisible();

  await away.click();
  await question.getByRole("button", { name: "Buang" }).click();
  await expect(page).toHaveURL("/accounts");
  expect(await names()).toEqual(before);
});

test("AC6 organization: a sign-out with a draft order asks nothing", async ({ browser }) => {
  const before = await names();
  const { page } = await actorWith(browser, ["admin_org:read", "admin_org:write"]);
  await open(page, TAB);
  await up(page, before[2]!).click();
  await expect(save(page)).toBeVisible();

  // The session is over before the page changes, so a question would hold a dead page open.
  await signOut(page);
  await expect(page.getByRole("alertdialog")).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Masuk" })).toBeVisible();
  expect(await names()).toEqual(before);
});

test("AC1 organization: the sheet Divisi makes a new Posisi with its Jabatan", async ({ page }) => {
  const division = await createDivision(unique("Posisi baru di sini"));
  const name = unique("Koordinator");
  await open(page, `/organization?division=${division.id}`);
  const dialog = page.getByRole("dialog", { name: division.name, exact: true });
  await dialog.getByRole("combobox", { name: "Tambah jabatan" }).click();
  await page.getByRole("combobox", { name: "Cari" }).fill(name);
  await page.getByRole("option", { name: `Buat posisi “${name}”` }).click();

  await expect(toast(page, "Jabatan dibuat.")).toBeVisible();
  await expect(dialog.getByRole("button", { name })).toBeVisible();
  expect(await names()).toContain(name);
});
