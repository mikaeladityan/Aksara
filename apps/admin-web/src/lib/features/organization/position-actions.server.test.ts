import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { createApi } from "#lib/server/api.ts";
import { actorBody, fakeEvent, fakeFetch } from "#lib/testing/fake.ts";
import { positionActions } from "./position-actions.server.ts";

beforeEach(() => vi.spyOn(console, "error").mockImplementation(() => {}));
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const writer = { ...actorBody, permissions: ["admin_org:write"] };
const id = "0197b1c2-0000-7000-8000-000000000005";
const position = {
  id,
  version: 4,
  name: "Staf",
  is_cross_division: false,
  is_system: false,
  role_count: 0,
  rank: 1,
};

type Name = keyof typeof positionActions;
const forms: Record<Name, Record<string, string>> = {
  createPosition: { name: "Staf" },
  updatePosition: { id, name: "Staf", is_cross_division: "true", version: "3" },
  orderPositions: {},
  deletePosition: { id },
};

function act(name: Name, form: Record<string, string>, actor: object | null = writer) {
  const api = createApi({
    token: "t",
    requestId: "r1",
    clientIp: () => "10.0.0.9",
    userAgent: null,
  });
  const event = fakeEvent({
    url: `http://localhost/organization?/${name}`,
    form,
    locals: { actor: async () => actor, api, requestId: "r1" },
  });
  return positionActions[name](event) as Promise<{ status?: number; data?: unknown } & object>;
}

// The order form holds a list, so it posts as JSON.
const orderBody = { positions: [{ id, version: 3 }] };

const rows: [Name, Record<string, string>, string, string, object | undefined, string][] = [
  [
    "createPosition",
    { name: "Staf", is_cross_division: "true" },
    "POST",
    "positions",
    { name: "Staf", is_cross_division: true },
    "Posisi dibuat.",
  ],
  [
    "updatePosition",
    forms.updatePosition,
    "PATCH",
    `positions/${id}`,
    { name: "Staf", is_cross_division: true, version: 3 },
    "Posisi disimpan.",
  ],
  [
    "deletePosition",
    forms.deletePosition,
    "DELETE",
    `positions/${id}`,
    undefined,
    "Posisi dihapus.",
  ],
];

describe.each(Object.keys(forms) as Name[])("%s", (name) => {
  test.each([
    [null, 401],
    [actorBody, 403],
  ])("actor %j is %i and calls nothing", async (actor, status) => {
    const { fetch } = fakeFetch({ status: 200 });
    await expect(act(name, forms[name], actor)).rejects.toMatchObject({ status });
    expect(fetch).not.toHaveBeenCalled();
  });
});

describe.each(rows)("%s", (name, form, method, path, body, text) => {
  test("calls the API once and says the result", async () => {
    const { requests } = fakeFetch(
      method === "DELETE" ? { status: 204 } : { status: 200, body: position },
    );
    const done = await act(name, form);
    expect(done).toMatchObject({ form: { message: { type: "success", text } } });
    expect(requests).toHaveLength(1);
    expect(requests[0]?.method).toBe(method);
    expect(requests[0]?.url).toBe(`http://api.test/admin/${path}`);
    const sent = await requests[0]?.text();
    expect(sent ? JSON.parse(sent) : undefined).toEqual(body);
  });
});

describe("orderPositions", () => {
  const post = () =>
    act("orderPositions", {
      // The wire format of a form with dataType json (devalue).
      __superform_json: `[{"positions":1},[2],{"id":3,"version":4},"${id}",3]`,
      __superform_id: "order-positions",
    });

  test("calls the API once with every Position and its version", async () => {
    const { requests } = fakeFetch({ status: 200, body: { items: [position] } });
    const done = await post();
    expect(done).toMatchObject({ form: { message: { text: "Urutan disimpan." } } });
    expect(await requests[0]?.json()).toEqual(orderBody);
  });

  test("a stale order keeps its code", async () => {
    fakeFetch({ status: 409, body: { code: "order_stale" } });
    const failed = await post();
    expect(failed.data).toMatchObject({
      form: {
        message: {
          code: "order_stale",
          text: "Daftar posisi sudah berubah. Muat ulang lalu susun lagi.",
        },
      },
    });
  });
});

describe("refusals", () => {
  test("a taken name is on the field", async () => {
    fakeFetch({ status: 409, body: { code: "name_taken" } });
    const failed = await act("createPosition", forms.createPosition);
    expect(failed.data).toMatchObject({
      form: { errors: { name: ["Nama ini sudah dipakai."] } },
    });
  });

  test("a stale edit says so and keeps the draft", async () => {
    fakeFetch({ status: 409, body: { code: "stale_version" } });
    const failed = await act("updatePosition", forms.updatePosition);
    expect(failed.data).toMatchObject({
      form: { data: { name: "Staf" }, message: { code: "stale_version" } },
    });
  });

  test("a used Position says so", async () => {
    fakeFetch({ status: 409, body: { code: "in_use" } });
    const failed = await act("deletePosition", forms.deletePosition);
    expect(failed.data).toMatchObject({
      form: { message: { text: "Data ini masih dipakai, jadi belum bisa dihapus." } },
    });
  });

  test("an empty name calls nothing", async () => {
    const { fetch } = fakeFetch({ status: 200 });
    const failed = await act("createPosition", { name: " " });
    expect(failed.status).toBe(400);
    expect(fetch).not.toHaveBeenCalled();
  });
});
