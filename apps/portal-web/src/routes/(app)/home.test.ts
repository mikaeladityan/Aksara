// The form actions of the home page: create and reopen a Lembaga (AC1, AC2, AC15).
import { afterEach, describe, expect, test, vi } from "vitest";
import { formResult, publicEvent } from "#lib/testing/action.ts";
import { actorBody, fakeFetch } from "#lib/testing/fake.ts";
import { profileBody, TENANT_A } from "#lib/testing/tenants.ts";
import { actions, load } from "./+page.server.ts";

afterEach(() => vi.unstubAllGlobals());

const KEY = "0197b1c2-0000-7000-8000-0000000000ee";
const form = { key: KEY, name: "Bimbel Cerdas", kind: "course", city_code: "35.78" };
const send = (
  action: keyof typeof actions,
  body: Record<string, string>,
  actor: object | null = actorBody,
) => actions[action](publicEvent({ url: "/", form: body, actor }) as never); // reason: the route's own event type

test("the page starts an empty form without a kind", async () => {
  const data = await load(publicEvent({ url: "/", actor: actorBody }) as never);
  expect(data).toMatchObject({ createForm: { data: { name: "", kind: "", city_code: "" } } });
});

describe("create", () => {
  test("sends the key as the Idempotency-Key and keeps it out of the body", async () => {
    const api = fakeFetch({ status: 201, body: profileBody });
    const result = await formResult(send("create", form));
    expect(result.status).toBe(200);
    expect(result.form.message).toEqual({
      type: "success",
      text: "Lembaga “Bimbel Cerdas” dibuat.",
    });
    expect(api.requests.map((request) => [request.method, request.url])).toEqual([
      ["POST", "http://api.test/portal/tenants"],
    ]);
    expect(api.requests[0]?.headers.get("idempotency-key")).toBe(KEY);
    expect(await api.requests[0]?.json()).toEqual({
      name: "Bimbel Cerdas",
      kind: "course",
      city_code: "35.78",
    });
  });

  test("a retry sends the same key", async () => {
    const api = fakeFetch({ status: 503, body: { code: "service_unavailable" } });
    await send("create", form);
    await send("create", form);
    expect(api.requests.map((request) => request.headers.get("idempotency-key"))).toEqual([
      KEY,
      KEY,
    ]);
  });

  test("a form without a session is 401 and calls nothing", async () => {
    const api = fakeFetch({ status: 201, body: profileBody });
    await expect(send("create", form, null)).rejects.toMatchObject({ status: 401 });
    expect(api.requests).toHaveLength(0);
  });

  test.each([
    [{ ...form, name: "Bi" }, "name"],
    [{ ...form, kind: "" }, "kind"],
    [{ ...form, city_code: "" }, "city_code"],
    [{ ...form, key: "x" }, "key"],
  ])("an invalid %o calls nothing", async (body, field) => {
    const api = fakeFetch({ status: 201, body: profileBody });
    const result = await formResult(send("create", body));
    expect(result.status).toBe(422);
    expect(result.form.errors[field]).toBeDefined();
    expect(api.requests).toHaveLength(0);
  });

  test("the limit of the Pemilik is a form message (AC2)", async () => {
    fakeFetch({ status: 409, body: { code: "owner_limit" } });
    const result = await formResult(send("create", form));
    expect([result.status, result.form.message?.text]).toEqual([
      409,
      "Satu akun bisa menjadi Pemilik di paling banyak 3 Lembaga.",
    ]);
  });

  test("a 422 of the API goes to its field", async () => {
    fakeFetch({
      status: 422,
      body: {
        code: "validation_failed",
        details: [{ path: "city_code", code: "unknown", message: "no" }],
      },
    });
    const result = await formResult(send("create", form));
    expect(result.status).toBe(422);
    expect(result.form.errors.city_code).toBeDefined();
  });

  test("a 500 has no upstream text", async () => {
    fakeFetch({ status: 500, body: { code: "internal", message: "stack" } });
    const result = await formResult(send("create", form));
    expect(result.form.message?.text).toBe("Terjadi kesalahan di server. Coba lagi.");
  });

  test("a key used with other values says what to do", async () => {
    fakeFetch({ status: 422, body: { code: "idempotency_key_reused" } });
    const result = await formResult(send("create", form));
    expect(result.form.message?.text).toBe(
      "Isian berubah sejak dikirim. Periksa daftar Lembaga Anda, lalu buka formulir lagi.",
    );
  });
});

describe("reopen", () => {
  const reopen = (actor?: object | null) => send("reopen", { id: TENANT_A }, actor);

  test("reopens the chosen Lembaga", async () => {
    const api = fakeFetch({ status: 204 });
    expect(await reopen()).toEqual({ reopened: true });
    expect(api.requests.map((request) => [request.method, request.url])).toEqual([
      ["POST", `http://api.test/portal/me/tenants/${TENANT_A}/reopen`],
    ]);
  });

  test("an unknown id calls nothing", async () => {
    const api = fakeFetch({ status: 204 });
    expect(await send("reopen", { id: "x" })).toMatchObject({ status: 400 });
    expect(api.requests).toHaveLength(0);
  });

  test("without a session it is 401 and calls nothing", async () => {
    const api = fakeFetch({ status: 204 });
    await expect(reopen(null)).rejects.toMatchObject({ status: 401 });
    expect(api.requests).toHaveLength(0);
  });

  test.each([
    [404, "not_a_member", "Lembaga ini sudah tidak bisa Anda buka."],
    [409, "invalid_state", "Lembaga ini tidak bisa dibuka kembali."],
    [500, "internal", "Terjadi kesalahan di server. Coba lagi."],
  ])("a %i %s shows its own text", async (status, code, text) => {
    fakeFetch({ status, body: { code } });
    expect(await reopen()).toMatchObject({ status, data: { error: text } });
  });
});
