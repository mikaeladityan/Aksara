// The load and the actions of the members page (AC4, AC9, AC11, AC19 to AC21, AB12).
import { afterEach, describe, expect, test, vi } from "vitest";
import { formResult, publicEvent } from "#lib/testing/action.ts";
import { actorBody, fakeFetch, outcome } from "#lib/testing/fake.ts";
import { activeTenant, TENANT_A, TENANT_B, tenantList } from "#lib/testing/tenants.ts";
import { actions, load } from "./+page.server.ts";

afterEach(() => vi.unstubAllGlobals());

const KEYS = ["members:read", "members:write"] as const;
const owner = tenantList(activeTenant(TENANT_A, [...KEYS]));
/** An Admin Lembaga holds the same two keys, and not the role Pemilik. */
const admin = tenantList({ ...activeTenant(TENANT_A, [...KEYS]), roles: ["admin"] });
const noKeys = tenantList(activeTenant(TENANT_A, []));
const readOnly = tenantList(activeTenant(TENANT_A, ["members:read"]));
/** The session moved to another Lembaga after the page made its form. */
const switched = tenantList(activeTenant(TENANT_B, [...KEYS]));

const ID = "0197b1c2-0000-7000-8000-000000000001";
const KEY = "0197b1c2-0000-7000-8000-0000000000ff";

type Options = { actor?: object | null; tenants?: object | null; url?: string };
const event = (
  form?: Record<string, string>,
  { url = "/lembaga/members", ...more }: Options = {},
) =>
  publicEvent({
    url,
    form,
    actor: actorBody,
    tenants: owner,
    ...more,
  }) as never; // reason: the route's own event type

const send = (action: keyof typeof actions, form: Record<string, string>, options?: Options) =>
  actions[action](event(form, options));

/** `roles` repeats in the body, so it is posted as two fields. */
const withRoles = (form: Record<string, string>, ...roles: string[]) => {
  const body = new URLSearchParams(form);
  for (const role of roles) body.append("roles", role);
  return body;
};

const sent = (form: Record<string, string>, roles: string[], options: Options = {}) => {
  const { url = "/lembaga/members", ...more } = options;
  const target = publicEvent({ url, actor: actorBody, tenants: owner, ...more });
  const request = new Request(target.url, { method: "POST", body: withRoles(form, ...roles) });
  return Object.assign(target, { request }) as never; // reason: the route's own event type
};

const calls = (requests: Request[]) =>
  requests.map((request) => [request.method, request.url.replace("http://api.test", "")]);

describe("load", () => {
  test("gives the Lembaga, the empty forms, and if the person may reach a Pemilik", async () => {
    const { result } = await outcome(load(event()));
    expect(result).toMatchObject({
      tenantId: TENANT_A,
      high: true,
      inviteForm: { data: { email: "", roles: [] } },
      removeForm: { data: { reason: "" } },
    });
    expect((await outcome(load(event(undefined, { tenants: admin })))).result).toMatchObject({
      high: false,
    });
  });

  test("without members:read it is the 403 page", async () => {
    await expect(load(event(undefined, { tenants: noKeys }))).rejects.toMatchObject({
      status: 403,
    });
  });

  test("without an active Lembaga the home page opens", async () => {
    expect(await outcome(load(event(undefined, { tenants: tenantList(null) })))).toEqual({
      status: 303,
      location: "/",
    });
  });
});

const invite = { tenant_id: TENANT_A, email: "guru@example.test", key: KEY };
const submitInvite = (options?: Options, form = invite, roles = ["teacher"]) =>
  actions.invite(sent(form, roles, options));

