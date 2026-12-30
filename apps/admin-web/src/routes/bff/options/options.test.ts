import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { createApi } from "#lib/server/api.ts";
import { actorBody, fakeEvent, fakeFetch } from "#lib/testing/fake.ts";
import { GET } from "./role/+server.ts";

beforeEach(() => vi.spyOn(console, "error").mockImplementation(() => {}));
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const chooser = { ...actorBody, references: ["role"] };
const id = "0197b1c2-0000-7000-8000-000000000005";
const choice = { id, label: "Ops · Staf", hint: "Direksi / Ops" };

function run(query = "", actor: object | null = chooser) {
  const api = createApi({
    token: "t",
    requestId: "r1",
    clientIp: () => "10.0.0.9",
    userAgent: null,
  });
  const event = fakeEvent({
    url: `http://localhost/bff/options/role${query}`,
    locals: { actor: async () => actor, api, requestId: "r1" },
  });
  return GET(event as never); // reason: the route's own event type
}

describe("GET /bff/options/role", () => {
  test.each([
    [null, 401],
    [actorBody, 403],
  ])("actor %j is %i and calls nothing", async (actor, status) => {
    const { fetch } = fakeFetch({ status: 200, body: { items: [] } });
    await expect(run("", actor)).rejects.toMatchObject({ status });
    expect(fetch).not.toHaveBeenCalled();
  });

  test.each(["", "?q=keu", `?ids=${id}%2C${id}`])(
    "%s asks the options operation once and answers named fields",
    async (query) => {
      const upstream = { ...choice, internal_note: "secret" };
      const { requests } = fakeFetch({ status: 200, body: { items: [upstream] } });

      const response = await run(query);

      expect(await response.json()).toEqual({ items: [choice] });
      expect(response.headers.get("content-type")).toContain("application/json");
      expect(requests.map((request) => request.url)).toEqual([
        `http://api.test/admin/roles/options${query}`,
      ]);
    },
  );

  test("a choice without a hint has none", async () => {
    fakeFetch({ status: 200, body: { items: [{ id, label: "Ops · Staf" }] } });
    expect(await (await run()).json()).toEqual({
      items: [{ id, label: "Ops · Staf", hint: null }],
    });
  });

  test.each(["?q=ab", "?ids=1", `?q=keu&ids=${id}`])(
    "the query %s is refused without a call",
    async (query) => {
      const { fetch } = fakeFetch({ status: 200, body: { items: [] } });
      await expect(run(query)).rejects.toMatchObject({ name: "ZodError" });
      expect(fetch).not.toHaveBeenCalled();
    },
  );
});
