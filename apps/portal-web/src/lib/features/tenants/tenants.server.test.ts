// AB12: a tab that shows Lembaga A must never act on Lembaga B, to which the session moved in another tab.
// The /bff handler of the same rule is in routes/bff/tenant.
import type { RequestEvent } from "@sveltejs/kit";
import { fail } from "@sveltejs/kit";
import { superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import { afterEach, expect, test, vi } from "vitest";
import type { z } from "zod";
import { failForm, type FormMessage } from "#lib/server/form.ts";
import { formResult, publicEvent } from "#lib/testing/action.ts";
import { actorBody, fakeFetch } from "#lib/testing/fake.ts";
import { activeTenant, profileBody, TENANT_A, TENANT_B, tenantList } from "#lib/testing/tenants.ts";
import { tenantForm } from "./schema.ts";
import { getProfile, leaveTenant } from "./tenants.server.ts";

const CHANGED = "Anda sudah berpindah Lembaga di tab lain. Muat ulang halaman ini.";

afterEach(() => vi.unstubAllGlobals());

/** The session is on Lembaga B. The page of the request still shows A. */
const event = (form?: Record<string, string>, actor: object | null = actorBody) =>
  publicEvent({
    url: "/lembaga",
    form,
    actor,
    tenants: tenantList(activeTenant(TENANT_B)),
  });

/** A form action of a tenant page, as T11 writes it. */
async function leave(request: RequestEvent) {
  const form = await superValidate<z.infer<typeof tenantForm>, FormMessage>(
    request,
    zod4(tenantForm),
  );
  if (!form.valid) return fail(400, { form });
  try {
    await leaveTenant(request, form.data.tenant_id);
  } catch (cause) {
    return failForm(form, cause, request.locals.requestId);
  }
  return { form };
}

test("a call to a tenant route sends the Lembaga of the page", async () => {
  const api = fakeFetch({ status: 200, body: profileBody });
  await getProfile(event(), TENANT_A);
  expect(api.requests.map((request) => request.url)).toEqual(["http://api.test/portal/tenant"]);
  expect(api.requests[0]?.headers.get("x-expected-tenant")).toBe(TENANT_A);
});

test("a form action sends the Lembaga of the form, not the one of the session", async () => {
  const api = fakeFetch({ status: 204 });
  await leave(event({ tenant_id: TENANT_A }));
  expect(api.requests.map((request) => request.url)).toEqual([
    "http://api.test/portal/tenant/leave",
  ]);
  expect(api.requests[0]?.headers.get("x-expected-tenant")).toBe(TENANT_A);
});

test("a form action shows the text of tenant_changed", async () => {
  fakeFetch({ status: 409, body: { code: "tenant_changed" } });
  const { status, form } = await formResult(leave(event({ tenant_id: TENANT_A })));
  expect([status, form.message?.text]).toEqual([409, CHANGED]);
});

test("a form without the Lembaga calls nothing and shows the same text", async () => {
  const api = fakeFetch({ status: 204 });
  const { status, form } = await formResult(leave(event({})));
  expect([status, form.message?.text]).toEqual([409, CHANGED]);
  expect(api.requests).toHaveLength(0);
});

test("a form without a session is 401 and calls nothing", async () => {
  const api = fakeFetch({ status: 204 });
  await expect(leave(event({ tenant_id: TENANT_A }, null))).rejects.toMatchObject({ status: 401 });
  expect(api.requests).toHaveLength(0);
});

test("the profile has the fields of the screen only (FD02)", async () => {
  fakeFetch({ status: 200, body: { ...profileBody, extra: "no" } });
  expect(await getProfile(event(), TENANT_A)).toStrictEqual(profileBody);
});
