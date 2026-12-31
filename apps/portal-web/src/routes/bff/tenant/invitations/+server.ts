import { listSentInvitations } from "#lib/features/tenants/members.server.ts";
import { memberSearch } from "#lib/features/tenants/schema.ts";
import type { RequestHandler } from "./$types";

/** `tenant` is the Lembaga that the page shows. It is in the query key too (FD05). */
export const GET: RequestHandler = async (event) => {
  const { tenant, ...search } = Object.fromEntries(event.url.searchParams);
  return Response.json(await listSentInvitations(event, memberSearch.parse(search), tenant));
};
