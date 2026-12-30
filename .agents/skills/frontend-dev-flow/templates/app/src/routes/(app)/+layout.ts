import { useAccount } from "#lib/query/client.ts";
import type { LayoutLoad } from "./$types";

export const load: LayoutLoad = async ({ parent, data }) => {
  const { queryClient } = await parent();
  useAccount(queryClient, data.actor.id);
  return data;
};
