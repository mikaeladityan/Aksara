// The close and the reopen of a Lembaga (BR20, BR21).
import {
  ageClosed,
  countMembers,
  done,
  ENDED_INVITATION,
  expect,
  heading,
  invite,
  mailedInvitation,
  member,
  newEmail,
  open,
  openMembers,
  openTenant,
  owner,
  question,
  SUBJECTS,
  test,
  waitForMail,
} from "./support.ts";

test("AC14, AC15 a close mails every Pemilik and locks all out, and a reopen on day 29 restores", async ({
  page,
  browser,
}) => {
  const { tenant, person } = await owner(page);
  const second = await member(browser, tenant, "Rina Pemilik", "owner");
  const sari = await member(browser, tenant, "Sari Wulandari", "teacher");
  const invited = newEmail();
  await openMembers(page);
  await invite(page, invited);
  await done(page, "Undangan dikirim.");
  const link = await mailedInvitation(invited);

  await open(page, "/lembaga");
  const ask = question(page, `Tutup ${tenant.name}?`);
  const typed = ask.getByRole("textbox", { name: "Ketik nama Lembaga" });
  const reason = ask.getByRole("textbox", { name: "Alasan" });
  const confirm = ask.getByRole("button", { name: "Tutup Lembaga" });
  await page.getByRole("button", { name: "Tutup Lembaga" }).click();
  await ask.getByRole("button", { name: "Batal" }).click();
  await expect(ask).toHaveCount(0);
  await expect(page).toHaveURL("/lembaga");
  await expect(heading(page)).toHaveText(tenant.name);

  await page.getByRole("button", { name: "Tutup Lembaga" }).click();
  await typed.fill("Nama yang salah");
  await reason.fill("minta budi@example.test");
  await confirm.click();
  await expect(ask.getByText("Hapus email dari alasan.")).toBeVisible();
  await reason.fill("Kegiatan selesai.\nSampai jumpa.");
  await confirm.click();
  await expect(ask.getByText("Nama yang diketik tidak sama dengan nama Lembaga.")).toBeVisible();
  await typed.fill(tenant.name);
  await confirm.click();
  await done(page, `Lembaga “${tenant.name}” ditutup.`);
  await expect(page).toHaveURL("/");

  for (const email of [person.email, second.person.email]) {
    await waitForMail(email, SUBJECTS.closed);
  }
  for (const screen of [second.page, sari.page]) {
    await open(screen, "/lembaga");
    await expect(screen).toHaveURL("/");
    await expect(screen.getByRole("button", { name: `Buka ${tenant.name}` })).toHaveCount(0);
  }
  await expect(sari.page.getByText(tenant.name)).toHaveCount(0);
  await open(sari.page, link);
  await expect(heading(sari.page)).toHaveText(ENDED_INVITATION);

  ageClosed(tenant.id, "29 days");
  await open(page, "/");
  const again = page.getByRole("button", { name: `Buka kembali ${tenant.name}` });
  const reopen = question(page, `Buka kembali ${tenant.name}?`);
  await expect(page.getByText(/^Ditutup, akan dihapus /)).toBeVisible();
  await again.click();
  await reopen.getByRole("button", { name: "Batal" }).click();
  await expect(reopen).toHaveCount(0);
  await expect(page).toHaveURL("/");
  await expect(again).toBeVisible();
  await again.click();
  await reopen.getByRole("button", { name: "Buka kembali" }).click();
  await done(page, `Lembaga “${tenant.name}” dibuka kembali.`);
  await expect(page).toHaveURL("/");
  await expect(page.getByRole("button", { name: `Buka ${tenant.name}` })).toBeVisible();

  // The members can work again, and the old invitation stays ended.
  await openTenant(sari.page, tenant.name);
  expect(countMembers(tenant.id, sari.person.email)).toBe(1);
  await openTenant(second.page, tenant.name);
  await openTenant(page, tenant.name);
  await openMembers(page, "?tab=invitations");
  await expect(page.getByText("Belum ada undangan.")).toBeVisible();
  await open(sari.page, link);
  await expect(heading(sari.page)).toHaveText(ENDED_INVITATION);
  await second.page.context().close();
  await sari.page.context().close();
});
