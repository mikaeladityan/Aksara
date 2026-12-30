import { encode } from "uqr";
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

const api = () =>
  createApi({
    token: "session-token",
    requestId: "r1",
    clientIp: () => "10.0.0.9",
    userAgent: null,
  });
const needsPassword = { ...actorBody, password_reset_required: true, mfa_enrolled: false };
const needsMfa = { ...actorBody, mfa_enrolled: false };
const uri = "otpauth://totp/Aksara:budi@example.test?secret=JBSWY3DPEHPK3PXP&issuer=Aksara";
const enrolled: Answer = { status: 200, body: { secret: "JBSWY3DPEHPK3PXP", otpauth_uri: uri } };
const codes = Array.from({ length: 10 }, (_, index) => `code-${index}`);
const confirmed: Answer = { status: 200, body: { recovery_codes: codes } };
const passwords = {
  current_password: "the temporary one",
  new_password: "a new password of budi",
  repeat_password: "a new password of budi",
};

function open({
  search = "",
  actor = needsPassword as object | null,
  method = "GET",
}: { search?: string; actor?: object | null; method?: "GET" | "POST" } = {}) {
  const event = fakeEvent({
    url: `http://localhost/setup${search}`,
    form: method === "POST" ? {} : undefined,
    locals: { actor: async () => actor },
  });
  return outcome(load(event as never)); // reason: the route's own event type
}

function act(
  name: keyof typeof actions,
  form: Record<string, string>,
  { actor = needsMfa as object | null, search = "" } = {},
) {
  const event = fakeEvent({
    url: `http://localhost/setup?/${name}${search}`,
    cookies: cookieJar({ "__Host-admin-session": "session-token" }),
    form,
    locals: { actor: async () => actor, api: api(), requestId: "r1" },
  });
  return outcome<unknown>(actions[name](event as never)); // reason: the route's own event type
}

/** The data that goes back to the browser, and the status of a failure. */
async function answer(done: ReturnType<typeof act>) {
  const { result } = await done;
  if (!result) throw new Error("a redirect, not an answer");
  return result as { status?: number; data?: unknown }; // reason: a test reads any shape
}

describe("load", () => {
  test("without a session it goes to the sign-in and keeps the target", async () => {
    expect(await open({ search: "?redirect=%2Faccount", actor: null })).toEqual({
      status: 303,
      location: "/login?redirect=%2Faccount",
    });
  });

  test.each([
    ["?redirect=%2Faccount", "/account"],
    ["?redirect=%2F%2Fevil.test", "/"],
  ])("a ready account leaves for the safe target: %s", async (search, location) => {
    expect(await open({ search, actor: actorBody })).toEqual({ status: 303, location });
  });

  test("the load after a POST keeps the answer of a ready account", async () => {
    const { result } = await open({ search: "?/confirm", actor: actorBody, method: "POST" });
    expect(result).toMatchObject({ step: "done", id: actorBody.id, email: actorBody.email });
  });

  test.each([
    ["password", needsPassword],
    ["mfa", needsMfa],
  ])("shows the step %s with its form", async (step, actor) => {
    const { result } = await open({ actor });
    expect(result).toMatchObject({ step, id: actorBody.id, form: { valid: false } });
    expect(Object.keys(result as object).sort()).toEqual(["email", "form", "id", "step", "target"]);
  });
});

describe("no session", () => {
  test.each([
    ["password", passwords],
    ["enroll", {}],
    ["confirm", { code: "123456" }],
  ] as const)("%s answers 401 and calls nothing", async (name, form) => {
    const { fetch } = fakeFetch(enrolled);
    await expect(act(name, form, { actor: null })).rejects.toMatchObject({ status: 401 });
    expect(fetch).not.toHaveBeenCalled();
  });
});

