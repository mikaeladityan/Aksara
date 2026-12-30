import { getAccount } from "#lib/features/accounts/accounts.server.ts";
import type { RequestHandler } from "./$types";

export const GET: RequestHandler = async (event) =>
  Response.json(await getAccount(event, event.params.id));
