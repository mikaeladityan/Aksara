import { can, type Operation } from "@aksara/api-client";
import { ApiError } from "@aksara/web-core/api-error";
import { redirect, type RequestEvent } from "@sveltejs/kit";
import { z } from "zod";
import { requireActor } from "#lib/server/actor.ts";

/** The Portal has no key without an active Lembaga, and no reference. */
const NO_KEYS = { permissions: [], references: [] };

/** The keys of the active Lembaga open a keyed operation (FS12). `can` passes every other one for a session. */
export async function requireOperation(event: RequestEvent, operation: Operation) {
  const actor = await requireActor(event);
  if (can(NO_KEYS, operation)) return actor;
  const permissions = (await event.locals.tenants())?.active?.permissions ?? [];
  if (!can({ permissions, references: [] }, operation)) throw new ApiError(403, "forbidden");
  return actor;
}

/** For the load of a page of the active Lembaga. Without one the home page opens. Never in /bff/*. */
export async function requireTenant(event: RequestEvent) {
  await requireActor(event);
  const active = (await event.locals.tenants())?.active;
  if (!active) redirect(303, "/");
  return active;
}

/**
 * First statement of every call to a path under /portal/tenant. `sent` is the Lembaga that the page shows: it comes
 * with the form or the /bff request, never from the session, because another tab can move the session (AB12). Gives
 * the header of the call. The API refuses a value that is not the active Lembaga.
 */
export async function requireTenantCall(event: RequestEvent, operation: Operation, sent: unknown) {
  await requireActor(event);
  const page = z.uuid().safeParse(sent);
  if (!page.success) throw new ApiError(409, "tenant_changed");
  if (!can(NO_KEYS, operation)) {
    const active = (await event.locals.tenants())?.active;
    if (!active) throw new ApiError(409, "no_active_tenant");
    // The keys of another Lembaga say nothing about this page.
    if (active.id !== page.data) throw new ApiError(409, "tenant_changed");
    await requireOperation(event, operation);
  }
  return { "x-expected-tenant": page.data };
}
