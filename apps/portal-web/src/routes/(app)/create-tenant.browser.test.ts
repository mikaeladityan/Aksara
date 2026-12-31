// FS09, S11: one Idempotency-Key per form instance. A retry sends it again; a new sheet makes a new one.
import { superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import { afterEach, expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import "#lib/testing/styles.css";
import { render } from "vitest-browser-svelte";
import CreateTenantSheet from "#lib/features/tenants/components/create-tenant-sheet.svelte";
import { createDefaults, createTenantForm } from "#lib/features/tenants/schema.ts";

afterEach(() => vi.unstubAllGlobals());

/** The city list answers. The post is lost, so the person can send the form again. */
function lostPost() {
  const posts: URLSearchParams[] = [];
  vi.stubGlobal(
    "fetch",
    vi.fn(async (input: URL | string, init?: RequestInit) => {
      if (String(input).includes("/bff/regions")) {
        return Response.json({
          items: [{ id: "35.78", label: "Kota Surabaya", hint: "Jawa Timur" }],
        });
      }
      posts.push(new URLSearchParams(String(init?.body)));
      // The answer of the form action for a lost call. A rejected fetch needs a started app.
      return Response.json({ type: "error", status: 503, error: { message: "lost" } });
    }),
  );
  return posts;
}

async function fill() {
  await page.getByRole("textbox", { name: "Nama Lembaga" }).fill("Bimbel Cerdas");
  await page.getByRole("combobox", { name: "Jenis" }).click();
  await page.getByRole("option", { name: "Bimbel atau kursus" }).click();
  await page.getByRole("combobox", { name: "Kota" }).click();
  await expect
    .element(page.getByRole("combobox", { name: "Cari", exact: true }))
    .toHaveAttribute("placeholder", "Cari kota atau kabupaten");
  await page.getByRole("option", { name: "Kota Surabaya Jawa Timur" }).click();
}

test("the create form sends one key per form instance", async () => {
  const posts = lostPost();
  const data = await superValidate(createDefaults, zod4(createTenantForm), {
    id: "create",
    errors: false,
  });
  const screen = await render(CreateTenantSheet, {
    data,
    open: true,
    onClose: vi.fn(),
    onCreated: vi.fn(),
    onCheck: vi.fn(),
  });
  await fill();
  await page.getByRole("button", { name: "Buat", exact: true }).click();
  await expect.element(page.getByText("Status penyimpanan belum pasti")).toBeVisible();
  await page.getByRole("button", { name: "Kirim Ulang" }).click();
  await expect.poll(() => posts.length).toBe(2);
  const first = posts[0]?.get("key");
  expect(first).toMatch(/^[0-9a-f-]{36}$/);
  expect(posts[1]?.get("key")).toBe(first);
  expect(posts[1]?.get("name")).toBe("Bimbel Cerdas");
  expect(posts[1]?.get("kind")).toBe("course");
  expect(posts[1]?.get("city_code")).toBe("35.78");

  await screen.rerender({ open: false });
  await expect.element(page.getByRole("dialog")).not.toBeInTheDocument();
  await screen.rerender({ open: true });
  await fill();
  await page.getByRole("button", { name: "Buat", exact: true }).click();
  await expect.poll(() => posts.length).toBe(3);
  expect(posts[2]?.get("key")).not.toBe(first);
});
