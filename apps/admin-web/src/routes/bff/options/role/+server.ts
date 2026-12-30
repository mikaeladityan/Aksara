import { roleOptions } from "#lib/features/organization/organization.server.ts";
import { optionsQuery } from "#lib/features/organization/schema.ts";
import { requireOperation } from "#lib/server/permission.ts";
import type { RequestHandler } from "./$types";

// A GET is allowed: the search text is a Division or a Position name, not personal data (FS11).
export const GET: RequestHandler = async (event) => {
  // The session and the key come before the query (FS01).
  await requireOperation(event, "GET /admin/roles/options");
  const query = optionsQuery.parse(Object.fromEntries(event.url.searchParams));
  return Response.json(await roleOptions(event, query));
};
