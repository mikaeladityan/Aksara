import { useAccount } from "#lib/query/client.ts";
import type { PageLoad } from "./$types";

/** Nobody is signed in here: the memory of the tab keeps no data of the last person. */
export const load: PageLoad = async ({ parent, data }) => {
  const { queryClient } = await parent();
  useAccount(queryClient, undefined);
  return data;
};
