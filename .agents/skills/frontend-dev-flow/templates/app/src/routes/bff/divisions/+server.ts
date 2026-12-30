import { listDivisions } from "#lib/features/divisions/divisions.server.ts";
import { divisionSearch } from "#lib/features/divisions/schema.ts";
import type { RequestHandler } from "./$types";

// A thrown ApiError becomes JSON with its status in handleError (hooks.server.ts).
export const GET: RequestHandler = async (event) =>
  Response.json(
    await listDivisions(event, divisionSearch.parse(Object.fromEntries(event.url.searchParams))),
  );
