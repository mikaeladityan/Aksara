import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { publicEvent } from "#lib/testing/action.ts";
import { actorBody, cookieJar, fakeFetch, outcome, type CookieJar } from "#lib/testing/fake.ts";
import { GET } from "./callback/+server.ts";
import { actions, load } from "./+page.server.ts";

const logged: string[] = [];
beforeEach(() => {
  logged.length = 0;
  for (const method of ["log", "info", "warn", "error"] as const) {
    vi.spyOn(console, method).mockImplementation((...args) => void logged.push(args.join(" ")));
  }
});
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const FLOW = "__Host-portal-google";
const LINK = "__Host-portal-link";
const SESSION = "__Host-portal-session";
const expiresAt = "2026-12-31T00:00:00Z";
const authorization = "https://accounts.google.com/o/oauth2/v2/auth?client_id=x&state=s1";
const failed = "/login?reason=google_failed";
const expired = "/login?reason=link_expired";
/** The sign-in keeps the return page, so a second try still ends there. */
const failedBack = `${failed}&redirect=%2Faccount`;

const flowCookie = (redirect = "/account") =>
  cookieJar({ [FLOW]: JSON.stringify({ flow_token: "flow-token", redirect }) });
const callback = (search = "?code=the-code&state=the-state", cookies = flowCookie()) =>
  outcome(
    GET(publicEvent({ url: `/login/google/callback${search}`, cookies }) as never), // reason: the route's own event type
  );
const start = (search = "", cookies = cookieJar(), actor: object | null = null) =>
  outcome(
    actions.default(
      publicEvent({ url: `/login/google${search}`, form: {}, cookies, actor }) as never, // reason: the route's own event type
    ),
  );
const written = (cookies: CookieJar, name: string) =>
  cookies.written.find((call) => call.name === name);

// Back in the browser opens the return address again: the flow is used up, and Google is fine.
test("the callback without a flow cookie goes to link_expired", async () => {
  const { requests } = fakeFetch({ status: 500 });
  expect(await callback(undefined, cookieJar())).toEqual({ status: 303, location: expired });
  expect(requests).toEqual([]);
});

describe("start", () => {
  const answer = {
    status: 200,
    body: { authorization_url: authorization, flow_token: "flow-token" },
  };

  test("keeps the flow in a 10 minute cookie and leaves for Google (AC14)", async () => {
    const { requests } = fakeFetch(answer);
    const cookies = cookieJar();
    const before = Date.now();
    expect(await start("?redirect=%2Faccount", cookies)).toEqual({
      status: 303,
      location: authorization,
    });
    expect(requests.map((r) => [r.method, r.url])).toEqual([
      ["POST", "http://api.test/portal/auth/google/start"],
    ]);
    const cookie = written(cookies, FLOW);
    expect(JSON.parse(cookie?.value ?? "")).toEqual({
      flow_token: "flow-token",
      redirect: "/account",
    });
    expect(cookie?.options).toMatchObject({
      path: "/",
      httpOnly: true,
      secure: true,
      sameSite: "lax",
    });
    const life = (cookie?.options.expires as Date).getTime() - before;
    expect(life).toBeGreaterThan(9 * 60_000);
    expect(life).toBeLessThanOrEqual(10 * 60_000 + 1000);
  });

  test("a foreign return page never enters the cookie (AB11)", async () => {
    fakeFetch(answer);
    const cookies = cookieJar();
    await start("?redirect=%2F%2Fevil.test", cookies);
    expect(JSON.parse(written(cookies, FLOW)?.value ?? "").redirect).toBe("/");
  });

  test.each([
    "https://evil.test/o/oauth2/v2/auth",
    "https://accounts.google.com.evil.test/auth",
    "javascript:alert(1)",
    "not a url",
  ])("an address outside the allowed origin is refused: %s", async (url) => {
    fakeFetch({ status: 200, body: { authorization_url: url, flow_token: "flow-token" } });
    const cookies = cookieJar();
    expect(await start("", cookies)).toEqual({ status: 303, location: failed });
    expect(cookies.written).toEqual([]);
  });

  test.each([
    [503, "google_unavailable"],
    [429, "rate_limited"],
    [500, "internal"],
  ])("a %i goes back to the sign-in", async (status, code) => {
    fakeFetch({ status, body: { code } });
    expect(await start()).toEqual({ status: 303, location: failed });
  });

  test("a signed-in person leaves without a call", async () => {
    const { requests } = fakeFetch(answer);
    expect(await start("?redirect=%2Faccount", cookieJar(), actorBody)).toEqual({
      status: 303,
      location: "/account",
    });
    expect(requests).toEqual([]);
  });

  test("a GET opens the sign-in", async () => {
    const opened = (async () => load({} as never))(); // reason: the load reads nothing
    expect(await outcome(opened)).toEqual({ status: 303, location: "/login" });
  });
});

