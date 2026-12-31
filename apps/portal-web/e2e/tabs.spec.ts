// A second tab of the same person: a switch, a leave, a removal, and a sign-out (FD05, FD10, AB12).
import {
  createTenant,
  done,
  expect,
  heading,
  member,
  open,
  openMembers,
  owner,
  question,
  REASON,
  row,
  sheet,
  signOut,
  switchTo,
  test,
} from "./support.ts";

const CHANGED = "Anda sudah berpindah Lembaga di tab lain. Muat ulang halaman ini.";

test("AC13 a switch in one tab loads the other tab with the new Lembaga", async ({ page }) => {
  const { tenant: first } = await owner(page);
  const second = await createTenant(page);
  const tab = await page.context().newPage();
  await open(tab, "/lembaga");
  await expect(heading(tab)).toHaveText(second.name);

  await switchTo(page, first.name);
  await expect(heading(page)).toHaveText(first.name);
  await expect(heading(tab)).toHaveText(first.name);
});

test("AB12 a switch against a tab with a draft: it stays, and its save changes nothing", async ({
  page,
}) => {
  const { tenant: first } = await owner(page);
  const second = await createTenant(page);
  const tab = await page.context().newPage();
  await open(tab, "/lembaga");
  await tab.getByRole("button", { name: "Ubah", exact: true }).click();
  const form = sheet(tab, "Ubah profil Lembaga");
  const name = form.getByRole("textbox", { name: "Nama Lembaga" });
  await name.fill("Nama dari tab lama");

  const asked = tab.waitForEvent("dialog");
  await switchTo(page, first.name);
  const dialog = await asked;
  expect(dialog.type()).toBe("beforeunload");
  await dialog.dismiss();
  await expect(name).toHaveValue("Nama dari tab lama");

  await form.getByRole("button", { name: "Simpan" }).click();
  await expect(form.getByText(CHANGED)).toBeVisible();
  await open(page, "/lembaga");
  await expect(heading(page)).toHaveText(first.name);
  await switchTo(page, second.name);
  await expect(heading(page)).toHaveText(second.name);
});

test("AB12 a switch against a tab with a draft: the person leaves the page, and the draft is gone", async ({
  page,
}) => {
  const { tenant: first } = await owner(page);
  await createTenant(page);
  const tab = await page.context().newPage();
  await open(tab, "/lembaga");
  await tab.getByRole("button", { name: "Ubah", exact: true }).click();
  const form = sheet(tab, "Ubah profil Lembaga");
  await form.getByRole("textbox", { name: "Nama Lembaga" }).fill("Nama dari tab lama");

  const asked = tab.waitForEvent("dialog");
  await switchTo(page, first.name);
  await (await asked).accept();
  await expect(heading(tab)).toHaveText(first.name);
  await expect(form).toHaveCount(0);
});

test("AC10 a leave in one tab takes the Lembaga away from the other tab", async ({
  page,
  browser,
}) => {
  const { tenant } = await owner(page);
  const sari = await member(browser, tenant, "Sari Wulandari", "teacher");
  const tab = await sari.page.context().newPage();
  await open(tab, "/lembaga");
  await expect(heading(tab)).toHaveText(tenant.name);

  await sari.page.getByRole("button", { name: "Keluar dari Lembaga" }).click();
  await question(sari.page, `Keluar dari ${tenant.name}?`)
    .getByRole("button", { name: "Keluar dari Lembaga" })
    .click();
  await expect(sari.page).toHaveURL("/");
  await expect(tab).toHaveURL("/");
  await expect(tab.getByRole("button", { name: `Buka ${tenant.name}` })).toHaveCount(0);
  await sari.page.context().close();
});

test("AC12 a removal in one tab drops the row in the other tab", async ({ page, browser }) => {
  const { tenant } = await owner(page);
  const sari = await member(browser, tenant, "Sari Wulandari", "teacher");
  await sari.page.context().close();
  const tab = await page.context().newPage();
  await openMembers(tab);
  await expect(row(tab, "Anggota", "Sari Wulandari")).toBeVisible();

  await openMembers(page);
  await page.getByRole("button", { name: "Hapus Sari Wulandari" }).click();
  const ask = question(page, "Hapus Sari Wulandari dari Lembaga?");
  await ask.getByRole("textbox", { name: "Alasan" }).fill(REASON);
  await ask.getByRole("button", { name: "Hapus anggota" }).click();
  await done(page, "Anggota dihapus.");
  await expect(row(tab, "Anggota", "Sari Wulandari")).toHaveCount(0);
});

test("AC13 a sign-out in one tab leaves no data of the Lembaga in the other tab", async ({
  page,
}) => {
  const { tenant } = await owner(page);
  const tab = await page.context().newPage();
  await openMembers(tab);
  await signOut(page);
  await expect(tab).toHaveURL(/\/login/);
  await expect(tab.getByText(tenant.name)).toHaveCount(0);
  await expect(tab.getByText("Budi Santoso")).toHaveCount(0);
});
