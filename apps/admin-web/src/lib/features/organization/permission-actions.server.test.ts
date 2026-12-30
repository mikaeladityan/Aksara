import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { createApi } from "#lib/server/api.ts";
import { actorBody, fakeEvent, fakeFetch } from "#lib/testing/fake.ts";
import { permissionActions } from "./permission-actions.server.ts";

beforeEach(() => vi.spyOn(console, "error").mockImplementation(() => {}));
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const writer = { ...actorBody, permissions: ["admin_org:write"] };
const id = "0197b1c2-0000-7000-8000-000000000005";
const key = "admin_org:read";
// The wire format of a form with dataType json (devalue).
const form = {
  __superform_json: `[{"id":1,"permissions":2,"reason":4,"version":5},"${id}",[3],"${key}","tugas baru",3]`,
  __superform_id: "set-permissions",
};
const body = { permissions: [key], reason: "tugas baru", version: 3 };

function act(sent: Record<string, string> = form, actor: object | null = writer) {
  const api = createApi({
    token: "t",
    requestId: "r1",
    clientIp: () => "10.0.0.9",
    userAgent: null,
  });
  const event = fakeEvent({
    url: "http://localhost/organization?/setPermissions",
    form: sent,
    locals: { actor: async () => actor, api, requestId: "r1" },
  });
  return permissionActions.setPermissions(event) as Promise<{ status?: number; data?: unknown }>;
}

test.each([
  [null, 401],
  [actorBody, 403],
])("actor %j is %i and calls nothing", async (actor, status) => {
  const { fetch } = fakeFetch({ status: 200 });
  await expect(act(form, actor)).rejects.toMatchObject({ status });
  expect(fetch).not.toHaveBeenCalled();
});

test("sends the whole set once and says the result", async () => {
  const { requests } = fakeFetch({
    status: 200,
    body: { id, version: 4, permissions: [], account_count: 0 },
  });
  // reason: the answer of the API holds more; only id and version are read by the server function
  expect(await act()).toMatchObject({
    form: { message: { type: "success", text: "Hak akses disimpan." } },
  });
  expect(requests).toHaveLength(1);
  expect(requests[0]?.method).toBe("PUT");
  expect(requests[0]?.url).toBe(`http://api.test/admin/roles/${id}/permissions`);
  expect(await requests[0]?.json()).toEqual(body);
});

describe("refusals", () => {
  const refuse = (status: number, code: string) => ({
    status,
    body: { code, message: "english", details: [{ path: "permissions", code, message: key }] },
  });

  test.each([
    [403, "permission_not_held", "Anda tidak memegang izin ini."],
    [422, "missing_prerequisite", "Izin Ubah memerlukan izin Lihat."],
    [422, "unknown_key", "Ada izin yang tidak dikenal. Muat ulang halaman, lalu coba lagi."],
  ])("%i %s names its keys", async (status, code, text) => {
    fakeFetch(refuse(status, code));
    const failed = await act();
    expect(failed.status).toBe(status);
    expect(failed.data).toMatchObject({ form: { message: { code, text, keys: [key] } } });
    expect(JSON.stringify(failed.data)).not.toContain("english");
  });

  test("a stale version keeps the draft", async () => {
    fakeFetch({ status: 409, body: { code: "stale_version" } });
    const failed = await act();
    expect(failed.data).toMatchObject({
      form: { data: { permissions: [key] }, message: { code: "stale_version" } },
    });
  });

  test("a system Role says so", async () => {
    fakeFetch({ status: 409, body: { code: "system_record" } });
    const failed = await act();
    expect(failed.data).toMatchObject({
      form: { message: { text: "Data sistem tidak bisa diubah." } },
    });
  });

  test("a set without a reason calls nothing", async () => {
    const { fetch } = fakeFetch({ status: 200 });
    const failed = await act({
      __superform_json: `[{"id":1,"permissions":2,"reason":3,"version":4},"${id}",[],"",3]`,
      __superform_id: "set-permissions",
    });
    expect(failed.status).toBe(400);
    expect(fetch).not.toHaveBeenCalled();
  });
});
