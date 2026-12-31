import { expect, test, vi } from "vitest";
import { TENANT_A, TENANT_B } from "#lib/testing/tenants.ts";
import { tenantKeys, tenantProfileOptions } from "./queries.ts";

test("the data of one Lembaga never answers for another (FD05)", () => {
  expect(tenantKeys.profile(TENANT_A)).toEqual(["tenants", TENANT_A, "profile"]);
  expect(tenantProfileOptions(TENANT_B).queryKey).toEqual(tenantKeys.profile(TENANT_B));
});

test("the read names the Lembaga of the page", async () => {
  const fetcher = vi.fn<typeof fetch>(async () => new Response("{}"));
  const { queryFn } = tenantProfileOptions(TENANT_A, fetcher);
  await (queryFn as (context: { signal: AbortSignal }) => Promise<unknown>)({
    signal: new AbortController().signal,
  }); // reason: the query function reads only the signal
  expect(fetcher.mock.calls[0]?.[0]).toBe(`/bff/tenant?tenant=${TENANT_A}`);
});
