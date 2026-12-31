// The edit sheet of a Lembaga: stale version (AC17, FD11, DS-M09), AB12, and the draft question (L013).
import { superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import { afterEach, expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import "#lib/testing/styles.css";
import { render } from "vitest-browser-svelte";
import TenantEditSheet from "#lib/features/tenants/components/tenant-edit-sheet.svelte";
import { editDefaults, editTenantForm } from "#lib/features/tenants/schema.ts";
import { profileBody, TENANT_A, TENANT_B } from "#lib/testing/tenants.ts";

afterEach(() => vi.unstubAllGlobals());

const latest = { ...profileBody, name: "Bimbel Cerdas Surabaya", version: 2 };

/** The save stays open: Kit reads an action answer only in a started app. */
function openPost() {
  const posts: string[] = [];
  vi.stubGlobal(
    "fetch",
    vi.fn((_input: unknown, init?: RequestInit) => {
      posts.push(String(new URLSearchParams(String(init?.body)).get("__superform_json")));
      return new Promise<never>(() => {});
    }),
  );
  return posts;
}

/** What the action gives back for 409 stale_version (the server test holds that side). */
const staleMessage = {
  type: "error" as const,
  text: "Data ini sudah berubah. Muat ulang untuk mengambil yang terbaru.",
  code: "stale_version",
};

async function open(message?: typeof staleMessage) {
  const data = await superValidate(editDefaults, zod4(editTenantForm), { errors: false });
  data.message = message;
  const onFetch = vi.fn(async () => latest);
  const onClose = vi.fn();
  const screen = await render(TenantEditSheet, {
    data,
    open: true,
    profile: profileBody,
    onFetch,
    onSaved: vi.fn(),
    onClose,
    onGone: vi.fn(),
    onStale: vi.fn(),
  });
  return { screen, onFetch, onClose };
}

const name = () => page.getByRole("textbox", { name: "Nama Lembaga" });
const save = () => page.getByRole("button", { name: "Simpan" });
const reload = () => page.getByRole("button", { name: "Muat ulang" });
const question = () => page.getByRole("alertdialog", { name: "Buang perubahan?" });

test("the city search has a hint (X8)", async () => {
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => Response.json({ items: [] })),
  );
  await open();
  await page.getByRole("combobox", { name: "Kota" }).click();
  await expect
    .element(page.getByRole("combobox", { name: "Cari", exact: true }))
    .toHaveAttribute("placeholder", "Cari kota atau kabupaten");
});

test("a stale version keeps the draft and offers Muat ulang", async () => {
  openPost();
  const { onFetch } = await open(staleMessage);
  await name().fill("Bimbel Cerdas Baru");
  await expect.element(page.getByRole("alert").getByText(/Data ini sudah berubah/)).toBeVisible();
  await expect.element(name()).toHaveValue("Bimbel Cerdas Baru");

  await reload().click();
  await question().getByRole("button", { name: "Batal" }).click();
  await expect.element(name()).toHaveValue("Bimbel Cerdas Baru");
  expect(onFetch).not.toHaveBeenCalled();

  await reload().click();
  await question().getByRole("button", { name: "Buang" }).click();
  await expect.element(name()).toHaveValue("Bimbel Cerdas Surabaya");
  expect(onFetch).toHaveBeenCalledOnce();
});

test("a changed record shows the banner, and the draft stays until Muat ulang (DS-M09)", async () => {
  const posts = openPost();
  const { screen } = await open();
  await name().fill("Bimbel Cerdas Baru");
  await screen.rerender({ profile: latest });
  await expect.element(page.getByText("Data ini sudah berubah.")).toBeVisible();
  await expect.element(name()).toHaveValue("Bimbel Cerdas Baru");
  await save().click();
  await expect.poll(() => posts.length).toBe(1);
  expect(posts[0]).toContain('"version"');
});

test("the form keeps the Lembaga that it was made for (AB12)", async () => {
  const posts = openPost();
  const { screen } = await open();
  await name().fill("Bimbel Cerdas Baru");
  await screen.rerender({ profile: { ...latest, id: TENANT_B } });
  await save().click();
  await expect.poll(() => posts.length).toBe(1);
  expect(posts[0]).toContain(TENANT_A);
  expect(posts[0]).not.toContain(TENANT_B);
});

test("Batal on a changed sheet asks: Batal keeps the draft, Buang closes (DS-O05)", async () => {
  openPost();
  const { onClose } = await open();
  const cancel = () => page.getByRole("dialog").getByRole("button", { name: "Batal" });
  await name().fill("Draf");

  await cancel().click();
  await question().getByRole("button", { name: "Batal" }).click();
  await expect.element(question()).not.toBeInTheDocument();
  await expect.element(name()).toHaveValue("Draf");
  expect(onClose).not.toHaveBeenCalled();

  await cancel().click();
  await question().getByRole("button", { name: "Buang" }).click();
  await expect.poll(() => onClose.mock.calls.length).toBe(1);
});
