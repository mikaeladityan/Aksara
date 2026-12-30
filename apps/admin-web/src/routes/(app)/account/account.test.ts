import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { createApi } from "#lib/server/api.ts";
import { actorBody, fakeEvent, fakeFetch, type Answer } from "#lib/testing/fake.ts";
import { actions, load } from "./+page.server.ts";

beforeEach(() => vi.spyOn(console, "error").mockImplementation(() => {}));
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const id = "0197b1c2-0000-7000-8000-000000000009";
const codes = Array.from({ length: 10 }, (_, index) => `code-${index}`);
const passwords = {
  current_password: "the old password",
  new_password: "a new password of budi",
  repeat_password: "a new password of budi",
};

function act(
  name: keyof typeof actions,
  form: Record<string, string>,
  actor: object | null = actorBody,
) {
  const api = createApi({
    token: "t",
    requestId: "r1",
    clientIp: () => "10.0.0.9",
    userAgent: null,
  });
  const event = fakeEvent({
    url: `http://localhost/account?/${name}`,
    form,
    locals: { actor: async () => actor, api, requestId: "r1" },
  });
  // reason: the route's own event type, and a test reads any shape
  return actions[name](event as never) as Promise<{ status?: number; data?: unknown } & object>;
}

const invalid = (path: string, code: string): Answer => ({
  status: 422,
  body: { code: "validation_failed", details: [{ path, code, message: "english text" }] },
});

test("the load gives the two empty forms and calls nothing", async () => {
  const { fetch } = fakeFetch({ status: 200 });
  const data = await load(fakeEvent() as never); // reason: the route's own event type
  expect(data).toMatchObject({
    passwordForm: { id: "password", valid: false },
    recoveryForm: { id: "recovery", valid: false },
  });
  expect(fetch).not.toHaveBeenCalled();
});

describe("no session", () => {
  test.each([
    ["password", passwords],
    ["recovery", { code: "123456" }],
    ["endSession", { id }],
  ] as const)("%s answers 401 and calls nothing", async (name, form) => {
    const { fetch } = fakeFetch({ status: 204 });
    await expect(act(name, form, null)).rejects.toMatchObject({ status: 401 });
    expect(fetch).not.toHaveBeenCalled();
  });
});

describe("password", () => {
  test("sends the two passwords of the contract and says the result", async () => {
    const { requests } = fakeFetch({ status: 204 });
    const done = await act("password", passwords);
    expect(done).toMatchObject({
      form: {
        message: { type: "success", text: "Password diganti. Sesi lain sudah berakhir." },
        data: { current_password: "", new_password: "", repeat_password: "" },
      },
    });
    expect(requests).toHaveLength(1);
    expect(requests[0]?.url).toBe("http://api.test/admin/me/password");
    expect(await requests[0]?.json()).toEqual({
      current_password: passwords.current_password,
      new_password: passwords.new_password,
    });
  });

  test("an empty form says how to fix it and calls nothing", async () => {
    const { fetch } = fakeFetch({ status: 204 });
    const failed = await act("password", {
      current_password: "",
      new_password: "",
      repeat_password: "",
    });
    expect(failed.status).toBe(400);
    expect(failed.data).toMatchObject({
      form: { errors: { current_password: ["Isi password sekarang."] } },
    });
    expect(fetch).not.toHaveBeenCalled();
  });

  test.each([
    ["current_password", "wrong_password", "Password sekarang salah."],
    [
      "new_password",
      "password_too_common",
      "Password ini terlalu umum atau mirip nama dan email Anda.",
    ],
    ["new_password", "same_password", "Password baru harus berbeda."],
  ])("422 %s %s is on its field, without a password", async (path, code, text) => {
    fakeFetch(invalid(path, code));
    const failed = await act("password", passwords);
    expect(failed.status).toBe(422);
    expect(failed.data).toMatchObject({ form: { errors: { [path]: [text] } } });
    expect(JSON.stringify(failed.data)).not.toContain("english");
    expect(JSON.stringify(failed.data)).not.toContain(passwords.new_password);
  });

  test("a 500 shows the generic text", async () => {
    fakeFetch({ status: 500, body: { code: "internal", message: "english text" } });
    const failed = await act("password", passwords);
    expect(failed.data).toMatchObject({
      form: { message: { text: "Terjadi kesalahan di server. Coba lagi." } },
    });
    expect(JSON.stringify(failed.data)).not.toContain("english");
  });
});

describe("recovery", () => {
  test("sends the code and answers the new codes", async () => {
    const { requests } = fakeFetch({ status: 200, body: { recovery_codes: codes } });
    const done = await act("recovery", { code: " 123456 " });
    expect(done).toMatchObject({ recovery_codes: codes });
    expect(requests).toHaveLength(1);
    expect(requests[0]?.url).toBe("http://api.test/admin/me/mfa/recovery-codes");
    expect(await requests[0]?.json()).toEqual({ code: "123456" });
  });

  test("a wrong code is on the field", async () => {
    fakeFetch(invalid("code", "invalid_code"));
    const failed = await act("recovery", { code: "000000" });
    expect(failed.status).toBe(422);
    expect(failed.data).toMatchObject({
      form: {
        errors: {
          code: ["Kode salah atau sudah dipakai. Tunggu kode berikutnya, lalu coba lagi."],
        },
      },
    });
  });

  test("an empty code calls nothing", async () => {
    const { fetch } = fakeFetch({ status: 200 });
    expect((await act("recovery", { code: " " })).status).toBe(400);
    expect(fetch).not.toHaveBeenCalled();
  });
});

describe("endSession", () => {
  test.each([
    [{ status: 204 }],
    [{ status: 404, body: { code: "not_found" } }], // it is gone already
  ])("%o is a success with one call", async (upstream) => {
    const { requests } = fakeFetch(upstream);
    expect(await act("endSession", { id })).toEqual({ ended: true });
    expect(requests).toHaveLength(1);
    expect(requests[0]?.method).toBe("DELETE");
    expect(requests[0]?.url).toBe(`http://api.test/admin/me/sessions/${id}`);
  });

  test.each([[{}], [{ id: "1" }], [{ id: "../password" }]])(
    "%o is refused before a call",
    async (form) => {
      const { fetch } = fakeFetch({ status: 204 });
      expect((await act("endSession", form)).status).toBe(400);
      expect(fetch).not.toHaveBeenCalled();
    },
  );

  test("a 500 shows the generic text", async () => {
    fakeFetch({ status: 500, body: { code: "internal", message: "english text" } });
    const failed = await act("endSession", { id });
    expect(failed.status).toBe(500);
    expect(failed.data).toEqual({ endError: "Terjadi kesalahan di server. Coba lagi." });
  });
});
