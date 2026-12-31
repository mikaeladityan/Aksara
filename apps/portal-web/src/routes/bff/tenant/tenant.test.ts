// AB12 through /bff: the page says which Lembaga it shows. The session is on another one.
import { afterEach, expect, test, vi } from "vitest";
import { publicEvent } from "#lib/testing/action.ts";
import { actorBody, fakeFetch } from "#lib/testing/fake.ts";
import { activeTenant, profileBody, TENANT_A, TENANT_B, tenantList } from "#lib/testing/tenants.ts";
import { GET } from "./+server.ts";

afterEach(() => vi.unstubAllGlobals());

const get = (url: string, actor: object | null = actorBody) =>
  Promise.resolve(
    GET(publicEvent({ url, actor, tenants: tenantList(activeTenant(TENANT_B)) }) as never),
  ); // reason: the route's own event type

test("sends the Lembaga of the page to the API", async () => {
  const api = fakeFetch({ status: 200, body: profileBody });
  const response = await get(`/bff/tenant?tenant=${TENANT_A}`);
  expect([response.status, await response.json()]).toEqual([200, profileBody]);
  expect(api.requests[0]?.headers.get("x-expected-tenant")).toBe(TENANT_A);
});

test.each(["/bff/tenant", "/bff/tenant?tenant=", "/bff/tenant?tenant=x"])(
  "%s names no Lembaga of the page and calls nothing",
  async (url) => {
    const api = fakeFetch({ status: 200, body: profileBody });
    await expect(get(url)).rejects.toMatchObject({ status: 409, code: "tenant_changed" });
    expect(api.requests).toHaveLength(0);
  },
);

test("a switched Lembaga is tenant_changed", async () => {
  fakeFetch({ status: 409, body: { code: "tenant_changed" } });
  await expect(get(`/bff/tenant?tenant=${TENANT_A}`)).rejects.toMatchObject({
    status: 409,
    code: "tenant_changed",
  });
});

test("without a session it is 401 and calls nothing", async () => {
  const api = fakeFetch({ status: 200, body: profileBody });
  await expect(get(`/bff/tenant?tenant=${TENANT_A}`, null)).rejects.toMatchObject({ status: 401 });
  expect(api.requests).toHaveLength(0);
});
