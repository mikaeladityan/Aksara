import { BffError } from "@aksara/web-core/bff";
import { isHttpError, isRedirect } from "@sveltejs/kit";
import { expect, test } from "vitest";
import { loginQuery, pageError } from "./session-end.ts";

const url = new URL("http://localhost/account?tab=sessions");

test("the sign-in gets the reason and the page to return to", () => {
  expect(loginQuery(url)).toBe("reason=ended&redirect=%2Faccount%3Ftab%3Dsessions");
});

function thrownBy(status: number) {
  try {
    pageError(url)(new BffError(status, "x", "Teks."));
  } catch (cause) {
    return cause;
  }
}

test("a dead session goes to the sign-in", () => {
  const thrown = thrownBy(401);
  expect(isRedirect(thrown) && thrown.location).toBe(`/login?${loginQuery(url)}`);
});

test("a refused page shows the error page", () => {
  const thrown = thrownBy(403);
  expect(isHttpError(thrown) && thrown.status).toBe(403);
});

test("a lost network passes", () => {
  const cause = new TypeError("fetch failed");
  expect(() => pageError(url)(cause)).toThrow(cause);
});
