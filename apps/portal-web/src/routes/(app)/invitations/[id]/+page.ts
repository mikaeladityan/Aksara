import { z } from "zod";
import { invitationOptions } from "#lib/features/tenants/queries.ts";
import { listError } from "#lib/query/session-end.ts";
import type { PageLoad } from "./$types";

export const load: PageLoad = async ({ parent, fetch, url, params }) => {
  const { queryClient } = await parent(); // also waits for the guard of the layout
  // The address is input of the browser: what is no id never becomes a path of a request (FF05).
  const id = z.uuid().safeParse(params.id).data ?? null;
  // A failed read shows in the page, so the shell stays.
  if (id) await queryClient.query(invitationOptions(id, fetch)).catch(listError(url));
  return { id };
};
