import { unwrap, unwrapEmpty } from "@aksara/web-core/api-error";
import type { RequestEvent } from "@sveltejs/kit";
import { requireTenantCall } from "#lib/server/permission.ts";

// `sent` is the Lembaga that the page shows (AB12). It never comes from the session.

export async function getProfile(event: RequestEvent, sent: unknown) {
  const header = await requireTenantCall(event, "GET /portal/tenant", sent);
  const tenant = unwrap(await event.locals.api.GET("/portal/tenant", { params: { header } }));
  const { id, name, kind, city, city_code, roles, status, created_at, version } = tenant;
  return { id, name, kind, city, city_code, roles, status, created_at, version };
}

export type TenantProfile = Awaited<ReturnType<typeof getProfile>>;

export async function leaveTenant(event: RequestEvent, sent: unknown) {
  const header = await requireTenantCall(event, "POST /portal/tenant/leave", sent);
  unwrapEmpty(await event.locals.api.POST("/portal/tenant/leave", { params: { header } }));
}
