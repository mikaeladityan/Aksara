import { expect, test } from "vitest";
import { safeRedirect } from "./safe-redirect.ts";

test.each([
  ["/account?tab=sessions", "/account?tab=sessions"],
  ["https://evil.test", "/"],
  ["//evil.test", "/"],
  ["/\\evil.test", "/"],
  ["/\t/evil.test", "/"],
  ["/.//evil.test", "/"],
  ["/x/..//evil.test", "/"],
  ["/%2e//evil.test", "/"],
  ["javascript:alert(1)", "/"],
  ["//[", "/"],
  ["/\\[", "/"],
  [null, "/"],
])("%s goes to %s", (target, expected) => {
  expect(safeRedirect(target, "/")).toBe(expected);
});
