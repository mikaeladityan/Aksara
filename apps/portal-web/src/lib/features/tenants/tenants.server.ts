import type { components } from "@aksara/api-client";
import { ApiError, unwrap, unwrapEmpty } from "@aksara/web-core/api-error";
import type { RequestEvent } from "@sveltejs/kit";
import { z } from "zod";
import { requireOperation, requireTenantCall } from "#lib/server/permission.ts";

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

export async function updateTenant(
  event: RequestEvent,
  { tenant_id, ...body }: components["schemas"]["UpdateTenantRequest"] & { tenant_id: string },
) {
  const header = await requireTenantCall(event, "PATCH /portal/tenant", tenant_id);
  unwrap(await event.locals.api.PATCH("/portal/tenant", { params: { header }, body }));
}

export async function closeTenant(
  event: RequestEvent,
  { tenant_id, ...body }: components["schemas"]["TenantCloseRequest"] & { tenant_id: string },
) {
  const header = await requireTenantCall(event, "POST /portal/tenant/close", tenant_id);
  unwrapEmpty(await event.locals.api.POST("/portal/tenant/close", { params: { header }, body }));
}

/** The own Lembaga for the home page. */
export async function listOwnTenants(event: RequestEvent) {
  await requireOperation(event, "GET /portal/me/tenants");
  const { items } = unwrap(await event.locals.api.GET("/portal/me/tenants"));
  return {
    items: items.map(({ id, name, kind, city, roles, status, delete_after }) => ({
      id,
      name,
      kind,
      city,
      roles,
      status,
      delete_after: delete_after ?? null,
    })),
  };
}

export type OwnTenant = Awaited<ReturnType<typeof listOwnTenants>>["items"][number];

const DAY_MS = 86_400_000;

export async function listInvitations(event: RequestEvent) {
  await requireOperation(event, "GET /portal/me/invitations");
  const { items } = unwrap(await event.locals.api.GET("/portal/me/invitations"));
  return {
    // Counted here: the server and the browser render the same number (FD08).
    items: items.map(({ id, tenant_name, roles, expires_at }) => ({
      id,
      tenant_name,
      roles,
      days_left: Math.max(1, Math.ceil((Date.parse(expires_at) - Date.now()) / DAY_MS)),
    })),
  };
}

export type InvitationRow = Awaited<ReturnType<typeof listInvitations>>["items"][number];

export type Invitation = components["schemas"]["MyInvitationDetailDto"];

/** An ended, a foreign, and an unknown invitation are one answer: the page shows one text for them (BR11). */
export async function getInvitation(event: RequestEvent, id: unknown) {
  await requireOperation(event, "GET /portal/me/invitations/{id}");
  const path = z.uuid().safeParse(id);
  if (!path.success) return { invitation: null };
  try {
    const found = unwrap(
      await event.locals.api.GET("/portal/me/invitations/{id}", {
        params: { path: { id: path.data } },
      }),
    );
    const { tenant_name, kind, city, inviter_name, roles, expires_at } = found;
    return {
      invitation: { id: found.id, tenant_name, kind, city, inviter_name, roles, expires_at },
    };
  } catch (cause) {
    if (cause instanceof ApiError && cause.status === 404) return { invitation: null };
    throw cause;
  }
}

export async function createTenant(
  event: RequestEvent,
  { key, ...body }: components["schemas"]["CreateTenantRequest"] & { key: string },
) {
  await requireOperation(event, "POST /portal/tenants");
  unwrap(
    await event.locals.api.POST("/portal/tenants", {
      params: { header: { "idempotency-key": key } },
      body,
    }),
  );
}

export async function reopenTenant(event: RequestEvent, id: string) {
  await requireOperation(event, "POST /portal/me/tenants/{id}/reopen");
  unwrapEmpty(
    await event.locals.api.POST("/portal/me/tenants/{id}/reopen", { params: { path: { id } } }),
  );
}

export async function answerInvitation(
  event: RequestEvent,
  id: unknown,
  answer: "accept" | "decline",
) {
  const operation = `POST /portal/me/invitations/{id}/${answer}` as const;
  await requireOperation(event, operation);
  const path = z.uuid().safeParse(id);
  if (!path.success) throw new ApiError(404, "not_found");
  unwrapEmpty(
    await event.locals.api.POST(`/portal/me/invitations/{id}/${answer}`, {
      params: { path: { id: path.data } },
    }),
  );
}

export async function regionOptions(event: RequestEvent, q: string | undefined) {
  await requireOperation(event, "GET /portal/regions/options");
  // No city has such a name, and the API refuses it (FF05).
  if (q !== undefined && q.length > 100) return { items: [] };
  const { items } = unwrap(
    await event.locals.api.GET("/portal/regions/options", { params: { query: { q } } }),
  );
  return { items };
}
