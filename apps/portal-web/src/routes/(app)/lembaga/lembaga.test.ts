// The load and the actions of the Lembaga page: edit, close, leave (AC10, AC14, AC17, AB12).
import { afterEach, describe, expect, test, vi } from "vitest";
import { formResult, publicEvent } from "#lib/testing/action.ts";
import { actorBody, fakeFetch, outcome } from "#lib/testing/fake.ts";
import { activeTenant, profileBody, TENANT_A, TENANT_B, tenantList } from "#lib/testing/tenants.ts";
import { actions, load } from "./+page.server.ts";

afterEach(() => vi.unstubAllGlobals());

const owner = tenantList(activeTenant(TENANT_A, ["tenants:write", "tenants:close"]));
/** The session moved to another Lembaga after the page made its form. */
const switched = tenantList(activeTenant(TENANT_B, ["tenants:write", "tenants:close"]));

type Options = { actor?: object | null; tenants?: object | null };
const event = (form?: Record<string, string>, options: Options = {}) =>
  publicEvent({
    url: "/lembaga",
    form,
    actor: actorBody,
    tenants: owner,
    ...options,
  }) as never; // reason: the route's own event type

const send = (action: keyof typeof actions, form: Record<string, string>, options?: Options) =>
  actions[action](event(form, options));

describe("load", () => {
  test("gives the active Lembaga and two empty forms", async () => {
    const { result } = await outcome(load(event()));
    expect(result).toMatchObject({
      tenantId: TENANT_A,
      editForm: { data: { name: "" } },
      closeForm: { data: { name: "", reason: "" } },
    });
  });

  test("without an active Lembaga the home page opens", async () => {
    expect(await outcome(load(event(undefined, { tenants: tenantList(null) })))).toEqual({
      status: 303,
      location: "/",
    });
  });
});

const edit = {
  tenant_id: TENANT_A,
  name: "Bimbel Cerdas Baru",
  kind: "course",
  city_code: "35.78",
  version: "1",
};

describe("edit", () => {
  test("sends the Lembaga of the page and the version that it read", async () => {
    const api = fakeFetch({ status: 200, body: profileBody });
    const result = await formResult(send("edit", edit));
    expect(result.form.message).toEqual({ type: "success", text: "Profil Lembaga disimpan." });
    expect(api.requests.map((request) => [request.method, request.url])).toEqual([
      ["PATCH", "http://api.test/portal/tenant"],
    ]);
    expect(api.requests[0]?.headers.get("x-expected-tenant")).toBe(TENANT_A);
    expect(await api.requests[0]?.json()).toEqual({
      name: "Bimbel Cerdas Baru",
      kind: "course",
      city_code: "35.78",
      version: 1,
    });
  });

  test("an old version keeps the posted values and says so (AC17)", async () => {
    fakeFetch({ status: 409, body: { code: "stale_version" } });
    const result = await formResult(send("edit", edit));
    expect(result.status).toBe(409);
    expect(result.form.message).toEqual({
      type: "error",
      code: "stale_version",
      text: "Data ini sudah berubah. Muat ulang untuk mengambil yang terbaru.",
    });
    expect(result.form.data.name).toBe("Bimbel Cerdas Baru");
  });

  test("a form of another Lembaga than the session changes nothing (AB12)", async () => {
    const api = fakeFetch({ status: 200, body: profileBody });
    const result = await formResult(send("edit", edit, { tenants: switched }));
    expect([result.status, result.form.message?.code]).toEqual([409, "tenant_changed"]);
    expect(api.requests).toHaveLength(0);
  });

  test("without the key it is refused without a call", async () => {
    const api = fakeFetch({ status: 200, body: profileBody });
    const tenants = tenantList(activeTenant(TENANT_A, []));
    const result = await formResult(send("edit", edit, { tenants }));
    expect([result.status, result.form.message?.code]).toEqual([403, "forbidden"]);
    expect(api.requests).toHaveLength(0);
  });

  test("without a session it is 401 and calls nothing", async () => {
    const api = fakeFetch({ status: 200, body: profileBody });
    await expect(send("edit", edit, { actor: null })).rejects.toMatchObject({ status: 401 });
    expect(api.requests).toHaveLength(0);
  });

  test("an invalid name calls nothing", async () => {
    const api = fakeFetch({ status: 200, body: profileBody });
    const result = await formResult(send("edit", { ...edit, name: "Bi" }));
    expect([result.status, Boolean(result.form.errors.name)]).toEqual([422, true]);
    expect(api.requests).toHaveLength(0);
  });

  test("a 500 has no upstream text", async () => {
    fakeFetch({ status: 500, body: { code: "internal", message: "stack" } });
    const result = await formResult(send("edit", edit));
    expect(result.form.message?.text).toBe("Terjadi kesalahan di server. Coba lagi.");
  });
});

const close = { tenant_id: TENANT_A, name: "Bimbel Cerdas", reason: "Kelas sudah selesai" };

