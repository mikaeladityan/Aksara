import { listSessions } from "#lib/features/auth/sessions.server.ts";
import type { RequestHandler } from "./$types";

// A thrown ApiError becomes JSON with its status in handleError (hooks.server.ts).
export const GET: RequestHandler = async (event) => Response.json(await listSessions(event));
