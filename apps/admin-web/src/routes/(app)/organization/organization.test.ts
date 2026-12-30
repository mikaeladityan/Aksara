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
const other = "0197b1c2-0000-7000-8000-000000000002";
const reason = "Diminta atasan";
const writer = {
  ...actorBody,
  permissions: ["admin_org:read", "admin_org:write", "admin_accounts:write"],
};
const reader = { ...actorBody, permissions: ["admin_org:read"] };
const saved = { id, version: 2, status: "active" };

// These come from their own files, with their own tests; here the route only has to offer them.
const SPREAD = [
  "createPosition",
  "updatePosition",
  "orderPositions",
  "deletePosition",
  "setPermissions",
] as const;
type Name = Exclude<keyof typeof actions, (typeof SPREAD)[number]>;
const forms: Record<Name, Record<string, string>> = {
  createDivision: { name: "Gudang", parent_id: other },
  saveDivision: { name: "Gudang", parent_id: other, version: "1" },
  hideDivision: { reason },
  showDivision: { reason },
  deleteDivision: {},
  createRole: { division_id: id, position_id: other },
  createPositionRole: { division_id: id, name: "Koordinator" },
  deleteRole: {},
  moveHere: { account_id: other, role_id: id, reason, version: "1" },
};
/** Name, method, path, body of the first API call, message. */
const calls: [Name, string, string, object | undefined, string][] = [
  [
    "createDivision",
    "POST",
    "/admin/divisions",
    { name: "Gudang", parent_id: other },
    "Divisi dibuat.",
  ],
  [
    "saveDivision",
    "PATCH",
    `/admin/divisions/${id}`,
    { name: "Gudang", parent_id: other, version: 1 },
    "Divisi disimpan.",
  ],
  ["hideDivision", "POST", `/admin/divisions/${id}/hide`, { reason }, "Divisi disembunyikan."],
  ["showDivision", "POST", `/admin/divisions/${id}/show`, { reason }, "Divisi ditampilkan."],
  ["deleteDivision", "DELETE", `/admin/divisions/${id}`, undefined, "Divisi dihapus."],
  [
    "createRole",
    "POST",
    "/admin/roles",
    { division_id: id, position_id: other },
    "Jabatan dibuat.",
  ],
  [
    "createPositionRole",
    "POST",
    "/admin/positions",
    { name: "Koordinator", is_cross_division: false },
    "Jabatan dibuat.",
  ],
  ["deleteRole", "DELETE", `/admin/roles/${id}`, undefined, "Jabatan dihapus."],
  [
    "moveHere",
    "POST",
    `/admin/accounts/${other}/role`,
    { role_id: id, reason, version: 1 },
    "Jabatan dipindah.",
  ],
];

function act(name: Name, form = forms[name], actor: object | null = writer) {
  const api = createApi({
    token: "t",
    requestId: "r1",
    clientIp: () => "10.0.0.9",
    userAgent: null,
  });
  const event = fakeEvent({
    url: `http://localhost/organization?/${name}&id=${id}`,
    form,
    locals: { actor: async () => actor, api, requestId: "r1" },
  });
  // reason: the route's own event type, and a test reads any shape
  return actions[name](event as never) as Promise<{ status?: number; data?: unknown } & object>;
}

const ok: Answer = { status: 200, body: saved };
const answer = (method: string): Answer => (method === "DELETE" ? { status: 204 } : ok);

describe("load", () => {
  const run = (actor: object | null) =>
    load(fakeEvent({ locals: { actor: async () => actor } }) as never); // reason: the route's own event type

  test.each([
    [null, 401],
    [actorBody, 403],
  ])("actor %j gets %i", async (actor, status) => {
    await expect(run(actor)).rejects.toMatchObject({ status });
  });

  test("a person with the key gets blank forms that no record form shares an id with", async () => {
    const data = (await run(reader)) as unknown as Record<string, { id: string }>;
    for (const form of Object.values(data)) {
      expect(["create-division", "hide-division", "move-here"]).not.toContain(form.id);
    }
  });
});

