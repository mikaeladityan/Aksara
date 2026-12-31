// Axe and sideways scroll on every screen of the Lembaga, in both themes (FU10).
import {
  account,
  checkAxe,
  done,
  expect,
  heading,
  invite,
  mailedInvitation,
  member,
  open,
  openMembers,
  owner,
  question,
  sheet,
  signIn,
  test,
} from "./support.ts";

test("AC1, AC6, AC7, AC14, AC15, AC18, AC21 every Lembaga screen passes the accessibility check", async ({
  page,
  browser,
}) => {
  const { tenant } = await owner(page);
  const other = await member(browser, tenant, "Rina Operator", "operator");
  await other.page.context().close();
  const sari = await account(browser, "Sari Wulandari");

  await checkAxe(page, "profile");
  await page.getByRole("button", { name: "Ubah", exact: true }).click();
  await expect(sheet(page, "Ubah profil Lembaga")).toBeVisible();
  await checkAxe(page, "edit sheet");
  await sheet(page, "Ubah profil Lembaga").getByRole("button", { name: "Batal" }).click();
  for (const [button, title] of [
    ["Tutup Lembaga", `Tutup ${tenant.name}?`],
    ["Keluar dari Lembaga", `Keluar dari ${tenant.name}?`],
  ] as const) {
    await page.getByRole("button", { name: button }).click();
    await expect(question(page, title)).toBeVisible();
    await checkAxe(page, button);
    await question(page, title).getByRole("button", { name: "Batal" }).click();
  }

  await openMembers(page);
  await checkAxe(page, "members tab");
  await page.getByRole("button", { name: "Undang anggota" }).click();
  await expect(sheet(page, "Undang anggota")).toBeVisible();
  await checkAxe(page, "invite sheet");
  await sheet(page, "Undang anggota").getByRole("textbox", { name: "Email" }).fill("x");
  await sheet(page, "Undang anggota").getByRole("button", { name: "Batal" }).click();
  await expect(question(page, "Buang perubahan?")).toBeVisible();
  await checkAxe(page, "discard question");
  await question(page, "Buang perubahan?").getByRole("button", { name: "Buang" }).click();
  await page.getByRole("button", { name: "Ubah peran Rina Operator" }).click();
  await expect(sheet(page, "Ubah peran")).toBeVisible();
  await checkAxe(page, "roles sheet");
  await sheet(page, "Ubah peran").getByRole("button", { name: "Batal" }).click();
  await page.getByRole("button", { name: "Hapus Rina Operator" }).click();
  const remove = question(page, "Hapus Rina Operator dari Lembaga?");
  await expect(remove).toBeVisible();
  await checkAxe(page, "remove dialog");
  await remove.getByRole("button", { name: "Batal" }).click();

  await invite(page, sari.person.email);
  await done(page, "Undangan dikirim.");
  await openMembers(page, "?tab=invitations");
  await checkAxe(page, "invitations tab");
  await page.getByRole("button", { name: `Tarik ${sari.person.email}` }).click();
  const withdraw = question(page, `Tarik undangan untuk ${sari.person.email}?`);
  await expect(withdraw).toBeVisible();
  await checkAxe(page, "withdraw dialog");
  await withdraw.getByRole("button", { name: "Batal" }).click();

  await signIn(sari.page, sari.person);
  await expect(sari.page.getByText("Undangan untuk Anda")).toBeVisible();
  await checkAxe(sari.page, "home with an invitation");
  await open(sari.page, await mailedInvitation(sari.person.email));
  await expect(heading(sari.page)).toHaveText(tenant.name);
  await checkAxe(sari.page, "invitation");
  await sari.page.getByRole("button", { name: "Tolak", exact: true }).click();
  await expect(question(sari.page, `Tolak undangan dari ${tenant.name}?`)).toBeVisible();
  await checkAxe(sari.page, "decline question");
  await sari.page.context().close();

  await open(page, "/");
  await expect(page.getByRole("button", { name: `Buka ${tenant.name}` })).toBeVisible();
  await checkAxe(page, "home with a Lembaga");
  await page.getByRole("button", { name: "Buat Lembaga" }).first().click();
  await expect(sheet(page, "Buat Lembaga")).toBeVisible();
  await checkAxe(page, "create sheet");
  await sheet(page, "Buat Lembaga").getByRole("button", { name: "Batal" }).click();

  await open(page, "/lembaga");
  await page.getByRole("button", { name: "Tutup Lembaga" }).click();
  const close = question(page, `Tutup ${tenant.name}?`);
  await close.getByRole("textbox", { name: "Ketik nama Lembaga" }).fill(tenant.name);
  await close.getByRole("textbox", { name: "Alasan" }).fill("Kegiatan selesai");
  await close.getByRole("button", { name: "Tutup Lembaga" }).click();
  await expect(page).toHaveURL("/");
  await expect(page.getByText(/^Ditutup, akan dihapus /)).toBeVisible();
  await checkAxe(page, "home with a closed Lembaga");
  await page.getByRole("button", { name: `Buka kembali ${tenant.name}` }).click();
  await expect(question(page, `Buka kembali ${tenant.name}?`)).toBeVisible();
  await checkAxe(page, "reopen question");
});
