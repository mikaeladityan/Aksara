// The Idempotency-Key of Kirim ulang lives in the page, not in the table of a tab (FS09).
import { superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import { afterEach, expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import "#lib/testing/styles.css";
import { render } from "vitest-browser-svelte";
import Fixture from "#lib/testing/page.fixture.svelte";
import { memberSearch, removeMemberForm } from "#lib/features/tenants/schema.ts";
import { invitationRow, memberRow } from "#lib/testing/members.ts";
import { activeTenant, TENANT_A } from "#lib/testing/tenants.ts";
import Page from "./+page.svelte";

afterEach(() => vi.unstubAllGlobals());

/** The lists answer. Each post gets `answer`. */
function server(answer: object) {
  const keys: (string | null)[] = [];
  vi.stubGlobal(
    "fetch",
    vi.fn(async (input: URL | string, init?: RequestInit) => {
      const url = String(input);
      if (url.includes("?/resend")) {
        keys.push(new URLSearchParams(String(init?.body)).get("key"));
        return Response.json(answer);
      }
      const items = url.includes("/bff/tenant/invitations")
        ? [invitationRow("1", "guru@example.test", ["teacher"])]
        : [memberRow("2", "Sari Guru", ["teacher"])];
      return Response.json({ items, next_cursor: null });
    }),
  );
  return keys;
}

async function open() {
  const form = await superValidate(zod4(removeMemberForm), { errors: false });
  const data = (tab: "members" | "invitations") => ({
    tenantId: TENANT_A,
    active: activeTenant(TENANT_A, ["members:read", "members:write"]),
    high: true,
    search: memberSearch.parse({ tab }),
    inviteForm: form,
    rolesForm: form,
    removeForm: form,
  });
  const screen = await render(Fixture, {
    view: Page as never,
    given: { data: data("invitations") },
  });
  return async () => {
    await screen.rerender({ given: { data: data("members") } });
    await expect.element(page.getByText("Sari Guru", { exact: true })).toBeVisible();
    await screen.rerender({ given: { data: data("invitations") } });
  };
}

const resend = () => page.getByRole("button", { name: "Kirim ulang guru@example.test" });

test.each([
  ["a lost answer keeps the key", { type: "error", status: 503, error: { message: "lost" } }, true],
  ["a refusal drops the key", { type: "failure", status: 409 }, false],
])("after a change of the tab, %s", async (_, answer, same) => {
  const keys = server(answer);
  const awayAndBack = await open();
  await resend().click();
  await expect.element(page.getByRole("alert")).toBeVisible();
  await awayAndBack();
  await resend().click();
  await expect.poll(() => keys.length).toBe(2);
  expect(keys[0]).toMatch(/^[0-9a-f-]{36}$/);
  expect(keys[1] === keys[0]).toBe(same);
});
