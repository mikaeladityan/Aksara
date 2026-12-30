import { afterEach, describe, expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import { renderWithQuery, stubFetch } from "#lib/testing/browser.ts";
import DivisionSheet from "./division-sheet.svelte";
import RoleSheet from "./role-sheet.svelte";
import { divisions, forms, ids, positions, role, writer } from "./fixtures.ts";

afterEach(() => vi.unstubAllGlobals());

const registry = { groups: [{ module: "admin_org", keys: ["admin_org:read", "admin_org:write"] }] };

/** Every action answers 401, the way Kit writes an ApiError of an action. */
const dead = (slow = 0) =>
  stubFetch(async ({ url }) => {
    if (url.includes("?/")) {
      return { status: 401, body: { type: "error", error: { status: 401, message: "Berakhir." } } };
    }
    if (url.startsWith("/bff/positions")) {
      await new Promise((done) => setTimeout(done, slow));
      return { body: { items: positions } };
    }
    if (url.startsWith("/bff/permissions")) return { body: registry };
    if (url.startsWith("/bff/roles/")) return { body: { id: ids.role, permissions: [] } };
    return new Promise<never>(() => {});
  });

const button = (name: string) => page.getByRole("button", { name, exact: true });
const at = (id: string) => divisions.find((row) => row.id === id)!;

async function divisionSheet(id: string, actor: object = writer, slow = 0) {
  await page.viewport(1280, 900);
  const calls = dead(slow);
  const props = {
    division: at(id),
    divisions,
    actor,
    forms: await forms(),
    onFetch: vi.fn(async () => at(id)),
    onClose: vi.fn(),
    onRole: vi.fn(),
  };
  const view = await renderWithQuery(DivisionSheet, props);
  await expect.element(page.getByRole("dialog", { name: at(id).name })).toBeVisible();
  return { ...view, calls, props };
}

async function roleSheet(accounts = 0, actor: object = writer) {
  await page.viewport(1280, 900);
  const calls = dead();
  const { confirmForm } = await forms();
  const view = await renderWithQuery(RoleSheet, {
    division: at(ids.ops),
    role: { ...role, account_count: accounts },
    divisions,
    actor,
    confirmData: confirmForm,
    onClose: vi.fn(),
  });
  await expect.element(page.getByRole("dialog", { name: "Operasional · Manager" })).toBeVisible();
  return { ...view, calls };
}

/** The read of the chart follows, and nothing says that the change worked. */
async function readsAgain(onRefresh: ReturnType<typeof vi.fn>) {
  await expect
    .poll(() => onRefresh.mock.calls.flat().map((key) => key?.[0]))
    .toContain("organization");
  expect(document.querySelector('[data-sonner-toast][data-type="success"]')).toBeNull();
}

describe("a dead session reads the chart again", () => {
  test("a rename", async () => {
    const { onRefresh } = await divisionSheet(ids.idle);
    await page.getByRole("textbox", { name: "Nama" }).fill("Gudang 2");
    await button("Simpan").click();
    await readsAgain(onRefresh);
  });

  test("a new sub-Divisi", async () => {
    const { onRefresh } = await divisionSheet(ids.idle);
    await button("Tambah sub-divisi").click();
    await page.getByRole("textbox", { name: "Nama" }).last().fill("Rak");
    await button("Simpan").last().click();
    await readsAgain(onRefresh);
  });

  test("a hide", async () => {
    const { onRefresh } = await divisionSheet(ids.idle);
    await button("Sembunyikan").click();
    await page.getByRole("textbox", { name: "Alasan" }).fill("Sudah tidak dipakai");
    await page.getByRole("alertdialog").getByRole("button", { name: "Sembunyikan" }).click();
    await readsAgain(onRefresh);
  });

  test("a delete", async () => {
    const { onRefresh } = await divisionSheet(ids.idle);
    await button("Hapus").click();
    await page.getByRole("alertdialog").getByRole("button", { name: "Hapus" }).click();
    await readsAgain(onRefresh);
  });

  test("a new Jabatan", async () => {
    const { onRefresh, calls } = await divisionSheet(ids.idle);
    await page.getByRole("combobox", { name: "Tambah jabatan" }).click();
    await page.getByRole("option", { name: "Staf" }).click();
    await readsAgain(onRefresh);
    expect(calls.some((call) => call.url.includes("?/createRole"))).toBe(true);
  });

  test("a new Posisi with its Jabatan", async () => {
    const { onRefresh, calls } = await divisionSheet(ids.idle);
    await page.getByRole("combobox", { name: "Tambah jabatan" }).click();
    await page.getByRole("combobox", { name: "Cari" }).fill("Koordinator");
    await page.getByRole("option", { name: "Buat posisi “Koordinator”" }).click();
    await readsAgain(onRefresh);
    const sent = calls.find((call) => call.url.includes("?/createPositionRole"));
    expect(sent?.body).toContain("Koordinator");
  });

  test("no create row for a Posisi name that exists", async () => {
    await divisionSheet(ids.idle, writer, 300);
    await page.getByRole("combobox", { name: "Tambah jabatan" }).click();
    await page.getByRole("combobox", { name: "Cari" }).fill("staf");
    await expect.element(page.getByRole("option", { name: "Staf" })).toBeVisible();
    await expect.element(page.getByRole("option", { name: /Buat posisi/ })).not.toBeInTheDocument();
  });

  test("a delete of a Jabatan", async () => {
    const { onRefresh } = await roleSheet();
    await button("Hapus jabatan").click();
    await page.getByRole("alertdialog").getByRole("button", { name: "Hapus jabatan" }).click();
    await readsAgain(onRefresh);
  });
});

describe("a refused action is off, with its reason", () => {
  test("a Divisi with a Jabatan cannot be deleted", async () => {
    await divisionSheet(ids.ops);
    await expect.element(button("Hapus")).toBeDisabled();
    await expect.element(button("Sembunyikan")).toBeEnabled();
  });

  test("a Jabatan with an Account cannot be deleted", async () => {
    await roleSheet(1);
    await expect.element(button("Hapus jabatan")).toBeDisabled();
    await expect
      .element(page.getByText("Jabatan hanya bisa dihapus bila tidak ada akun di dalamnya."))
      .toBeVisible();
  });
});

describe("a reader", () => {
  const reader = { permissions: ["admin_org:read"], all_permissions: false };

  test("sees the Divisi without a change button", async () => {
    await divisionSheet(ids.ops, reader);
    for (const name of ["Simpan", "Hapus", "Sembunyikan", "Tambah sub-divisi"]) {
      await expect.element(button(name)).not.toBeInTheDocument();
    }
    await expect.element(page.getByRole("combobox")).not.toBeInTheDocument();
  });

  test("sees the Jabatan without a change button", async () => {
    await roleSheet(0, reader);
    await expect.element(button("Hapus jabatan")).not.toBeInTheDocument();
    await expect.element(button("Atur hak akses")).not.toBeInTheDocument();
  });
});

test.each([
  ["the registry", 150, 0],
  ["the Jabatan", 0, 150],
])("a reader sees the keys also when %s answers last", async (_, registrySlow, roleSlow) => {
  const later = (ms: number) => new Promise((done) => setTimeout(done, ms));
  stubFetch(async ({ url }) => {
    if (url.startsWith("/bff/permissions")) {
      await later(registrySlow);
      return { body: registry };
    }
    await later(roleSlow);
    return { body: { id: ids.role, permissions: ["admin_org:read"] } };
  });
  await renderWithQuery(RoleSheet, {
    division: at(ids.ops),
    role,
    divisions,
    actor: { permissions: ["admin_org:read"], references: [], all_permissions: false },
    confirmData: (await forms()).confirmForm,
    onClose: vi.fn(),
  });
  await expect.element(page.getByText("1 izin aktif")).toBeVisible();
});
