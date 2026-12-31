// The error of Kirim ulang shows above the table. From a low row it must come into view and take the focus (X1).
import { superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import { afterEach, expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import "#lib/testing/styles.css";
import { render } from "vitest-browser-svelte";
import Fixture from "#lib/testing/page.fixture.svelte";
import { memberSearch, removeMemberForm } from "#lib/features/tenants/schema.ts";
import { invitationRow } from "#lib/testing/members.ts";
import { activeTenant, TENANT_A } from "#lib/testing/tenants.ts";
import Page from "./+page.svelte";

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const rows = Array.from({ length: 20 }, (_, i) =>
  invitationRow(String(i), `guru${i}@example.test`, ["teacher"]),
);

async function open() {
  vi.stubGlobal(
    "fetch",
    vi.fn(async (input: URL | string) =>
      String(input).includes("?/resend")
        ? Response.json({ type: "error", status: 503, error: { message: "Gagal terkirim." } })
        : Response.json({ items: rows, next_cursor: null }),
    ),
  );
  const form = await superValidate(zod4(removeMemberForm), { errors: false });
  await render(Fixture, {
    view: Page as never,
    given: {
      data: {
        tenantId: TENANT_A,
        active: activeTenant(TENANT_A, ["members:read", "members:write"]),
        high: true,
        search: memberSearch.parse({ tab: "invitations" }),
        inviteForm: form,
        rolesForm: form,
        removeForm: form,
      },
    },
  });
}

const lowRow = () => page.getByRole("button", { name: "Kirim ulang guru19@example.test" });
const alert = () => page.getByRole("alert");

test("from a low row the error comes into view with the focus, also the second time", async () => {
  await open();
  await lowRow().click();
  await expect.element(alert()).toHaveFocus();
  await expect.element(alert()).toHaveAttribute("tabindex", "-1");
  await expect.element(alert()).toBeInViewport();

  await lowRow().click(); // the click scrolls down again
  await expect.element(alert()).toHaveFocus();
  await expect.element(alert()).toBeInViewport();
});

test.each([
  [true, "auto"],
  [false, "smooth"],
])("with reduced motion %s the scroll is %s", async (reduced, behavior) => {
  const media = window.matchMedia.bind(window);
  vi.spyOn(window, "matchMedia").mockImplementation((query) =>
    query === "(prefers-reduced-motion: reduce)"
      ? ({ ...media(query), matches: reduced } as MediaQueryList)
      : media(query),
  );
  const scroll = vi.spyOn(Element.prototype, "scrollIntoView");
  await open();
  await lowRow().click();
  await expect.element(alert()).toHaveFocus();
  expect(scroll).toHaveBeenCalledWith({ block: "center", behavior });
});
