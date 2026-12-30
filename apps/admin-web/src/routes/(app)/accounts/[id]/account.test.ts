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
const password = "abcd-efgh-ijkl-mnop";
const reason = "Diminta atasan";
const writer = { ...actorBody, permissions: ["admin_accounts:write"] };
const account = (version = 1) => ({ id, version, status: "active" });

type Name = keyof typeof actions;
const forms: Record<Name, Record<string, string>> = {
  edit: { name: "Hana", email: "hana@example.test", version: "1" },
  move: { role_id, reason, version: "1" },
  suspend: { reason },
  reactivate: { reason },
  unlock: { reason },
  resetPassword: { password, reason },
  resetMfa: { reason },
  endSessions: { reason },
};
const calls: [Name, string, string, object, string][] = [
  ["edit", "PATCH", "", { name: "Hana", email: "hana@example.test", version: 1 }, "Akun disimpan."],
  ["move", "POST", "/role", { role_id, reason, version: 1 }, "Jabatan dipindah."],
  ["suspend", "POST", "/suspend", { reason }, "Akun ditangguhkan."],
  ["reactivate", "POST", "/reactivate", { reason }, "Akun diaktifkan."],
  ["unlock", "POST", "/unlock", { reason }, "Kunci dibuka."],
  ["resetPassword", "POST", "/password-reset", { password, reason }, "Password direset."],
  ["resetMfa", "POST", "/mfa-reset", { reason }, "MFA direset."],
  ["endSessions", "POST", "/sessions/revoke", { reason }, "Semua sesi diakhiri."],
];

function act(name: Name, form = forms[name], actor: object | null = writer) {
  const api = createApi({
    token: "t",
    requestId: "r1",
    clientIp: () => "10.0.0.9",
    userAgent: null,
  });
  const event = fakeEvent({
    url: `http://localhost/accounts/${id}?/${name}`,
    form,
    locals: { actor: async () => actor, api, requestId: "r1" },
  });
  Object.assign(event, { params: { id } });
  // reason: the route's own event type, and a test reads any shape
  return actions[name](event as never) as Promise<{ status?: number; data?: unknown } & object>;
}

describe("load", () => {
  const run = (actor: object | null) =>
    load(fakeEvent({ locals: { actor: async () => actor } }) as never); // reason: the route's own event type

  test("gives the forms and says whether the actor is a Super Admin", async () => {
    const { fetch } = fakeFetch({ status: 200 });
    const data = await run({ ...writer, all_permissions: true });
    expect(data).toMatchObject({ superAdmin: true });
    // Superforms fills a form from the page data form with the same id. A blank one of the load
    // must not have the id of a form that opens with the values of the record.
    const { editForm, moveForm, reasonForm, resetForm } = data as Record<string, { id: string }>;
    for (const form of [editForm, moveForm, reasonForm, resetForm]) {
      expect(["edit", ...Object.keys(forms)]).not.toContain(form?.id);
    }
    expect(await run(writer)).toMatchObject({ superAdmin: false });
    expect(await run(null)).toMatchObject({ superAdmin: false });
    expect(fetch).not.toHaveBeenCalled();
  });
});

describe.each(calls)("%s", (name, method, path, body, text) => {
  test("answers 401 without a session and 403 without the key, with no call", async () => {
    const { fetch } = fakeFetch({ status: 200 });
    await expect(act(name, forms[name], null)).rejects.toMatchObject({ status: 401 });
    const reader = { ...actorBody, permissions: ["admin_accounts:read"] };
    await expect(act(name, forms[name], reader)).rejects.toMatchObject({ status: 403 });
    expect(fetch).not.toHaveBeenCalled();
  });

  test("calls the API once with the body and says the result", async () => {
    const { requests } = fakeFetch({ status: 200, body: account(2) });
    const done = await act(name);
    expect(done).toMatchObject({ form: { message: { type: "success", text } } });
    expect(requests).toHaveLength(1);
    expect([requests[0]?.method, requests[0]?.url]).toEqual([
      method,
      `http://api.test/admin/accounts/${id}${path}`,
    ]);
    expect(await requests[0]?.json()).toEqual(body);
    expect(JSON.stringify(done)).not.toContain(password);
  });

  test("an empty form calls nothing", async () => {
    const { fetch } = fakeFetch({ status: 200 });
    const failed = await act(name, {});
    expect(failed.status).toBe(400);
    expect(fetch).not.toHaveBeenCalled();
  });

  test.each([
    [409, "invalid_state", "Status data sudah berubah. Muat ulang lalu coba lagi."],
    [409, "own_account", "Ini akun Anda sendiri. Ubah lewat Akun saya."],
    [409, "last_super_admin", "Harus ada minimal satu Super Admin aktif."],
    [429, "rate_limited", "Terlalu banyak percobaan. Coba lagi nanti."],
    [503, "service_unavailable", "Layanan sedang terganggu. Coba lagi sebentar lagi."],
    [500, "internal", "Terjadi kesalahan di server. Coba lagi."],
  ])("shows the text of %i %s", async (status, code, shown) => {
    fakeFetch({ status, body: { code, message: "english text" } });
    const failed = await act(name);
    expect(failed.data).toMatchObject({ form: { message: { text: shown, code } } });
    expect(JSON.stringify(failed.data)).not.toContain("english");
    expect(JSON.stringify(failed.data)).not.toContain(password);
  });

  test("a refusal about the keys of the account is a form message", async () => {
    fakeFetch(notHeld("account_id"));
    const failed = await act(name);
    expect(failed.data).toMatchObject({
      form: { message: { text: "Akun ini memegang izin yang tidak Anda miliki." } },
    });
  });
});

function notHeld(path: string): Answer {
  return {
    status: 403,
    body: {
      code: "permission_not_held",
      details: [{ path, code: "permission_not_held", message: "admin_org:write" }],
    },
  };
}

describe("fields", () => {
  test("a refused Jabatan of a move is on role_id", async () => {
    fakeFetch(notHeld("role_id"));
    const failed = await act("move");
    expect(failed.data).toMatchObject({
      form: { errors: { role_id: ["Anda tidak memegang izin ini."] } },
    });
  });

  test("an inactive Jabatan of a move is on role_id", async () => {
    fakeFetch({ status: 409, body: { code: "inactive" } });
    const failed = await act("move");
    expect(failed.data).toMatchObject({
      form: {
        errors: { role_id: ["Divisi ini tersembunyi. Tampilkan dulu divisinya."] },
      },
    });
  });

  test("a taken email of an edit is on email", async () => {
    fakeFetch({ status: 409, body: { code: "email_taken" } });
    const failed = await act("edit");
    expect(failed.data).toMatchObject({
      form: { errors: { email: ["Email ini sudah dipakai akun lain."] } },
    });
  });

  test("a stale edit keeps the draft and says so", async () => {
    fakeFetch({ status: 409, body: { code: "stale_version" } });
    const failed = await act("edit");
    expect(failed.data).toMatchObject({
      form: {
        data: { name: "Hana", version: 1 },
        message: {
          code: "stale_version",
          text: "Data ini sudah diubah orang lain. Muat ulang untuk melihat data terbaru.",
        },
      },
    });
  });

  test("an edit that changes nothing says so", async () => {
    fakeFetch({ status: 200, body: account(1) });
    const done = await act("edit");
    expect(done).toMatchObject({
      form: { message: { type: "success", code: "unchanged", text: "Tidak ada perubahan." } },
    });
  });
});
