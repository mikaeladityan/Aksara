import type { RequestEvent } from "@sveltejs/kit";
import { describe, expect, test, vi } from "vitest";
import { type ApiError, unwrap } from "#lib/server/api-error.ts";
import { editDivision, listDivisions } from "./divisions.server.ts";
import { divisionKeys } from "./queries.ts";
import { divisionSearch } from "./schema.ts";

const row = {
  id: "0197b1c2-0000-7000-8000-000000000000",
  name: "Keuangan",
  status: "active",
  version: 2,
  position_count: 3,
  internal_note: "x",
};

/** A small event with a fake API client: only the network is fake (FQ03). */
function event(permissions: string[] | null, answer: { status: number; body: unknown }) {
  const call = vi.fn(async () => {
    const ok = answer.status < 400;
    return {
      data: ok ? answer.body : undefined,
      error: ok ? undefined : answer.body,
      response: new Response(null, { status: answer.status }),
    };
  });
  const locals = {
    actor: async () => permissions && { id: "a", name: "Budi", permissions },
    api: { GET: call, POST: call, PATCH: call },
  };
  return { event: { locals } as unknown as RequestEvent, call }; // reason: a test double of the parts in use
}
const failure = (promise: Promise<unknown>) =>
  promise.then(
    () => null,
    (e: ApiError) => [e.status, e.code],
  );
const search = divisionSearch.parse({});

describe("listDivisions", () => {
  test("no session is 401 and the API is not called", async () => {
    const { event: e, call } = event(null, { status: 200, body: {} });
    expect(await failure(listDivisions(e, search))).toEqual([401, "unauthorized"]);
    expect(call).not.toHaveBeenCalled();
  });
  test("a session without the key is 403 and the API is not called", async () => {
    const { event: e, call } = event([], { status: 200, body: {} });
    expect(await failure(listDivisions(e, search))).toEqual([403, "forbidden"]);
    expect(call).not.toHaveBeenCalled();
  });
  test("the answer holds the named fields only, with one call", async () => {
    const { event: e, call } = event(["admin_org:read"], {
      status: 200,
      body: { items: [row], next_cursor: null },
    });
    const expected = {
      id: row.id,
      name: row.name,
      status: "active",
      version: 2,
      position_count: 3,
    };
    expect(await listDivisions(e, search)).toEqual({ items: [expected], next_cursor: null });
    expect(call).toHaveBeenCalledTimes(1);
  });
});

test("a stale version keeps its code", async () => {
  const { event: e } = event(["admin_org:write"], { status: 409, body: { code: "stale_version" } });
  expect(await failure(editDivision(e, { id: row.id, name: "X", version: 1 }))).toEqual([
    409,
    "stale_version",
  ]);
});

test("a 500 shows no text of the API", () => {
  const response = new Response(null, { status: 500 });
  expect(() =>
    unwrap({ error: { code: "internal", message: "relation x does not exist" }, response }),
  ).toThrow("Terjadi kesalahan di server. Coba lagi.");
});

test("a wrong URL falls back, and the key holds the whole search", () => {
  const parsed = divisionSearch.parse({
    status: "evil",
    sort: "password",
    cursor: "a".repeat(501),
  });
  expect(parsed).toEqual({ status: undefined, sort: "name", cursor: undefined });
  expect(divisionKeys.list(parsed)).toEqual(["divisions", "list", parsed]);
});
