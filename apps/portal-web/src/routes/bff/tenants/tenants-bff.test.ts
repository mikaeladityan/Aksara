// The /bff reads of the home page and of one invitation (AC3, AC5, AC6, BR11).
import { afterEach, describe, expect, test, vi } from "vitest";
import { publicEvent } from "#lib/testing/action.ts";
import { actorBody, fakeFetch } from "#lib/testing/fake.ts";
import { tenantItem, tenantList, TENANT_A } from "#lib/testing/tenants.ts";
import { GET as invitations } from "../invitations/+server.ts";
import { GET as invitation } from "../invitations/[id]/+server.ts";
import { GET as regions } from "../regions/+server.ts";
import { GET as tenants } from "./+server.ts";

afterEach(() => {
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

const ID = "0197b1c2-0000-7000-8000-0000000000dd";
const detail = {
  id: ID,
  tenant_name: "Bimbel Cerdas",
  kind: "course",
  city: "Kota Surabaya",
  inviter_name: "Budi",
  roles: ["teacher"],
  expires_at: "2027-01-07T00:00:00Z",
};

type Handler = (event: never) => unknown;
const get = (handler: Handler, url: string, actor: object | null = actorBody, params = {}) => {
  const event = { ...publicEvent({ url, actor }), params };
  return Promise.resolve(handler(event as never) as Response); // reason: the route's own event type
};

test.each([
  ["own list", tenants, "/bff/tenants"],
  ["invitations", invitations, "/bff/invitations"],
  ["invitation", invitation, `/bff/invitations/${ID}`],
  ["regions", regions, "/bff/regions"],
] as [string, Handler, string][])(
  "%s without a session is 401 and calls nothing",
  async (_name, handler, url) => {
    const api = fakeFetch({ status: 200, body: {} });
    await expect(get(handler, url, null, { id: ID })).rejects.toMatchObject({ status: 401 });
    expect(api.requests).toHaveLength(0);
  },
);

test("the own list has the fields of the screen only (FD02)", async () => {
  const closed = tenantItem(TENANT_A, "Lama", {
    status: "closed",
    delete_after: "2027-01-30T00:00:00Z",
  });
  fakeFetch({ status: 200, body: { ...tenantList(), items: [closed] } });
  const response = await get(tenants, "/bff/tenants");
  expect(await response.json()).toStrictEqual({
    items: [
      {
        id: TENANT_A,
        name: "Lama",
        kind: "course",
        city: "Kota Surabaya",
        roles: ["owner"],
        status: "closed",
        delete_after: "2027-01-30T00:00:00Z",
      },
    ],
  });
});

test("an invitation of the list names the days that are left", async () => {
  vi.useFakeTimers({ now: new Date("2027-01-01T00:00:00Z") });
  const row = { id: ID, tenant_name: "Bimbel Cerdas", roles: ["teacher"] };
  fakeFetch({
    status: 200,
    body: {
      items: [
        { ...row, expires_at: "2027-01-05T12:00:00Z" },
        { ...row, expires_at: "2027-01-01T00:00:01Z" },
      ],
    },
  });
  const response = await get(invitations, "/bff/invitations");
  expect(await response.json()).toStrictEqual({
    items: [
      { ...row, days_left: 5 },
      { ...row, days_left: 1 },
    ],
  });
});

describe("one invitation", () => {
  const open = (id = ID) => get(invitation, `/bff/invitations/${id}`, actorBody, { id });

  test("gives the facts of BR13", async () => {
    const api = fakeFetch({ status: 200, body: detail });
    expect(await (await open()).json()).toStrictEqual({ invitation: detail });
    expect(api.requests[0]?.url).toBe(`http://api.test/portal/me/invitations/${ID}`);
  });

  test("an ended or a foreign one is no invitation", async () => {
    fakeFetch({ status: 404, body: { code: "not_found" } });
    expect(await (await open()).json()).toStrictEqual({ invitation: null });
  });

  test("an id that is no id calls nothing", async () => {
    const api = fakeFetch({ status: 200, body: detail });
    expect(await (await open("x")).json()).toStrictEqual({ invitation: null });
    expect(api.requests).toHaveLength(0);
  });

  test("a failure of the API stays a failure", async () => {
    fakeFetch({ status: 503, body: { code: "service_unavailable" } });
    await expect(open()).rejects.toMatchObject({ status: 503 });
  });
});

test("the city choice sends the search text", async () => {
  const items = [{ id: "35.78", label: "Kota Surabaya", hint: "Jawa Timur" }];
  const api = fakeFetch({ status: 200, body: { items } });
  const response = await get(regions, "/bff/regions?q=sura");
  expect(await response.json()).toStrictEqual({ items });
  expect(api.requests[0]?.url).toBe("http://api.test/portal/regions/options?q=sura");
});

test("a city search above 100 characters gives an empty list without a call (FF05)", async () => {
  const api = fakeFetch({ status: 200, body: { items: [] } });
  const long = await get(regions, `/bff/regions?q=${"a".repeat(101)}`);
  expect(await long.json()).toStrictEqual({ items: [] });
  expect(api.requests).toHaveLength(0);
  await get(regions, `/bff/regions?q=${"a".repeat(100)}`);
  expect(api.requests).toHaveLength(1);
});
