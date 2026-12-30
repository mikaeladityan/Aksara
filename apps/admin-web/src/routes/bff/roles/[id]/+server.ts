import { getRole } from "#lib/features/organization/organization.server.ts";
import type { RequestHandler } from "./$types";

export const GET: RequestHandler = async (event) =>
  Response.json(await getRole(event, event.params.id));
