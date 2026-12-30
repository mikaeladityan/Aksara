import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { createApi } from "#lib/server/api.ts";
import {
  actorBody,
  cookieJar,
  fakeEvent,
  fakeFetch,
  outcome,
  type Answer,
} from "#lib/testing/fake.ts";
import { actions, load } from "./+page.server.ts";

beforeEach(() => vi.spyOn(console, "error").mockImplementation(() => {}));
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const api = () => createApi({ requestId: "r1", clientIp: () => "10.0.0.9", userAgent: null });
const expiresAt = "2026-12-31T00:00:00Z";
const signedIn: Answer = {
  status: 200,
  body: { status: "authenticated", token: "session-token", expires_at: expiresAt },
};
const challenged: Answer = {
  status: 200,
  body: { status: "mfa_required", challenge_token: "challenge-token", expires_at: expiresAt },
};

function submit({
  search = "",
  cookies = cookieJar(),
  form = { email: "budi@example.test", password: "a password of budi" },
}: {
  search?: string;
  cookies?: ReturnType<typeof cookieJar>;
  form?: Record<string, string>;
} = {}) {
  const event = fakeEvent({
    url: `http://localhost/login${search}`,
    cookies,
    form,
    locals: { api: api(), requestId: "r1" },
  });
  return { cookies, done: outcome(actions.default(event as never)) }; // reason: the route's own event type
}

function open(search: string, actor: object | null = null) {
  const event = fakeEvent({
    url: `http://localhost/login${search}`,
    locals: { actor: async () => actor },
  });
  return outcome(load(event as never)); // reason: the route's own event type
}

/** The data of the form that goes back to the browser. */
async function failure(done: ReturnType<typeof submit>["done"]) {
  const { result } = await done;
  if (!result || !("status" in result)) throw new Error("not a failure");
  return result;
}

describe("load", () => {
  test.each([
    ["", null],
    ["?reason=ended", "Sesi Anda berakhir. Silakan masuk lagi."],
    ["?reason=expired", "Waktu habis. Masukkan password lagi."],
    ["?reason=other", null],
  ])("%s shows the notice %s", async (search, notice) => {
    expect((await open(search)).result).toMatchObject({ notice });
  });

  test.each([
    ["?redirect=%2Faccount", "/account"],
    ["?redirect=%2F%2Fevil.test", "/"],
  ])("a signed-in person leaves for the safe target: %s", async (search, location) => {
    expect(await open(search, actorBody)).toEqual({ status: 303, location });
  });

  test("a signed-in person with a due step goes to the setup", async () => {
    const actor = { ...actorBody, password_reset_required: true };
    expect(await open("?redirect=%2Faccount", actor)).toEqual({
      status: 303,
      location: "/setup?redirect=%2Faccount",
    });
  });
});

describe("sign-in", () => {
  test("a password that is enough writes the session and goes to the setup", async () => {
    const { requests } = fakeFetch(signedIn);
    const { cookies, done } = submit({
      search: "?redirect=%2Faccount",
      cookies: cookieJar({ "__Host-admin-mfa": "old" }),
    });
    expect(await done).toEqual({ status: 303, location: "/setup?redirect=%2Faccount" });
    expect(cookies.written).toMatchObject([
      {
        name: "__Host-admin-session",
        value: "session-token",
        options: { expires: new Date(expiresAt), httpOnly: true, secure: true },
      },
    ]);
    expect(cookies.deleted.map((call) => call.name)).toEqual(["__Host-admin-mfa"]);
    expect(requests).toHaveLength(1);
    expect(await requests[0]?.json()).toEqual({
      email: "budi@example.test",
      password: "a password of budi",
    });
  });

  test("an account with MFA gets the challenge cookie and the code step", async () => {
    fakeFetch(challenged);
    const { cookies, done } = submit({ search: "?redirect=%2Faccount" });
    expect(await done).toEqual({ status: 303, location: "/login/mfa?redirect=%2Faccount" });
    expect(cookies.written).toMatchObject([
      {
        name: "__Host-admin-mfa",
        value: "challenge-token",
        options: { expires: new Date(expiresAt) },
      },
    ]);
  });

  test("an evil redirect is dropped", async () => {
    fakeFetch(challenged);
    const { done } = submit({ search: "?redirect=%2F%2Fevil.test" });
    expect(await done).toEqual({ status: 303, location: "/login/mfa" });
  });

  test.each([
    [401, "invalid_credentials"],
    [422, "validation_failed"],
  ])("a %i shows one text, keeps the email, and empties the password", async (status, code) => {
    fakeFetch({
      status,
      body: { code, details: [{ path: "email", code: "email", message: "bad" }] },
    });
    const { cookies, done } = submit();
    const failed = await failure(done);
    expect(failed.data.form.message?.text).toBe("Email atau password salah.");
    expect(failed.data.form.errors).toEqual({});
    expect(failed.data.form.data).toEqual({ email: "budi@example.test", password: "" });
    expect(JSON.stringify(failed.data)).not.toContain("a password of budi");
    expect(cookies.written).toEqual([]);
  });

  test.each([
    [
      { status: 429, body: { code: "rate_limited" }, headers: { "retry-after": "120" } },
      "Terlalu banyak percobaan. Coba lagi dalam 2 menit.",
    ],
    [
      { status: 503, body: { code: "service_unavailable" } },
      "Layanan masuk sedang terganggu. Coba lagi sebentar lagi.",
    ],
    [
      { status: 504, body: { code: "timeout" } },
      "Layanan masuk sedang terganggu. Coba lagi sebentar lagi.",
    ],
  ])("%o shows its text", async (answer, text) => {
    fakeFetch(answer);
    const failed = await failure(submit().done);
    expect(failed.data.form.message?.text).toBe(text);
    expect(failed.data.form.data.password).toBe("");
  });

  test("an empty form makes no call", async () => {
    const { fetch } = fakeFetch(signedIn);
    const failed = await failure(submit({ form: { email: "budi", password: "" } }).done);
    expect(failed.status).toBe(400);
    expect(fetch).not.toHaveBeenCalled();
  });

  test("a password that is too long does not come back", async () => {
    const { fetch } = fakeFetch(signedIn);
    const password = "x".repeat(129);
    const failed = await failure(submit({ form: { email: "budi@example.test", password } }).done);
    expect(JSON.stringify(failed.data)).not.toContain(password);
    expect(fetch).not.toHaveBeenCalled();
  });
});
