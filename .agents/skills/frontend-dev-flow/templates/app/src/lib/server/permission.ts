import type { RequestEvent } from "@sveltejs/kit";
import { type Operation, can } from "#lib/generated/operations.ts";
import { ApiError } from "./api-error.ts";

export async function requireActor(event: RequestEvent) {
  const actor = await event.locals.actor();
  if (!actor) throw new ApiError(401, "unauthorized");
  return actor;
}

/** First statement of every function that calls the API (FS01, FS12). */
export async function requireOperation(event: RequestEvent, operation: Operation) {
  const actor = await requireActor(event);
  if (!can(actor, operation)) throw new ApiError(403, "forbidden");
  return actor;
}
