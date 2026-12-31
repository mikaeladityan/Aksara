import { ApiError, GENERIC } from "@aksara/web-core/api-error";
import type { RequestEvent } from "@sveltejs/kit";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { actorBody, cookieJar, fakeEvent, fakeFetch } from "#lib/testing/fake.ts";
import { TENANT_A, tenantList } from "#lib/testing/tenants.ts";
import { handle, handleError } from "./hooks.server.ts";

beforeEach(() => {
  vi.spyOn(console, "info").mockImplementation(() => {});
  vi.spyOn(console, "error").mockImplementation(() => {});
});
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

/** Runs the hook and hands the event back after `use` did its work in the request. */
async function run(
  event: RequestEvent,
  use: (event: RequestEvent) => Promise<unknown> = async () => {},
) {
  const html: string[] = [];
  const response = await handle({
    event,
    resolve: async (current, options) => {
      await use(current);
      html.push((await options?.transformPageChunk?.({ html: "%theme%", done: true })) ?? "");
      return new Response("ok");
    },
  });
  return { response, html: html[0] };
}

const signedIn = () => cookieJar({ "__Host-portal-session": "tok" });

describe("actor", () => {
  test("is asked at most once per request", async () => {
    const api = fakeFetch({ status: 200, body: actorBody });
    await run(fakeEvent({ cookies: signedIn() }), async (event) => {
      expect(await event.locals.actor()).toMatchObject({ name: "Budi" });
      await event.locals.actor();
    });
    expect(api.requests).toHaveLength(1);
    expect(api.requests[0]?.url).toBe("http://api.test/portal/me");
  });

  test("a request that never asks makes no call", async () => {
    const api = fakeFetch({ status: 200, body: actorBody });
    await run(fakeEvent({ cookies: signedIn() }));
    expect(api.requests).toHaveLength(0);
  });

  test("no cookie is nobody, without a call", async () => {
    const api = fakeFetch({ status: 200, body: actorBody });
    await run(fakeEvent(), async (event) => expect(await event.locals.actor()).toBeNull());
    expect(api.requests).toHaveLength(0);
  });

  test("a 401 clears the session cookie", async () => {
    fakeFetch({ status: 401, body: { code: "unauthorized" } });
    const cookies = signedIn();
    await run(fakeEvent({ cookies }), async (event) =>
      expect(await event.locals.actor()).toBeNull(),
    );
    expect(cookies.deleted.map((call) => call.name)).toEqual(["__Host-portal-session"]);
  });

  test("a 503 throws and keeps the session", async () => {
    fakeFetch({ status: 503, body: { code: "service_unavailable" } });
    const cookies = signedIn();
    await run(fakeEvent({ cookies }), async (event) =>
      expect(event.locals.actor()).rejects.toMatchObject({ status: 503 }),
    );
    expect(cookies.deleted).toEqual([]);
  });

  test.each([
    ["TimeoutError", 504, "timeout"],
    ["TypeError", 503, "service_unavailable"],
  ])("a %s of the network throws %i and keeps the session", async (name, status, code) => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => {
        throw new DOMException("failed", name);
      }),
    );
    const cookies = signedIn();
    await run(fakeEvent({ cookies }), async (event) => {
      const failure = event.locals.actor();
      await expect(failure).rejects.toBeInstanceOf(ApiError);
      await expect(failure).rejects.toMatchObject({ status, code });
    });
    expect(cookies.deleted).toEqual([]);
  });
});

describe("own Lembaga", () => {
  test("are asked at most once per request, next to the actor", async () => {
    const api = fakeFetch({ status: 200, body: tenantList() });
    await run(fakeEvent({ cookies: signedIn() }), async (event) => {
      expect(await event.locals.tenants()).toMatchObject({ active: { id: TENANT_A } });
      await event.locals.tenants();
    });
    expect(api.requests.map((request) => request.url)).toEqual([
      "http://api.test/portal/me/tenants",
    ]);
  });

  test("no cookie is none, without a call", async () => {
    const api = fakeFetch({ status: 200, body: tenantList() });
    await run(fakeEvent(), async (event) => expect(await event.locals.tenants()).toBeNull());
    expect(api.requests).toHaveLength(0);
  });

  test("a 401 clears the session cookie", async () => {
    fakeFetch({ status: 401, body: { code: "unauthorized" } });
    const cookies = signedIn();
    await run(fakeEvent({ cookies }), async (event) =>
      expect(await event.locals.tenants()).toBeNull(),
    );
    expect(cookies.deleted.map((call) => call.name)).toEqual(["__Host-portal-session"]);
  });
});

