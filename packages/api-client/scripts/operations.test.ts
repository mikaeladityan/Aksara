import { afterAll, expect, test } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { operationsSource } from "./operations.ts";

const enums = {
  components: {
    schemas: { Permission: { enum: ["org:read", "org:write"] }, Reference: { enum: ["position"] } },
  },
};
const op = (extra: object) => ({ responses: {}, ...extra });

const folder = mkdtempSync(join(tmpdir(), "aksara-operations-"));
afterAll(() => rmSync(folder, { recursive: true }));

async function load(paths: Parameters<typeof operationsSource>[0]["paths"]) {
  const file = join(folder, "operations.ts");
  await Bun.write(file, operationsSource({ paths, ...enums }));
  return (await import(file)) as { can: (actor: object | null, operation: string) => boolean };
}

test("can follows the key, the reference, the session, and the public gate", async () => {
  const { can } = await load({
    "/orgs": { get: op({ "x-permission": "org:read" }), post: op({ "x-permission": "org:write" }) },
    "/orgs/options": { get: op({ "x-reference": "position" }) },
    "/me": { get: op({ "x-permission": "authenticated" }) },
    "/login": { post: op({ "x-permission": "public" }) },
  });
  const actor = { permissions: ["org:read"], references: ["position"] };
  const bare = { permissions: [], references: [] };

  expect(can(actor, "GET /orgs")).toBe(true);
  expect(can(actor, "POST /orgs")).toBe(false);
  expect(can(actor, "GET /orgs/options")).toBe(true);
  expect(can(bare, "GET /orgs/options")).toBe(false);
  expect(can(bare, "GET /me")).toBe(true);
  expect(can(null, "GET /me")).toBe(false);
  expect(can(null, "GET /orgs")).toBe(false);
  expect(can(null, "POST /login")).toBe(true);
  expect(() => can(actor, "GET /unknown")).toThrow();
});

test("an operation without one known gate stops the build", () => {
  for (const operation of [
    op({}),
    op({ "x-permission": "org:read", "x-reference": "position" }),
    op({ "x-permission": "org:delete" }),
    op({ "x-reference": "division" }),
  ]) {
    expect(() => operationsSource({ paths: { "/orgs": { get: operation } }, ...enums })).toThrow(
      "GET /orgs",
    );
  }
});

test("path parameters shared by the methods are not an operation", () => {
  const source = operationsSource({
    paths: { "/orgs/{id}": { parameters: [], get: op({ "x-permission": "org:read" }) } },
    ...enums,
  });
  expect(source).toContain('"GET /orgs/{id}": "org:read"');
  expect(source).not.toContain("PARAMETERS");
});
