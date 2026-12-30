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
const verified: Answer = { status: 200, body: { token: "session-token", expires_at: expiresAt } };
const waiting = () => cookieJar({ "__Host-admin-mfa": "challenge-token" });

function submit({ search = "", cookies = waiting(), code = " 123456 " } = {}) {
  const event = fakeEvent({
    url: `http://localhost/login/mfa${search}`,
    cookies,
    form: { code },
    locals: { api: api(), requestId: "r1" },
  });
  return { cookies, done: outcome(actions.default(event as never)) }; // reason: the route's own event type
}

function open(search: string, cookies = waiting(), actor: object | null = null) {
  const event = fakeEvent({
    url: `http://localhost/login/mfa${search}`,
    cookies,
    locals: { actor: async () => actor },
  });
  return outcome(load(event as never)); // reason: the route's own event type
}

async function failure(done: ReturnType<typeof submit>["done"]) {
  const { result } = await done;
  if (!result || !("status" in result)) throw new Error("not a failure");
  return result;
}

describe("load", () => {
  test("without the challenge cookie it goes to the sign-in", async () => {
    expect(await open("?redirect=%2Faccount", cookieJar())).toEqual({
      status: 303,
      location: "/login?redirect=%2Faccount",
    });
  });

  test("shows the form and the way back, without the challenge", async () => {
    const { result } = await open("?redirect=%2Faccount");
    expect(result).toMatchObject({ back: "/login?redirect=%2Faccount" });
    expect(JSON.stringify(result)).not.toContain("challenge-token");
  });

  test("a signed-in person leaves", async () => {
    expect(await open("", waiting(), actorBody)).toEqual({ status: 303, location: "/" });
  });
});

describe("code step", () => {
  test("a right code writes the session and goes to the target", async () => {
    const { requests } = fakeFetch(verified);
    const { cookies, done } = submit({ search: "?redirect=%2Faccount" });
    expect(await done).toEqual({ status: 303, location: "/account" });
    expect(cookies.written).toMatchObject([
      { name: "__Host-admin-session", value: "session-token" },
    ]);
    expect(cookies.deleted.map((call) => call.name)).toEqual(["__Host-admin-mfa"]);
    expect(await requests[0]?.json()).toEqual({
      challenge_token: "challenge-token",
      code: "123456",
    });
  });

  test("an evil redirect goes home", async () => {
    fakeFetch(verified);
    const { done } = submit({ search: "?redirect=https%3A%2F%2Fevil.test" });
    expect(await done).toEqual({ status: 303, location: "/" });
  });

  test("a wrong code is a field error, and the field is emptied", async () => {
    fakeFetch({ status: 401, body: { code: "invalid_code" } });
    const { cookies, done } = submit();
    const failed = await failure(done);
    expect(failed.status).toBe(401);
    expect(failed.data.form.errors).toEqual({
      code: ["Kode salah atau sudah dipakai. Tunggu kode berikutnya, lalu coba lagi."],
    });
    expect(failed.data.form.data).toEqual({ code: "" });
    expect(JSON.stringify(failed.data)).not.toContain("challenge-token");
    expect(cookies.deleted).toEqual([]);
  });

  test("an expired challenge goes back to the password", async () => {
    fakeFetch({ status: 401, body: { code: "challenge_expired" } });
    const { cookies, done } = submit({ search: "?redirect=%2Faccount" });
    expect(await done).toEqual({
      status: 303,
      location: "/login?reason=expired&redirect=%2Faccount",
    });
    expect(cookies.deleted.map((call) => call.name)).toEqual(["__Host-admin-mfa"]);
  });

  test("a gone challenge cookie goes back without a call", async () => {
    const { fetch } = fakeFetch(verified);
    const { done } = submit({ cookies: cookieJar() });
    expect(await done).toEqual({ status: 303, location: "/login?reason=expired" });
    expect(fetch).not.toHaveBeenCalled();
  });

  test.each([
    [{ status: 429, body: { code: "rate_limited" } }, "Terlalu banyak percobaan. Coba lagi nanti."],
    [
      { status: 503, body: { code: "service_unavailable" } },
      "Layanan masuk sedang terganggu. Coba lagi sebentar lagi.",
    ],
  ])("%o shows its text", async (answer, text) => {
    fakeFetch(answer);
    const failed = await failure(submit().done);
    expect(failed.data.form.message?.text).toBe(text);
  });

  test("an empty code makes no call", async () => {
    const { fetch } = fakeFetch(verified);
    const failed = await failure(submit({ code: "  " }).done);
    expect(failed.status).toBe(400);
    expect(fetch).not.toHaveBeenCalled();
  });
});
