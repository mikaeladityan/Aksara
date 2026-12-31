import { isRedirect } from "@sveltejs/kit";
import { expect, test } from "vitest";
import { actorBody, fakeEvent } from "#lib/testing/fake.ts";
import { activeTenant, TENANT_A, TENANT_B, tenantList } from "#lib/testing/tenants.ts";
import { requireOperation, requireTenant, requireTenantCall } from "./permission.ts";

function event(actor: object | null, tenants = tenantList()) {
  return fakeEvent({ locals: { actor: async () => actor, tenants: async () => tenants } });
}
const code = (promise: Promise<unknown>) =>
  promise.then(
    () => null,
    (cause: { status: number; code: string }) => [cause.status, cause.code],
  );
const members = (keys: Parameters<typeof activeTenant>[1]) =>
  event(actorBody, tenantList(activeTenant(TENANT_A, keys)));

test("no session is 401", async () => {
  expect(await code(requireOperation(event(null), "GET /portal/me"))).toEqual([
    401,
    "unauthorized",
  ]);
  expect(await code(requireTenantCall(event(null), "GET /portal/tenant", TENANT_A))).toEqual([
    401,
    "unauthorized",
  ]);
});

test("an operation for every signed-in person needs no key", async () => {
  await expect(requireOperation(event(actorBody), "GET /portal/me/tenants")).resolves.toMatchObject(
    { name: "Budi" },
  );
});

test("a key of the active Lembaga opens the operation", async () => {
  expect(await code(requireOperation(members([]), "GET /portal/tenant/members"))).toEqual([
    403,
    "forbidden",
  ]);
  await expect(
    requireOperation(members(["members:read"]), "GET /portal/tenant/members"),
  ).resolves.toBeTruthy();
});

test("a tenant call gives the header of the Lembaga of the page", async () => {
  await expect(
    requireTenantCall(members(["members:read"]), "GET /portal/tenant/members", TENANT_A),
  ).resolves.toEqual({ "x-expected-tenant": TENANT_A });
});

// The keys of the other Lembaga say nothing about the page: the answer is tenant_changed, not forbidden.
test("another active Lembaga is tenant_changed before the key check", async () => {
  expect(
    await code(requireTenantCall(members([]), "GET /portal/tenant/members", TENANT_B)),
  ).toEqual([409, "tenant_changed"]);
});

test("a tenant call without the key is 403", async () => {
  expect(
    await code(requireTenantCall(members([]), "GET /portal/tenant/members", TENANT_A)),
  ).toEqual([403, "forbidden"]);
});

test("a keyed call without an active Lembaga is no_active_tenant", async () => {
  const none = event(actorBody, tenantList(null));
  expect(await code(requireTenantCall(none, "GET /portal/tenant/members", TENANT_A))).toEqual([
    409,
    "no_active_tenant",
  ]);
});

test("a page with an active Lembaga gets it, and every other one leads home", async () => {
  await expect(requireTenant(event(actorBody))).resolves.toMatchObject({ id: TENANT_A });
  const thrown = await requireTenant(event(actorBody, tenantList(null))).catch(
    (cause: unknown) => cause,
  );
  expect(isRedirect(thrown) && [thrown.status, thrown.location]).toEqual([303, "/"]);
});
