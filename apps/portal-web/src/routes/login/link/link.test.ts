import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { formResult, publicEvent } from "#lib/testing/action.ts";
import { actorBody, cookieJar, fakeFetch, outcome } from "#lib/testing/fake.ts";
import { actions, load } from "./+page.server.ts";

beforeEach(() => vi.spyOn(console, "error").mockImplementation(() => {}));
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const LINK = "__Host-portal-link";
const expired = "/login?reason=link_expired";
const linkCookie = () =>
  cookieJar({
    [LINK]: JSON.stringify({ challenge_token: "challenge", email: "budi@example.test" }),
  });
const form = { password: "a password of budi" };
const open = (search = "", cookies = linkCookie(), actor: object | null = null) =>
  outcome(load(publicEvent({ url: `/login/link${search}`, cookies, actor }) as never)); // reason: the route's own event type
const submit = (search = "", cookies = linkCookie(), sent = form) =>
  actions.default(publicEvent({ url: `/login/link${search}`, form: sent, cookies }) as never); // reason: the route's own event type

test("the page shows the email of the link cookie, never the challenge (FD02)", async () => {
  const { result } = await open();
  expect(result).toMatchObject({ email: "budi@example.test" });
  expect(JSON.stringify(result)).not.toContain("challenge");
});

test.each([cookieJar(), cookieJar({ [LINK]: "{}" })])(
  "without a link cookie the page sends the person back",
  async (cookies) => {
    expect(await open("", cookies)).toEqual({ status: 303, location: expired });
  },
);

test("a signed-in person leaves for the safe target", async () => {
  expect(await open("?redirect=%2F%2Fevil.test", linkCookie(), actorBody)).toEqual({
    status: 303,
    location: "/",
  });
});

test("the right password links, starts a session, and clears the cookie (AC17)", async () => {
  const { requests } = fakeFetch({
    status: 200,
    body: { token: "session-token", expires_at: "2026-12-31T00:00:00Z" },
  });
  const cookies = linkCookie();
  expect(await outcome(submit("?redirect=%2Faccount", cookies))).toEqual({
    status: 303,
    location: "/account",
  });
  expect(requests[0]?.url).toBe("http://api.test/portal/auth/google/link");
  expect(await requests[0]?.json()).toEqual({ challenge_token: "challenge", ...form });
  expect(cookies.written.map((call) => [call.name, call.value])).toEqual([
    ["__Host-portal-session", "session-token"],
  ]);
  expect(cookies.deleted.map((call) => call.name)).toEqual([LINK]);
});

test("a foreign return page opens the home page (AB11)", async () => {
  fakeFetch({ status: 200, body: { token: "t", expires_at: "2026-12-31T00:00:00Z" } });
  expect(await outcome(submit("?redirect=https%3A%2F%2Fevil.test"))).toEqual({
    status: 303,
    location: "/",
  });
});

test.each([
  [401, "invalid_credentials"],
  [422, "validation_failed"],
])("a %i says that the password is wrong and keeps the cookie", async (status, code) => {
  fakeFetch({ status, body: { code } });
  const cookies = linkCookie();
  const result = await formResult(submit("", cookies));
  expect(result.status).toBe(401);
  expect(result.form.message?.text).toBe(
    "Password salah. Setelah 5 kali salah, tunggu 15 menit atau pakai Lupa password.",
  );
  expect(result.form.data.password).toBe("");
  expect(cookies.deleted).toEqual([]);
});

test.each([
  [401, "challenge_expired", expired],
  [409, "google_other_identity", "/login?reason=google_other"],
])("a %i %s ends the link step", async (status, code, location) => {
  fakeFetch({ status, body: { code } });
  const cookies = linkCookie();
  expect(await outcome(submit("", cookies))).toEqual({ status: 303, location });
  expect(cookies.deleted.map((call) => call.name)).toEqual([LINK]);
});

test("a submit without a link cookie calls no API", async () => {
  const { requests } = fakeFetch({ status: 500 });
  expect(await outcome(submit("", cookieJar()))).toEqual({ status: 303, location: expired });
  expect(requests).toEqual([]);
});

test("an empty password calls no API", async () => {
  const { requests } = fakeFetch({ status: 500 });
  const result = await formResult(submit("", linkCookie(), { password: "" }));
  expect(result.status).toBe(400);
  expect(requests).toEqual([]);
});

test.each([
  [429, "rate_limited", "Terlalu banyak percobaan. Coba lagi dalam 14 menit."],
  [503, "service_unavailable", "Layanan masuk sedang terganggu. Coba lagi sebentar lagi."],
])("a %i is a message on this page", async (status, code, text) => {
  fakeFetch({ status, body: { code }, headers: { "retry-after": "840" } });
  const result = await formResult(submit());
  expect(result.status).toBe(status);
  expect(result.form.message?.text).toBe(text);
});
