import { regionOptions } from "#lib/features/tenants/tenants.server.ts";
import type { RequestHandler } from "./$types";

/** The search text is a city name, so it may go into the URL (FS11). */
export const GET: RequestHandler = async (event) =>
  Response.json(await regionOptions(event, event.url.searchParams.get("q") ?? undefined));
