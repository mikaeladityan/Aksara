import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { actorBody, cookieJar, fakeFetch, outcome } from "#lib/testing/fake.ts";
import { formResult, publicEvent } from "#lib/testing/action.ts";
import { tenantList } from "#lib/testing/tenants.ts";
import { actions, load } from "./+page.server.ts";

beforeEach(() => vi.spyOn(console, "error").mockImplementation(() => {}));
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const expiresAt = "2026-12-31T00:00:00Z";
const session = { status: 200, body: { token: "session-token", expires_at: expiresAt } };
const form = { email: "budi@example.test", password: "a password of budi" };
const submit = (search = "", cookies = cookieJar()) =>
  actions.default(publicEvent({ url: `/login${search}`, form, cookies }) as never); // reason: the route's own event type
const open = (search: string, actor: object | null = null) =>
  outcome(load(publicEvent({ url: `/login${search}`, actor }) as never)); // reason: the route's own event type

describe("load", () => {
  test.each([
    ["", null],
    ["?reason=ended", { tone: "info", text: "Sesi Anda berakhir. Silakan masuk lagi." }],
    ["?reason=confirmed", { tone: "success", text: "Akun Anda aktif. Silakan masuk." }],
    ["?reason=reset", { tone: "success", text: "Password sudah diganti. Silakan masuk lagi." }],
    ["?reason=link_expired", { tone: "info", text: "Waktu habis. Masuk lagi dengan Google." }],
    ["?reason=other", null],
    ["?reason=toString", null],
  ])("%s shows the notice %o (AC6)", async (search, notice) => {
    expect((await open(search)).result).toMatchObject({ notice });
  });

  test.each([
    ["?redirect=%2Faccount", "/account"],
    ["?redirect=%2F%2Fevil.test", "/"],
  ])("a signed-in person leaves for the safe target: %s", async (search, location) => {
    expect(await open(search, actorBody)).toEqual({ status: 303, location });
  });
});

test("the right password starts a session and returns to the safe target", async () => {
  const { requests } = fakeFetch(session);
  const cookies = cookieJar();
  expect(await outcome(submit("?redirect=%2Faccount", cookies))).toEqual({
    status: 303,
    location: "/account",
  });
  expect(cookies.written.map((call) => [call.name, call.value])).toEqual([
    ["__Host-portal-session", "session-token"],
  ]);
  expect(requests[0]?.url).toBe("http://api.test/portal/auth/login");
  expect(await requests[0]?.json()).toEqual(form);
});

// The next person on a shared computer must not read the address of the last one on /login/link.
test("the right password drops the unfinished Google steps", async () => {
  fakeFetch(session);
  const cookies = cookieJar({ "__Host-portal-link": "{}", "__Host-portal-google": "{}" });
  await outcome(submit("", cookies));
  expect(cookies.deleted.map((call) => call.name)).toEqual([
    "__Host-portal-link",
    "__Host-portal-google",
  ]);
});

// The invitation mail links to /login without a target: the home page lists the invitation (AC5).
test("without a target and without a Lembaga, the sign-in opens the home page", async () => {
  fakeFetch(session, { status: 200, body: { active: null, items: [] } });
  expect(await outcome(submit())).toEqual({ status: 303, location: "/" });
});

test("a target on an invitation survives the sign-in", async () => {
  fakeFetch(session);
  const target = "/invitations/0197b1c2-0000-7000-8000-0000000000dd";
  expect(await outcome(submit(`?redirect=${encodeURIComponent(target)}`))).toEqual({
    status: 303,
    location: target,
  });
});

// The invitation mail links to the invitation itself, so no rule of the sign-in is needed for it.
test("a target on an invitation also wins for a person with an active Lembaga", async () => {
  fakeFetch(session, { status: 200, body: tenantList() });
  const target = "/invitations/0197b1c2-0000-7000-8000-0000000000dd";
  expect(await outcome(submit(`?redirect=${encodeURIComponent(target)}`))).toEqual({
    status: 303,
    location: target,
  });
});

test("a foreign redirect target opens the home page (AB11)", async () => {
  fakeFetch(session);
  expect(await outcome(submit("?redirect=https%3A%2F%2Fevil.test"))).toEqual({
    status: 303,
    location: "/",
  });
});

test.each([
  [401, "invalid_credentials"],
  [422, "validation_failed"],
])("a %i is one message and no password (BR7)", async (status, code) => {
  fakeFetch({ status, body: { code } });
  const cookies = cookieJar();
  const result = await formResult(submit("", cookies));
  expect(result.status).toBe(401);
  expect(result.form.message?.text).toBe(
    "Email atau password salah. Setelah 5 kali salah, tunggu 15 menit atau pakai Lupa password.",
  );
  expect(result.form.data.password).toBe("");
  expect(cookies.written).toEqual([]);
});

test("a 429 names the waiting time (AC20)", async () => {
  fakeFetch({ status: 429, body: { code: "rate_limited" }, headers: { "retry-after": "840" } });
  const result = await formResult(submit());
  expect(result.status).toBe(429);
  expect(result.form.message?.text).toBe("Terlalu banyak percobaan. Coba lagi dalam 14 menit.");
});

test("a 503 is a message on this page, not a redirect", async () => {
  fakeFetch({ status: 503, body: { code: "service_unavailable" } });
  const result = await formResult(submit());
  expect(result.form.message?.text).toBe(
    "Layanan masuk sedang terganggu. Coba lagi sebentar lagi.",
  );
});
