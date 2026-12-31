// The invitations: the real mail, the invitation page, and every way that one ends.
import {
  account,
  addMember,
  ageInvitation,
  ageMailSlot,
  countMembers,
  createAccount,
  done,
  draft,
  ENDED_INVITATION,
  expect,
  fillSignIn,
  heading,
  invite,
  mailedInvitation,
  mailsTo,
  member,
  newEmail,
  newPerson,
  open,
  openMembers,
  owner,
  question,
  REASON,
  row,
  seedSends,
  sheet,
  signIn,
  SUBJECTS,
  test,
  textOf,
  waitForMail,
} from "./support.ts";

const ALREADY_MEMBER = "Email ini sudah menjadi anggota.";
const ALREADY_INVITED = "Email ini sudah punya undangan. Kirim ulang dari tab Undangan.";
const SENT = "Undangan dikirim.";

test("AC4, AC5, AC6, AC7 a new person gets a neutral mail, registers, accepts, and is a member", async ({
  page,
  browser,
}) => {
  const { tenant } = await owner(page);
  const email = newEmail();
  await openMembers(page);
  await invite(page, email);
  await done(page, SENT);

  const mail = await waitForMail(email, SUBJECTS.invitation);
  const text = `${mail.Subject}\n${await textOf(mail)}`;
  // Booleans: a failure must not print the text, it holds a link.
  expect(text.includes(tenant.name), "the mail names the Lembaga").toBe(false);
  expect(text.includes("Budi Santoso"), "the mail names the inviter").toBe(false);
  const link = await mailedInvitation(email);

  // Sari has no account: the link of the mail leads to the sign-in.
  const sari = await newPerson(browser);
  await open(sari, link);
  await expect(sari).toHaveURL(/\/login\?/);
  const person = await createAccount(sari, { ...draft(email), name: "Sari Wulandari" });
  await signIn(sari, person);

  await expect(
    sari.getByText(`Pengajar di ${tenant.name}, sisa 7 hari`, { exact: true }),
  ).toBeVisible();
  await sari.getByRole("link", { name: `Lihat undangan dari ${tenant.name}` }).click();
  await expect(heading(sari)).toHaveText(tenant.name);
  const main = sari.getByRole("main");
  for (const fact of [
    "Belum diperiksa Tim Aksara",
    "Bimbel atau kursus",
    "Kota Surabaya",
    "Budi Santoso",
    "Pengajar",
  ]) {
    await expect(main.getByText(fact, { exact: true })).toBeVisible();
  }
  await expect(main.getByText("Berlaku sampai")).toBeVisible();

  await sari.getByRole("button", { name: "Terima undangan" }).click();
  await done(sari, `Anda menjadi anggota ${tenant.name}.`);
  await expect(sari).toHaveURL("/lembaga");
  await expect(heading(sari)).toHaveText(tenant.name);
  await expect(sari.getByRole("link", { name: "Profil Lembaga" })).toBeVisible();
  await expect(sari.getByRole("link", { name: "Anggota" })).toHaveCount(0);
  expect((await sari.goto("/lembaga/members"))?.status()).toBe(403);

  await openMembers(page);
  await expect(row(page, "Anggota", "Sari Wulandari")).toContainText("Pengajar");
  await sari.context().close();
});

