import { afterEach, describe, expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import { renderWithQuery, stubFetch, type Call } from "#lib/testing/browser.ts";
import {
  actor,
  bigRegistry,
  K,
  otherRoleId,
  registry,
  role,
  roleId,
  source,
} from "#lib/testing/permissions.ts";
import { roleKeys } from "#lib/features/organization/queries.ts";
import PermissionDialog from "./permission-dialog.svelte";
import PermissionHost from "#lib/testing/permission-host.svelte";
// The layout tests need the real styles.
import "#lib/testing/styles.css";

afterEach(() => vi.unstubAllGlobals());

type Options = {
  actor?: typeof actor;
  copy?: boolean;
  stored?: typeof role;
  groups?: typeof registry;
  height?: number;
};

async function show(options: Options = {}) {
  await page.viewport(1280, options.height ?? 900);
  const current = { value: options.stored ?? role };
  // A post stays open: Kit reads an action answer only in a started app.
  const calls = stubFetch((call: Call) => {
    if (call.method === "POST") return new Promise<never>(() => {});
    if (call.url.startsWith("/bff/permissions")) return { body: options.groups ?? registry };
    if (call.url.startsWith(`/bff/roles/${otherRoleId}`)) return { body: source };
    if (call.url.startsWith("/bff/options/")) {
      const items = [{ id: otherRoleId, label: "Keuangan · Manager", hint: null }];
      return { body: { items } };
    }
    return { body: current.value };
  });
  const onClose = vi.fn();
  const rendered = await renderWithQuery(PermissionDialog, {
    roleId,
    actor: options.actor ?? actor,
    open: true,
    copy: options.copy ?? false,
    onClose,
  });
  await expect.element(page.getByRole("dialog")).toBeVisible();
  await expect.element(page.getByRole("button", { name: "Simpan hak akses" })).toBeVisible();
  return { ...rendered, calls, current, onClose };
}

const button = (name: string) => page.getByRole("button", { name, exact: true });
const card = (name: string) => page.getByRole("checkbox", { name, exact: true });
const level = (module: string, name: string) =>
  page.getByRole("radiogroup", { name: `Level ${module}` }).getByRole("radio", { name });
const reason = () => page.getByRole("textbox", { name: "Alasan" });
const posts = (calls: Call[]) => calls.filter((call) => call.method === "POST");
const sent = (calls: Call[]) =>
  new URLSearchParams(posts(calls)[0]?.body).get("__superform_json") ?? "";

describe("the dialog", () => {
  // Both orders: a query that the template did not read while it loaded must still show.
  test.each([
    ["the registry answers first", "/bff/roles/"],
    ["the Role answers first", "/bff/permissions"],
  ])("renders when %s", async (_, slow) => {
    await page.viewport(1280, 900);
    stubFetch(async ({ url }) => {
      if (url.startsWith(slow)) await new Promise((resolve) => setTimeout(resolve, 300));
      return { body: url.startsWith("/bff/permissions") ? registry : role };
    });
    const props = { roleId, actor, open: true, copy: false, onClose: vi.fn() };
    await renderWithQuery(PermissionDialog, props);
    await expect.element(card("Lihat akun")).toBeChecked();
  });

  test("names the Jabatan and its accounts, and counts per module", async () => {
    await show();
    await expect
      .element(page.getByRole("dialog", { name: "Hak akses · Dukungan Pelanggan · Kepala Unit" }))
      .toBeVisible();
    await expect.element(page.getByText("1 akun terpengaruh", { exact: false })).toBeVisible();
    await expect.element(page.getByText("2 / 4 izin dipilih")).toBeVisible();
    await expect.element(button("Semua modul 2 / 4")).toBeVisible();
    await expect.element(button("Akun admin 1 / 2")).toBeVisible();
    await expect.element(page.getByText("Belum ada perubahan")).toBeVisible();
    await expect.element(button("Simpan hak akses")).toBeDisabled();
  });

  test("a card has its line as description", async () => {
    await show();
    await expect.element(card("Lihat akun")).toBeChecked();
    await expect.element(card("Lihat akun")).toHaveAccessibleDescription(/Daftar dan detail akun/);
    await expect.element(card("Kelola akun")).not.toBeChecked();
  });

  test("the menu shows one module; a search filters, and says when nothing matches", async () => {
    await show();
    await button("Organisasi 1 / 2").click();
    await expect.element(card("Lihat akun")).not.toBeInTheDocument();
    await expect.element(card("Lihat organisasi")).toBeVisible();
    await button("Semua modul 2 / 4").click();
    await page.getByRole("searchbox", { name: "Cari modul atau izin" }).fill("reset password");
    await expect.element(card("Kelola akun")).toBeVisible();
    await expect.element(card("Lihat akun")).not.toBeInTheDocument();
    await page.getByRole("searchbox", { name: "Cari modul atau izin" }).fill("zzz");
    await expect.element(page.getByText("Tidak ada izin yang cocok")).toBeVisible();
  });
});

describe("the draft", () => {
  test("a write card adds its read card and says so", async () => {
    await show({ stored: { ...role, permissions: [] } });
    await card("Kelola akun").click();
    await expect.element(card("Lihat akun")).toBeChecked();
    await expect.element(page.getByText("+ Akun admin: Kelola akun")).toBeVisible();
    await expect.element(page.getByText("Ditambahkan otomatis: Lihat akun")).toBeVisible();
    await expect.element(page.getByText("Baru", { exact: true }).first()).toBeVisible();
    await expect.element(button("Simpan hak akses")).toBeEnabled();
  });

  test("removing a read card that others need asks and names them", async () => {
    await show({ stored: { ...role, permissions: [K.accountRead, K.accountWrite] } });
    await card("Lihat akun").click();
    const dialog = page.getByRole("alertdialog", { name: "Hapus izin Lihat akun?" });
    await expect.element(dialog.getByText("Kelola akun", { exact: false })).toBeVisible();
    await dialog.getByRole("button", { name: "Batal" }).click();
    await expect.element(card("Kelola akun")).toBeChecked();
    await card("Lihat akun").click();
    await page.getByRole("alertdialog").getByRole("button", { name: "Hapus" }).click();
    await expect.element(card("Kelola akun")).not.toBeChecked();
    await expect.element(page.getByText("− Akun admin: Kelola akun")).toBeVisible();
  });

  test("a level sets the cards of its module", async () => {
    await show();
    await expect.element(level("Akun admin", "Lihat")).toBeChecked();
    await level("Akun admin", "Penuh").click();
    await expect.element(card("Kelola akun")).toBeChecked();
    await level("Akun admin", "Tidak ada").click();
    await expect.element(card("Lihat akun")).not.toBeChecked();
  });

  test("a mix shows Kustom and no level is active", async () => {
    const all = bigRegistry.groups.flatMap((group) => group.keys);
    const stored = { ...role, permissions: [all[0] ?? ""] };
    await show({ groups: bigRegistry, stored, actor: { ...actor, permissions: all } });
    await page.getByRole("checkbox", { name: "modul_01:export" }).click();
    await expect.element(page.getByText("Kustom")).toBeVisible();
    await expect.element(level("modul_01", "Lihat")).not.toBeChecked();
  });

  test("keys that the actor lacks are off, with a hint and the level too", async () => {
    await show({ actor: { ...actor, permissions: [K.accountRead, K.orgRead] } });
    await expect.element(card("Kelola akun")).toBeDisabled();
    await expect.element(page.getByText("Anda tidak memegang izin ini").first()).toBeVisible();
    await expect.element(level("Akun admin", "Penuh")).toBeDisabled();
    await expect.element(level("Akun admin", "Lihat")).toBeEnabled();
  });

  test("closing a draft asks first", async () => {
    const { onClose } = await show();
    await card("Kelola akun").click();
    await button("Batal").click();
    await expect.element(page.getByRole("alertdialog", { name: "Buang perubahan?" })).toBeVisible();
    expect(onClose).not.toHaveBeenCalled();
    await button("Buang").click();
    expect(onClose).toHaveBeenCalled();
  });

  test("gives the focus back to the opener, also after Buang", async () => {
    await page.viewport(1280, 900);
    stubFetch(({ url }) => ({ body: url.startsWith("/bff/permissions") ? registry : role }));
    await renderWithQuery(PermissionHost, {});
    await button("Buka dialog").click();
    await card("Kelola akun").click();
    await button("Batal").click();
    await button("Buang").click();
    await expect.element(button("Buka dialog")).toHaveFocus();
  });

  test("closing without a draft does not ask", async () => {
    const { onClose } = await show();
    await button("Batal").click();
    expect(onClose).toHaveBeenCalled();
  });
});

describe("save", () => {
  test("needs a reason and posts the whole set with the version", async () => {
    const { calls } = await show();
    await card("Kelola akun").click();
    await button("Simpan hak akses").click();
    await expect.element(page.getByText("Isi alasan minimal 3 karakter.")).toBeVisible();
    expect(posts(calls)).toHaveLength(0);
    await reason().fill("Mulai menangani reset password tim");
    await button("Simpan hak akses").click();
    await expect.poll(() => posts(calls).length).toBe(1);
    expect(posts(calls)[0]?.url).toContain("?/setPermissions");
    expect(sent(calls)).toContain(roleId);
    expect(sent(calls)).toContain(K.accountWrite);
    expect(sent(calls)).toContain("Mulai menangani reset password tim");
  });

  test("the own Jabatan warns, and dropping the own access asks once more", async () => {
    const own = { ...actor, role_id: roleId };
    const stored = { ...role, permissions: [K.orgRead, K.orgWrite] };
    const { calls } = await show({ actor: own, stored });
    await expect
      .element(page.getByText("Anda sedang mengubah jabatan Anda sendiri."))
      .toBeVisible();
    await card("Kelola organisasi").click();
    await reason().fill("Serah terima tugas");
    await button("Simpan hak akses").click();
    const dialog = page.getByRole("alertdialog");
    await expect
      .element(dialog.getByText("Anda akan kehilangan akses untuk mengubah halaman ini."))
      .toBeVisible();
    expect(posts(calls)).toHaveLength(0);
    await dialog.getByRole("button", { name: "Simpan hak akses" }).click();
    await expect.poll(() => posts(calls).length).toBe(1);
  });

  test("another Jabatan has no warning", async () => {
    await show();
    await expect
      .element(page.getByText("Anda sedang mengubah jabatan Anda sendiri."))
      .not.toBeInTheDocument();
  });
});

describe("copy from another Jabatan", () => {
  test("opens at once with copy, and the source becomes the draft", async () => {
    const { calls } = await show({ copy: true });
    await page.getByRole("option", { name: "Keuangan · Manager" }).click();
    await expect.element(card("Kelola akun")).toBeChecked();
    await expect.element(card("Lihat organisasi")).not.toBeChecked();
    await expect
      .element(
        page.getByText("Pilihan diganti dengan hak akses Keuangan · Manager.", { exact: false }),
      )
      .toBeVisible();
    expect(posts(calls)).toHaveLength(0);
  });

  test("keys that the actor lacks stay, and a line says so", async () => {
    await show({
      actor: { ...actor, permissions: [K.accountRead, K.accountWrite] },
      stored: { ...role, permissions: [K.orgRead] },
    });
    await page.getByRole("combobox", { name: "Salin dari Jabatan" }).click();
    await page.getByRole("option", { name: "Keuangan · Manager" }).click();
    await expect.element(card("Lihat organisasi")).toBeChecked();
    await expect
      .element(
        page.getByText("Izin yang tidak Anda pegang tetap seperti semula.", { exact: false }),
      )
      .toBeVisible();
  });
});

describe("stale data", () => {
  test("a change elsewhere keeps the draft until Muat ulang", async () => {
    const shown = await show();
    await card("Kelola akun").click();
    shown.current.value = { ...role, permissions: [], version: 4 };
    await shown.client.invalidateQueries({ queryKey: roleKeys.detail(roleId) });
    await expect.element(page.getByText("Data ini sudah berubah.")).toBeVisible();
    await expect.element(card("Kelola akun")).toBeChecked();
    await button("Muat ulang").click();
    await page
      .getByRole("alertdialog", { name: "Buang perubahan?" })
      .getByRole("button", { name: "Buang" })
      .click();
    await expect.element(card("Kelola akun")).not.toBeChecked();
    await expect.element(page.getByText("Data ini sudah berubah.")).not.toBeInTheDocument();
  });
});

test("12 modules of 6 permissions scroll in the module area; header and footer stay", async () => {
  await show({ groups: bigRegistry, stored: { ...role, permissions: [] }, height: 800 });
  const area = page.getByRole("region", { name: "Daftar izin" }).element();
  expect(area.scrollHeight).toBeGreaterThan(area.clientHeight);
  const dialog = page.getByRole("dialog").element().getBoundingClientRect();
  const save = button("Simpan hak akses").element().getBoundingClientRect();
  expect(dialog.height).toBeLessThanOrEqual(800);
  expect(save.bottom).toBeLessThanOrEqual(dialog.bottom);
  expect(dialog.width).toBeLessThanOrEqual(1000);
  await expect
    .element(page.getByRole("heading", { name: "Hak akses · Dukungan Pelanggan · Kepala Unit" }))
    .toBeInViewport();
  expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(1280);
});
