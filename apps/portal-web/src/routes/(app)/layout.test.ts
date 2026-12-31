import { expect, test } from "vitest";
import { actorBody, cookieJar, fakeEvent, outcome } from "#lib/testing/fake.ts";
import { load } from "./+layout.server.ts";

function open(url: string, actor: object | null, headers: Record<string, string> = {}) {
  const event = fakeEvent({
    url: `http://localhost${url}`,
    cookies: cookieJar(),
    headers,
    locals: { actor: async () => actor },
  });
  return outcome(load(event as never)); // reason: the route's own event type
}

test("nobody goes to the sign-in without a notice", async () => {
  expect(await open("/", null)).toEqual({ status: 303, location: "/login" });
});

test("a session that ended says so and keeps the page", async () => {
  const cookie = "__Host-portal-session=old";
  expect(await open("/account?x=1", null, { cookie })).toEqual({
    status: 303,
    location: "/login?reason=ended&redirect=%2Faccount%3Fx%3D1",
  });
});

test("the page gets the id, the name, the email, and the sidebar only (FD02)", async () => {
  expect((await open("/", actorBody)).result).toEqual({
    actor: { id: actorBody.id, name: "Budi", email: "budi@example.test" },
    sidebar: "open",
  });
});
