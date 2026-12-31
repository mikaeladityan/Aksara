import { ApiError } from "@aksara/web-core/api-error";
import { expect, test } from "vitest";
import { actorBody, cookieJar, fakeEvent, outcome } from "#lib/testing/fake.ts";
import { activeTenant, TENANT_A, TENANT_B, tenantItem, tenantList } from "#lib/testing/tenants.ts";
import { load } from "./+layout.server.ts";

function open(
  url: string,
  actor: object | null,
  headers: Record<string, string> = {},
  tenants: () => Promise<object | null> = async () => null,
) {
  const event = fakeEvent({
    url: `http://localhost${url}`,
    cookies: cookieJar(),
    headers,
    locals: { actor: async () => actor, tenants },
  });
  return outcome(load(event as never)); // reason: the route's own event type
}

test("nobody goes to the sign-in without a notice", async () => {
  expect(await open("/", null)).toEqual({ status: 303, location: "/login" });
});

test("a session that ended says so and keeps the page", async () => {
  const cookie = "__Host-portal-session=old";
  expect(await open("/account?x=1", null, { cookie })).toEqual({
    status: 303,
    location: "/login?reason=ended&redirect=%2Faccount%3Fx%3D1",
  });
});

test("the page gets the id, the name, the email, and the sidebar only (FD02)", async () => {
  expect((await open("/", actorBody)).result).toEqual({
    actor: { id: actorBody.id, name: "Budi", email: "budi@example.test" },
    sidebar: "open",
    tenants: [],
    active: null,
  });
});

test("the shell gets the open Lembaga by name, and the keys of the active one", async () => {
  const list = tenantList(activeTenant(TENANT_A, ["members:read"]));
  list.items.push(tenantItem("0197b1c2-0000-7000-8000-00000000000c", "Lama", { status: "closed" }));
  expect((await open("/", actorBody, {}, async () => list)).result).toMatchObject({
    tenants: [
      { id: TENANT_A, name: "Bimbel Cerdas" },
      { id: TENANT_B, name: "SMAN 5 Surabaya" },
    ],
    active: { id: TENANT_A, permissions: ["members:read"] },
  });
});

// ui.md → States: the switcher does not show, and the page still works.
test("a failed list of the Lembaga does not break the page", async () => {
  const failing = async () => {
    throw new ApiError(503, "service_unavailable");
  };
  expect((await open("/", actorBody, {}, failing)).result).toMatchObject({
    tenants: [],
    active: null,
  });
});
