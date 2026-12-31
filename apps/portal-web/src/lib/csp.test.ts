import { expect, test } from "vitest";
import { cspFor } from "./csp.ts";
import { GOOGLE_ORIGIN_DEFAULT } from "./google-origin.ts";

const CSP = cspFor(GOOGLE_ORIGIN_DEFAULT);

test("a form may go to this site and to the Google sign-in only (N4)", () => {
  expect(CSP.directives["form-action"]).toEqual(["self", "https://accounts.google.com"]);
});

test("the Google address is the setting, as an origin", () => {
  expect(cspFor("http://127.0.0.1:4010/").directives["form-action"]).toEqual([
    "self",
    "http://127.0.0.1:4010",
  ]);
});

test("nothing loads that is not named", () => {
  expect(CSP.mode).toBe("nonce");
  expect(CSP.directives["default-src"]).toEqual(["none"]);
  expect(CSP.directives["script-src"]).toEqual(["self"]);
  expect(CSP.directives["frame-ancestors"]).toEqual(["none"]);
  expect(CSP.directives["base-uri"]).toEqual(["none"]);
});
