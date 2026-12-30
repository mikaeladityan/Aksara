import { expect, test } from "vitest";
import { safeRedirect } from "./safe-redirect.ts";

test.each([
  ["/divisions?status=active", "/divisions?status=active"],
  ["https://evil.test", "/divisions"],
  ["//evil.test", "/divisions"],
  ["/\\evil.test", "/divisions"],
  ["//[", "/divisions"],
  ["/\t/evil.test", "/divisions"],
  ["/.//evil.test", "/divisions"],
  ["/x/..//evil.test", "/divisions"],
  ["/%2e//evil.test", "/divisions"],
  ["javascript:alert(1)", "/divisions"],
  [null, "/divisions"],
])("%s goes to %s", (target, expected) => {
  expect(safeRedirect(target)).toBe(expected);
});