describe("password", () => {
  const submit = (form = passwords, search = "") =>
    act("password", form, { actor: needsPassword, search });

  test("sends the two passwords of the contract and stays in the setup", async () => {
    const { requests } = fakeFetch({ status: 204 });
    expect(await submit(passwords, "&redirect=%2Faccount")).toEqual({
      status: 303,
      location: "/setup?redirect=%2Faccount",
    });
    expect(requests).toHaveLength(1);
    expect(requests[0]?.url).toBe("http://api.test/admin/me/password");
    expect(await requests[0]?.json()).toEqual({
      current_password: passwords.current_password,
      new_password: passwords.new_password,
    });
  });

  test("a repeat that differs stays on the form", async () => {
    const { fetch } = fakeFetch({ status: 204 });
    const failed = await answer(submit({ ...passwords, repeat_password: "something else here" }));
    expect(failed.status).toBe(400);
    expect(failed.data).toMatchObject({
      form: { errors: { repeat_password: ["Password tidak sama."] } },
    });
    expect(fetch).not.toHaveBeenCalled();
  });

  test.each([
    ["short", "short"],
    ["x".repeat(129), "x".repeat(129)],
  ])("a new password of a wrong length makes no call", async (value, repeat) => {
    const { fetch } = fakeFetch({ status: 204 });
    const failed = await answer(
      submit({ ...passwords, new_password: value, repeat_password: repeat }),
    );
    expect(failed.status).toBe(400);
    expect(JSON.stringify(failed.data)).not.toContain(value);
    expect(fetch).not.toHaveBeenCalled();
  });

  test.each([
    ["current_password", "wrong_password", "Password sementara salah."],
    [
      "new_password",
      "password_too_common",
      "Password ini terlalu umum atau mirip nama dan email Anda.",
    ],
    ["new_password", "same_password", "Password baru harus berbeda."],
  ])("%s %s shows its text and empties every password", async (path, code, text) => {
    fakeFetch({
      status: 422,
      body: { code: "validation_failed", details: [{ path, code, message: "english text" }] },
    });
    const failed = await answer(submit());
    expect(failed.status).toBe(422);
    expect(failed.data).toMatchObject({
      form: {
        errors: { [path]: [text] },
        data: { current_password: "", new_password: "", repeat_password: "" },
      },
    });
    expect(JSON.stringify(failed.data)).not.toContain("english");
    expect(JSON.stringify(failed.data)).not.toContain(passwords.new_password);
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
      { status: 500, body: { code: "internal", message: "english text" } },
      "Terjadi kesalahan di server. Coba lagi.",
    ],
  ])("%o shows its text", async (upstream, text) => {
    fakeFetch(upstream);
    const failed = await answer(submit());
    expect(failed.data).toMatchObject({
      form: { message: { text }, data: { current_password: "", new_password: "" } },
    });
    expect(JSON.stringify(failed.data)).not.toContain("english");
  });
});

describe("enroll", () => {
  test("answers the QR path and the secret, without the link", async () => {
    const { requests } = fakeFetch(enrolled);
    const result = await answer(act("enroll", {}));
    expect(requests).toHaveLength(1);
    expect(requests[0]?.url).toBe("http://api.test/admin/me/mfa/enrollment");
    expect(JSON.stringify(result)).not.toContain("otpauth");

    const expected = encode(uri, { border: 4 });
    const { qr, secret } = result as unknown as {
      qr: { size: number; path: string };
      secret: string;
    }; // reason: a test reads the shape it asserts
    expect(secret).toBe("JBSWY3DPEHPK3PXP");
    expect(qr.size).toBe(expected.size);
    expect(qr.path.match(/M\d+ \d+h1v1h-1z/g)).toHaveLength(
      expected.data.flat().filter(Boolean).length,
    );
    // The quiet zone: no dark module in the first 4 rows or columns.
    expect(qr.path).not.toMatch(/M[0-3] |M\d+ [0-3]h/);
  });

  test("an account that has MFA goes on", async () => {
    fakeFetch({ status: 409, body: { code: "mfa_already_enrolled" } });
    expect(await act("enroll", {}, { search: "&redirect=%2Faccount" })).toEqual({
      status: 303,
      location: "/setup?redirect=%2Faccount",
    });
  });

  test("a failure shows a text and no secret", async () => {
    fakeFetch({ status: 503, body: { code: "service_unavailable" } });
    const failed = await answer(act("enroll", {}));
    expect(failed.status).toBe(503);
    expect(failed.data).toEqual({
      enrollError: "Layanan masuk sedang terganggu. Coba lagi sebentar lagi.",
    });
  });
});

describe("confirm", () => {
  test("sends the code and answers the recovery codes", async () => {
    const { requests } = fakeFetch(confirmed);
    const result = await answer(act("confirm", { code: " 123456 " }));
    expect(requests).toHaveLength(1);
    expect(requests[0]?.url).toBe("http://api.test/admin/me/mfa/confirm");
    expect(await requests[0]?.json()).toEqual({ code: "123456" });
    expect(result).toMatchObject({ recovery_codes: codes });
  });

  test("a wrong code is on the field", async () => {
    fakeFetch({
      status: 422,
      body: {
        code: "validation_failed",
        details: [{ path: "code", code: "invalid_code", message: "the code is wrong" }],
      },
    });
    const failed = await answer(act("confirm", { code: "000000" }));
    expect(failed.data).toMatchObject({
      form: {
        errors: {
          code: ["Kode salah atau sudah dipakai. Tunggu kode berikutnya, lalu coba lagi."],
        },
      },
    });
    expect(JSON.stringify(failed.data)).not.toContain("the code is wrong");
  });

  test("an account that has MFA goes on", async () => {
    fakeFetch({ status: 409, body: { code: "mfa_already_enrolled" } });
    expect(await act("confirm", { code: "123456" })).toEqual({ status: 303, location: "/setup" });
  });

  test("a lost enrollment asks for a new QR code", async () => {
    fakeFetch({ status: 409, body: { code: "mfa_not_started" } });
    const failed = await answer(act("confirm", { code: "123456" }));
    expect(failed.data).toMatchObject({
      form: {
        message: {
          code: "mfa_not_started",
          text: "Kode QR sudah tidak berlaku. Tampilkan kode QR lagi.",
        },
      },
    });
  });

  test("an empty code makes no call", async () => {
    const { fetch } = fakeFetch(confirmed);
    expect((await answer(act("confirm", { code: "  " }))).status).toBe(400);
    expect(fetch).not.toHaveBeenCalled();
  });
});
