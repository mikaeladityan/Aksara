// The regions of the home page (ui.md → Home, States) and the question before a reopen (L013).
import { afterEach, describe, expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import "#lib/testing/styles.css";
import { render } from "vitest-browser-svelte";
import OwnInvitations from "#lib/features/tenants/components/own-invitations.svelte";
import OwnTenants from "#lib/features/tenants/components/own-tenants.svelte";
import { TENANT_A, TENANT_B } from "#lib/testing/tenants.ts";

afterEach(() => vi.unstubAllGlobals());

const open = {
  id: TENANT_A,
  name: "Bimbel Cerdas",
  kind: "course" as const,
  city: "Kota Surabaya",
  roles: ["owner" as const],
  status: "open" as const,
  delete_after: null,
};
const closed = {
  ...open,
  id: TENANT_B,
  name: "Bimbel Lama",
  status: "closed" as const,
  delete_after: "2027-01-30T00:00:00Z",
};
const props = {
  failed: false,
  onRetry: vi.fn(),
  onOpen: vi.fn(),
  onCreate: vi.fn(),
  onReopened: vi.fn(),
  onGone: vi.fn(),
};

describe("own Lembaga", () => {
  test("an open one opens, a closed one says until when it stays", async () => {
    const onOpen = vi.fn();
    await render(OwnTenants, { ...props, rows: [open, closed], onOpen });
    await expect
      .element(page.getByText("Bimbel atau kursus · Kota Surabaya · Pemilik"))
      .toBeVisible();
    await expect.element(page.getByText("Ditutup, akan dihapus 30 Jan 2027")).toBeVisible();
    await page.getByRole("button", { name: "Buka Bimbel Cerdas" }).click();
    expect(onOpen).toHaveBeenCalledWith(TENANT_A);
  });

  test("only a Pemilik can reopen", async () => {
    await render(OwnTenants, { ...props, rows: [{ ...closed, roles: ["teacher"] }] });
    await expect
      .element(page.getByRole("button", { name: "Buka kembali Bimbel Lama" }))
      .not.toBeInTheDocument();
  });

  test("the reopen question: Batal sends nothing, the verb sends the id", async () => {
    const fetch = vi.fn<(url: URL, init: RequestInit) => Promise<Response>>(
      () => new Promise<Response>(() => {}),
    );
    vi.stubGlobal("fetch", fetch);
    await render(OwnTenants, { ...props, rows: [closed] });
    const ask = page.getByRole("button", { name: "Buka kembali Bimbel Lama" });
    const question = page.getByRole("alertdialog", { name: "Buka kembali Bimbel Lama?" });

    await ask.click();
    await question.getByRole("button", { name: "Batal" }).click();
    await expect.element(question).not.toBeInTheDocument();
    expect(fetch).not.toHaveBeenCalled();

    await ask.click();
    await question.getByRole("button", { name: "Buka kembali" }).click();
    await expect.poll(() => fetch.mock.calls.length).toBe(1);
    expect(String(fetch.mock.calls[0]?.[0])).toContain("?/reopen");
    expect(String(fetch.mock.calls[0]?.[1].body)).toBe(`id=${TENANT_B}`);
  });

  test("an empty list offers to create one", async () => {
    const onCreate = vi.fn();
    await render(OwnTenants, { ...props, rows: [], onCreate });
    await expect.element(page.getByRole("heading", { name: "Belum ada Lembaga." })).toBeVisible();
    await page.getByRole("button", { name: "Buat Lembaga" }).click();
    expect(onCreate).toHaveBeenCalledOnce();
  });

  test("a failed load offers Coba lagi", async () => {
    const onRetry = vi.fn();
    await render(OwnTenants, { ...props, rows: undefined, failed: true, onRetry });
    await expect.element(page.getByText("Data belum bisa dimuat.")).toBeVisible();
    await page.getByRole("button", { name: "Coba lagi" }).click();
    expect(onRetry).toHaveBeenCalledOnce();
  });
});

describe("own invitations", () => {
  const rows = [
    { id: TENANT_A, tenant_name: "Bimbel Cerdas", roles: ["teacher" as const], days_left: 5 },
  ];
  const region = () => page.getByRole("heading", { name: "Undangan untuk Anda" });

  test("names the role, the Lembaga, and the days, and links to the invitation", async () => {
    await render(OwnInvitations, { rows, failed: false, onRetry: vi.fn() });
    await expect.element(page.getByText("Pengajar di Bimbel Cerdas, sisa 5 hari")).toBeVisible();
    await expect
      .element(page.getByRole("link", { name: "Lihat undangan dari Bimbel Cerdas" }))
      .toHaveAttribute("href", `/invitations/${TENANT_A}`);
  });

  test("does not show without an invitation", async () => {
    await render(OwnInvitations, { rows: [], failed: false, onRetry: vi.fn() });
    await expect.element(region()).not.toBeInTheDocument();
  });

  test("a failed load keeps the region with Coba lagi", async () => {
    const onRetry = vi.fn();
    await render(OwnInvitations, { rows: undefined, failed: true, onRetry });
    await expect.element(region()).toBeVisible();
    await page.getByRole("button", { name: "Coba lagi" }).click();
    expect(onRetry).toHaveBeenCalledOnce();
  });
});
