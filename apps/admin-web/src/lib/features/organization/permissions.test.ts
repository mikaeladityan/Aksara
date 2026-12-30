import { expect, test } from "vitest";
import { holds } from "./permissions.ts";

const R = "admin_org:read";
const W = "admin_org:write";

test.each([
  [{ permissions: [R], all_permissions: false }, R, true],
  [{ permissions: [R], all_permissions: false }, W, false],
  [{ permissions: [], all_permissions: true }, W, true],
])("%j %s -> %s", (actor, key, expected) => {
  expect(holds(actor, key)).toBe(expected);
});