test("the route offers the actions of the Posisi tab and the permission dialog", () => {
  expect(Object.keys(actions)).toEqual(expect.arrayContaining([...SPREAD]));
});

describe.each(calls)("%s", (name, method, path, body, text) => {
  test("answers 401 without a session and 403 without the key, with no call", async () => {
    const { fetch } = fakeFetch(ok);
    await expect(act(name, forms[name], null)).rejects.toMatchObject({ status: 401 });
    await expect(act(name, forms[name], reader)).rejects.toMatchObject({ status: 403 });
    expect(fetch).not.toHaveBeenCalled();
  });

  test("calls the API with the body and says the result", async () => {
    const { requests } = fakeFetch(answer(method));
    const done = await act(name);
    expect(done).toMatchObject({ form: { message: { type: "success", text } } });
    expect(new URL(requests[0]!.url).pathname).toBe(path);
    expect(requests[0]!.method).toBe(method);
    if (body) expect(await requests[0]!.json()).toEqual(body);
  });
});

describe("refusals", () => {
  const refuse = (code: string): Answer => ({ status: 409, body: { code, message: "x" } });

  test("a cycle shows at Induk", async () => {
    fakeFetch(refuse("division_cycle"));
    const done = await act("saveDivision");
    expect(done).toMatchObject({
      status: 409,
      data: {
        form: {
          errors: { parent_id: ["Divisi tidak bisa dipindah ke bawah dirinya sendiri."] },
        },
      },
    });
  });

  test("a second Jabatan of one pair is a form message", async () => {
    fakeFetch(refuse("role_exists"));
    const done = await act("createRole");
    expect(done).toMatchObject({
      data: { form: { message: { text: "Jabatan ini sudah ada di divisi tersebut." } } },
    });
  });

  test("a new Posisi with a used name creates no Jabatan", async () => {
    const { requests } = fakeFetch(refuse("name_taken"));
    const done = await act("createPositionRole");
    expect(done).toMatchObject({
      data: { form: { errors: { name: ["Nama ini sudah dipakai."] } } },
    });
    expect(requests).toHaveLength(1);
  });

  test("a new Posisi takes its Jabatan in a second call", async () => {
    const { requests } = fakeFetch({ status: 201, body: saved });
    await act("createPositionRole");
    expect(requests.map((request) => new URL(request.url).pathname)).toEqual([
      "/admin/positions",
      "/admin/roles",
    ]);
  });

  test("a 500 shows the generic text and nothing of the API", async () => {
    fakeFetch({ status: 500, body: { code: "internal", message: "db password wrong" } });
    const done = await act("createDivision");
    expect(done.status).toBe(500);
    expect(JSON.stringify(done)).not.toContain("db password wrong");
  });

  test("a 422 of the API shows at its field", async () => {
    fakeFetch({
      status: 422,
      body: {
        code: "validation_failed",
        message: "x",
        details: [{ path: "name", code: "length", message: "length" }],
      },
    });
    const done = await act("createDivision");
    expect(done).toMatchObject({
      status: 422,
      data: { form: { errors: { name: ["Isian ini belum benar."] } } },
    });
  });

  test("an id that is not a uuid is a 404 with no call", async () => {
    const { fetch } = fakeFetch(ok);
    const api = createApi({
      token: "t",
      requestId: "r1",
      clientIp: () => "10.0.0.9",
      userAgent: null,
    });
    const event = fakeEvent({
      url: "http://localhost/organization?/deleteRole&id=../admin",
      form: {},
      locals: { actor: async () => writer, api, requestId: "r1" },
    });
    // reason: the route's own event type
    await expect(actions.deleteRole(event as never)).rejects.toMatchObject({ status: 404 });
    expect(fetch).not.toHaveBeenCalled();
  });
});