describe("callback", () => {
  const session = {
    status: 200,
    body: { status: "authenticated", token: "session-token", expires_at: expiresAt },
  };

  test("deletes the flow cookie before the call, then starts the session (AC14, AC15)", async () => {
    const cookies = flowCookie();
    const { requests, fetch } = fakeFetch(session);
    const answer = fetch.getMockImplementation();
    fetch.mockImplementation(async (request: Request) => {
      expect(cookies.deleted.map((call) => call.name)).toContain(FLOW);
      return answer!(request);
    });
    expect(await callback(undefined, cookies)).toEqual({ status: 303, location: "/account" });
    expect(requests[0]?.url).toBe("http://api.test/portal/auth/google/finish");
    expect(await requests[0]?.json()).toEqual({
      code: "the-code",
      state: "the-state",
      flow_token: "flow-token",
    });
    expect(cookies.written.map((call) => [call.name, call.value])).toEqual([
      [SESSION, "session-token"],
    ]);
  });

  test("a foreign return page in the cookie opens the home page (AB11)", async () => {
    fakeFetch(session);
    expect(await callback(undefined, flowCookie("https://evil.test"))).toEqual({
      status: 303,
      location: "/",
    });
  });

  test("an account with a password goes to the link page with a link cookie (AC17)", async () => {
    fakeFetch({
      status: 200,
      body: { status: "link_required", challenge_token: "challenge", email: "budi@example.test" },
    });
    const cookies = flowCookie();
    expect(await callback(undefined, cookies)).toEqual({
      status: 303,
      location: "/login/link?redirect=%2Faccount",
    });
    const cookie = written(cookies, LINK);
    expect(JSON.parse(cookie?.value ?? "")).toEqual({
      challenge_token: "challenge",
      email: "budi@example.test",
    });
    expect(cookie?.options).toMatchObject({ httpOnly: true, secure: true, sameSite: "lax" });
    expect(written(cookies, SESSION)).toBeUndefined();
  });

  test.each([
    [401, "google_flow_invalid", "link_expired", "AB5"],
    [503, "google_unavailable", "google_failed", "BR18"],
    [422, "google_email_unverified", "google_unverified", "AC16"],
    [422, "validation_failed", "google_failed", "AB5"],
    [409, "google_other_identity", "google_other", "AC18, AC24"],
    [429, "rate_limited", "google_failed", "BR22"],
    [500, "internal", "google_failed", "FD03"],
  ])("a %i %s maps to %s (%s)", async (status, code, reason) => {
    fakeFetch({ status, body: { code } });
    const cookies = flowCookie();
    expect(await callback(undefined, cookies)).toEqual({
      status: 303,
      location: `/login?reason=${reason}&redirect=%2Faccount`,
    });
    expect(cookies.written).toEqual([]);
    expect(cookies.deleted.map((call) => call.name)).toEqual([FLOW]);
  });

  test("an address that Google does not own goes to the registration, with the return page (BR28, AC27)", async () => {
    fakeFetch({ status: 409, body: { code: "google_confirm_email" } });
    const cookies = flowCookie();
    expect(await callback(undefined, cookies)).toEqual({
      status: 303,
      location: "/register?reason=google_confirm&redirect=%2Faccount",
    });
    expect(cookies.written).toEqual([]);
    expect(cookies.deleted.map((call) => call.name)).toEqual([FLOW]);
  });

  test("a cancel at Google deletes the flow cookie and calls no API (AC23)", async () => {
    const { requests } = fakeFetch({ status: 500 });
    const cookies = flowCookie();
    expect(await callback("?error=access_denied&state=the-state", cookies)).toEqual({
      status: 303,
      location: "/login?reason=google_cancelled&redirect=%2Faccount",
    });
    expect(cookies.deleted.map((call) => call.name)).toEqual([FLOW]);
    expect(requests).toEqual([]);
  });

  test.each(["", "?code=the-code", "?state=the-state"])(
    "a return without code and state calls no API: %s",
    async (search) => {
      const { requests } = fakeFetch({ status: 500 });
      expect(await callback(search)).toEqual({ status: 303, location: failedBack });
      expect(requests).toEqual([]);
    },
  );

  test("a broken flow cookie counts as none", async () => {
    const { requests } = fakeFetch({ status: 500 });
    expect(await callback(undefined, cookieJar({ [FLOW]: "{not json" }))).toEqual({
      status: 303,
      location: expired,
    });
    expect(requests).toEqual([]);
  });

  test("the code and the state reach no log and no cookie (AB9)", async () => {
    fakeFetch({ status: 500, body: { code: "internal" } });
    const cookies = flowCookie();
    await callback(undefined, cookies);
    fakeFetch(session);
    await callback(undefined, cookies);
    const seen = [...logged, ...cookies.written.map((call) => call.value)].join("\n");
    expect(seen).not.toContain("the-code");
    expect(seen).not.toContain("the-state");
  });
});
