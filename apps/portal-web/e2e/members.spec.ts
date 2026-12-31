// The members: rights of a Pemilik and an Admin Lembaga, removal, leave, reasons, and paging.
import {
  countMembers,
  done,
  editRoles,
  expect,
  GONE,
  heading,
  LAST_OWNER,
  member,
  openMembers,
  owner,
  question,
  REASON,
  row,
  seedMembers,
  sheet,
  test,
} from "./support.ts";

test("AC9 an Admin Lembaga sees no action on a Pemilik and cannot give a high role", async ({
  page,
  browser,
}) => {
  const { tenant } = await owner(page);
  const admin = await member(browser, tenant, "Rina Admin", "admin");
  const dodi = await member(browser, tenant, "Dodi Operator", "operator");
  await dodi.page.context().close();
  await openMembers(admin.page);
  await expect(row(admin.page, "Anggota", "Budi Santoso")).toBeVisible();
  await expect(admin.page.getByRole("button", { name: /Budi Santoso$/ })).toHaveCount(0);
  await admin.page.getByRole("button", { name: "Ubah peran Dodi Operator" }).click();
  const form = sheet(admin.page, "Ubah peran");
  await expect(form.getByRole("checkbox", { name: "Operator" })).toBeChecked();
  await expect(form.getByRole("checkbox", { name: "Admin Lembaga" })).toHaveCount(0);
  await expect(form.getByRole("checkbox", { name: "Pemilik" })).toHaveCount(0);
  await form.getByRole("button", { name: "Batal" }).click();
  await admin.page.getByRole("button", { name: "Undang anggota" }).click();
  const invite = sheet(admin.page, "Undang anggota");
  await expect(invite.getByRole("checkbox", { name: "Pengajar" })).toBeVisible();
  await expect(invite.getByRole("checkbox", { name: "Admin Lembaga" })).toHaveCount(0);
  await expect(invite.getByRole("checkbox", { name: "Pemilik" })).toHaveCount(0);
  await admin.page.context().close();
});

// The screens offer no forbidden action, so the refusal shows with a form that was open before the right was lost.
test("AC9 a role Admin Lembaga and the removal of a Pemilik are refused after the right is gone", async ({
  page,
  browser,
}) => {
  const { tenant, person } = await owner(page);
  const second = await member(browser, tenant, "Rina Pemilik", "owner");
  const dodi = await member(browser, tenant, "Dodi Operator", "operator");
  await dodi.page.context().close();

  await openMembers(second.page);
  const roles = await editRoles(second.page, "Dodi Operator", ["Admin Lembaga"], []);
  const third = await second.page.context().newPage();
  await openMembers(third);
  await third.getByRole("button", { name: "Hapus Budi Santoso" }).click();
  const removal = question(third, "Hapus Budi Santoso dari Lembaga?");
  await removal.getByRole("textbox", { name: "Alasan" }).fill(REASON);

  await openMembers(page);
  const demote = await editRoles(page, "Rina Pemilik", ["Admin Lembaga"], ["Pemilik"]);
  await demote.getByRole("button", { name: "Simpan" }).click();
  await done(page, "Peran disimpan.");

  const answer = second.page.waitForResponse((r) => r.url().includes("?/roles"));
  await roles.getByRole("button", { name: "Simpan" }).click();
  expect(await (await answer).json()).toMatchObject({ type: "failure", status: 403 });
  await expect(roles).toBeVisible();
  await expect(second.page.locator("[data-sonner-toast]")).toHaveCount(0);

  await removal.getByRole("button", { name: "Hapus anggota" }).click();
  await expect(removal.getByRole("alert")).toBeVisible();
  expect(countMembers(tenant.id, person.email)).toBe(1);
  await openMembers(page);
  await expect(row(page, "Anggota", "Dodi Operator")).not.toContainText("Admin Lembaga");
  await second.page.context().close();
});

