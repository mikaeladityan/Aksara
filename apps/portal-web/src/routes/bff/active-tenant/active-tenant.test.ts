import { afterEach, expect, test, vi } from "vitest";
import { publicEvent } from "#lib/testing/action.ts";
import { actorBody, fakeFetch } from "#lib/testing/fake.ts";
import { TENANT_B } from "#lib/testing/tenants.ts";
import { PUT } from "./+server.ts";

afterEach(() => vi.unstubAllGlobals());

function put(
  body: string,
  actor: object | null = actorBody,
  origin: string | null = "http://localhost",
) {
  const event = publicEvent({ url: "/bff/active-tenant", actor });
  const request = new Request(event.url, {
    method: "PUT",
    headers: origin ? { origin } : {},
    body,
  });
  return Promise.resolve(PUT({ ...event, request } as never)); // reason: the route's own event type
}

const chosen = JSON.stringify({ tenant_id: TENANT_B });

test("sends the chosen Lembaga and answers 204", async () => {
  const api = fakeFetch({ status: 204 });
  expect((await put(chosen)).status).toBe(204);
  expect(api.requests.map((request) => [request.method, request.url])).toEqual([
    ["PUT", "http://api.test/portal/me/active-tenant"],
  ]);
  expect(await api.requests[0]?.json()).toEqual({ tenant_id: TENANT_B });
  // The one request that names a Lembaga: it is no call of the active one.
  expect(api.requests[0]?.headers.get("x-expected-tenant")).toBeNull();
});

test("a Lembaga without a membership stays 404 not_a_member", async () => {
  fakeFetch({ status: 404, body: { code: "not_a_member" } });
  await expect(put(chosen)).rejects.toMatchObject({ status: 404, code: "not_a_member" });
});

test.each<[string, () => Promise<unknown>, number]>([
  ["without a session", () => put(chosen, null), 401],
  ["a foreign Origin", () => put(chosen, actorBody, "http://evil.test"), 403],
  ["a missing Origin", () => put(chosen, actorBody, null), 403],
  ["a body that is not JSON", () => put("x"), 400],
  ["an id that is no uuid", () => put('{"tenant_id":"1"}'), 400],
])("%s is refused and calls nothing", async (_name, run, status) => {
  const api = fakeFetch({ status: 204 });
  await expect(run()).rejects.toMatchObject({ status });
  expect(api.requests).toHaveLength(0);
});
