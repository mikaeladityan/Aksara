import { organizationOptions } from "#lib/features/organization/queries.ts";
import { organizationSearch } from "#lib/features/organization/schema.ts";
import { listError } from "#lib/query/session-end.ts";
import type { PageLoad } from "./$types";

export const load: PageLoad = async ({ url, parent, fetch, data }) => {
  const { queryClient } = await parent(); // also waits for the guard of the layout
  const search = organizationSearch.parse(Object.fromEntries(url.searchParams));
  if (search.tab === "chart") {
    await queryClient.query(organizationOptions(fetch)).catch(listError(url));
  }
  return { ...data, search }; // without `...data` the forms of +page.server.ts are gone
};