test("AC10 the only Pemilik cannot leave and cannot give up the role", async ({ page }) => {
  const { tenant } = await owner(page);
  const ask = question(page, `Keluar dari ${tenant.name}?`);
  await page.getByRole("button", { name: "Keluar dari Lembaga" }).click();
  await ask.getByRole("button", { name: "Batal" }).click();
  await expect(ask).toHaveCount(0);
  await expect(page).toHaveURL("/lembaga");
  await page.getByRole("button", { name: "Keluar dari Lembaga" }).click();
  await ask.getByRole("button", { name: "Keluar dari Lembaga" }).click();
  await expect(ask.getByText(LAST_OWNER)).toBeVisible();
  await ask.getByRole("button", { name: "Batal" }).click();
  await expect(heading(page)).toHaveText(tenant.name);

  await openMembers(page);
  const form = await editRoles(page, "Budi Santoso", ["Pengajar"], ["Pemilik"]);
  await form.getByRole("button", { name: "Simpan" }).click();
  await expect(form.getByText(LAST_OWNER)).toBeVisible();
  await openMembers(page);
  await expect(row(page, "Anggota", "Budi Santoso")).toContainText("Pemilik");
});

test('AC10 a member leaves: "Batal" stays, and the confirm goes home', async ({
  page,
  browser,
}) => {
  const { tenant } = await owner(page);
  const sari = await member(browser, tenant, "Sari Wulandari", "teacher");
  const ask = question(sari.page, `Keluar dari ${tenant.name}?`);
  await sari.page.getByRole("button", { name: "Keluar dari Lembaga" }).click();
  await ask.getByRole("button", { name: "Batal" }).click();
  await expect(sari.page).toHaveURL("/lembaga");
  expect(countMembers(tenant.id, sari.person.email)).toBe(1);
  await sari.page.getByRole("button", { name: "Keluar dari Lembaga" }).click();
  await ask.getByRole("button", { name: "Keluar dari Lembaga" }).click();
  await done(sari.page, `Anda keluar dari ${tenant.name}.`);
  await expect(sari.page).toHaveURL("/");
  await expect(sari.page.getByRole("button", { name: `Buka ${tenant.name}` })).toHaveCount(0);
  expect(countMembers(tenant.id, sari.person.email)).toBe(0);
  await sari.page.context().close();
});

test("AC12 a removed person sees no data of the Lembaga at the next request", async ({
  page,
  browser,
}) => {
  const { tenant } = await owner(page);
  const sari = await member(browser, tenant, "Sari Wulandari", "admin");
  await openMembers(sari.page);

  await openMembers(page);
  const ask = question(page, "Hapus Sari Wulandari dari Lembaga?");
  await page.getByRole("button", { name: "Hapus Sari Wulandari" }).click();
  await ask.getByRole("button", { name: "Batal" }).click();
  await expect(ask).toHaveCount(0);
  await expect(page).toHaveURL("/lembaga/members");
  await expect(row(page, "Anggota", "Sari Wulandari")).toBeVisible();
  await page.getByRole("button", { name: "Hapus Sari Wulandari" }).click();
  await ask.getByRole("textbox", { name: "Alasan" }).fill(REASON);
  await ask.getByRole("button", { name: "Hapus anggota" }).click();
  await done(page, "Anggota dihapus.");
  await expect(page).toHaveURL("/lembaga/members");
  await expect(row(page, "Anggota", "Sari Wulandari")).toHaveCount(0);

  // The next request of Sari: the other tab of the list.
  await sari.page.getByRole("tab", { name: "Undangan" }).click();
  await expect(sari.page.getByRole("main").getByText(GONE)).toBeVisible();
  await expect(sari.page).toHaveURL("/");
  await expect(sari.page.getByText(tenant.name)).toHaveCount(0);
  await expect(sari.page.getByText("Budi Santoso", { exact: true })).toHaveCount(0);
  await sari.page.goto("/lembaga/members");
  await expect(sari.page).toHaveURL("/");
  await sari.page.context().close();
});

