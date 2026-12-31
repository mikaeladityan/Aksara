import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { fakeFetch, outcome } from "#lib/testing/fake.ts";
import { formResult, publicEvent } from "#lib/testing/action.ts";
import { actions, load } from "./+page.server.ts";

beforeEach(() => vi.spyOn(console, "error").mockImplementation(() => {}));
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const password = "a long password of budi";
const open = (url = "/reset-password?token=t2") => outcome(load(publicEvent({ url }) as never)); // reason: the route's own event type
const submit = () =>
  actions.default(
    publicEvent({
      url: "/reset-password?token=t2",
      form: { password, repeat_password: password },
    }) as never, // reason: the route's own event type
  );

test("the load only checks the token (BR13)", async () => {
  const { requests } = fakeFetch({ status: 204 });
  expect((await open()).result).toMatchObject({ dead: false });
  expect(requests.map((r) => `${r.method} ${r.url}`)).toEqual([
    "POST http://api.test/portal/auth/password-resets/open",
  ]);
  expect(await requests[0]?.json()).toEqual({ token: "t2" });
});

test("a used or replaced link is dead (AC10)", async () => {
  fakeFetch({ status: 404, body: { code: "link_invalid" } });
  expect((await open()).result).toMatchObject({ dead: true });
});

test("a 503 on the load is the error view", async () => {
  fakeFetch({ status: 503, body: {} });
  await expect(open()).rejects.toMatchObject({ status: 503 });
});

test("a saved password goes to the sign-in (AC11, AC12)", async () => {
  const { requests } = fakeFetch({ status: 204 });
  expect(await outcome(submit())).toEqual({ status: 303, location: "/login?reason=reset" });
  expect(await requests[0]?.json()).toEqual({ token: "t2", password });
});

test("a second save is refused (AC11)", async () => {
  fakeFetch({ status: 404, body: { code: "link_invalid" } });
  const result = await formResult(submit());
  expect(result.form.message?.code).toBe("link_invalid");
});