test("the API call carries the headers of this server and not those of the browser", async () => {
  const api = fakeFetch({ status: 200, body: actorBody });
  const headers = {
    "x-client-ip": "6.6.6.6",
    "x-forwarded-for": "7.7.7.7",
    "user-agent": "a".repeat(600),
  };
  await run(fakeEvent({ cookies: signedIn(), headers }), (event) => event.locals.actor());
  const sent = api.requests[0]?.headers;
  expect(sent?.get("authorization")).toBe("Bearer tok");
  expect(sent?.get("x-client-ip")).toBe("10.0.0.9");
  expect(sent?.get("x-forwarded-for")).toBeNull();
  expect(sent?.get("x-bff-secret")).toBe("test-only-bff-secret-not-a-real-one");
  expect(sent?.get("x-request-id")).toMatch(/^[0-9a-f-]{36}$/);
  expect(sent?.get("user-agent")).toBe("a".repeat(500));
});

describe("client address", () => {
  // A wrong proxy setting makes the read throw. A request without an API call must still answer.
  const unreadable = (): RequestEvent => ({
    ...fakeEvent({ cookies: signedIn() }),
    getClientAddress: () => {
      throw new Error("no address header");
    },
  });

  test("is not read by a request without an API call", async () => {
    const { response } = await run(unreadable());
    expect(response.status).toBe(200);
  });

  test("fails the API call that needs it, and sends no other address", async () => {
    const api = fakeFetch({ status: 200, body: actorBody });
    await run(unreadable(), async (event) =>
      expect(event.locals.actor()).rejects.toThrow("no address header"),
    );
    expect(api.requests).toHaveLength(0);
  });
});

describe("answer", () => {
  test("has the security headers and no-store", async () => {
    const { response } = await run(fakeEvent());
    expect(response.headers.get("x-content-type-options")).toBe("nosniff");
    expect(response.headers.get("referrer-policy")).toBe("same-origin");
    expect(response.headers.get("cache-control")).toBe("no-store");
  });

  // The URL of a mail page holds the token. `strict-origin` keeps the path and the token in the page,
  // and a form post keeps its Origin, which `no-referrer` turns into `null`.
  test.each(["/register/confirm", "/reset-password"])("%s sends the origin only", async (id) => {
    const { response } = await run({ ...fakeEvent(), route: { id } } as never); // reason: a route id of this app
    expect(response.headers.get("referrer-policy")).toBe("strict-origin");
  });

  test.each([
    ["dark", "dark"],
    ["light", "light"],
    ['"><script>', ""],
  ])("puts only a known theme into the page: %s", async (cookie, expected) => {
    const { html } = await run(fakeEvent({ cookies: cookieJar({ theme: cookie }) }));
    expect(html).toBe(expected);
  });
});

describe("handleError", () => {
  const event = () => fakeEvent({ locals: { requestId: "r1" } });

  test("an ApiError keeps its status and text", async () => {
    const error = new ApiError(403, "forbidden");
    const result = await handleError({ error, event: event(), kind: "unknown" } as never); // reason: the hook's full input is large
    expect(result).toEqual({
      status: 403,
      code: "forbidden",
      message: "Anda tidak punya izin untuk tindakan ini.",
      requestId: "r1",
    });
  });

  // AB12: a /bff answer ends in the text of the module, not in the common "Permintaan ditolak.".
  test("a code of the Lembaga routes gets its text", async () => {
    const error = new ApiError(409, "tenant_changed");
    const result = await handleError({ error, event: event(), kind: "unknown" } as never); // reason: the hook's full input is large
    expect(result).toEqual({
      status: 409,
      code: "tenant_changed",
      message: "Anda sudah berpindah Lembaga di tab lain. Muat ulang halaman ini.",
      requestId: "r1",
    });
  });

  test("an unexpected error shows the generic text", async () => {
    const error = new Error("relation x does not exist");
    const result = await handleError({ error, event: event(), kind: "unknown" } as never); // reason: the hook's full input is large
    expect(result).toEqual({ status: 500, code: "internal", message: GENERIC, requestId: "r1" });
  });
});

test.each([
  [404, "Not Found", "Halaman tidak ditemukan"],
  [405, "Method Not Allowed", GENERIC],
])("a %i of the framework gets no English text", async (status, message, text) => {
  const event = fakeEvent();
  event.locals.requestId = "r1";
  const answer = await handleError({
    kind: "framework",
    error: { status, message },
    event,
  } as never); // reason: the event of the hook
  expect(answer).toEqual({ message: text, requestId: "r1" });
});