test("AC21 a removal needs a reason: none and an email are refused, line breaks pass", async ({
  page,
  browser,
}) => {
  const { tenant } = await owner(page);
  const sari = await member(browser, tenant, "Sari Wulandari", "teacher");
  await sari.page.context().close();
  await openMembers(page);
  await page.getByRole("button", { name: "Hapus Sari Wulandari" }).click();
  const ask = question(page, "Hapus Sari Wulandari dari Lembaga?");
  const reason = ask.getByRole("textbox", { name: "Alasan" });
  const confirm = ask.getByRole("button", { name: "Hapus anggota" });

  await confirm.click();
  await expect(ask.getByText("Isi alasan minimal 5 karakter.")).toBeVisible();
  await reason.fill("minta sari@example.test");
  await confirm.click();
  await expect(ask.getByText("Hapus email dari alasan.")).toBeVisible();
  expect(countMembers(tenant.id, sari.person.email)).toBe(1);

  await reason.fill("Pindah kota.\nTidak mengajar lagi.");
  await confirm.click();
  await done(page, "Anggota dihapus.");
  expect(countMembers(tenant.id, sari.person.email)).toBe(0);
});

test("AC9 a change of the own roles changes a second tab too", async ({ page, browser }) => {
  const { tenant } = await owner(page);
  const second = await member(browser, tenant, "Rina Pemilik", "owner");
  await second.page.context().close();
  const tab = await page.context().newPage();
  await openMembers(tab);
  await openMembers(page);
  await expect(tab.getByRole("button", { name: "Hapus Rina Pemilik" })).toBeVisible();

  const form = await editRoles(page, "Budi Santoso", ["Pengajar"], ["Pemilik"]);
  await form.getByRole("button", { name: "Simpan" }).click();
  await done(page, "Peran disimpan.");
  for (const screen of [page, tab]) {
    await expect(screen.getByRole("link", { name: "Anggota" })).toHaveCount(0);
    await expect(screen.getByRole("table", { name: "Anggota" })).toHaveCount(0);
    await expect(screen.getByText("Rina Pemilik")).toHaveCount(0);
  }
});

test("AC7 a list of more than 20 members is paged, and no name goes into the URL", async ({
  page,
}) => {
  const { tenant } = await owner(page);
  seedMembers(tenant.id, 25);
  await openMembers(page);
  const rows = page.getByRole("table", { name: "Anggota" }).locator("tbody tr");
  const previous = page.getByRole("button", { name: "Sebelumnya" });
  const next = page.getByRole("button", { name: "Berikutnya" });
  await expect(rows).toHaveCount(20);
  await expect(previous).toBeDisabled();
  await next.click();
  await expect(rows).toHaveCount(6);
  await expect(next).toBeDisabled();
  await expect(page).toHaveURL(/\/lembaga\/members\?cursor=[^&]+$/);
  const cursor = new URL(page.url()).searchParams.get("cursor")!;
  expect(Buffer.from(cursor, "base64url").toString()).not.toMatch(/Anggota|Budi|@/);

  await previous.click();
  await expect(rows).toHaveCount(20);
  await expect(page).toHaveURL("/lembaga/members");
  await openMembers(page, `?cursor=${encodeURIComponent(cursor)}`);
  await expect(rows).toHaveCount(6);
  await page.getByRole("button", { name: "Halaman pertama" }).click();
  await expect(rows).toHaveCount(20);

  await page.getByRole("combobox", { name: "Peran" }).click();
  await page.getByRole("option", { name: "Pemilik" }).click();
  await expect(rows).toHaveCount(1);
  await expect(page).toHaveURL("/lembaga/members?role=owner");
  await page.getByRole("button", { name: "Hapus filter" }).click();
  await expect(rows).toHaveCount(20);
});
