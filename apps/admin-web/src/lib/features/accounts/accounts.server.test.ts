import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { createApi } from "#lib/server/api.ts";
import { actorBody, fakeEvent, fakeFetch } from "#lib/testing/fake.ts";
import {
  createAccount,
  moveAccount,
  reactivateAccount,
  resetAccountMfa,
  resetAccountPassword,
  revokeAccountSessions,
  suspendAccount,
  unlockAccount,
  updateAccount,
} from "./accounts.server.ts";

beforeEach(() => vi.spyOn(console, "error").mockImplementation(() => {}));
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const writer = { ...actorBody, permissions: ["admin_accounts:write"] };
const id = "0197b1c2-0000-7000-8000-000000000005";
const roleId = actorBody.role.id;
const saved = { id, version: 4, status: "active" };
const answered = { ...saved, name: "Sari", email: "sari@example.test" };
// Extra input, such as a repeat field of a form, must not reach the API.
const extra = { repeat: "x" };
const reason = { reason: "rotasi" };

function event(actor: object | null) {
  const api = createApi({
    token: "t",
    requestId: "r1",
    clientIp: () => "10.0.0.9",
    userAgent: null,
  });
  return fakeEvent({ locals: { actor: async () => actor, api, requestId: "r1" } });
}

type Call = (actor: object | null, accountId?: string) => Promise<unknown>;

const account = { name: "Sari", email: "sari@example.test" };
const create = { ...account, password: "p".repeat(12), role_id: roleId };
const update = { ...account, version: 3 };
const move = { role_id: roleId, reason: "rotasi", version: 3 };
const reset = { password: "p".repeat(12), reason: "lupa" };

const calls: [string, Call, string, string, object][] = [
  ["create", (a) => createAccount(event(a), { ...create, ...extra }), "POST", "", create],
  [
    "update",
    (a, i = id) => updateAccount(event(a), i, { ...update, ...extra }),
    "PATCH",
    `/${id}`,
    update,
  ],
  [
    "move",
    (a, i = id) => moveAccount(event(a), i, { ...move, ...extra }),
    "POST",
    `/${id}/role`,
    move,
  ],
  [
    "suspend",
    (a, i = id) => suspendAccount(event(a), i, { ...reason, ...extra }),
    "POST",
    `/${id}/suspend`,
    reason,
  ],
  [
    "reactivate",
    (a, i = id) => reactivateAccount(event(a), i, reason),
    "POST",
    `/${id}/reactivate`,
    reason,
  ],
  ["unlock", (a, i = id) => unlockAccount(event(a), i, reason), "POST", `/${id}/unlock`, reason],
  [
    "password reset",
    (a, i = id) => resetAccountPassword(event(a), i, { ...reset, ...extra }),
    "POST",
    `/${id}/password-reset`,
    reset,
  ],
  [
    "MFA reset",
    (a, i = id) => resetAccountMfa(event(a), i, reason),
    "POST",
    `/${id}/mfa-reset`,
    reason,
  ],
  [
    "session revoke",
    (a, i = id) => revokeAccountSessions(event(a), i, reason),
    "POST",
    `/${id}/sessions/revoke`,
    reason,
  ],
];

describe.each(calls)("%s", (name, call, method, path, body) => {
  test.each([
    [null, 401],
    [actorBody, 403],
  ])("actor %j is %i and calls nothing", async (actor, status) => {
    const { fetch } = fakeFetch({ status: 200, body: answered });
    await expect(call(actor)).rejects.toMatchObject({ status });
    expect(fetch).not.toHaveBeenCalled();
  });

  test("sends exactly its body once and answers what the page needs", async () => {
    const { requests } = fakeFetch({ status: 200, body: answered });

    const result = await call(writer);

    // The password reset answers nothing to the caller.
    expect(result).toEqual(name === "password reset" ? undefined : saved);
    expect(requests).toHaveLength(1);
    expect(requests[0]?.method).toBe(method);
    expect(requests[0]?.url).toBe(`http://api.test/admin/accounts${path}`);
    expect(await requests[0]?.json()).toEqual(body);
  });

  test("a refusal of the API keeps its code", async () => {
    fakeFetch({ status: 409, body: { code: "own_account" } });
    await expect(call(writer)).rejects.toMatchObject({ status: 409, code: "own_account" });
  });
});

describe.each(calls.filter(([name]) => name !== "create"))("%s on a bad id", (_, call) => {
  test("is 404 without a call", async () => {
    const { fetch } = fakeFetch({ status: 200, body: answered });
    await expect(call(writer, "1")).rejects.toMatchObject({ status: 404 });
    expect(fetch).not.toHaveBeenCalled();
  });
});