describe("invite", () => {
  test("sends the email, the roles, the key, and the Lembaga of the form (AC4)", async () => {
    const api = fakeFetch({ status: 201, body: { id: ID } });
    const result = await formResult(submitInvite());
    expect(result.form.message).toEqual({ type: "success", text: "Undangan dikirim." });
    expect(calls(api.requests)).toEqual([["POST", "/portal/tenant/invitations"]]);
    const request = api.requests[0];
    expect(request?.headers.get("x-expected-tenant")).toBe(TENANT_A);
    expect(request?.headers.get("idempotency-key")).toBe(KEY);
    expect(request?.headers.get("x-bff-secret")).toBeTruthy();
    expect(await request?.json()).toEqual({ email: "guru@example.test", roles: ["teacher"] });
  });

  test.each([
    [409, "already_member", "Email ini sudah menjadi anggota."],
    [409, "already_invited", "Email ini sudah punya undangan. Kirim ulang dari tab Undangan."],
  ])("%i %s goes to the email field (AC20)", async (status, code, text) => {
    fakeFetch({ status, body: { code } });
    const result = await formResult(submitInvite());
    expect(result.status).toBe(status);
    expect(result.form.errors.email).toEqual([text]);
  });

  test("403 of the API goes to the roles (AC9)", async () => {
    fakeFetch({ status: 403, body: { code: "forbidden" } });
    const result = await formResult(submitInvite());
    expect(result.status).toBe(403);
    expect(JSON.stringify(result.form.errors.roles)).toContain("tidak punya izin");
  });

  test.each([
    ["120", "2 menit"],
    ["3540", "59 menit"],
    ["3541", "1 jam"],
    ["3600", "1 jam"],
    ["3601", "2 jam"],
    ["86100", "24 jam"],
  ])("429 with a wait of %s seconds says %s (AC11)", async (seconds, wait) => {
    fakeFetch({
      status: 429,
      body: { code: "invitation_limit" },
      headers: { "retry-after": seconds },
    });
    const result = await formResult(submitInvite());
    expect(result.form.message?.text).toBe(
      `Batas 20 undangan per hari tercapai. Coba lagi dalam ${wait}.`,
    );
  });

  test("a second try sends the same key", async () => {
    const api = fakeFetch({ status: 503, body: { code: "service_unavailable" } });
    await formResult(submitInvite());
    await formResult(submitInvite());
    expect(api.requests.map((r) => r.headers.get("idempotency-key"))).toEqual([KEY, KEY]);
  });

  test.each([
    ["email", { ...invite, email: "bukan-email" }, ["teacher"]],
    ["roles", invite, []],
  ])("an invalid %s calls nothing", async (field, form, roles) => {
    const api = fakeFetch({ status: 201, body: {} });
    const result = await formResult(submitInvite(undefined, form, roles));
    expect(result.status).toBe(422);
    expect(result.form.errors[field]).toBeDefined();
    expect(api.requests).toHaveLength(0);
  });

  test.each([
    ["another Lembaga than the session (AB12)", { tenants: switched }, 409],
    ["no key", { tenants: readOnly }, 403],
  ])("with %s it calls nothing", async (_, options, status) => {
    const api = fakeFetch({ status: 201, body: {} });
    const result = await formResult(submitInvite(options));
    expect(result.status).toBe(status);
    expect(api.requests).toHaveLength(0);
  });

  test("without a session it is 401 and calls nothing", async () => {
    const api = fakeFetch({ status: 201, body: {} });
    await expect(submitInvite({ actor: null })).rejects.toMatchObject({ status: 401 });
    expect(api.requests).toHaveLength(0);
  });
});

const member = { id: ID, roles: ["teacher"], version: 4 };

const change = { tenant_id: TENANT_A, id: ID, reason: "Ganti tugas mengajar", version: "3" };
const submitRoles = (options?: Options, form = change) =>
  actions.roles(sent(form, ["teacher", "proctor"], options));

describe("roles", () => {
  test("sends the roles, the reason, and the version that it read (AC9)", async () => {
    const api = fakeFetch({ status: 200, body: member });
    const result = await formResult(submitRoles());
    expect(result.form.message).toEqual({ type: "success", text: "Peran disimpan." });
    expect(calls(api.requests)).toEqual([["PUT", `/portal/tenant/members/${ID}/roles`]]);
    expect(await api.requests[0]?.json()).toEqual({
      roles: ["teacher", "proctor"],
      reason: "Ganti tugas mengajar",
      version: 3,
    });
  });

  test.each([
    ["Isi alasan minimal 5 karakter.", "abc"],
    ["Hapus email dari alasan.", "Minta dari sari@example.test"],
  ])("a bad reason reads %s and calls nothing", async (text, reason) => {
    const api = fakeFetch({ status: 200, body: member });
    const result = await formResult(submitRoles(undefined, { ...change, reason }));
    expect(result.form.errors.reason).toEqual([text]);
    expect(api.requests).toHaveLength(0);
  });

  test.each([
    ["last_owner", "minimal satu Pemilik"],
    ["owner_limit", "paling banyak 3 Lembaga"],
    ["stale_version", "Data ini sudah berubah"],
  ])("409 %s is a form message", async (code, text) => {
    fakeFetch({ status: 409, body: { code } });
    const result = await formResult(submitRoles());
    expect(result.form.message).toMatchObject({ type: "error", code });
    expect(result.form.message?.text).toContain(text);
  });

  test("without members:write it calls nothing (FS01)", async () => {
    const api = fakeFetch({ status: 200, body: member });
    const result = await formResult(submitRoles({ tenants: readOnly }));
    expect(result.status).toBe(403);
    expect(api.requests).toHaveLength(0);
  });

  test("without a session it is 401 and calls nothing", async () => {
    const api = fakeFetch({ status: 200, body: member });
    await expect(submitRoles({ actor: null })).rejects.toMatchObject({ status: 401 });
    expect(api.requests).toHaveLength(0);
  });

  // The API decides who reaches a high role (BR5). The BFF sends the call on.
  test("an Admin Lembaga who posts a high role reads the refusal at the roles (AC9)", async () => {
    const api = fakeFetch({ status: 403, body: { code: "forbidden" } });
    const result = await formResult(actions.roles(sent(change, ["owner"], { tenants: admin })));
    expect(result.status).toBe(403);
    expect(JSON.stringify(result.form.errors.roles)).toContain("tidak punya izin");
    expect(api.requests).toHaveLength(1);
  });

  test("a form of another Lembaga changes nothing (AB12)", async () => {
    const api = fakeFetch({ status: 200, body: member });
    const result = await formResult(submitRoles({ tenants: switched }));
    expect(result.form.message?.code).toBe("tenant_changed");
    expect(api.requests).toHaveLength(0);
  });
});

