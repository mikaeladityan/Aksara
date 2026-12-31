// The Lembaga of a person: create, the limit of three, the switcher, the profile, and long names.
import type { Page } from "@playwright/test";
import {
  account,
  addMember,
  createSheet,
  createTenant,
  done,
  expect,
  fillTenant,
  heading,
  member,
  newTenantName,
  open,
  openMembers,
  owner,
  question,
  row,
  sheet,
  signIn,
  signOut,
  switcher,
  switchTo,
  test,
} from "./support.ts";

const LIMIT = "Satu akun bisa menjadi Pemilik di paling banyak 3 Lembaga.";
const STALE = "Data ini sudah berubah. Muat ulang untuk mengambil yang terbaru.";

async function closeTenant(page: Page, name: string) {
  await open(page, "/lembaga");
  await page.getByRole("button", { name: "Tutup Lembaga" }).click();
  const dialog = question(page, `Tutup ${name}?`);
  await dialog.getByRole("textbox", { name: "Ketik nama Lembaga" }).fill(name);
  await dialog.getByRole("textbox", { name: "Alasan" }).fill("Kegiatan sudah selesai");
  await dialog.getByRole("button", { name: "Tutup Lembaga" }).click();
  await page.waitForURL("/");
}

test("AC1 a person without a Lembaga creates one, and it opens with that person as Pemilik", async ({
  page,
}) => {
  const { tenant } = await owner(page);
  await done(page, `Lembaga “${tenant.name}” dibuat.`);
  const main = page.getByRole("main");
  await expect(main.getByText("Bimbel atau kursus")).toBeVisible();
  await expect(main.getByText("Kota Surabaya")).toBeVisible();
  await expect(main.getByText("Pemilik", { exact: true })).toBeVisible();
  await expect(switcher(page)).toHaveAccessibleName(`Lembaga: ${tenant.name}`);
  await expect(page.getByRole("link", { name: "Anggota" })).toBeVisible();
});

test('AC1 "Batal" of a filled form asks, and only "Buang" drops the draft', async ({ page }) => {
  const { tenant } = await owner(page);
  await open(page, "/");
  await page.getByRole("button", { name: "Buat Lembaga" }).first().click();
  const form = createSheet(page);
  const name = form.getByRole("textbox", { name: "Nama Lembaga" });
  await name.fill("Lembaga yang belum disimpan");
  await form.getByRole("button", { name: "Batal" }).click();
  const discard = question(page, "Buang perubahan?");
  await discard.getByRole("button", { name: "Batal" }).click();
  await expect(name).toHaveValue("Lembaga yang belum disimpan");
  await expect(page).toHaveURL("/");

  await form.getByRole("button", { name: "Batal" }).click();
  await discard.getByRole("button", { name: "Buang" }).click();
  await expect(form).toHaveCount(0);
  await expect(page).toHaveURL("/");
  await expect(page.getByRole("button", { name: /^Buka / })).toHaveCount(1);
  await expect(page.getByRole("button", { name: `Buka ${tenant.name}` })).toBeVisible();
});

test("AC2 the fourth Lembaga of a Pemilik is refused, also when one of three is closed", async ({
  page,
}) => {
  const { tenant } = await owner(page);
  await createTenant(page);
  const third = await createTenant(page);
  await closeTenant(page, third.name);

  await page.getByRole("button", { name: "Buat Lembaga" }).first().click();
  const name = newTenantName();
  await fillTenant(page, name);
  await createSheet(page).getByRole("button", { name: "Buat", exact: true }).click();
  await expect(createSheet(page).getByText(LIMIT)).toBeVisible();
  await expect(page).toHaveURL("/");
  await open(page, "/");
  await expect(page.getByRole("button", { name: `Buka ${tenant.name}` })).toBeVisible();
  await expect(page.getByText(name)).toHaveCount(0);
});

test("AC3 two accounts create the same name, and each sees only its own Lembaga", async ({
  page,
  browser,
}) => {
  const name = newTenantName("SMAN 5 Surabaya");
  await owner(page, name);
  const other = await account(browser, "Sari Wulandari");
  await signIn(other.page, other.person);
  await open(other.page, "/");
  await expect(other.page.getByText(name)).toHaveCount(0);
  await other.page.getByRole("button", { name: "Buat Lembaga" }).first().click();
  await fillTenant(other.page, name);
  await createSheet(other.page).getByRole("button", { name: "Buat", exact: true }).click();
  await expect(heading(other.page)).toHaveText(name);

  for (const screen of [page, other.page]) {
    await open(screen, "/");
    await expect(screen.getByRole("button", { name: `Buka ${name}` })).toHaveCount(1);
  }
  await openMembers(other.page);
  await expect(row(other.page, "Anggota", "Sari Wulandari")).toBeVisible();
  await expect(other.page.getByText("Budi Santoso")).toHaveCount(0);
  await other.page.context().close();
});

