import { getInvitation } from "#lib/features/tenants/tenants.server.ts";
import type { RequestHandler } from "./$types";

export const GET: RequestHandler = async (event) =>
  Response.json(await getInvitation(event, event.params.id));