const remove = { tenant_id: TENANT_A, id: ID, reason: "Sudah tidak mengajar" };

describe("remove", () => {
  test("sends the reason (AC12)", async () => {
    const api = fakeFetch({ status: 204 });
    const result = await formResult(send("remove", remove));
    expect(result.form.message).toEqual({ type: "success", text: "Anggota dihapus." });
    expect(calls(api.requests)).toEqual([["POST", `/portal/tenant/members/${ID}/remove`]]);
    expect(await api.requests[0]?.json()).toEqual({ reason: "Sudah tidak mengajar" });
  });

  test("without a reason nothing is removed (AC21)", async () => {
    const api = fakeFetch({ status: 204 });
    const result = await formResult(send("remove", { ...remove, reason: "" }));
    expect(result.status).toBe(422);
    expect(api.requests).toHaveLength(0);
  });

  test.each([
    [{ tenants: switched }, "tenant_changed"],
    [{ tenants: readOnly }, "forbidden"],
  ])("%o calls nothing", async (options, code) => {
    const api = fakeFetch({ status: 204 });
    const result = await formResult(send("remove", remove, options));
    expect(result.form.message?.code).toBe(code);
    expect(api.requests).toHaveLength(0);
  });

  test("without a session it is 401 and calls nothing", async () => {
    const api = fakeFetch({ status: 204 });
    await expect(send("remove", remove, { actor: null })).rejects.toMatchObject({ status: 401 });
    expect(api.requests).toHaveLength(0);
  });

  test("a 500 has no upstream text", async () => {
    fakeFetch({ status: 500, body: { code: "internal", message: "stack" } });
    const result = await formResult(send("remove", remove));
    expect(result.form.message?.text).toBe("Terjadi kesalahan di server. Coba lagi.");
  });
});

describe.each([
  ["resend", { tenant_id: TENANT_A, id: ID, key: KEY }, "resent"],
  ["withdraw", { tenant_id: TENANT_A, id: ID }, "withdrawn"],
] as const)("%s", (action, form, done) => {
  test("acts on the invitation of the Lembaga of the form", async () => {
    const api = fakeFetch({ status: 204 });
    expect(await send(action, form)).toEqual({ [done]: true });
    expect(calls(api.requests)).toEqual([["POST", `/portal/tenant/invitations/${ID}/${action}`]]);
    expect(api.requests[0]?.headers.get("x-expected-tenant")).toBe(TENANT_A);
    if (action === "resend") expect(api.requests[0]?.headers.get("idempotency-key")).toBe(KEY);
  });

  test("an ended invitation shows its text (AC18)", async () => {
    fakeFetch({ status: 409, body: { code: "invitation_ended" } });
    expect(await send(action, form)).toMatchObject({
      status: 409,
      data: {
        error: "Undangan ini sudah tidak berlaku. Minta undangan baru ke pengundang.",
        code: "invitation_ended",
      },
    });
  });

  test("another Lembaga, no key, or no session calls nothing", async () => {
    const api = fakeFetch({ status: 204 });
    expect(await send(action, form, { tenants: switched })).toMatchObject({ status: 409 });
    expect(await send(action, form, { tenants: readOnly })).toMatchObject({ status: 403 });
    await expect(send(action, form, { actor: null })).rejects.toMatchObject({ status: 401 });
    expect(api.requests).toHaveLength(0);
  });

  test("an id that is not one is 404 without a call", async () => {
    const api = fakeFetch({ status: 204 });
    expect(await send(action, { ...form, id: "../x" })).toMatchObject({ status: 404 });
    expect(api.requests).toHaveLength(0);
  });
});

// The session and the key come before the 422: a person without them learns nothing from the form (FS01).
describe("an invalid form", () => {
  const forms = {
    invite: { ...invite, email: "x" },
    roles: { ...change, reason: "x" },
    remove: { ...remove, reason: "x" },
  };
  describe.each(["invite", "roles", "remove"] as const)("%s", (action) => {
    test.each([
      ["without members:write", { tenants: readOnly }, 403, "forbidden"],
      ["of another Lembaga", { tenants: switched }, 409, "tenant_changed"],
    ])("%s is refused without a call", async (_, options, status, code) => {
      const api = fakeFetch({ status: 204 });
      const result = await formResult(send(action, forms[action], options));
      expect(result.status).toBe(status);
      expect(result.form.message?.code ?? "forbidden").toBe(code);
      expect(api.requests).toHaveLength(0);
    });

    test("without a session is 401", async () => {
      const api = fakeFetch({ status: 204 });
      await expect(send(action, forms[action], { actor: null })).rejects.toMatchObject({
        status: 401,
      });
      expect(api.requests).toHaveLength(0);
    });
  });
});