describe("close", () => {
  test("sends the typed name and the reason, with its line breaks (AC14)", async () => {
    const api = fakeFetch({ status: 204 });
    const reason = "Kelas sudah selesai.\nTahun ajaran habis.";
    const result = await formResult(send("close", { ...close, reason }));
    expect(result.form.message).toEqual({
      type: "success",
      text: "Lembaga “Bimbel Cerdas” ditutup.",
    });
    expect(api.requests.map((request) => [request.method, request.url])).toEqual([
      ["POST", "http://api.test/portal/tenant/close"],
    ]);
    expect(api.requests[0]?.headers.get("x-expected-tenant")).toBe(TENANT_A);
    expect(await api.requests[0]?.json()).toEqual({ name: "Bimbel Cerdas", reason });
  });

  test.each([
    [{ ...close, reason: "Hubungi budi@example.test" }, "reason", "Hapus email dari alasan."],
    [{ ...close, reason: "abc" }, "reason", "Isi alasan minimal 5 karakter."],
    [{ ...close, name: "" }, "name", "Ketik nama Lembaga."],
  ])("an invalid %o calls nothing", async (body, field, text) => {
    const api = fakeFetch({ status: 204 });
    const result = await formResult(send("close", body));
    expect(result.status).toBe(422);
    expect(result.form.errors[field]).toEqual([text]);
    expect(api.requests).toHaveLength(0);
  });

  test("a wrong name goes to the name field", async () => {
    fakeFetch({ status: 422, body: { code: "name_mismatch" } });
    const result = await formResult(send("close", close));
    expect(result.status).toBe(422);
    expect(result.form.errors.name).toEqual(["Nama yang diketik tidak sama dengan nama Lembaga."]);
  });

  test("a form of another Lembaga than the session closes nothing (AB12)", async () => {
    const api = fakeFetch({ status: 204 });
    const result = await formResult(send("close", close, { tenants: switched }));
    expect(result.form.message?.code).toBe("tenant_changed");
    expect(api.requests).toHaveLength(0);
  });

  test("without the key it is refused without a call", async () => {
    const api = fakeFetch({ status: 204 });
    const tenants = tenantList(activeTenant(TENANT_A, ["tenants:write"]));
    const result = await formResult(send("close", close, { tenants }));
    expect(result.status).toBe(403);
    expect(api.requests).toHaveLength(0);
  });

  test("without a session it is 401 and calls nothing", async () => {
    const api = fakeFetch({ status: 204 });
    await expect(send("close", close, { actor: null })).rejects.toMatchObject({ status: 401 });
    expect(api.requests).toHaveLength(0);
  });
});

describe("leave", () => {
  const leave = (options?: Options) => send("leave", { tenant_id: TENANT_A }, options);

  test("leaves the Lembaga of the page, also when the session moved (AB12)", async () => {
    const api = fakeFetch({ status: 204 });
    expect(await leave({ tenants: switched })).toEqual({ left: true });
    expect(api.requests.map((request) => [request.method, request.url])).toEqual([
      ["POST", "http://api.test/portal/tenant/leave"],
    ]);
    expect(api.requests[0]?.headers.get("x-expected-tenant")).toBe(TENANT_A);
  });

  test.each([
    [
      409,
      "last_owner",
      "Lembaga harus punya minimal satu Pemilik. Beri peran Pemilik ke anggota lain dulu.",
    ],
    [409, "tenant_changed", "Anda sudah berpindah Lembaga di tab lain. Muat ulang halaman ini."],
    [404, "not_a_member", "Lembaga ini sudah tidak bisa Anda buka."],
  ])("a %i %s shows its text and keeps the code", async (status, code, text) => {
    fakeFetch({ status, body: { code } });
    expect(await leave()).toMatchObject({ status, data: { error: text, code } });
  });

  test("a form without a Lembaga calls nothing", async () => {
    const api = fakeFetch({ status: 204 });
    expect(await send("leave", {})).toMatchObject({ status: 409 });
    expect(api.requests).toHaveLength(0);
  });

  test("without a session it is 401 and calls nothing", async () => {
    const api = fakeFetch({ status: 204 });
    await expect(leave({ actor: null })).rejects.toMatchObject({ status: 401 });
    expect(api.requests).toHaveLength(0);
  });
});

// The session and the key come before the 422: a person without them learns nothing from the form (FS01).
describe.each([
  ["edit", { ...edit, name: "B" }],
  ["close", { ...close, reason: "x" }],
] as const)("an invalid %s form", (action, form) => {
  test.each([
    ["without the key", { tenants: tenantList(activeTenant(TENANT_A, [])) }, 403, "forbidden"],
    ["of another Lembaga", { tenants: switched }, 409, "tenant_changed"],
  ])("%s is refused without a call", async (_, options, status, code) => {
    const api = fakeFetch({ status: 204 });
    const result = await formResult(send(action, form, options));
    expect([result.status, result.form.message?.code]).toEqual([status, code]);
    expect(api.requests).toHaveLength(0);
  });
});
