// The /bff reads of the members and the invitations of a Lembaga: the key, the page size, and no name in a cursor.
import { afterEach, describe, expect, test, vi } from "vitest";
import { publicEvent } from "#lib/testing/action.ts";
import { actorBody, fakeFetch } from "#lib/testing/fake.ts";
import { activeTenant, TENANT_A, TENANT_B, tenantList } from "#lib/testing/tenants.ts";
import { GET as invitationsGet } from "./invitations/+server.ts";
import { GET as membersGet } from "./members/+server.ts";

afterEach(() => vi.unstubAllGlobals());

const KEYS = ["members:read", "members:write"] as const;
const owner = tenantList(activeTenant(TENANT_A, [...KEYS]));
const noKeys = tenantList(activeTenant(TENANT_A, []));
const switched = tenantList(activeTenant(TENANT_B, [...KEYS]));
const ID = "0197b1c2-0000-7000-8000-000000000001";

type Options = { actor?: object | null; tenants?: object | null; url?: string };
const event = (_: undefined, { url = "/", ...more }: Options = {}) =>
  publicEvent({ url, actor: actorBody, tenants: owner, ...more }) as never; // reason: the route's own event type

const calls = (requests: Request[]) =>
  requests.map((request) => [request.method, request.url.replace("http://api.test", "")]);

const member = {
  id: ID,
  name: "Sari",
  email: actorBody.email,
  roles: ["teacher"],
  joined_at: "2026-12-31T00:00:00Z",
  version: 3,
};

describe("bff", () => {
  type Handler = typeof membersGet | typeof invitationsGet;
  const get = async (handler: Handler, url: string, options?: Options) =>
    (handler as typeof membersGet)(event(undefined, { url, ...options })); // reason: the two differ in route id only

  test("members: 20 by the day of joining, so that no name enters a cursor (FS11)", async () => {
    const api = fakeFetch({ status: 200, body: { items: [member], next_cursor: "c2" } });
    const response = await get(
      membersGet,
      `/bff/tenant/members?tenant=${TENANT_A}&role=teacher&cursor=c1`,
    );
    expect(await response.json()).toEqual({
      items: [{ ...member, own: true }],
      next_cursor: "c2",
    });
    expect(calls(api.requests)).toEqual([
      ["GET", "/portal/tenant/members?sort=joined_at&role=teacher&cursor=c1&limit=20"],
    ]);
    expect(api.requests[0]?.headers.get("x-expected-tenant")).toBe(TENANT_A);
  });

  test("invitations: 20 by the end, and only the shown fields", async () => {
    const invitation = {
      id: ID,
      email: "guru@example.test",
      roles: ["teacher"],
      inviter_name: "Budi",
      expires_at: "2027-01-07T00:00:00Z",
    };
    const api = fakeFetch({ status: 200, body: { items: [invitation] } });
    const response = await get(invitationsGet, `/bff/tenant/invitations?tenant=${TENANT_A}`);
    expect(await response.json()).toEqual({ items: [invitation], next_cursor: null });
    expect(calls(api.requests)).toEqual([
      ["GET", "/portal/tenant/invitations?sort=expires_at&limit=20"],
    ]);
  });

  test.each([membersGet, invitationsGet])(
    "without the key or a session: no call",
    async (handler) => {
      const api = fakeFetch({ status: 200, body: { items: [] } });
      const url = `/bff/x?tenant=${TENANT_A}`;
      await expect(get(handler, url, { tenants: noKeys })).rejects.toMatchObject({ status: 403 });
      await expect(get(handler, url, { actor: null })).rejects.toMatchObject({ status: 401 });
      await expect(get(handler, url, { tenants: switched })).rejects.toMatchObject({ status: 409 });
      expect(api.requests).toHaveLength(0);
    },
  );
});
