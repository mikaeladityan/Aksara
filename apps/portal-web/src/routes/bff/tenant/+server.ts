import { getProfile } from "#lib/features/tenants/tenants.server.ts";
import type { RequestHandler } from "./$types";

/** `tenant` is the Lembaga that the page shows. It is in the query key too (FD05). */
export const GET: RequestHandler = async (event) =>
  Response.json(await getProfile(event, event.url.searchParams.get("tenant")));
