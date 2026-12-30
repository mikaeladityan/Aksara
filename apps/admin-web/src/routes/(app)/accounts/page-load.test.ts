import { QueryClient } from "@tanstack/svelte-query";
import { describe, expect, test } from "vitest";
import { load } from "./+page.ts";

function run(status: number) {
  const fetcher = async () =>
    new Response(JSON.stringify({ code: "x", message: "y" }), {
      status,
      headers: { "content-type": "application/json" },
    });
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return load({
    url: new URL("http://localhost/accounts"),
    parent: async () => ({ queryClient }),
    fetch: fetcher as typeof fetch,
    data: {},
  } as never) as Promise<object>; // reason: the route's own event type
}

describe("a failed list read", () => {
  test("a dead session goes to the sign-in", async () => {
    await expect(run(401)).rejects.toMatchObject({ status: 303 });
  });

  test("a refusal ends the page", async () => {
    await expect(run(403)).rejects.toMatchObject({ status: 403 });
  });

  test.each([500, 504])("a %i stays on the page: the table area says it", async (status) => {
    await expect(run(status)).resolves.toMatchObject({ search: { sort: "name" } });
  });
});
