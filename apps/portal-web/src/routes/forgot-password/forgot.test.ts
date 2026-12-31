import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { actorBody, fakeFetch, outcome } from "#lib/testing/fake.ts";
import { formResult, publicEvent } from "#lib/testing/action.ts";
import { actions, load } from "./+page.server.ts";

beforeEach(() => vi.spyOn(console, "error").mockImplementation(() => {}));
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const submit = (email: string) =>
  formResult(
    actions.default(publicEvent({ url: "/forgot-password", form: { email } }) as never), // reason: the route's own event type
  );

test("the answer is the same for a known and an unknown email (BR11, AC9)", async () => {
  const { requests } = fakeFetch({ status: 202 });
  const known = await submit("budi@example.test");
  const unknown = await submit("nobody@example.test");

  expect(known.form.message).toEqual(unknown.form.message);
  expect(known.form.message?.text).toBe("Cek email Anda. Belum masuk? Coba lagi setelah 1 menit.");
  expect(unknown.form.data.email).toBe("nobody@example.test");
  expect(requests[0]?.url).toBe("http://api.test/portal/auth/password-resets");
  expect(await requests[0]?.json()).toEqual({ email: "budi@example.test" });
});

test("a 503 is a form message", async () => {
  fakeFetch({ status: 503, body: { code: "service_unavailable" } });
  const result = await submit("budi@example.test");
  expect(result.form.message?.text).toBe(
    "Layanan masuk sedang terganggu. Coba lagi sebentar lagi.",
  );
});

test("a signed-in person can ask too", async () => {
  const event = publicEvent({ url: "/forgot-password", actor: actorBody });
  const { result } = await outcome(load(event as never)); // reason: the route's own event type
  expect(result).toMatchObject({ form: { data: { email: "" } } });
});
