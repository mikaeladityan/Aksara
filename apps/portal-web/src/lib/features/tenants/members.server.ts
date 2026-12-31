import type { components } from "@aksara/api-client";
import { ApiError, unwrap, unwrapEmpty } from "@aksara/web-core/api-error";
import type { RequestEvent } from "@sveltejs/kit";
import { z } from "zod";
import { requireActor } from "#lib/server/actor.ts";
import { requireTenantCall } from "#lib/server/permission.ts";

export type MemberRow = components["schemas"]["TenantMemberDto"] & { own: boolean };
export type SentInvitation = components["schemas"]["TenantInvitationDto"];
export type MemberPage = { items: MemberRow[]; next_cursor: string | null };
export type InvitationPage = { items: SentInvitation[]; next_cursor: string | null };

const PAGE_SIZE = 20;

// `sent` is the Lembaga that the page shows (AB12). It never comes from the session.

/** The order is the day of joining: a cursor holds the last sort value, and a name must not enter the URL (FS11). */
export async function listMembers(
  event: RequestEvent,
  { role, cursor }: { role?: components["schemas"]["PortalRole"]; cursor?: string },
  sent: unknown,
): Promise<MemberPage> {
  const header = await requireTenantCall(event, "GET /portal/tenant/members", sent);
  const actor = await requireActor(event);
  const page = unwrap(
    await event.locals.api.GET("/portal/tenant/members", {
      params: { header, query: { sort: "joined_at", role, cursor, limit: PAGE_SIZE } },
    }),
  );
  return {
    items: page.items.map(({ id, name, email, roles, joined_at, version }) => ({
      id,
      name,
      email,
      roles,
      joined_at,
      version,
      own: email === actor.email,
    })),
    next_cursor: page.next_cursor ?? null,
  };
}

export async function listSentInvitations(
  event: RequestEvent,
  { cursor }: { cursor?: string },
  sent: unknown,
): Promise<InvitationPage> {
  const header = await requireTenantCall(event, "GET /portal/tenant/invitations", sent);
  const page = unwrap(
    await event.locals.api.GET("/portal/tenant/invitations", {
      params: { header, query: { sort: "expires_at", cursor, limit: PAGE_SIZE } },
    }),
  );
  return {
    items: page.items.map(({ id, email, roles, inviter_name, expires_at }) => ({
      id,
      email,
      roles,
      inviter_name,
      expires_at,
    })),
    next_cursor: page.next_cursor ?? null,
  };
}

export async function inviteMember(
  event: RequestEvent,
  {
    tenant_id,
    key,
    ...body
  }: components["schemas"]["InvitationRequest"] & { tenant_id: string; key: string },
) {
  const header = await requireTenantCall(event, "POST /portal/tenant/invitations", tenant_id);
  unwrap(
    await event.locals.api.POST("/portal/tenant/invitations", {
      params: { header: { ...header, "idempotency-key": key } },
      body,
    }),
  );
}

export async function changeRoles(
  event: RequestEvent,
  {
    tenant_id,
    id,
    ...body
  }: components["schemas"]["TenantMemberRolesRequest"] & { tenant_id: string; id: string },
) {
  const operation = "PUT /portal/tenant/members/{id}/roles";
  const header = await requireTenantCall(event, operation, tenant_id);
  unwrap(
    await event.locals.api.PUT("/portal/tenant/members/{id}/roles", {
      params: { header, path: { id } },
      body,
    }),
  );
}

export async function removeMember(
  event: RequestEvent,
  {
    tenant_id,
    id,
    ...body
  }: components["schemas"]["TenantReasonRequest"] & { tenant_id: string; id: string },
) {
  const operation = "POST /portal/tenant/members/{id}/remove";
  const header = await requireTenantCall(event, operation, tenant_id);
  unwrapEmpty(
    await event.locals.api.POST("/portal/tenant/members/{id}/remove", {
      params: { header, path: { id } },
      body,
    }),
  );
}

/** A path id that is not one never reaches the API. */
function invitationId(id: unknown) {
  const path = z.uuid().safeParse(id);
  if (!path.success) throw new ApiError(404, "not_found");
  return path.data;
}

export async function resendInvitation(
  event: RequestEvent,
  { tenant_id, id, key }: { tenant_id: unknown; id: unknown; key: unknown },
) {
  const operation = "POST /portal/tenant/invitations/{id}/resend";
  const header = await requireTenantCall(event, operation, tenant_id);
  const path = { id: invitationId(id) };
  const once = z.uuid().safeParse(key);
  if (!once.success) throw new ApiError(400, "bad_request");
  unwrapEmpty(
    await event.locals.api.POST("/portal/tenant/invitations/{id}/resend", {
      params: { header: { ...header, "idempotency-key": once.data }, path },
    }),
  );
}

export async function withdrawInvitation(
  event: RequestEvent,
  { tenant_id, id }: { tenant_id: unknown; id: unknown },
) {
  const operation = "POST /portal/tenant/invitations/{id}/withdraw";
  const header = await requireTenantCall(event, operation, tenant_id);
  unwrapEmpty(
    await event.locals.api.POST("/portal/tenant/invitations/{id}/withdraw", {
      params: { header, path: { id: invitationId(id) } },
    }),
  );
}