test("AC13 a switch shows only the data of the chosen Lembaga, also after the next sign-in", async ({
  page,
  browser,
}) => {
  const { person, tenant: first } = await owner(page);
  const second = await createTenant(page);
  const sari = await account(browser, "Sari Wulandari");
  addMember(first.id, sari.person.email, "teacher");
  await sari.page.context().close();

  await switchTo(page, first.name);
  await expect(page).toHaveURL("/lembaga");
  await expect(heading(page)).toHaveText(first.name);
  await expect(page.getByRole("main").getByText(second.name)).toHaveCount(0);
  await openMembers(page);
  await expect(row(page, "Anggota", "Sari Wulandari")).toBeVisible();

  await switchTo(page, second.name);
  await expect(heading(page)).toHaveText(second.name);
  await openMembers(page);
  await expect(page.getByText("Undang orang lain untuk membantu.")).toBeVisible();
  await expect(page.getByText("Sari Wulandari")).toHaveCount(0);

  await signOut(page);
  await signIn(page, person);
  await expect(page).toHaveURL("/lembaga");
  await expect(heading(page)).toHaveText(second.name);
});

test("AC17 the second of two edits from one read is asked to load again", async ({
  page,
  browser,
}) => {
  const { tenant } = await owner(page);
  const admin = await member(browser, tenant, "Rina Admin", "admin");
  const mine = sheet(page, "Ubah profil Lembaga");
  const theirs = sheet(admin.page, "Ubah profil Lembaga");
  await page.getByRole("button", { name: "Ubah", exact: true }).click();
  await admin.page.getByRole("button", { name: "Ubah", exact: true }).click();

  const first = newTenantName("Nama Pertama");
  await mine.getByRole("textbox", { name: "Nama Lembaga" }).fill(first);
  await mine.getByRole("button", { name: "Simpan" }).click();
  await done(page, "Profil Lembaga disimpan.");

  const name = theirs.getByRole("textbox", { name: "Nama Lembaga" });
  await name.fill("Nama Kedua");
  await theirs.getByRole("button", { name: "Simpan" }).click();
  await expect(theirs.getByText(STALE)).toBeVisible();

  // The draft is not lost without a question (both buttons, L013).
  const discard = question(admin.page, "Buang perubahan?");
  await theirs.getByRole("button", { name: "Muat ulang" }).click();
  await discard.getByRole("button", { name: "Batal" }).click();
  await expect(name).toHaveValue("Nama Kedua");
  await theirs.getByRole("button", { name: "Muat ulang" }).click();
  await discard.getByRole("button", { name: "Buang" }).click();
  await expect(name).toHaveValue(first);
  await expect(admin.page).toHaveURL("/lembaga");

  await open(page, "/lembaga");
  await expect(heading(page)).toHaveText(first);
  await admin.page.context().close();
});

test("AC17 the switcher and a second tab show the new name after a rename", async ({ page }) => {
  await owner(page);
  const second = await page.context().newPage();
  await open(second, "/lembaga");
  const name = newTenantName("Bimbel Baru");
  await page.getByRole("button", { name: "Ubah", exact: true }).click();
  const form = sheet(page, "Ubah profil Lembaga");
  await form.getByRole("textbox", { name: "Nama Lembaga" }).fill(name);
  await form.getByRole("button", { name: "Simpan" }).click();
  await done(page, "Profil Lembaga disimpan.");
  await expect(heading(page)).toHaveText(name);
  await expect(switcher(page)).toHaveAccessibleName(`Lembaga: ${name}`);
  await expect(heading(second)).toHaveText(name);
  await switcher(page).click();
  await expect(page.getByRole("menuitemradio", { name })).toBeVisible();
});

test("AC1 a name of 100 characters without a space causes no sideways scroll", async ({ page }) => {
  const name = `${crypto.randomUUID().replaceAll("-", "")}${"W".repeat(100)}`.slice(0, 100);
  await owner(page, name);

  const fits = async (screen: string) => {
    const wider = await page.evaluate(() =>
      [
        document.documentElement,
        ...document.querySelectorAll(
          "main, header, [role=dialog], [role=alertdialog], [role=menu]",
        ),
      ]
        .filter((node) => node.scrollWidth > node.clientWidth + 1)
        .map((node) => node.tagName + (node.getAttribute("role") ?? "")),
    );
    expect.soft(wider, screen).toEqual([]);
  };
  await fits("profile");
  await switcher(page).click();
  await expect(page.getByRole("menuitemradio", { name })).toBeVisible();
  await fits("switcher menu");
  await page.keyboard.press("Escape");
  for (const [button, title] of [
    ["Tutup Lembaga", `Tutup ${name}?`],
    ["Keluar dari Lembaga", `Keluar dari ${name}?`],
  ] as const) {
    await page.getByRole("button", { name: button }).click();
    await expect(question(page, title)).toBeVisible();
    await fits(button);
    // Escape: a dialog that is too wide puts its buttons off the screen, and the other screens still count.
    await page.keyboard.press("Escape");
    await expect(question(page, title)).toHaveCount(0);
  }
  await open(page, "/");
  await fits("home");
});
