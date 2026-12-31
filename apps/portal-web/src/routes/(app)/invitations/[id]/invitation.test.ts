// The form actions of one own invitation: accept and decline (AC7, AC8, AC18).
import { QueryClient } from "@tanstack/svelte-query";
import { afterEach, describe, expect, test, vi } from "vitest";
import { publicEvent } from "#lib/testing/action.ts";
import { actorBody, fakeFetch } from "#lib/testing/fake.ts";
import { actions } from "./+page.server.ts";
import { load } from "./+page.ts";

afterEach(() => vi.unstubAllGlobals());

const ID = "0197b1c2-0000-7000-8000-0000000000dd";

function send(action: "accept" | "decline", actor: object | null = actorBody, id = ID) {
  const event = publicEvent({ url: `/invitations/${id}`, form: {}, actor });
  return Promise.resolve(actions[action]({ ...event, params: { id } } as never)); // reason: the route's own event type
}

describe.each(["accept", "decline"] as const)("%s", (action) => {
  test("answers the invitation of the address", async () => {
    const api = fakeFetch({ status: 204 });
    expect(await send(action)).toEqual({ done: action });
    expect(api.requests.map((request) => [request.method, request.url])).toEqual([
      ["POST", `http://api.test/portal/me/invitations/${ID}/${action}`],
    ]);
  });

  test("without a session it is 401 and calls nothing", async () => {
    const api = fakeFetch({ status: 204 });
    await expect(send(action, null)).rejects.toMatchObject({ status: 401 });
    expect(api.requests).toHaveLength(0);
  });

  test("an id that is no id is not found", async () => {
    const api = fakeFetch({ status: 204 });
    expect(await send(action, actorBody, "x")).toMatchObject({ status: 404 });
    expect(api.requests).toHaveLength(0);
  });

  test.each([
    [
      409,
      "invitation_ended",
      "Undangan ini sudah tidak berlaku. Minta undangan baru ke pengundang.",
    ],
    [500, "internal", "Terjadi kesalahan di server. Coba lagi."],
  ])("a %i %s shows its text", async (status, code, text) => {
    fakeFetch({ status, body: { code } });
    expect(await send(action)).toMatchObject({ status, data: { error: text, code } });
  });
});

test("accept names the limit of the Pemilik", async () => {
  fakeFetch({ status: 409, body: { code: "owner_limit" } });
  expect(await send("accept")).toMatchObject({
    status: 409,
    data: { error: "Satu akun bisa menjadi Pemilik di paling banyak 3 Lembaga." },
  });
});

describe("load", () => {
  const open = async (id: string) => {
    const fetch = vi.fn(async () => Response.json({ invitation: null }));
    const event = {
      parent: async () => ({ queryClient: new QueryClient() }),
      fetch,
      url: new URL(`http://app.test/invitations/x`),
      params: { id },
    };
    return { result: await load(event as never), fetch }; // reason: the route's own event type
  };

  test("an id of the address that is one reads the invitation", async () => {
    const { result, fetch } = await open(ID);
    expect(result).toEqual({ id: ID });
    expect(fetch).toHaveBeenCalledOnce();
  });

  test.each(["x", "../tenant?tenant=x#"])("%s sends no request (FF05)", async (id) => {
    const { result, fetch } = await open(id);
    expect(result).toEqual({ id: null });
    expect(fetch).not.toHaveBeenCalled();
  });
});
