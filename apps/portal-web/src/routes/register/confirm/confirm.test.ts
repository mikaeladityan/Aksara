import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { fakeFetch, outcome } from "#lib/testing/fake.ts";
import { formResult, publicEvent } from "#lib/testing/action.ts";
import { actions, load } from "./+page.server.ts";

beforeEach(() => vi.spyOn(console, "error").mockImplementation(() => {}));
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const draft = { status: 200, body: { name: "Budi", email: "budi@example.test" } };
const password = "a long password of budi";
const open = (url = "/register/confirm?token=t1") => outcome(load(publicEvent({ url }) as never)); // reason: the route's own event type
const submit = (form: Record<string, string> = {}) =>
  actions.default(
    publicEvent({
      url: "/register/confirm?token=t1",
      form: { name: "Budi S", password, repeat_password: password, ...form },
    }) as never, // reason: the route's own event type
  );

test("the load reads the draft with the token in the body (BR13)", async () => {
  const { requests } = fakeFetch(draft);
  const { result } = await open();
  expect(result).toMatchObject({
    dead: false,
    email: "budi@example.test",
    form: { data: { name: "Budi", password: "" } },
  });
  expect(requests.map((r) => `${r.method} ${r.url}`)).toEqual([
    "POST http://api.test/portal/auth/registrations/open",
  ]);
  expect(await requests[0]?.json()).toEqual({ token: "t1" });
});

test.each([400, 404, 422])("an API %i is a dead link (AC2, AC3)", async (status) => {
  fakeFetch({ status, body: { code: "link_invalid" } });
  expect((await open()).result).toMatchObject({ dead: true });
});

test("a link without a token is dead and calls nothing", async () => {
  const { requests } = fakeFetch(draft);
  expect((await open("/register/confirm")).result).toMatchObject({ dead: true });
  expect(requests).toHaveLength(0);
});

test.each([429, 500, 503])("an API %i is the error view", async (status) => {
  fakeFetch({ status, body: {} });
  await expect(open()).rejects.toMatchObject({ status });
});

test("a saved password goes to the sign-in (AC1)", async () => {
  const { requests } = fakeFetch({ status: 204 });
  expect(await outcome(submit())).toEqual({ status: 303, location: "/login?reason=confirmed" });
  expect(await requests[0]?.json()).toEqual({ token: "t1", name: "Budi S", password });
});

test("a used link says that it ended", async () => {
  fakeFetch({ status: 404, body: { code: "link_invalid" } });
  const result = await formResult(submit());
  expect(result.form.message?.code).toBe("link_invalid");
});

// The API names the field `new_password` also on this route, so the code decides.
test.each(["password", "new_password"])(
  "a common password shows on the password field (path %s)",
  async (path) => {
    fakeFetch({
      status: 422,
      body: {
        code: "validation_failed",
        details: [{ path, code: "password_too_common", message: "too common" }],
      },
    });
    const result = await formResult(submit());
    expect(result.status).toBe(422);
    expect(result.form.errors.password).toEqual([
      "Password ini terlalu umum atau mirip nama dan email Anda.",
    ]);
    expect([result.form.data.password, result.form.data.repeat_password]).toEqual(["", ""]);
  },
);

test("an invalid form calls nothing and keeps no password", async () => {
  const { requests } = fakeFetch({ status: 204 });
  const result = await formResult(submit({ repeat_password: "another long password" }));
  expect(result.form.errors.repeat_password).toEqual(["Password tidak sama."]);
  expect(result.form.data.password).toBe("");
  expect(requests).toHaveLength(0);
});
