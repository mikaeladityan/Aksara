// The chart and the two sheets of /organization (docs/modules/admin-organization).
import type { Page } from "@playwright/test";
import {
  admin,
  adminTest as test,
  chart,
  confirmWithReason,
  createAccount,
  createDivision,
  expect,
  newRole,
  open,
  pick,
  seed,
  toast,
  toastCount,
  unique,
} from "./support.ts";

const node = (page: Page, name: string) => chart(page).getByRole("button", { name, exact: true });
const sheet = (page: Page, name: string) => page.getByRole("dialog", { name, exact: true });
const jabatan = (page: Page, division: string) =>
  chart(page).getByRole("list", { name: `Jabatan ${division}` });

type Row = { id: string; parent_id: string | null; status: string; roles: { id: string }[] };
const divisionOf = async (id: string): Promise<Row> =>
  (await admin("/admin/organization")).divisions.find((row: Row) => row.id === id);

async function addDivision(page: Page, dialog: string, name: string) {
  const form = sheet(page, dialog);
  await form.getByRole("textbox", { name: "Nama" }).fill(name);
  await form.getByRole("button", { name: "Simpan" }).click();
  await expect(form).toHaveCount(0);
}

test("AC1 organization: a Divisi, a sub-Divisi, and a Jabatan are made on the chart", async ({
  page,
}) => {
  const [top, child] = [unique("Direksi"), unique("Operasional")];
  await open(page, "/organization");
  await page.getByRole("button", { name: "Divisi puncak", exact: true }).click();
  await addDivision(page, "Divisi puncak", top);
  await expect(toast(page, "Divisi dibuat.")).toBeVisible();

  await node(page, top).click();
  await sheet(page, top).getByRole("button", { name: "Tambah sub-divisi" }).click();
  await addDivision(page, "Tambah sub-divisi", child);
  await page.keyboard.press("Escape");
  await expect(sheet(page, top)).toHaveCount(0);

  await node(page, child).click();
  await sheet(page, child).getByRole("combobox", { name: "Tambah jabatan" }).click();
  await page.getByRole("combobox", { name: "Cari" }).fill(seed().shared.name);
  await page.getByRole("option", { name: seed().shared.name, exact: true }).click();
  await expect(toast(page, "Jabatan dibuat.")).toBeVisible();
  await page.keyboard.press("Escape");

  await expect(node(page, top)).toBeVisible();
  await expect(node(page, child)).toBeVisible();
  const row = jabatan(page, child).getByRole("button", { name: seed().shared.name });
  await row.click();
  const role = sheet(page, `${child} · ${seed().shared.name}`);
  await expect(role.getByText("Belum ada izin.", { exact: false })).toBeVisible();
  await expect(role.getByText(`${top} / ${child}`)).toBeVisible();
});

test("AC2 organization: a move below itself is refused and the chart does not change", async ({
  page,
}) => {
  const top = await createDivision(unique("Direksi"));
  const next = await createDivision(unique("Operasional"));
  const below = await createDivision(unique("Anak"), { parent: top });
  await open(page, `/organization?division=${top.id}`);
  const dialog = sheet(page, top.name);
  const parent = dialog.getByRole("combobox", { name: "Induk" });

  await parent.click();
  await page.getByRole("combobox", { name: "Cari" }).fill(below.name);
  await expect(page.getByText("Tidak ada yang cocok.")).toBeVisible();
  await page.keyboard.press("Escape");

  await pick(parent, next.name);
  // Another person moves the new parent below this Divisi before the save.
  await admin(`/admin/divisions/${next.id}`, { parent_id: top.id, version: 1 }, "PATCH");
  await dialog.getByRole("button", { name: "Simpan" }).click();

  await expect(
    dialog.getByText("Divisi tidak bisa dipindah ke bawah dirinya sendiri."),
  ).toBeVisible();
  expect((await divisionOf(top.id)).parent_id).toBeNull();
  // After the read above, a toast of this save would be on screen.
  expect(await toastCount(page, "Divisi disimpan.")).toBe(0);
});

test("AC4 organization: a hide with a sub-Divisi or an Account names the reason", async ({
  page,
}) => {
  const top = await createDivision(unique("Berisi"));
  const role = await newRole("Sub berisi", [], top);
  await createAccount({ role: role.id, name: unique("Penghuni") });

  await open(page, `/organization?division=${top.id}`);
  const hide = sheet(page, top.name).getByRole("button", { name: "Sembunyikan", exact: true });
  await expect(hide).toBeDisabled();
  await expect(hide).toHaveAccessibleDescription("Divisi ini masih punya sub-divisi aktif.");

  await open(page, `/organization?division=${role.division.id}`);
  const below = sheet(page, role.division.name).getByRole("button", {
    name: "Sembunyikan",
    exact: true,
  });
  await expect(below).toBeDisabled();
  await expect(below).toHaveAccessibleDescription(
    "Masih ada akun di jabatan divisi ini. Pindahkan akunnya dulu.",
  );
  expect((await divisionOf(top.id)).status).toBe("active");
  expect((await divisionOf(role.division.id)).status).toBe("active");
});

