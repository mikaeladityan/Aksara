import { expect, test } from "vitest";
import { redirectTarget, withRedirect } from "./redirect.ts";

test.each([
  ["?redirect=%2Faccount", "/account"],
  ["?redirect=%2F%2Fevil.test", "/"],
  ["?redirect=https%3A%2F%2Fevil.test", "/"],
  ["", "/"],
])("%s returns to %s", (search, expected) => {
  expect(redirectTarget(new URL(`http://localhost/login${search}`))).toBe(expected);
});

test("keeps only a target that is not the home page", () => {
  expect(withRedirect("/setup", "/")).toBe("/setup");
  expect(withRedirect("/setup", "/account")).toBe("/setup?redirect=%2Faccount");
  expect(withRedirect("/login", "/", "expired")).toBe("/login?reason=expired");
  expect(withRedirect("/login", "/account", "expired")).toBe(
    "/login?reason=expired&redirect=%2Faccount",
  );
});
