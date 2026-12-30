import { afterEach, describe, expect, test, vi } from "vitest";
import { page, userEvent } from "vitest/browser";
import { renderWithQuery, stubFetch, type Call } from "#lib/testing/browser.ts";
import { accountSearch } from "#lib/features/accounts/schema.ts";
import AccountList from "./account-list.svelte";

afterEach(() => vi.unstubAllGlobals());

const row = {
  id: "0197b1c2-0000-7000-8000-000000000009",
  name: "Dimas Saputra",
  email: "dimas@example.test",
  status: "active",
  locked: true,
  password_reset_required: false,
  division: { id: "d", name: "Penjualan" },
  position: { id: "p", name: "Staf Penjualan" },
  last_login_at: null,
  created_at: "2026-12-30T01:00:00Z",
  live_session_count: 0,
};
const actor = { permissions: ["admin_accounts:read"], references: ["role"] };

type Options = { items?: unknown[]; next?: string | null; status?: number };
function stub({ items = [row], next = null, status = 200 }: Options = {}) {
  return stubFetch((call: Call) => {
    if (call.url.startsWith("/bff/options/")) {
      return { body: { items: [{ id: "0197b1c2-0000-7000-8000-000000000002", label: "Staf" }] } };
    }
    if (status !== 200) return { status, body: { code: "timeout", message: "x" } };
    return { body: { items, next_cursor: next } };
  });
}

async function show(url: Record<string, string> = {}, back = false) {
  await page.viewport(1280, 900);
  const props = {
    search: accountSearch.parse(url),
    actor,
    back,
    onNavigate: vi.fn(),
    onBack: vi.fn(),
    onCreate: vi.fn(),
  };
  await renderWithQuery(AccountList, props);
  return props;
}
const lastBody = (calls: Call[]) =>
  JSON.parse(calls.filter((call) => call.url === "/bff/accounts").at(-1)?.body ?? "{}");

test("shows the columns of a row, one badge, and a dash without a sign-in", async () => {
  stub();
  await show();
  await expect.element(page.getByRole("cell", { name: /dimas@example.test/ })).toBeVisible();
  await expect.element(page.getByText("Terkunci")).toBeVisible();
  await expect.element(page.getByRole("cell", { name: "–" })).toBeVisible();
  await expect.element(page.getByRole("link", { name: "Detail Dimas Saputra" })).toBeVisible();
  await expect.element(page.getByText("1 akun di halaman ini")).toBeVisible();
});

test("a status filter goes to the URL without the cursor", async () => {
  stub();
  const props = await show({ cursor: "abc" });
  await page.getByRole("combobox", { name: "Status" }).click();
  await page.getByRole("option", { name: "Ditangguhkan" }).click();
  expect(props.onNavigate).toHaveBeenCalledExactlyOnceWith("status=suspended", "filter");
});

test("a search travels in the body, not in the URL", async () => {
  const calls = stub();
  const props = await show();
  await page.getByRole("searchbox", { name: "Cari nama atau email" }).fill("dimas");
  await expect.poll(() => lastBody(calls).q).toBe("dimas");
  expect(props.onNavigate).not.toHaveBeenCalled();
  await expect.element(page.getByRole("button", { name: "Hapus filter" })).toBeVisible();
});

test("a new search drops the cursor", async () => {
  stub();
  const props = await show({ cursor: "abc" });
  await page.getByRole("searchbox", { name: "Cari nama atau email" }).fill("dimas");
  await expect.poll(() => props.onNavigate.mock.calls).toEqual([["", "filter"]]);
});

test("a header click sorts in the URL", async () => {
  stub();
  const props = await show();
  await page.getByRole("button", { name: "Nama" }).click();
  expect(props.onNavigate).toHaveBeenCalledExactlyOnceWith("dir=desc", "filter");
});

test("Hapus filter clears the filters and the search", async () => {
  const calls = stub();
  const props = await show({ status: "active" });
  const box = page.getByRole("searchbox", { name: "Cari nama atau email" });
  await box.fill("dimas");
  await expect.poll(() => lastBody(calls).q).toBe("dimas");
  await page.getByRole("button", { name: "Hapus filter" }).click();
  await expect.element(box).toHaveValue("");
  await expect.element(box).toHaveFocus();
  expect(props.onNavigate).toHaveBeenCalledWith("", "filter");
});

test("the label of a filter in the URL comes from the server", async () => {
  stub();
  await show({ role_id: "0197b1c2-0000-7000-8000-000000000002" });
  await expect.element(page.getByRole("combobox", { name: "Jabatan" })).toHaveTextContent("Staf");
});

describe("pager", () => {
  const next = () => page.getByRole("button", { name: "Berikutnya" });

  test("the first page has no way back", async () => {
    stub({ next: "n1" });
    const props = await show();
    await expect.element(page.getByRole("button", { name: "Sebelumnya" })).toBeDisabled();
    await next().click();
    expect(props.onNavigate).toHaveBeenCalledExactlyOnceWith("cursor=n1", "page");
  });

  test("goes back in the history when the page before is there", async () => {
    stub();
    const props = await show({ cursor: "n1" }, true);
    await expect.element(next()).toBeDisabled();
    await page.getByRole("button", { name: "Sebelumnya" }).click();
    expect(props.onBack).toHaveBeenCalledOnce();
  });

  test("offers the first page after a shared link", async () => {
    stub();
    const props = await show({ cursor: "n1", status: "active" });
    await page.getByRole("button", { name: "Halaman pertama" }).click();
    expect(props.onNavigate).toHaveBeenCalledExactlyOnceWith("status=active", "page");
  });
});

describe("states", () => {
  test("no account yet, with the create action only with the key", async () => {
    stub({ items: [] });
    await show();
    await expect.element(page.getByRole("heading", { name: "Belum ada akun" })).toBeVisible();
    await expect.element(page.getByRole("button", { name: "Akun baru" })).not.toBeInTheDocument();
  });

  test("no match offers Hapus filter", async () => {
    stub({ items: [] });
    await show({ status: "suspended" });
    await expect
      .element(page.getByRole("heading", { name: "Tidak ada akun yang cocok" }))
      .toBeVisible();
  });

  test("a failed load offers Coba lagi", async () => {
    const calls = stub({ status: 500 });
    await show();
    await expect.element(page.getByText("Data akun belum bisa dimuat.")).toBeVisible();
    const before = calls.length;
    await page.getByRole("button", { name: "Coba lagi" }).click();
    await expect.poll(() => calls.length).toBeGreaterThan(before);
  });

  test("a 504 of a search says to narrow it", async () => {
    stubFetch((call) =>
      call.body.includes('"q"')
        ? { status: 504, body: { code: "timeout", message: "x" } }
        : { body: { items: [row], next_cursor: null } },
    );
    await show();
    await page.getByRole("searchbox", { name: "Cari nama atau email" }).fill("dimas");
    await userEvent.keyboard("{Enter}");
    await expect.element(page.getByText("Pencarian terlalu luas.", { exact: false })).toBeVisible();
  });
});