test("AC5 organization: an empty Divisi is hidden, shown again, and deleted", async ({ page }) => {
  const division = await createDivision(unique("Kosong"));
  await open(page, "/organization");
  await node(page, division.name).click();
  await sheet(page, division.name).getByRole("button", { name: "Sembunyikan" }).click();
  await confirmWithReason(page.getByRole("alertdialog"), "Sembunyikan");

  await expect(toast(page, "Divisi disembunyikan.")).toBeVisible();
  await expect(sheet(page, division.name)).toHaveCount(0);
  await expect(node(page, division.name)).toHaveCount(0);
  await expect(chart(page)).toBeFocused();

  await page.getByRole("button", { name: /^Divisi tersembunyi/ }).click();
  await page.getByRole("button", { name: `Tampilkan lagi ${division.name}` }).click();
  await confirmWithReason(page.getByRole("alertdialog"), "Tampilkan lagi");
  await expect(toast(page, "Divisi ditampilkan.")).toBeVisible();

  await node(page, division.name).click();
  await sheet(page, division.name).getByRole("button", { name: "Hapus", exact: true }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Hapus", exact: true }).click();
  await expect(toast(page, "Divisi dihapus.")).toBeVisible();
  await expect(node(page, division.name)).toHaveCount(0);
  await expect(chart(page)).toBeFocused();
});

test("AC7 organization: a Jabatan is deleted after its Account moved away", async ({ page }) => {
  const role = await newRole("Akan hapus");
  const target = await newRole("Tujuan pindah");
  const name = unique("Penghuni pindah");
  await createAccount({ role: role.id, name });
  await open(page, "/organization");
  const button = jabatan(page, role.division.name).getByRole("button");
  await button.click();
  const remove = sheet(page, role.name).getByRole("button", { name: "Hapus jabatan" });
  await expect(remove).toBeDisabled();
  await expect(remove).toHaveAccessibleDescription(
    "Jabatan hanya bisa dihapus bila tidak ada akun di dalamnya.",
  );
  await page.keyboard.press("Escape");
  await expect(button).toBeFocused();

  await jabatan(page, target.division.name).getByRole("button").click();
  const into = sheet(page, target.name);
  await into.getByRole("combobox", { name: "Pindahkan akun ke sini" }).click();
  await page.getByRole("combobox", { name: "Cari" }).fill(name);
  await page.getByRole("option", { name }).click();
  const move = page.getByRole("alertdialog", {
    name: `Pindahkan akun ${name} ke ${target.name}?`,
  });
  await confirmWithReason(move, "Pindah Jabatan");
  await expect(toast(page, "Jabatan dipindah.")).toBeVisible();
  await expect(into.getByRole("link", { name: `Detail ${name}` })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(into).toHaveCount(0);

  await button.click();
  await remove.click();
  await page
    .getByRole("alertdialog", { name: `Hapus jabatan ${role.name}?` })
    .getByRole("button", { name: "Hapus jabatan" })
    .click();
  await expect(toast(page, "Jabatan dihapus.")).toBeVisible();
  await expect(button).toHaveCount(0);
  await expect(chart(page)).toBeFocused();
});

test("AC13 organization: a search keeps the parents and stays out of the URL", async ({ page }) => {
  const top = await createDivision(unique("Induk cari"));
  const role = await newRole("Anak cari", [], top);
  const other = await createDivision(unique("Lain cari"));
  const person = `Cari ${crypto.randomUUID().slice(0, 8)}`;
  await createAccount({ role: role.id, name: person });
  const urls: string[] = [];
  page.on("request", (request) => urls.push(decodeURIComponent(request.url())));
  await open(page, "/organization");
  const box = page.getByRole("searchbox", { name: "Cari divisi, jabatan, atau akun" });
  await expect(node(page, other.name)).toBeVisible();

  await box.fill(role.division.name);
  await expect(node(page, other.name)).toHaveCount(0);
  await expect(node(page, role.division.name)).toBeVisible();
  await expect(node(page, top.name)).toBeVisible();

  await box.fill(seed().staff.position.name);
  await expect(node(page, seed().home.name)).toBeVisible();
  await expect(node(page, role.division.name)).toHaveCount(0);

  await box.fill(person);
  await expect(node(page, role.division.name)).toBeVisible();
  await expect(node(page, top.name)).toBeVisible();
  await expect(node(page, seed().home.name)).toHaveCount(0);

  await box.fill(`${person} tidak ada`);
  await expect(page.getByText("Tidak ada divisi, jabatan, atau akun yang cocok.")).toBeVisible();

  await expect(page).toHaveURL("/organization");
  expect(urls.filter((url) => url.includes(person.split(" ")[1]!))).toEqual([]);
});

test("AC1 organization: Back closes a sheet and the focus returns", async ({ page }) => {
  const division = await createDivision(unique("Tutup"));
  await open(page, "/organization");
  await node(page, division.name).click();
  await expect(sheet(page, division.name)).toBeVisible();
  await page.goBack();
  await expect(sheet(page, division.name)).toHaveCount(0);
  await expect(page).toHaveURL("/organization");
  await expect(node(page, division.name)).toBeFocused();
});

test("AC1 organization: a link to an unknown Jabatan says that it is gone", async ({ page }) => {
  await open(page, `/organization?role=${crypto.randomUUID()}`);
  await expect(page.getByText("Data ini sudah dihapus.")).toBeVisible();
});
