import { expect, test } from "vitest";
import { redirectTarget, withRedirect } from "./redirect.ts";

test.each([
  ["", "/"],
  ["?redirect=%2Faccount", "/account"],
  ["?redirect=%2F%2Fevil.test", "/"],
  ["?redirect=https%3A%2F%2Fevil.test", "/"],
])("%s returns to %s (FS04)", (search, target) => {
  expect(redirectTarget(new URL(`http://localhost/login${search}`))).toBe(target);
});

// The return page rides in the Google flow cookie, and a browser drops a cookie that is too large.
test.each([
  [`/${"a".repeat(499)}`, `/${"a".repeat(499)}`],
  [`/${"a".repeat(500)}`, "/"],
  [`/${"é".repeat(100)}`, "/"],
])("a return page above 500 characters is the home page: %s", (page, target) => {
  expect(
    redirectTarget(new URL(`http://localhost/login?redirect=${encodeURIComponent(page)}`)),
  ).toBe(target);
});

test.each([
  ["/", undefined, "/login"],
  ["/account", undefined, "/login?redirect=%2Faccount"],
  ["/", "ended" as const, "/login?reason=ended"],
  ["/account", "ended" as const, "/login?reason=ended&redirect=%2Faccount"],
])("the target %s with the reason %s is %s", (target, reason, path) => {
  expect(withRedirect("/login", target, reason)).toBe(path);
});
