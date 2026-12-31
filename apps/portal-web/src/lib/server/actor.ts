import type { components } from "@aksara/api-client";
import { ApiError } from "@aksara/web-core/api-error";
import type { RequestEvent } from "@sveltejs/kit";

/** The answer of `GET /portal/me`. */
export type Actor = components["schemas"]["PortalMeDto"];

/** The answer of `GET /portal/me/tenants`: the own Lembaga, the active one, and its keys. */
export type TenantList = components["schemas"]["MyTenantList"];

/** First statement of every handler and action that needs a session (FS01). Keys belong to a Lembaga: see permission.ts. */
export async function requireActor(event: RequestEvent) {
  const actor = await event.locals.actor();
  if (!actor) throw new ApiError(401, "unauthorized");
  return actor;
}
