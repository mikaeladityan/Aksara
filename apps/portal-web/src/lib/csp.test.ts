import { expect, test } from "vitest";
import { CSP } from "./csp.ts";

test("a form may go to this site and to the Google sign-in only (N4)", () => {
  expect(CSP.directives["form-action"]).toEqual(["self", "https://accounts.google.com"]);
});

test("nothing loads that is not named", () => {
  expect(CSP.mode).toBe("nonce");
  expect(CSP.directives["default-src"]).toEqual(["none"]);
  expect(CSP.directives["script-src"]).toEqual(["self"]);
  expect(CSP.directives["frame-ancestors"]).toEqual(["none"]);
  expect(CSP.directives["base-uri"]).toEqual(["none"]);
});
