import { bffQuery } from "@aksara/web-core/bff";
import { queryOptions } from "@tanstack/svelte-query";
import type { TenantProfile } from "./tenants.server.ts";

/** Every key of tenant data holds the Lembaga of the page, so a switch never shows the data of another one (FD05). */
export const tenantKeys = {
  all: ["tenants"] as const,
  of: (tenantId: string) => [...tenantKeys.all, tenantId] as const,
  profile: (tenantId: string) => [...tenantKeys.of(tenantId), "profile"] as const,
};

/** `tenant` is the Lembaga of the page. The BFF sends it on as X-Expected-Tenant (AB12). */
export const tenantProfileOptions = (tenantId: string, fetcher?: typeof fetch) =>
  queryOptions({
    queryKey: tenantKeys.profile(tenantId),
    queryFn: bffQuery<TenantProfile>("/bff/tenant", { search: { tenant: tenantId }, fetcher }),
  });
