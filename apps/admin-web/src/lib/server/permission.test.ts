import { expect, test } from "vitest";
import { actorBody, fakeEvent } from "#lib/testing/fake.ts";
import { requireActor, requireOperation } from "./permission.ts";

const withActor = (actor: object | null) => fakeEvent({ locals: { actor: async () => actor } });
const code = (promise: Promise<unknown>) =>
  promise.then(
    () => null,
    (cause: { status: number; code: string }) => [cause.status, cause.code],
  );

test("no session is 401", async () => {
  expect(await code(requireActor(withActor(null)))).toEqual([401, "unauthorized"]);
  expect(await code(requireOperation(withActor(null), "GET /admin/accounts"))).toEqual([
    401,
    "unauthorized",
  ]);
});

test("a session without the key is 403", async () => {
  const event = withActor(actorBody);
  expect(await code(requireOperation(event, "GET /admin/accounts"))).toEqual([403, "forbidden"]);
});

test("the key opens the operation", async () => {
  const event = withActor({ ...actorBody, permissions: ["admin_accounts:read"] });
  await expect(requireOperation(event, "GET /admin/accounts")).resolves.toMatchObject({
    name: "Budi",
  });
});
