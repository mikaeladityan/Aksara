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

test.each([
  ["/", undefined, "/login"],
  ["/account", undefined, "/login?redirect=%2Faccount"],
  ["/", "ended" as const, "/login?reason=ended"],
  ["/account", "ended" as const, "/login?reason=ended&redirect=%2Faccount"],
])("the target %s with the reason %s is %s", (target, reason, path) => {
  expect(withRedirect("/login", target, reason)).toBe(path);
});
