import { sessionListOptions } from "#lib/features/auth/queries.ts";
import type { PageLoad } from "./$types";

export const load: PageLoad = async ({ parent, fetch, data }) => {
  const { queryClient } = await parent(); // also waits for the guard of the layout
  // A secondary panel: the table shows its own error state.
  await queryClient.query(sessionListOptions(fetch)).catch(() => {});
  return { ...data };
};
