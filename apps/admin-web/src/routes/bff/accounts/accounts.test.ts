import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { createApi } from "#lib/server/api.ts";
import { actorBody, fakeEvent, fakeFetch } from "#lib/testing/fake.ts";
import { GET } from "./[id]/+server.ts";
import { POST } from "./+server.ts";

beforeEach(() => vi.spyOn(console, "error").mockImplementation(() => {}));
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const reader = { ...actorBody, permissions: ["admin_accounts:read"] };
const id = "0197b1c2-0000-7000-8000-000000000005";
const account = {
  id,
  name: "Sari",
  email: "sari@example.test",
  status: "active",
  version: 3,
  locked: false,
  password_reset_required: false,
  mfa_enrolled: true,
  division: { id: actorBody.division.id, name: "Ops" },
  position: { id: actorBody.position.id, name: "Admin" },
  all_permissions: false,
  role_id: actorBody.role.id,
  last_login_at: "2026-12-30T01:00:00Z",
  created_at: "2026-12-01T01:00:00Z",
  live_session_count: 2,
};
// A field that a later API could add must not reach the browser (FD02).
const upstream = {
  ...account,
  role_id: undefined,
  role: actorBody.role,
  password_hash: "secret-hash",
};

function locals(actor: object | null) {
  const api = createApi({
    token: "t",
    requestId: "r1",
    clientIp: () => "10.0.0.9",
    userAgent: null,
  });
  return { actor: async () => actor, api, requestId: "r1" };
}

function list(body: string, actor: object | null = reader) {
  const event = fakeEvent({
    url: "http://localhost/bff/accounts",
    body,
    headers: { "content-type": "application/json" },
    locals: locals(actor),
  });
  return POST(event as never); // reason: the route's own event type
}

function detail(accountId: string, actor: object | null = reader) {
  const event = { ...fakeEvent({ locals: locals(actor) }), params: { id: accountId } };
  return GET(event as never); // reason: the route's own event type
}

describe("POST /bff/accounts", () => {
  test.each([
    [null, 401],
    [actorBody, 403],
  ])("actor %j is %i and calls nothing", async (actor, status) => {
    const { fetch } = fakeFetch({ status: 200, body: { items: [] } });
    await expect(list("{}", actor)).rejects.toMatchObject({ status });
    await expect(list("not json", actor)).rejects.toMatchObject({ status });
    expect(fetch).not.toHaveBeenCalled();
  });

  test("sends the search to the API once and answers named fields", async () => {
    const { requests } = fakeFetch({ status: 200, body: { items: [upstream], next_cursor: "c2" } });
    const body = { q: "sari", status: "active", role_id: actorBody.role.id, cursor: "c1" };

    const response = await list(JSON.stringify(body));

    const hidden = ["version", "mfa_enrolled", "all_permissions"];
    const row = Object.fromEntries(
      Object.entries(account).filter(([key]) => !hidden.includes(key)),
    );
    expect(await response.json()).toEqual({ items: [row], next_cursor: "c2" });
    expect(requests).toHaveLength(1);
    expect(requests[0]?.method).toBe("GET");
    const url = new URL(requests[0]?.url ?? "");
    expect(url.pathname).toBe("/admin/accounts");
    expect(Object.fromEntries(url.searchParams)).toEqual({ ...body, sort: "name", dir: "asc" });
  });

  test.each(['{"q":"ab"}', '{"limit":1}', "not json", "[]", ""])(
    "the body %j is refused without a call",
    async (body) => {
      const { fetch } = fakeFetch({ status: 200, body: { items: [] } });
      await expect(list(body)).rejects.toMatchObject({ name: "ZodError" });
      expect(fetch).not.toHaveBeenCalled();
    },
  );

  test("a slow search keeps its status and code", async () => {
    fakeFetch({ status: 504, body: { code: "timeout" } });
    await expect(list("{}")).rejects.toMatchObject({ status: 504, code: "timeout" });
  });
});

describe("GET /bff/accounts/[id]", () => {
  test.each([
    [null, 401],
    [actorBody, 403],
  ])("actor %j is %i and calls nothing", async (actor, status) => {
    const { fetch } = fakeFetch({ status: 200, body: account });
    await expect(detail(id, actor)).rejects.toMatchObject({ status });
    expect(fetch).not.toHaveBeenCalled();
  });

  test("answers named fields after one call", async () => {
    const { requests } = fakeFetch({ status: 200, body: upstream });

    expect(await (await detail(id)).json()).toEqual(account);

    expect(requests.map((request) => request.url)).toEqual([
      `http://api.test/admin/accounts/${id}`,
    ]);
  });

  test("an id that is no uuid is 404 without a call", async () => {
    const { fetch } = fakeFetch({ status: 200, body: account });
    await expect(detail("../me")).rejects.toMatchObject({ status: 404 });
    expect(fetch).not.toHaveBeenCalled();
  });
});
