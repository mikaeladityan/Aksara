import { expect, test } from "vitest";
import { actorBody, cookieJar, fakeEvent } from "#lib/testing/fake.ts";
import { POST } from "./+server.ts";

function post(
  body: string,
  actor: object | null = actorBody,
  headers: Record<string, string> = { origin: "http://localhost" },
) {
  const cookies = cookieJar();
  const event = fakeEvent({
    url: "http://localhost/bff/preferences",
    cookies,
    headers,
    body,
    locals: { actor: async () => actor },
  });
  return { cookies, done: Promise.resolve(POST(event as never)) }; // reason: the route's own event type
}

test("without a session it answers 401 and writes nothing", async () => {
  const { cookies, done } = post('{"theme":"dark"}', null);
  await expect(done).rejects.toMatchObject({ status: 401 });
  expect(cookies.written).toEqual([]);
});

// SvelteKit checks the origin of a form post only, not of a JSON post (FS07).
test.each<[string, Record<string, string>]>([
  ["a foreign", { origin: "http://evil.test" }],
  ["a null", { origin: "null" }],
  ["a missing", {}],
])("%s Origin answers 403 and writes nothing", async (_name, headers) => {
  const { cookies, done } = post('{"theme":"dark"}', actorBody, headers);
  await expect(done).rejects.toMatchObject({ status: 403 });
  expect(cookies.written).toEqual([]);
});

test.each(["not json", '{"theme":"blue"}', '{"sidebar":1}', "[]"])(
  "the body %s answers 400 and writes nothing",
  async (body) => {
    const { cookies, done } = post(body);
    await expect(done).rejects.toMatchObject({ status: 400 });
    expect(cookies.written).toEqual([]);
  },
);

test("writes the cookies and answers 204", async () => {
  const { cookies, done } = post('{"theme":"dark","sidebar":"open"}');
  expect((await done).status).toBe(204);
  expect(cookies.written.map(({ name, value }) => [name, value])).toEqual([
    ["theme", "dark"],
    ["sidebar", "open"],
  ]);
});
