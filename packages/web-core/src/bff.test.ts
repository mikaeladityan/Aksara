import { expect, test, vi } from "vitest";
import { BffError, bffPost, bffQuery, toQuery } from "./bff.ts";

test("toQuery leaves out a value that is not set", () => {
  expect(toQuery({ status: "active", cursor: undefined, sort: "" })).toBe("status=active");
});

const signal = new AbortController().signal;
const answer = (body: BodyInit | null, status = 200) =>
  vi.fn<typeof fetch>(async () => new Response(body, { status }));

test("bffQuery asks for JSON and returns the data", async () => {
  const fetcher = answer('{"items":[]}');
  const query = bffQuery("/bff/sessions", { search: { a: "1" }, fetcher });
  await expect(query({ signal })).resolves.toEqual({ items: [] });
  expect(fetcher).toHaveBeenCalledExactlyOnceWith("/bff/sessions?a=1", {
    signal,
    headers: { accept: "application/json" },
  });
});

async function failure(body: string, status: number) {
  const query = bffQuery("/bff/sessions", { fetcher: answer(body, status) });
  const error = await query({ signal }).catch((cause: unknown) => cause);
  if (!(error instanceof BffError)) throw new Error("not a BffError");
  return [error.status, error.code, error.message];
}

test("an error of our server is a BffError", async () => {
  expect(await failure('{"code":"forbidden","message":"Tidak boleh."}', 403)).toEqual([
    403,
    "forbidden",
    "Tidak boleh.",
  ]);
});

test.each(["<html>", "null", '{"code":1,"message":{}}'])(
  "a body %j that is not as expected gets the defaults",
  async (body) => {
    expect(await failure(body, 502)).toEqual([502, "unknown", "Data belum bisa dimuat."]);
  },
);

test("bffPost sends the input as JSON and never in the URL", async () => {
  const fetcher = answer('{"items":[]}');
  const query = bffPost("/bff/accounts", { q: "budi", status: undefined }, { fetcher });
  await expect(query({ signal })).resolves.toEqual({ items: [] });
  expect(fetcher).toHaveBeenCalledExactlyOnceWith("/bff/accounts", {
    method: "POST",
    signal,
    headers: { accept: "application/json", "content-type": "application/json" },
    body: '{"q":"budi"}',
  });
});

test("bffPost fails like bffQuery", async () => {
  const fetcher = answer('{"code":"timeout","message":"Lama."}', 504);
  await expect(bffPost("/bff/accounts", {}, { fetcher })({ signal })).rejects.toEqual(
    new BffError(504, "timeout", "Lama."),
  );
});
