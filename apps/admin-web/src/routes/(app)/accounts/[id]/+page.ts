import { accountDetailOptions } from "#lib/features/accounts/queries.ts";
import { pageError } from "#lib/query/session-end.ts";
import type { PageLoad } from "./$types";

export const load: PageLoad = async ({ params, url, parent, fetch, data }) => {
  const { queryClient } = await parent(); // also waits for the guard of the layout
  await queryClient.query(accountDetailOptions(params.id, fetch)).catch(pageError(url));
  return { ...data, id: params.id }; // without `...data` the forms of +page.server.ts are gone
};
