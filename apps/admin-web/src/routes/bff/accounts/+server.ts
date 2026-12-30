import { listAccounts } from "#lib/features/accounts/accounts.server.ts";
import { accountListBody } from "#lib/features/accounts/schema.ts";
import { requireOperation } from "#lib/server/permission.ts";
import type { RequestHandler } from "./$types";

// A POST although it only reads: the search text stays out of the URL (FS11).
export const POST: RequestHandler = async (event) => {
  // The session and the key come before the body (FS01).
  await requireOperation(event, "GET /admin/accounts");
  const body: unknown = await event.request.json().catch(() => undefined);
  return Response.json(await listAccounts(event, accountListBody.parse(body)));
};
