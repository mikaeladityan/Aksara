import { pageError } from "#lib/query/bff.ts";
import { divisionListOptions } from "#lib/features/divisions/queries.ts";
import { divisionSearch } from "#lib/features/divisions/schema.ts";
import type { PageLoad } from "./$types";

// Runs on the server for the first page and in the browser after it.
export const load: PageLoad = async ({ url, parent, fetch, data }) => {
  const { queryClient } = await parent(); // also waits for the guard of the layout
  const search = divisionSearch.parse(Object.fromEntries(url.searchParams));
  await queryClient.query(divisionListOptions(search, fetch)).catch(pageError(url));
  return { ...data, search }; // without `...data` the forms of +page.server.ts are gone
};
