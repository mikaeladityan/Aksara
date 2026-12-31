import { bffQuery } from "@aksara/web-core/bff";
import { queryOptions } from "@tanstack/svelte-query";
import type { Invitation, InvitationRow, OwnTenant, TenantProfile } from "./tenants.server.ts";

/** Every key of tenant data holds the Lembaga of the page, so a switch never shows the data of another one (FD05). */
export const tenantKeys = {
  all: ["tenants"] as const,
  of: (tenantId: string) => [...tenantKeys.all, tenantId] as const,
  profile: (tenantId: string) => [...tenantKeys.of(tenantId), "profile"] as const,
  /** Data of the account, not of one Lembaga. */
  mine: () => [...tenantKeys.all, "mine"] as const,
  invitations: () => [...tenantKeys.all, "invitations"] as const,
  invitation: (id: string) => [...tenantKeys.invitations(), id] as const,
};

/** The layout data with the names of the switcher depends on this (`invalidate` after a rename). */
export const TENANT_NAMES = "portal:tenants";

/** `tenant` is the Lembaga of the page. The BFF sends it on as X-Expected-Tenant (AB12). */
export const tenantProfileOptions = (tenantId: string, fetcher?: typeof fetch) =>
  queryOptions({
    queryKey: tenantKeys.profile(tenantId),
    queryFn: bffQuery<TenantProfile>("/bff/tenant", { search: { tenant: tenantId }, fetcher }),
  });

export const ownTenantsOptions = (fetcher?: typeof fetch) =>
  queryOptions({
    queryKey: tenantKeys.mine(),
    queryFn: bffQuery<{ items: OwnTenant[] }>("/bff/tenants", { fetcher }),
  });

export const invitationListOptions = (fetcher?: typeof fetch) =>
  queryOptions({
    queryKey: tenantKeys.invitations(),
    queryFn: bffQuery<{ items: InvitationRow[] }>("/bff/invitations", { fetcher }),
  });

export const invitationOptions = (id: string, fetcher?: typeof fetch) =>
  queryOptions({
    queryKey: tenantKeys.invitation(id),
    queryFn: bffQuery<{ invitation: Invitation | null }>(`/bff/invitations/${id}`, { fetcher }),
  });

/** The `search` of the city combobox. A combobox drops a late answer itself. */
export async function regionChoices(q?: string) {
  const query = bffQuery<{ items: { id: string; label: string; hint: string }[] }>("/bff/regions", {
    search: { q },
  });
  return (await query({ signal: new AbortController().signal })).items;
}
