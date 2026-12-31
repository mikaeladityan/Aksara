import { invitationOptions } from "#lib/features/tenants/queries.ts";
import { listError } from "#lib/query/session-end.ts";
import type { PageLoad } from "./$types";

export const load: PageLoad = async ({ parent, fetch, url, params }) => {
  const { queryClient } = await parent(); // also waits for the guard of the layout
  // A failed read shows in the page, so the shell stays.
  await queryClient.query(invitationOptions(params.id, fetch)).catch(listError(url));
  return { id: params.id };
};
