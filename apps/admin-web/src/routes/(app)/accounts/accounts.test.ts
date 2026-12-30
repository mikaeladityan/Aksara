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
const role_id = "0197b1c2-0000-7000-8000-000000000002";
const writer = { ...actorBody, permissions: ["admin_accounts:write"] };
const input = {
  name: "Hana Lestari",
  email: "hana@example.test",
  password: "abcd-efgh-ijkl-mnop",
  role_id,
};
const created = { id, version: 1, status: "active" };

function create(form: Record<string, string> = input, actor: object | null = writer) {
  const api = createApi({
    token: "t",
    requestId: "r1",
    clientIp: () => "10.0.0.9",
    userAgent: null,
  });
  const event = fakeEvent({
    url: "http://localhost/accounts?/create",
    form,
    locals: { actor: async () => actor, api, requestId: "r1" },
  });
  // reason: the route's own event type, and a test reads any shape
  return actions.create(event as never) as Promise<{ status?: number; data?: unknown } & object>;
}

test("the load gives an empty form and calls nothing", async () => {
  const { fetch } = fakeFetch({ status: 200 });
  const data = await load(fakeEvent() as never); // reason: the route's own event type
  expect(data).toMatchObject({ createForm: { id: "create", valid: false } });
  expect(fetch).not.toHaveBeenCalled();
});

test.each([
  ["no session", null, 401],
  ["no key", { ...actorBody, permissions: ["admin_accounts:read"] }, 403],
])("%s answers %i and calls nothing", async (_name, actor, status) => {
  const { fetch } = fakeFetch({ status: 201 });
  await expect(create(input, actor)).rejects.toMatchObject({ status });
  expect(fetch).not.toHaveBeenCalled();
});

test("sends the four fields once and answers the id without the password", async () => {
  const { requests } = fakeFetch({ status: 201, body: created });
  const done = await create();
  expect(done).toMatchObject({
    id,
    form: { message: { type: "success", text: "Akun dibuat." }, data: { password: "" } },
  });
  expect(JSON.stringify(done)).not.toContain(input.password);
  expect(requests).toHaveLength(1);
  expect([requests[0]?.method, requests[0]?.url]).toEqual([
    "POST",
    "http://api.test/admin/accounts",
  ]);
  expect(await requests[0]?.json()).toEqual(input);
});

test("an invalid form says how to fix it, calls nothing, and keeps no password", async () => {
  const { fetch } = fakeFetch({ status: 201 });
  const failed = await create({ ...input, email: "hana@example", role_id: "" });
  expect(failed.status).toBe(400);
  expect(failed.data).toMatchObject({
    form: { errors: { role_id: ["Pilih Jabatan."] }, data: { password: "" } },
  });
  expect(JSON.stringify(failed.data)).not.toContain(input.password);
  expect(fetch).not.toHaveBeenCalled();
});

describe("a refusal of the API", () => {
  const refusal = (status: number, code: string): Answer => ({ status, body: { code } });

  test.each([
    [409, "email_taken", "email", "Email ini sudah dipakai akun lain."],
    [409, "inactive", "role_id", "Divisi ini tersembunyi. Tampilkan dulu divisinya."],
    [403, "permission_not_held", "role_id", "Anda tidak memegang izin ini."],
  ])("%i %s is on the field %s", async (status, code, field, text) => {
    fakeFetch(refusal(status, code));
    const failed = await create();
    expect(failed.status).toBe(status);
    expect(failed.data).toMatchObject({ form: { errors: { [field]: [text] } } });
    expect(JSON.stringify(failed.data)).not.toContain(input.password);
  });

  test.each([
    [429, "rate_limited", "Terlalu banyak percobaan. Coba lagi nanti."],
    [503, "service_unavailable", "Layanan sedang terganggu. Coba lagi sebentar lagi."],
    [500, "internal", "Terjadi kesalahan di server. Coba lagi."],
  ])("%i %s is a form message", async (status, code, text) => {
    fakeFetch({ status, body: { code, message: "english text" } });
    const failed = await create();
    expect(failed.data).toMatchObject({ form: { message: { type: "error", text } } });
    expect(JSON.stringify(failed.data)).not.toContain("english");
  });
});
