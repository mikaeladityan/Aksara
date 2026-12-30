import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { createApi } from "#lib/server/api.ts";
import { actorBody, fakeEvent, fakeFetch } from "#lib/testing/fake.ts";
import { GET } from "./+server.ts";

beforeEach(() => vi.spyOn(console, "error").mockImplementation(() => {}));
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const agent = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) Chrome/141.0 Safari/537.36";
const session = {
  id: "0197b1c2-0000-7000-8000-000000000009",
  current: true,
  ip: "10.0.0.9",
  user_agent: agent,
  created_at: "2026-12-30T01:00:00Z",
  last_seen_at: "2026-12-30T02:00:00Z",
  expires_at: "2026-12-31T01:00:00Z",
};

function get(actor: object | null = actorBody) {
  const api = createApi({
    token: "t",
    requestId: "r1",
    clientIp: () => "10.0.0.9",
    userAgent: null,
  });
  const event = fakeEvent({
    url: "http://localhost/bff/sessions",
    locals: { actor: async () => actor, api, requestId: "r1" },
  });
  return GET(event as never); // reason: the route's own event type
}

describe("GET /bff/sessions", () => {
  test("without a session it is 401 and calls nothing", async () => {
    const { fetch } = fakeFetch({ status: 200, body: { items: [] } });
    await expect(get(null)).rejects.toMatchObject({ status: 401 });
    expect(fetch).not.toHaveBeenCalled();
  });

  test("answers the device name and never the raw user agent", async () => {
    const { requests } = fakeFetch({ status: 200, body: { items: [session] } });
    const response = await get();
    const text = await response.text();
    expect(JSON.parse(text)).toEqual({
      items: [
        {
          id: session.id,
          current: true,
          device: "Chrome di macOS",
          ip: "10.0.0.9",
          created_at: session.created_at,
          last_seen_at: session.last_seen_at,
        },
      ],
    });
    expect(text).not.toContain("Mozilla");
    expect(requests).toHaveLength(1);
    expect(requests[0]?.url).toBe("http://api.test/admin/me/sessions");
  });

  test("a failure of the API is thrown with its status", async () => {
    fakeFetch({ status: 503, body: { code: "service_unavailable" } });
    await expect(get()).rejects.toMatchObject({ status: 503 });
  });
});
