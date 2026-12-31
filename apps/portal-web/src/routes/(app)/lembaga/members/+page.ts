import { memberListOptions, sentInvitationOptions } from "#lib/features/tenants/queries.ts";
import { memberSearch } from "#lib/features/tenants/schema.ts";
import { listError } from "#lib/query/session-end.ts";
import type { PageLoad } from "./$types";

export const load: PageLoad = async ({ url, parent, fetch, data }) => {
  const { queryClient } = await parent(); // also waits for the guard of the layout
  const search = memberSearch.parse(Object.fromEntries(url.searchParams));
  // A failed read shows in the table area, so the shell stays.
  const read =
    search.tab === "members"
      ? queryClient.query(memberListOptions(data.tenantId, search, fetch))
      : queryClient.query(sentInvitationOptions(data.tenantId, search, fetch));
  await read.catch(listError(url));
  return { ...data, search }; // without `...data` the forms of +page.server.ts are gone
};