test("AC6, AC7 a signed-out person with an account follows the mail link over the sign-in", async ({
  page,
  browser,
}) => {
  const { tenant } = await owner(page);
  const sari = await account(browser, "Sari Wulandari");
  await openMembers(page);
  await invite(page, sari.person.email, ["Operator"]);
  await done(page, SENT);

  await open(sari.page, await mailedInvitation(sari.person.email));
  await fillSignIn(sari.page, sari.person.email, sari.person.password);
  await expect(sari.page).toHaveURL(/\/invitations\//);
  await expect(heading(sari.page)).toHaveText(tenant.name);
  await sari.page.getByRole("button", { name: "Terima undangan" }).click();
  await expect(sari.page).toHaveURL("/lembaga");
  await openMembers(page);
  await expect(row(page, "Anggota", "Sari Wulandari")).toContainText("Operator");
  await sari.page.context().close();
});

test("AC8 an invitation of 8 days ago is refused, and the person is no member", async ({
  page,
  browser,
}) => {
  const { tenant } = await owner(page);
  const sari = await account(browser, "Sari Wulandari");
  await openMembers(page);
  await invite(page, sari.person.email);
  await done(page, SENT);
  await signIn(sari.page, sari.person);
  await open(sari.page, await mailedInvitation(sari.person.email));
  await expect(heading(sari.page)).toHaveText(tenant.name);

  ageInvitation(sari.person.email, "8 days");
  await sari.page.getByRole("button", { name: "Terima undangan" }).click();
  await expect(heading(sari.page)).toHaveText(ENDED_INVITATION);
  expect(countMembers(tenant.id, sari.person.email)).toBe(0);
  await sari.page.getByRole("link", { name: "Ke beranda" }).click();
  await expect(sari.page).toHaveURL("/");
  await expect(sari.page.getByText(tenant.name)).toHaveCount(0);
  await sari.page.context().close();
});

test('AC18 "Tarik" asks first, and a withdrawn invitation cannot be accepted', async ({
  page,
  browser,
}) => {
  const { tenant } = await owner(page);
  const sari = await account(browser, "Sari Wulandari");
  const email = sari.person.email;
  await openMembers(page);
  await invite(page, email);
  await done(page, SENT);
  await signIn(sari.page, sari.person);
  await open(sari.page, await mailedInvitation(email));
  await expect(heading(sari.page)).toHaveText(tenant.name);

  await openMembers(page, "?tab=invitations");
  const withdraw = page.getByRole("button", { name: `Tarik ${email}` });
  const ask = question(page, `Tarik undangan untuk ${email}?`);
  await withdraw.click();
  await ask.getByRole("button", { name: "Batal" }).click();
  await expect(ask).toHaveCount(0);
  await expect(page).toHaveURL("/lembaga/members?tab=invitations");
  await expect(row(page, "Undangan", email)).toBeVisible();
  await withdraw.click();
  await ask.getByRole("button", { name: "Tarik undangan" }).click();
  await done(page, "Undangan ditarik.");
  await expect(page).toHaveURL("/lembaga/members?tab=invitations");
  await expect(page.getByText("Belum ada undangan.")).toBeVisible();

  await sari.page.getByRole("button", { name: "Terima undangan" }).click();
  await expect(heading(sari.page)).toHaveText(ENDED_INVITATION);
  expect(countMembers(tenant.id, email)).toBe(0);
  await sari.page.context().close();
});

test('AC18 "Tolak" asks first, and a declined invitation cannot be accepted', async ({
  page,
  browser,
}) => {
  const { tenant } = await owner(page);
  const sari = await account(browser, "Sari Wulandari");
  await openMembers(page);
  await invite(page, sari.person.email);
  await done(page, SENT);
  await signIn(sari.page, sari.person);
  const link = await mailedInvitation(sari.person.email);
  await open(sari.page, link);
  const second = await sari.page.context().newPage();
  await open(second, link);
  const address = sari.page.url();

  const ask = question(sari.page, `Tolak undangan dari ${tenant.name}?`);
  await sari.page.getByRole("button", { name: "Tolak", exact: true }).click();
  await ask.getByRole("button", { name: "Batal" }).click();
  await expect(ask).toHaveCount(0);
  await expect(sari.page).toHaveURL(address);
  await expect(sari.page.getByRole("button", { name: "Terima undangan" })).toBeVisible();

  await sari.page.getByRole("button", { name: "Tolak", exact: true }).click();
  await ask.getByRole("button", { name: "Tolak undangan" }).click();
  await done(sari.page, `Undangan dari ${tenant.name} ditolak.`);
  await expect(sari.page).toHaveURL("/");
  await expect(sari.page.getByText("Undangan untuk Anda")).toHaveCount(0);
  // The second tab of the same person reads again.
  await expect(heading(second)).toHaveText(ENDED_INVITATION);
  await expect(second.getByRole("button", { name: "Terima undangan" })).toHaveCount(0);
  expect(countMembers(tenant.id, sari.person.email)).toBe(0);
  await sari.page.context().close();
});

test("AC19 the invitation of a removed Admin Lembaga gives no access", async ({
  page,
  browser,
}) => {
  const { tenant } = await owner(page);
  const admin = await member(browser, tenant, "Rina Admin", "admin");
  const sari = await account(browser, "Sari Wulandari");
  await openMembers(admin.page);
  await invite(admin.page, sari.person.email);
  await done(admin.page, SENT);
  await signIn(sari.page, sari.person);
  await open(sari.page, await mailedInvitation(sari.person.email));
  await expect(heading(sari.page)).toHaveText(tenant.name);

  await openMembers(page);
  await page.getByRole("button", { name: "Hapus Rina Admin" }).click();
  const ask = question(page, "Hapus Rina Admin dari Lembaga?");
  await ask.getByRole("textbox", { name: "Alasan" }).fill(REASON);
  await ask.getByRole("button", { name: "Hapus anggota" }).click();
  await done(page, "Anggota dihapus.");

  await sari.page.getByRole("button", { name: "Terima undangan" }).click();
  await expect(heading(sari.page)).toHaveText(ENDED_INVITATION);
  expect(countMembers(tenant.id, sari.person.email)).toBe(0);
  await open(sari.page, "/");
  await expect(sari.page.getByText("Undangan untuk Anda")).toHaveCount(0);
  await admin.page.context().close();
  await sari.page.context().close();
});

test("AC20 an email of a member or with an open invitation is refused", async ({
  page,
  browser,
}) => {
  const { tenant } = await owner(page);
  const sari = await account(browser, "Sari Wulandari");
  addMember(tenant.id, sari.person.email, "teacher");
  await sari.page.context().close();
  await openMembers(page);

  await invite(page, sari.person.email);
  const form = sheet(page, "Undang anggota");
  await expect(form.getByText(ALREADY_MEMBER)).toBeVisible();
  await form.getByRole("button", { name: "Batal" }).click();
  const discard = question(page, "Buang perubahan?");
  await discard.getByRole("button", { name: "Batal" }).click();
  await expect(form.getByRole("textbox", { name: "Email" })).toHaveValue(sari.person.email);
  await form.getByRole("button", { name: "Batal" }).click();
  await discard.getByRole("button", { name: "Buang" }).click();
  await expect(form).toHaveCount(0);
  await expect(page).toHaveURL("/lembaga/members");

  const email = newEmail();
  await invite(page, email);
  await done(page, SENT);
  await invite(page, email);
  await expect(form.getByText(ALREADY_INVITED)).toBeVisible();
  await openMembers(page, "?tab=invitations");
  await expect(row(page, "Undangan", email)).toHaveCount(1);
});

test("AC11 the 21st invitation mail of a day is refused with the time to wait", async ({
  page,
}) => {
  const { tenant } = await owner(page);
  const first = newEmail();
  await openMembers(page);
  await invite(page, first);
  await done(page, SENT);
  seedSends(tenant.id, 19);

  const email = newEmail();
  await invite(page, email);
  const form = sheet(page, "Undang anggota");
  const refused = /Batas 20 undangan per hari tercapai\. Coba lagi dalam .+\./;
  await expect(form.getByText(refused)).toBeVisible();
  await openMembers(page, "?tab=invitations");
  await expect(row(page, "Undangan", first)).toBeVisible();
  await expect(page.getByText(email)).toHaveCount(0);
  await page.getByRole("button", { name: `Kirim ulang ${first}` }).click();
  await expect(page.getByRole("alert").filter({ hasText: refused })).toBeVisible();
  expect(await mailsTo(email)).toHaveLength(0);
});

test("AC4 the invite and a resend on the real API each send one mail", async ({ page }) => {
  await owner(page);
  const email = newEmail();
  await openMembers(page);
  await invite(page, email, ["Pengajar", "Pengawas"]);
  await done(page, SENT);
  await waitForMail(email, SUBJECTS.invitation);
  await openMembers(page, "?tab=invitations");
  await expect(row(page, "Undangan", email)).toContainText("Pengajar, Pengawas");
  ageMailSlot(email);
  await page.getByRole("button", { name: `Kirim ulang ${email}` }).click();
  await done(page, "Undangan dikirim ulang.");
  await waitForMail(email, SUBJECTS.invitation, 2);
});

test("AB4, AC6 another account that opens a forwarded link sees no invitation", async ({
  page,
  browser,
}) => {
  const { tenant } = await owner(page);
  const email = newEmail();
  await openMembers(page);
  await invite(page, email);
  await done(page, SENT);
  const link = await mailedInvitation(email);

  const other = await account(browser, "Orang Lain");
  await signIn(other.page, other.person);
  await open(other.page, link);
  await expect(heading(other.page)).toHaveText(ENDED_INVITATION);
  await expect(other.page.getByText(tenant.name)).toHaveCount(0);
  await expect(other.page.getByRole("button", { name: "Terima undangan" })).toHaveCount(0);
  await open(other.page, "/");
  await expect(other.page.getByText("Undangan untuk Anda")).toHaveCount(0);
  await other.page.context().close();
});
