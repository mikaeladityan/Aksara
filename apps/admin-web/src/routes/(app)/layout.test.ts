import { describe, expect, test } from "vitest";
import { actorBody, cookieJar, fakeEvent, outcome } from "#lib/testing/fake.ts";
import { load } from "./+layout.server.ts";

function open(
  path: string,
  { actor = actorBody as object | null, cookie = "", cookies = cookieJar() } = {},
) {
  const event = fakeEvent({
    url: `http://localhost${path}`,
    cookies,
    headers: cookie ? { cookie } : {},
    locals: { actor: async () => actor },
  });
  return outcome<unknown>(load(event as never)); // reason: the route's own event type
}

describe("guard", () => {
  test.each([
    ["/", "/login"],
    ["/account?tab=1", "/login?redirect=%2Faccount%3Ftab%3D1"],
  ])("a stranger on %s goes to %s", async (path, location) => {
    expect(await open(path, { actor: null })).toEqual({ status: 303, location });
  });

  // BR24: the cookie was there and the API refused it, so a session has ended.
  test.each([
    ["/", "/login?reason=ended"],
    ["/account", "/login?reason=ended&redirect=%2Faccount"],
  ])("a dead session on %s goes to %s", async (path, location) => {
    const cookie = "__Host-admin-session=dead";
    expect(await open(path, { actor: null, cookie })).toEqual({ status: 303, location });
  });

  test.each([[{ password_reset_required: true }], [{ mfa_enrolled: false }]])(
    "a due step goes to the setup: %o",
    async (due) => {
      expect(await open("/account", { actor: { ...actorBody, ...due } })).toEqual({
        status: 303,
        location: "/setup?redirect=%2Faccount",
      });
    },
  );

  test("gives the page only the fields that it shows", async () => {
    const { result } = await open("/", { cookies: cookieJar({ sidebar: "collapsed" }) });
    expect(result).toEqual({
      actor: {
        id: actorBody.id,
        name: "Budi",
        email: "budi@example.test",
        division: "Ops",
        position: "Admin",
        role_id: actorBody.role.id,
        permissions: [],
        references: [],
      },
      sidebar: "collapsed",
    });
  });
});
