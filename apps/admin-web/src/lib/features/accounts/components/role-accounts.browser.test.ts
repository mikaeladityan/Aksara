import { superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import { afterEach, expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import { renderWithQuery, stubFetch } from "#lib/testing/browser.ts";
import { moveIntoForm } from "#lib/features/accounts/schema.ts";
import RoleAccounts from "./role-accounts.svelte";

afterEach(() => vi.unstubAllGlobals());

const roleId = "0197b1c2-0000-7000-8000-000000000007";
const account = {
  id: "0197b1c2-0000-7000-8000-000000000008",
  name: "Sari Utami",
  email: "sari@example.test",
  role_id: "0197b1c2-0000-7000-8000-000000000009",
  version: 3,
};
const actor = { permissions: ["admin_accounts:read", "admin_accounts:write"] };

test("a picked account moves with its version, and a dead session reads again", async () => {
  await page.viewport(1280, 900);
  const calls = stubFetch(({ url, body }) => {
    if (url.includes("?/")) {
      return { status: 401, body: { type: "error", error: { status: 401, message: "Berakhir." } } };
    }
    if (url.startsWith(`/bff/accounts/${account.id}`)) return { body: account };
    const items = body.includes(roleId) ? [] : [account];
    return { body: { items, next_cursor: null } };
  });
  const moveData = await superValidate(zod4(moveIntoForm));
  const { onRefresh } = await renderWithQuery(RoleAccounts, {
    roleId,
    roleName: "Operasional · Manager",
    system: false,
    actor: { ...actor, all_permissions: false },
    moveData,
  });
  await expect.element(page.getByText("Belum ada akun di jabatan ini.")).toBeVisible();
  await page.getByRole("combobox", { name: "Pindahkan akun ke sini" }).click();
  await page.getByRole("option", { name: /Sari Utami/ }).click();
  await page.getByRole("textbox", { name: "Alasan" }).fill("Pindah tim");
  await page.getByRole("button", { name: "Pindah Jabatan" }).click();
  await expect
    .poll(() => onRefresh.mock.calls.flat().map((key) => key?.[0]))
    .toContain("organization");
  const sent = calls.find((call) => call.url.includes("?/moveHere"));
  expect(sent?.body).toContain(account.id);
  expect(sent?.body).toContain("3");
});
