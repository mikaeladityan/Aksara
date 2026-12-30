// AC22: an action that answers 401 reads the record again. That read goes to the sign-in (lib/query/client.ts).
import { afterEach, describe, expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import { renderWithQuery, stubFetch } from "#lib/testing/browser.ts";
import { actor, registry, role, roleId } from "#lib/testing/permissions.ts";
import { positions, writer } from "#lib/testing/positions.ts";
import { positionKeys, roleKeys } from "#lib/features/organization/queries.ts";
import PermissionDialog from "./permission-dialog.svelte";
import PositionsTab from "./positions-tab.svelte";

afterEach(() => vi.unstubAllGlobals());

/** Every action answers 401, the way Kit writes an ApiError of an action. */
const dead = () =>
  stubFetch(({ url }) => {
    if (url.includes("?/")) {
      return { status: 401, body: { type: "error", error: { status: 401, message: "Berakhir." } } };
    }
    if (url.startsWith("/bff/permissions")) return { body: registry };
    if (url.startsWith("/bff/roles/")) return { body: role };
    return { body: { items: positions } };
  });

const button = (name: string) => page.getByRole("button", { name, exact: true });

async function show(create = false) {
  await page.viewport(1280, 900);
  dead();
  return renderWithQuery(PositionsTab, { actor: writer, create, onCreateClosed: vi.fn() });
}

/** The read of the Positions follows, and nothing says that the change worked. */
async function readsAgain(onRefresh: ReturnType<typeof vi.fn>, key: string = positionKeys.all[0]) {
  await expect.poll(() => onRefresh.mock.calls.flat().map((part) => part?.[0])).toContain(key);
  expect(document.querySelector('[data-sonner-toast][data-type="success"]')).toBeNull();
}

describe("the tab Posisi", () => {
  test("a new Position", async () => {
    const { onRefresh } = await show(true);
    await page.getByRole("textbox", { name: "Nama" }).fill("Analis");
    await button("Simpan").click();
    await readsAgain(onRefresh);
  });

  test("a change of a Position", async () => {
    const { onRefresh } = await show();
    await button("Ubah Staf").click();
    await page.getByRole("textbox", { name: "Nama" }).fill("Staf inti");
    await button("Simpan").click();
    await readsAgain(onRefresh);
  });

  test("the order", async () => {
    const { onRefresh } = await show();
    await button("Naikkan Staf").click();
    await button("Simpan urutan").click();
    await readsAgain(onRefresh);
  });

  test("a delete", async () => {
    const { onRefresh } = await show();
    await button("Hapus Staf").click();
    await page.getByRole("alertdialog").getByRole("button", { name: "Hapus", exact: true }).click();
    await readsAgain(onRefresh);
  });
});

test("the key set of a Jabatan", async () => {
  await page.viewport(1280, 900);
  dead();
  const props = { roleId, actor, open: true, copy: false, onClose: vi.fn() };
  const { onRefresh } = await renderWithQuery(PermissionDialog, props);
  await page.getByRole("checkbox", { name: "Kelola akun" }).click();
  await page.getByRole("textbox", { name: "Alasan" }).fill("Tugas baru");
  await button("Simpan hak akses").click();
  await readsAgain(onRefresh, roleKeys.all[0]);
});
