import { listPositions } from "#lib/features/organization/organization.server.ts";
import type { RequestHandler } from "./$types";

export const GET: RequestHandler = async (event) => Response.json(await listPositions(event));
