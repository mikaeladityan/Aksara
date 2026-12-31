import { afterEach, expect, test, vi } from "vitest";
import { TENANT_B } from "#lib/testing/tenants.ts";
import { switchTenant } from "./switch-tenant.ts";

afterEach(() => vi.unstubAllGlobals());

function answer(status: number, body?: object) {
  const fetch = vi.fn<typeof globalThis.fetch>(
    async () => new Response(body ? JSON.stringify(body) : null, { status }),
  );
  vi.stubGlobal("fetch", fetch);
  return fetch;
}

test("a switch asks the BFF, then opens the page of the Lembaga", async () => {
  const fetch = answer(204);
  const changed = vi.fn(async () => {});
  expect(await switchTenant(TENANT_B, changed)).toBeNull();
  expect(fetch.mock.calls[0]?.[0]).toBe("/bff/active-tenant");
  expect(fetch.mock.calls[0]?.[1]).toMatchObject({
    method: "PUT",
    body: JSON.stringify({ tenant_id: TENANT_B }),
  });
  expect(changed).toHaveBeenCalledWith("/lembaga");
});

test("a Lembaga that is gone loads the list again, at home, and says why", async () => {
  answer(404, { code: "not_a_member", message: "Lembaga ini sudah tidak bisa Anda buka." });
  const changed = vi.fn(async () => {});
  expect(await switchTenant(TENANT_B, changed)).toBe("Lembaga ini sudah tidak bisa Anda buka.");
  expect(changed).toHaveBeenCalledWith("/");
});

test.each([
  ["a server error", () => answer(500, { code: "internal", message: "Teks." }), "Teks."],
  [
    "a lost network",
    () => vi.stubGlobal("fetch", vi.fn().mockRejectedValue(new TypeError("x"))),
    "Lembaga belum bisa diganti. Coba lagi.",
  ],
])("%s keeps the page and the cache", async (_name, fail, text) => {
  fail();
  const changed = vi.fn(async () => {});
  expect(await switchTenant(TENANT_B, changed)).toBe(text);
  expect(changed).not.toHaveBeenCalled();
});
