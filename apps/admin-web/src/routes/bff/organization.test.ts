// The GET endpoints of the organization: the chart, the Positions, one Role, and the registry.
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { createApi } from "#lib/server/api.ts";
import { actorBody, fakeEvent, fakeFetch } from "#lib/testing/fake.ts";
import { GET as chart } from "./organization/+server.ts";
import { GET as registry } from "./permissions/+server.ts";
import { GET as positions } from "./positions/+server.ts";
import { GET as role } from "./roles/[id]/+server.ts";

beforeEach(() => vi.spyOn(console, "error").mockImplementation(() => {}));
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const reader = { ...actorBody, permissions: ["admin_org:read"] };
const id = "0197b1c2-0000-7000-8000-000000000005";
const position = {
  id,
  name: "Staf",
  rank: 2,
  is_cross_division: false,
  is_system: false,
};
const listed = { ...position, version: 4, role_count: 1 };
const chartRole = {
  id,
  position,
  permission_count: 1,
  account_count: 2,
  version: 3,
};
const division = {
  id,
  parent_id: null,
  name: "Keuangan",
  status: "active",
  is_system: false,
  version: 2,
  roles: [chartRole],
};
const detail = {
  id,
  division: { id, name: "Keuangan", status: "active" },
  position,
  permissions: ["admin_org:read"],
  account_count: 2,
  version: 3,
};
const groups = [{ module: "admin_org", keys: ["admin_org:read", "admin_org:write"] }];
// A field that a later API could add must not reach the browser (FD02).
const extra = { internal_note: "secret" };

type Handler = (event: never) => Response | Promise<Response>;

function run(handler: Handler, actor: object | null = reader, params: object = {}) {
  const api = createApi({
    token: "t",
    requestId: "r1",
    clientIp: () => "10.0.0.9",
    userAgent: null,
  });
  const event = fakeEvent({ locals: { actor: async () => actor, api, requestId: "r1" } });
  return handler({ ...event, params } as never); // reason: the route's own event type
}

const endpoints: [string, Handler, object, object, object, string][] = [
  [
    "GET /bff/organization",
    chart,
    {},
    { divisions: [{ ...division, ...extra, roles: [{ ...chartRole, ...extra }] }] },
    { divisions: [division] },
    "organization",
  ],
  [
    "GET /bff/positions",
    positions,
    {},
    { items: [{ ...listed, ...extra }] },
    { items: [listed] },
    "positions",
  ],
  ["GET /bff/roles/[id]", role, { id }, { ...detail, ...extra }, detail, `roles/${id}`],
  ["GET /bff/permissions", registry, {}, { groups, ...extra }, { groups }, "permissions"],
];

describe.each(endpoints)("%s", (_, handler, params, upstream, expected, path) => {
  test.each([
    [null, 401],
    [actorBody, 403],
  ])("actor %j is %i and calls nothing", async (actor, status) => {
    const { fetch } = fakeFetch({ status: 200, body: upstream });
    await expect(run(handler, actor, params)).rejects.toMatchObject({ status });
    expect(fetch).not.toHaveBeenCalled();
  });

  test("answers named fields after one call", async () => {
    const { requests } = fakeFetch({ status: 200, body: upstream });

    expect(await (await run(handler, reader, params)).json()).toEqual(expected);

    expect(requests.map((request) => request.url)).toEqual([`http://api.test/admin/${path}`]);
  });
});

test("a top Division and a system Position have null, not a missing field", async () => {
  const system = { id, name: "Super Admin", is_cross_division: true, is_system: true };
  const top = { ...division, parent_id: undefined, roles: [{ ...chartRole, position: system }] };
  fakeFetch({ status: 200, body: { divisions: [top] } });

  const { divisions } = await (await run(chart)).json();

  expect(divisions[0].parent_id).toBeNull();
  expect(divisions[0].roles[0].position.rank).toBeNull();
});

test("a Role id that is no uuid is 404 without a call", async () => {
  const { fetch } = fakeFetch({ status: 200, body: detail });
  await expect(run(role, reader, { id: "options" })).rejects.toMatchObject({ status: 404 });
  expect(fetch).not.toHaveBeenCalled();
});
