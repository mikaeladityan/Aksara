import { invitationListOptions, ownTenantsOptions } from "#lib/features/tenants/queries.ts";
import { listError } from "#lib/query/session-end.ts";
import type { PageLoad } from "./$types";

export const load: PageLoad = async ({ parent, fetch, url, data }) => {
  const { queryClient } = await parent(); // also waits for the guard of the layout
  // Two regions: each shows its own error state.
  await Promise.all([
    queryClient.query(ownTenantsOptions(fetch)).catch(listError(url)),
    queryClient.query(invitationListOptions(fetch)).catch(listError(url)),
  ]);
  return { ...data };
};
