import { accountListOptions } from "#lib/features/accounts/queries.ts";
import { accountSearch } from "#lib/features/accounts/schema.ts";
import { listError } from "#lib/query/session-end.ts";
import type { PageLoad } from "./$types";

export const load: PageLoad = async ({ url, parent, fetch, data }) => {
  const { queryClient } = await parent(); // also waits for the guard of the layout
  const search = accountSearch.parse(Object.fromEntries(url.searchParams));
  await queryClient.query(accountListOptions(search, fetch)).catch(listError(url));
  return { ...data, search }; // without `...data` the form of +page.server.ts is gone
};
