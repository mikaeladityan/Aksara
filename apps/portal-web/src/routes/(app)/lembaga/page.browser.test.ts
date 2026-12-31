// The profile of a Lembaga (ui.md → Profile, Permission matrix) and its two questions (L013, AB12).
import { superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import { afterEach, describe, expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import "#lib/testing/styles.css";
import { render } from "vitest-browser-svelte";
import TenantCloseDialog from "#lib/features/tenants/components/tenant-close-dialog.svelte";
import TenantLeaveDialog from "#lib/features/tenants/components/tenant-leave-dialog.svelte";
import TenantProfileView from "#lib/features/tenants/components/tenant-profile-view.svelte";
import { closeTenantForm, editDefaults, editTenantForm } from "#lib/features/tenants/schema.ts";
import Fixture from "#lib/testing/page.fixture.svelte";
import { activeTenant, profileBody, TENANT_A, TENANT_B } from "#lib/testing/tenants.ts";
import Page from "./+page.svelte";

afterEach(() => vi.unstubAllGlobals());

const button = (name: string) => page.getByRole("button", { name, exact: true });

describe("profile", () => {
  const props = {
    profile: profileBody,
    failed: false,
    onRetry: vi.fn(),
    onEdit: vi.fn(),
    onCloseTenant: vi.fn(),
    onLeave: vi.fn(),
  };

  test("a Pemilik reads the facts and can edit, close, and leave", async () => {
    const onEdit = vi.fn();
    const onCloseTenant = vi.fn();
    const onLeave = vi.fn();
    await render(TenantProfileView, {
      ...props,
      permissions: ["tenants:write", "tenants:close"],
      onEdit,
      onCloseTenant,
      onLeave,
    });
    await expect
      .element(page.getByRole("heading", { level: 1, name: "Bimbel Cerdas" }))
      .toBeVisible();
    await expect.element(page.getByText("Belum diperiksa Tim Aksara")).toBeVisible();
    for (const text of ["Bimbel atau kursus", "Kota Surabaya", "31 Des 2026", "Pemilik"]) {
      await expect.element(page.getByText(text, { exact: true })).toBeVisible();
    }
    await button("Ubah").click();
    await button("Tutup Lembaga").click();
    await button("Keluar dari Lembaga").click();
    expect(onEdit).toHaveBeenCalledOnce();
    expect(onCloseTenant).toHaveBeenCalledOnce();
    expect(onLeave).toHaveBeenCalledOnce();
  });

  test("a Pengajar can only leave", async () => {
    await render(TenantProfileView, {
      ...props,
      profile: { ...profileBody, roles: ["teacher"] },
      permissions: [],
    });
    await expect.element(page.getByText("Pengajar", { exact: true })).toBeVisible();
    await expect.element(button("Ubah")).not.toBeInTheDocument();
    await expect.element(button("Tutup Lembaga")).not.toBeInTheDocument();
    await expect.element(button("Keluar dari Lembaga")).toBeVisible();
  });

  test("a failed load offers Coba lagi", async () => {
    const onRetry = vi.fn();
    await render(TenantProfileView, {
      ...props,
      profile: undefined,
      failed: true,
      permissions: [],
      onRetry,
    });
    await button("Coba lagi").click();
    expect(onRetry).toHaveBeenCalledOnce();
  });
});

/** The post stays open, or is lost with `error`. */
function posts(answer?: "error") {
  const sent: string[] = [];
  vi.stubGlobal(
    "fetch",
    vi.fn((_input: unknown, init?: RequestInit) => {
      sent.push(String(init?.body));
      return answer
        ? Promise.resolve(
            Response.json({ type: "error", status: 503, error: { message: "Gagal terkirim." } }),
          )
        : new Promise<never>(() => {});
    }),
  );
  return sent;
}

const tenant = { id: TENANT_A, name: "Bimbel Cerdas" };
const other = { id: TENANT_B, name: "SMAN 5 Surabaya" };

describe("close", () => {
  const dialog = () => page.getByRole("alertdialog", { name: "Tutup Bimbel Cerdas?" });
  const typed = () => page.getByRole("textbox", { name: "Ketik nama Lembaga" });
  const reason = () => page.getByRole("textbox", { name: "Alasan", exact: true });

  async function open() {
    const data = await superValidate(zod4(closeTenantForm));
    const onCancel = vi.fn();
    const screen = await render(TenantCloseDialog, {
      data,
      tenant,
      onDone: vi.fn(),
      onGone: vi.fn(),
      onCancel,
    });
    return { screen, onCancel };
  }

  test("says what ends and what can come back, and warns about names and emails", async () => {
    await open();
    await expect.element(dialog()).toHaveAccessibleDescription(/undangan yang masih terbuka/);
    await expect.element(dialog()).toHaveAccessibleDescription(/membukanya kembali.*30 hari/);
    await expect
      .element(reason())
      .toHaveAccessibleDescription("5 sampai 500 karakter. Jangan tulis nama atau email.");
  });

  test("an email in the reason stays in the dialog", async () => {
    const sent = posts();
    await open();
    await typed().fill("Bimbel Cerdas");
    await reason().fill("Hubungi budi@example.test");
    await button("Tutup Lembaga").click();
    await expect.element(page.getByText("Hapus email dari alasan.")).toBeVisible();
    expect(sent).toHaveLength(0);
  });

  test("the verb sends the Lembaga of the dialog, the name, and the reason (AB12)", async () => {
    const sent = posts();
    const { screen } = await open();
    await screen.rerender({ tenant: other });
    await typed().fill("Bimbel Cerdas");
    await reason().fill("Kelas selesai.\nTahun habis.");
    await button("Tutup Lembaga").click();
    await expect.poll(() => sent.length).toBe(1);
    const body = String(new URLSearchParams(sent[0]).get("__superform_json"));
    expect(body).toContain(TENANT_A);
    expect(body).not.toContain(TENANT_B);
    expect(body).toContain("Kelas selesai.\\nTahun habis.");
  });

  test("a lost answer shows in the dialog", async () => {
    posts("error");
    await open();
    await typed().fill("Bimbel Cerdas");
    await reason().fill("Kelas sudah selesai");
    await button("Tutup Lembaga").click();
    await expect.element(dialog().getByRole("alert")).toBeVisible();
  });
});

describe("leave", () => {
  const dialog = () => page.getByRole("alertdialog", { name: "Keluar dari Bimbel Cerdas?" });

  async function open() {
    const onCancel = vi.fn();
    const screen = await render(TenantLeaveDialog, {
      tenant,
      onDone: vi.fn(),
      onGone: vi.fn(),
      onCancel,
    });
    return { screen, onCancel };
  }

  test("the verb sends the Lembaga that the dialog was made for (AB12)", async () => {
    const sent = posts();
    const { screen } = await open();
    await screen.rerender({ tenant: other });
    await dialog().getByRole("button", { name: "Keluar dari Lembaga" }).click();
    await expect.poll(() => sent.length).toBe(1);
    expect(sent[0]).toBe(`tenant_id=${TENANT_A}`);
  });

  test("a failure keeps the dialog and its text", async () => {
    posts("error");
    await open();
    await dialog().getByRole("button", { name: "Keluar dari Lembaga" }).click();
    await expect.element(dialog().getByRole("alert")).toHaveTextContent("Gagal terkirim.");
  });
});

// The page owns the open state of both questions, so the dialog leaves only through the page (L013).
describe("Batal on the page", () => {
  async function open() {
    const sent: string[] = [];
    vi.stubGlobal(
      "fetch",
      vi.fn(async (_input: unknown, init?: RequestInit) => {
        if (init?.method === "POST") sent.push(String(init.body));
        return Response.json(profileBody);
      }),
    );
    const data = {
      tenantId: TENANT_A,
      active: activeTenant(TENANT_A, ["tenants:write", "tenants:close"]),
      editForm: await superValidate(editDefaults, zod4(editTenantForm), { errors: false }),
      closeForm: await superValidate(zod4(closeTenantForm)),
    };
    await render(Fixture, { view: Page as never, given: { data } });
    return sent;
  }

  test.each([
    ["Tutup Lembaga", "Tutup Bimbel Cerdas?"],
    ["Keluar dari Lembaga", "Keluar dari Bimbel Cerdas?"],
  ])("%s: the dialog is gone and nothing was sent", async (action, title) => {
    const sent = await open();
    const dialog = () => page.getByRole("alertdialog", { name: title });
    await button(action).click();
    await dialog().getByRole("button", { name: "Batal" }).click();
    await expect.element(dialog()).not.toBeInTheDocument();
    expect(sent).toHaveLength(0);
  });
});
