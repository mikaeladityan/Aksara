import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { createApi } from "#lib/server/api.ts";
import { actorBody, fakeEvent, fakeFetch } from "#lib/testing/fake.ts";
import {
  createDivision,
  createPosition,
  createRole,
  deleteDivision,
  deletePosition,
  deleteRole,
  hideDivision,
  orderPositions,
  setRolePermissions,
  showDivision,
  updateDivision,
  updatePosition,
} from "./organization.server.ts";

beforeEach(() => vi.spyOn(console, "error").mockImplementation(() => {}));
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const writer = { ...actorBody, permissions: ["admin_org:write"] };
const id = "0197b1c2-0000-7000-8000-000000000005";
const other = "0197b1c2-0000-7000-8000-000000000006";
// Extra input, such as a field of a form, must not reach the API.
const extra = { repeat: "x" };
const reason = { reason: "rotasi" };

function event(actor: object | null) {
  const api = createApi({
    token: "t",
    requestId: "r1",
    clientIp: () => "10.0.0.9",
    userAgent: null,
  });
  return fakeEvent({ locals: { actor: async () => actor, api, requestId: "r1" } });
}

type Call = (actor: object | null, rowId?: string) => Promise<unknown>;

const division = { name: "Operasional", parent_id: null };
const divisionUpdate = { name: "Operasional", parent_id: other, version: 3 };
const position = { name: "Manager", is_cross_division: false };
const positionUpdate = { ...position, version: 3 };
const order = { positions: [{ id, version: 3 }] };
const role = { division_id: id, position_id: other };
const keys = { permissions: ["admin_org:read"], reason: "tugas", version: 3 };

const divisionRow = { id, version: 4, status: "inactive" };
const positionRow = { id, version: 4 };
const positionDto = {
  ...positionRow,
  name: "Manager",
  is_cross_division: false,
  is_system: false,
  role_count: 0,
  rank: 1,
};
const divisionDto = { ...divisionRow, name: "Operasional", is_system: false };
const roleDto = {
  ...positionRow,
  division: { id, name: "Ops", status: "active" },
  position: positionDto,
  permissions: [],
  account_count: 0,
};

type Row = [
  name: string,
  call: Call,
  method: string,
  path: string,
  body: object | undefined,
  dto: object | undefined,
  result: object | undefined,
];

const calls: Row[] = [
  [
    "division create",
    (a) => createDivision(event(a), { ...division, ...extra }),
    "POST",
    "divisions",
    division,
    divisionDto,
    divisionRow,
  ],
  [
    "division update",
    (a, i = id) => updateDivision(event(a), i, { ...divisionUpdate, ...extra }),
    "PATCH",
    `divisions/${id}`,
    divisionUpdate,
    divisionDto,
    divisionRow,
  ],
  [
    "division hide",
    (a, i = id) => hideDivision(event(a), i, { ...reason, ...extra }),
    "POST",
    `divisions/${id}/hide`,
    reason,
    divisionDto,
    divisionRow,
  ],
  [
    "division show",
    (a, i = id) => showDivision(event(a), i, reason),
    "POST",
    `divisions/${id}/show`,
    reason,
    divisionDto,
    divisionRow,
  ],
  [
    "division delete",
    (a, i = id) => deleteDivision(event(a), i),
    "DELETE",
    `divisions/${id}`,
    undefined,
    undefined,
    undefined,
  ],
  [
    "position create",
    (a) => createPosition(event(a), { ...position, ...extra }),
    "POST",
    "positions",
    position,
    positionDto,
    positionRow,
  ],
  [
    "position update",
    (a, i = id) => updatePosition(event(a), i, { ...positionUpdate, ...extra }),
    "PATCH",
    `positions/${id}`,
    positionUpdate,
    positionDto,
    positionRow,
  ],
  [
    "position order",
    (a) => orderPositions(event(a), { ...order, ...extra }),
    "PUT",
    "positions/order",
    order,
    { items: [positionDto] },
    undefined,
  ],
  [
    "position delete",
    (a, i = id) => deletePosition(event(a), i),
    "DELETE",
    `positions/${id}`,
    undefined,
    undefined,
    undefined,
  ],
  [
    "role create",
    (a) => createRole(event(a), { ...role, ...extra }),
    "POST",
    "roles",
    role,
    roleDto,
    positionRow,
  ],
  [
    "role key set",
    (a, i = id) => setRolePermissions(event(a), i, { ...keys, ...extra }),
    "PUT",
    `roles/${id}/permissions`,
    keys,
    roleDto,
    positionRow,
  ],
  [
    "role delete",
    (a, i = id) => deleteRole(event(a), i),
    "DELETE",
    `roles/${id}`,
    undefined,
    undefined,
    undefined,
  ],
];

const answer = (dto: object | undefined) => ({ status: dto ? 200 : 204, body: dto });

describe.each(calls)("%s", (_, call, method, path, body, dto, result) => {
  test.each([
    [null, 401],
    [actorBody, 403],
  ])("actor %j is %i and calls nothing", async (actor, status) => {
    const { fetch } = fakeFetch(answer(dto));
    await expect(call(actor)).rejects.toMatchObject({ status });
    expect(fetch).not.toHaveBeenCalled();
  });

  test("sends exactly its body once and answers what the page needs", async () => {
    const { requests } = fakeFetch(answer(dto));

    expect(await call(writer)).toEqual(result);

    expect(requests).toHaveLength(1);
    expect(requests[0]?.method).toBe(method);
    expect(requests[0]?.url).toBe(`http://api.test/admin/${path}`);
    const sent = await requests[0]?.text();
    expect(sent ? JSON.parse(sent) : undefined).toEqual(body);
  });

  test("a refusal of the API keeps its code", async () => {
    fakeFetch({ status: 409, body: { code: "stale_version" } });
    await expect(call(writer)).rejects.toMatchObject({ status: 409, code: "stale_version" });
  });
});

const byId = calls.filter(([, , , path]) => path.includes(id));

describe.each(byId)("%s on a bad id", (_, call) => {
  test("is 404 without a call", async () => {
    const { fetch } = fakeFetch({ status: 204 });
    await expect(call(writer, "1")).rejects.toMatchObject({ status: 404 });
    expect(fetch).not.toHaveBeenCalled();
  });
});
