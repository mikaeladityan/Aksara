import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { actorBody, fakeFetch, outcome } from "#lib/testing/fake.ts";
import { formResult, publicEvent } from "#lib/testing/action.ts";
import { actions, load } from "./+page.server.ts";

beforeEach(() => vi.spyOn(console, "error").mockImplementation(() => {}));
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const budi = { name: "Budi", email: "budi@example.test" };
const submit = (form: Record<string, string> = budi) =>
  formResult(actions.default(publicEvent({ url: "/register", form }) as never)); // reason: the route's own event type

test("registration shows the same answer for a known email (BR5, AC4)", async () => {
  // The API answers 202 with an empty body for every email.
  const { requests } = fakeFetch({ status: 202 });
  const unknown = await submit();
  const known = await submit({ name: "Budi", email: "BUDI@example.test" });

  expect(unknown.form.message).toEqual(known.form.message);
  expect(unknown.form.message).toEqual({
    type: "success",
    text: "Cek email Anda. Belum masuk? Coba lagi setelah 1 menit.",
  });
  // The typed email stays on the card.
  expect(known.form.data.email).toBe("BUDI@example.test");
  expect(requests).toHaveLength(2);
  expect(requests[0]?.url).toBe("http://api.test/portal/auth/registrations");
  expect(await requests[0]?.json()).toEqual(budi);
});

test("an invalid form calls nothing", async () => {
  const { requests } = fakeFetch({ status: 202 });
  const result = await submit({ name: "", email: "budi" });
  expect(result.status).toBe(400);
  expect(Object.keys(result.form.errors).sort()).toEqual(["email", "name"]);
  expect(requests).toHaveLength(0);
});

test.each([
  [
    { status: 429, body: { code: "rate_limited" }, headers: { "retry-after": "290" } },
    "Terlalu banyak percobaan. Coba lagi dalam 5 menit.",
  ],
  [
    { status: 503, body: { code: "service_unavailable" } },
    "Layanan masuk sedang terganggu. Coba lagi sebentar lagi.",
  ],
])("the answer %o is a form message", async (answer, text) => {
  fakeFetch(answer);
  const result = await submit();
  expect(result.status).toBe(answer.status);
  expect(result.form.message?.text).toBe(text);
});

test("a signed-in person leaves for the home page", async () => {
  const event = publicEvent({ url: "/register", actor: actorBody });
  expect(await outcome(load(event as never))).toEqual({ status: 303, location: "/" }); // reason: the route's own event type
});

describe("load", () => {
  const notice = async (search: string) => {
    const event = publicEvent({ url: `/register${search}` });
    const { result } = await outcome(load(event as never)); // reason: the route's own event type
    return (result as { notice: unknown }).notice; // reason: the load's own result type
  };

  test("explains the mail step after a Google address that Google does not own (BR28, AC27)", async () => {
    expect(await notice("?reason=google_confirm")).toEqual({
      tone: "info",
      text: "Email akun Google Anda perlu dikonfirmasi. Daftar di bawah dengan email itu, buka tautannya, lalu hubungkan Google saat masuk.",
    });
  });

  test.each(["", "?reason=ended", "?reason=<script>"])(
    "drops any other reason: %s",
    async (search) => {
      expect(await notice(search)).toBeNull();
    },
  );

  test("gives an empty form to a visitor", async () => {
    const event = publicEvent({ url: "/register" });
    const { result } = await outcome(load(event as never)); // reason: the route's own event type
    expect(result).toMatchObject({ form: { data: { name: "", email: "" } } });
  });
});
