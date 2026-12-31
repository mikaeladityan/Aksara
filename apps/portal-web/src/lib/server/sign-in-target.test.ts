import { afterEach, expect, test, vi } from "vitest";
import { publicEvent } from "#lib/testing/action.ts";
import { fakeFetch } from "#lib/testing/fake.ts";
import { tenantList } from "#lib/testing/tenants.ts";
import { TENANT_HOME } from "#lib/navigation.ts";
import { signInTarget, startPage } from "./sign-in-target.ts";

afterEach(() => vi.unstubAllGlobals());
const event = () => publicEvent({ url: "/login" });

test("a person with an active Lembaga starts at its page, everybody else at home", () => {
  expect(startPage(tenantList().active, "/lembaga")).toBe("/lembaga");
  expect(startPage(null, "/lembaga")).toBe("/");
});

test("asks for the Lembaga with the token of the new session", async () => {
  const api = fakeFetch({ status: 200, body: tenantList() });
  expect(await signInTarget(event(), "new-token", "/")).toBe(TENANT_HOME);
  expect(api.requests.map((request) => request.url)).toEqual(["http://api.test/portal/me/tenants"]);
  expect(api.requests[0]?.headers.get("authorization")).toBe("Bearer new-token");
});

test("a redirect target wins, without a call", async () => {
  const api = fakeFetch({ status: 200, body: tenantList() });
  expect(await signInTarget(event(), "new-token", "/account")).toBe("/account");
  expect(api.requests).toHaveLength(0);
});

test("a failed call never stops a sign-in", async () => {
  fakeFetch({ status: 503, body: { code: "service_unavailable" } });
  expect(await signInTarget(event(), "new-token", "/")).toBe("/");
});
