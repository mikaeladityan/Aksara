import { ApiError, unwrapEmpty } from "@aksara/web-core/api-error";
import { switchTenant } from "#lib/features/tenants/schema.ts";
import { requireOperation } from "#lib/server/permission.ts";
import type { RequestHandler } from "./$types";

/** The one request that names a Lembaga. The API checks the membership. */
export const PUT: RequestHandler = async (event) => {
  await requireOperation(event, "PUT /portal/me/active-tenant");
  // SvelteKit checks the origin of a form post only, not of a JSON one (FS07).
  if (event.request.headers.get("origin") !== event.url.origin) {
    throw new ApiError(403, "forbidden");
  }
  const body = switchTenant.safeParse(await event.request.json().catch(() => null));
  if (!body.success) throw new ApiError(400, "bad_request");
  unwrapEmpty(await event.locals.api.PUT("/portal/me/active-tenant", { body: body.data }));
  return new Response(null, { status: 204 });
};
