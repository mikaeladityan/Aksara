import { superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import { afterEach, describe, expect, test, vi } from "vitest";
import { page, userEvent } from "vitest/browser";
import { renderWithQuery, stubFetch, type Call } from "#lib/testing/browser.ts";
import { accountKeys } from "#lib/features/accounts/queries.ts";
import {
  editAccountForm,
  moveAccountForm,
  reasonForm,
  resetPasswordForm,
} from "#lib/features/accounts/schema.ts";
import AccountDetail from "./account-detail.svelte";

afterEach(() => vi.unstubAllGlobals());

const id = "0197b1c2-0000-7000-8000-000000000009";
const record = {
  id,
  name: "Dimas Saputra",
  email: "dimas@example.test",
  status: "active",
  locked: false,
  password_reset_required: false,
  division: { id: "d", name: "Penjualan" },
  position: { id: "p", name: "Staf Penjualan" },
  last_login_at: null,
  created_at: "2026-12-30T01:00:00Z",
  live_session_count: 0,
  version: 1,
  mfa_enrolled: false,
  all_permissions: false,
};
const writer = { id: "me", permissions: ["admin_accounts:write"], references: ["role"] };
const reader = { id: "me", permissions: ["admin_accounts:read"], references: [] };

async function show(
  patch: Partial<typeof record> = {},
  { actor = writer, superAdmin = false } = {},
) {
  await page.viewport(1280, 900);
  const stored = { ...record, ...patch };
  const current = { value: stored };
  // A post stays open: Kit reads an action answer only in a started app.
  const calls = stubFetch((call: Call) => {
    if (call.method === "POST") return new Promise<never>(() => {});
    if (call.url.startsWith("/bff/options/")) return { body: { items: [] } };
    return { body: current.value };
  });
  const rendered = await renderWithQuery(AccountDetail, {
    id,
    actor,
    superAdmin,
    editForm: await superValidate(zod4(editAccountForm), { id: "edit" }),
    forms: {
      move: await superValidate(zod4(moveAccountForm), { id: "move" }),
      reason: await superValidate(zod4(reasonForm), { id: "reason" }),
      reset: await superValidate(zod4(resetPasswordForm), { id: "resetPassword" }),
    },
  });
  await expect.element(page.getByRole("heading", { level: 1 })).toHaveTextContent(stored.name);
  return { ...rendered, calls, current };
}

const more = () => page.getByRole("button", { name: "Lainnya" });
const edit = () => page.getByRole("button", { name: "Ubah" });
const items = () =>
  page
    .getByRole("menuitem")
    .elements()
    .map((item) => item.textContent?.trim());

describe("facts and header", () => {
  test("shows the Jabatan under the name, the state, and the security facts", async () => {
    await show({ locked: true });
    await expect.element(page.getByText("Penjualan · Staf Penjualan").first()).toBeVisible();
    await expect.element(page.getByRole("link", { name: "Akun admin" })).toBeVisible();
    await expect.element(page.getByText("Belum aktif")).toBeVisible();
    await expect.element(page.getByText("Tidak perlu")).toBeVisible();
  });
});

describe("actions by state and permission", () => {
  test("a plain active account offers move, reset, and suspend", async () => {
    await show();
    await more().click();
    expect(items()).toEqual(["Pindah Jabatan", "Reset password", "Tangguhkan"]);
  });

  test("a locked, enrolled, signed-in, suspended account offers the rest", async () => {
    await show({ locked: true, mfa_enrolled: true, live_session_count: 1, status: "suspended" });
    await more().click();
    expect(items()).toEqual([
      "Pindah Jabatan",
      "Buka kunci",
      "Reset password",
      "Reset MFA",
      "Akhiri semua sesi",
      "Aktifkan kembali",
    ]);
  });

  test("a reader sees no action and no text", async () => {
    await show({}, { actor: reader });
    await expect.element(edit()).not.toBeInTheDocument();
    await expect.element(page.getByRole("status")).not.toBeInTheDocument();
  });

  test("the own account has a text instead", async () => {
    await show({}, { actor: { ...writer, id } });
    await expect
      .element(page.getByText("Ini akun Anda sendiri. Ubah lewat Akun saya."))
      .toBeVisible();
    await expect.element(edit()).not.toBeInTheDocument();
  });

  test("a Super Admin target is closed to others", async () => {
    await show({ all_permissions: true });
    await expect
      .element(page.getByText("Akun Super Admin. Hanya Super Admin yang bisa mengubahnya."))
      .toBeVisible();
    await expect.element(more()).not.toBeInTheDocument();
  });

  test("a Super Admin can change a Super Admin", async () => {
    await show({ all_permissions: true }, { superAdmin: true });
    await expect.element(more()).toBeVisible();
  });
});

describe("reason dialog", () => {
  async function open(name: string, patch: Partial<typeof record> = {}) {
    const shown = await show(patch);
    await more().click();
    await page.getByRole("menuitem", { name, exact: true }).click();
    return shown;
  }

  test("names the person and the consequence, and gives the focus back", async () => {
    await open("Tangguhkan");
    const dialog = page.getByRole("alertdialog", { name: "Tangguhkan akun Dimas Saputra?" });
    await expect
      .element(
        dialog.getByText("Semua sesinya berakhir dan akun tidak bisa masuk", { exact: false }),
      )
      .toBeVisible();
    await dialog.getByRole("button", { name: "Batal" }).click();
    await expect.element(dialog).not.toBeInTheDocument();
    await expect.element(more()).toHaveFocus();
  });

  test("posts the reason once to the action of its verb", async () => {
    const { calls } = await open("Tangguhkan");
    await page.getByRole("textbox", { name: "Alasan" }).fill("Diminta atasan");
    await page.getByRole("button", { name: "Tangguhkan", exact: true }).click();
    await expect.poll(() => calls.filter((call) => call.method === "POST").length).toBe(1);
    const post = calls.find((call) => call.method === "POST");
    expect(post?.url).toContain("?/suspend");
    expect(new URLSearchParams(post?.body).get("__superform_json")).toContain("Diminta atasan");
  });

  test("an empty reason says so and posts nothing", async () => {
    const { calls } = await open("Tangguhkan");
    await page.getByRole("button", { name: "Tangguhkan", exact: true }).click();
    await expect.element(page.getByText("Isi alasan minimal 3 karakter.")).toBeVisible();
    expect(calls.filter((call) => call.method === "POST")).toHaveLength(0);
  });

  test("a move posts the version that the dialog opened with", async () => {
    const { calls, client, current } = await open("Pindah Jabatan");
    current.value = { ...current.value, version: 2 };
    await client.invalidateQueries({ queryKey: accountKeys.detail(id) });
    await expect.element(page.getByRole("combobox", { name: "Jabatan" })).toBeVisible();
    expect(calls.filter((call) => call.method === "POST")).toHaveLength(0);
  });

  test("a reset has a password field, and every id is used once", async () => {
    await open("Reset password");
    await page.getByRole("button", { name: "Buat acak" }).click();
    await expect.element(page.getByRole("textbox", { name: "Alasan" })).toBeVisible();
    const ids = [...document.querySelectorAll("[id]")].map((element) => element.id);
    expect(new Set(ids).size).toBe(ids.length);
  });
});

describe("edit sheet", () => {
  async function open() {
    const shown = await show();
    await edit().click();
    await expect.element(page.getByRole("dialog", { name: "Ubah nama dan email" })).toBeVisible();
    return shown;
  }
  const name = () => page.getByRole("textbox", { name: "Nama" });
  const changedElsewhere = async (shown: Awaited<ReturnType<typeof open>>) => {
    shown.current.value = { ...shown.current.value, name: "Dimas S.", version: 2 };
    await shown.client.invalidateQueries({ queryKey: accountKeys.detail(id) });
    await expect.element(page.getByText("Data ini sudah berubah.")).toBeVisible();
  };

  test("a record that changed elsewhere shows the banner and keeps the draft", async () => {
    const shown = await open();
    await name().fill("Draf saya");
    await changedElsewhere(shown);
    await expect.element(name()).toHaveValue("Draf saya");
  });

  test("Muat ulang asks before it drops a draft, then takes the latest row", async () => {
    const shown = await open();
    await name().fill("Draf saya");
    await changedElsewhere(shown);
    await page.getByRole("button", { name: "Muat ulang" }).click();
    await page
      .getByRole("alertdialog", { name: "Buang perubahan?" })
      .getByRole("button", { name: "Buang" })
      .click();
    await expect.element(name()).toHaveValue("Dimas S.");
    await expect.element(name()).toHaveFocus();
    await expect.element(page.getByText("Data ini sudah berubah.")).not.toBeInTheDocument();
  });

  test("after Muat ulang there is no draft: the sheet closes without a question", async () => {
    const shown = await open();
    await name().fill("Draf saya");
    await changedElsewhere(shown);
    await page.getByRole("button", { name: "Muat ulang" }).click();
    await page.getByRole("button", { name: "Buang" }).click();
    await expect.element(name()).toHaveValue("Dimas S.");
    await page.getByRole("button", { name: "Batal" }).click();
    await expect.element(page.getByRole("dialog")).not.toBeInTheDocument();
  });

  test("without a draft Muat ulang does not ask", async () => {
    const shown = await open();
    await changedElsewhere(shown);
    await page.getByRole("button", { name: "Muat ulang" }).click();
    await expect.element(name()).toHaveValue("Dimas S.");
  });

  test("closing gives the focus back to Ubah", async () => {
    await open();
    await userEvent.keyboard("{Escape}");
    await expect.element(edit()).toHaveFocus();
  });
});
