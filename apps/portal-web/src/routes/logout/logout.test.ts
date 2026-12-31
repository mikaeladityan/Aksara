import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { createApi } from "#lib/server/api.ts";
import { cookieJar, fakeEvent, fakeFetch, outcome } from "#lib/testing/fake.ts";
import { actions, load } from "./+page.server.ts";

beforeEach(() => vi.spyOn(console, "error").mockImplementation(() => {}));
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

test.each([204, 401, 503])("signs out when the API answers %i", async (status) => {
  const { requests } = fakeFetch({ status });
  const cookies = cookieJar({
    "__Host-portal-session": "session-token",
    "__Host-portal-link": "{}",
    "__Host-portal-google": "{}",
  });
  const api = createApi({
    token: "session-token",
    requestId: "r1",
    clientIp: () => "10.0.0.9",
    userAgent: null,
  });
  const event = fakeEvent({
    url: "http://localhost/logout",
    cookies,
    headers: { cookie: "__Host-portal-session=session-token" },
    form: {},
    locals: { api },
  });

  const done = outcome(actions.default(event as never)); // reason: the route's own event type
  expect(await done).toEqual({ status: 303, location: "/login" });
  expect(requests.map((request) => `${request.method} ${request.url}`)).toEqual([
    "POST http://api.test/portal/auth/logout",
  ]);
  expect(cookies.deleted.map((call) => call.name)).toEqual([
    "__Host-portal-session",
    "__Host-portal-link",
    "__Host-portal-google",
  ]);
});

test("without a session it calls no API and still goes to the sign-in (FS01, FQ04)", async () => {
  const { requests } = fakeFetch({ status: 401 });
  const cookies = cookieJar({ "__Host-portal-link": "{}" });
  const api = createApi({
    token: undefined,
    requestId: "r1",
    clientIp: () => "10.0.0.9",
    userAgent: null,
  });
  const event = fakeEvent({ url: "http://localhost/logout", cookies, form: {}, locals: { api } });

  const done = outcome(actions.default(event as never)); // reason: the route's own event type
  expect(await done).toEqual({ status: 303, location: "/login" });
  expect(requests).toHaveLength(0);
  expect(cookies.deleted.map((call) => call.name)).toEqual([
    "__Host-portal-session",
    "__Host-portal-link",
    "__Host-portal-google",
  ]);
});

test("a GET changes nothing and goes home", async () => {
  const done = outcome(load(fakeEvent() as never)); // reason: the route's own event type
  expect(await done).toEqual({ status: 303, location: "/" });
});
