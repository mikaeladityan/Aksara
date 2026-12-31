import type { components } from "@aksara/api-client";
import { ApiError } from "@aksara/web-core/api-error";
import type { RequestEvent } from "@sveltejs/kit";

/** The answer of `GET /portal/me`. */
export type Actor = components["schemas"]["PortalMeDto"];

/** First statement of every handler and action that needs a session (FS01). The Portal has no permission keys. */
export async function requireActor(event: RequestEvent) {
  const actor = await event.locals.actor();
  if (!actor) throw new ApiError(401, "unauthorized");
  return actor;
}
