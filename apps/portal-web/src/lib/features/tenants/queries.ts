import { bffQuery } from "@aksara/web-core/bff";
import { queryOptions } from "@tanstack/svelte-query";
import type { PortalRole } from "./labels.ts";
import type { InvitationPage, MemberPage } from "./members.server.ts";
import type { Invitation, InvitationRow, OwnTenant, TenantProfile } from "./tenants.server.ts";

/** Every key of tenant data holds the Lembaga of the page, so a switch never shows the data of another one (FD05). */
export const tenantKeys = {
  all: ["tenants"] as const,
  of: (tenantId: string) => [...tenantKeys.all, tenantId] as const,
  profile: (tenantId: string) => [...tenantKeys.of(tenantId), "profile"] as const,
  members: (tenantId: string) => [...tenantKeys.of(tenantId), "members"] as const,
  /** The open invitations of the Lembaga. `invitations()` below is the list of the own ones. */
  sent: (tenantId: string) => [...tenantKeys.of(tenantId), "sent-invitations"] as const,
  /** Data of the account, not of one Lembaga. */
  mine: () => [...tenantKeys.all, "mine"] as const,
  invitations: () => [...tenantKeys.all, "invitations"] as const,
  invitation: (id: string) => [...tenantKeys.invitations(), id] as const,
};

type Page = { role?: PortalRole; cursor?: string };

/** Paged, 20 rows, 30 s (ui.md → List loading mode). */
const STALE_TIME = 30_000;

export const memberListOptions = (
  tenantId: string,
  { role, cursor }: Page,
  fetcher?: typeof fetch,
) =>
  queryOptions({
    queryKey: [...tenantKeys.members(tenantId), { role, cursor }],
    queryFn: bffQuery<MemberPage>("/bff/tenant/members", {
      search: { tenant: tenantId, role, cursor },
      fetcher,
    }),
    staleTime: STALE_TIME,
  });

export const sentInvitationOptions = (tenantId: string, { cursor }: Page, fetcher?: typeof fetch) =>
  queryOptions({
    queryKey: [...tenantKeys.sent(tenantId), { cursor }],
    queryFn: bffQuery<InvitationPage>("/bff/tenant/invitations", {
      search: { tenant: tenantId, cursor },
      fetcher,
    }),
    staleTime: STALE_TIME,
  });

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
