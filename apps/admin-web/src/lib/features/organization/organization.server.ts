// One function per operation of admin-organization api.md. Each returns named fields only (FD02).
import type { components } from "@aksara/api-client";
import { unwrap, unwrapEmpty } from "@aksara/web-core/api-error";
import type { RequestEvent } from "@sveltejs/kit";
import type { z } from "zod";
import { requireOperation } from "#lib/server/permission.ts";
import { requireId } from "./require-id.server.ts";
import type {
  createDivisionForm,
  OptionsQuery,
  permissionForm,
  positionForm,
  positionOrderForm,
  reasonForm,
  roleForm,
  updateDivisionForm,
  updatePositionForm,
} from "./schema.ts";

type Schemas = components["schemas"];
type Reason = z.infer<typeof reasonForm>;

const positionRef = (position: Schemas["AdminRolePosition"]) => ({
  id: position.id,
  name: position.name,
  rank: position.rank ?? null,
  is_cross_division: position.is_cross_division,
  is_system: position.is_system,
});

const chartRole = (role: Schemas["AdminChartRole"]) => ({
  id: role.id,
  position: positionRef(role.position),
  permission_count: role.permission_count,
  account_count: role.account_count,
  version: role.version,
});

const chartDivision = (division: Schemas["AdminChartDivision"]) => ({
  id: division.id,
  parent_id: division.parent_id ?? null,
  name: division.name,
  status: division.status,
  is_system: division.is_system,
  version: division.version,
  roles: division.roles.map(chartRole),
});

const positionRow = (position: Schemas["AdminPositionDto"]) => ({
  ...positionRef(position),
  version: position.version,
  role_count: position.role_count,
});

const roleDetail = (role: Schemas["AdminRoleDetailDto"]) => ({
  id: role.id,
  division: { id: role.division.id, name: role.division.name, status: role.division.status },
  position: positionRef(role.position),
  permissions: role.permissions,
  account_count: role.account_count,
  version: role.version,
});

/** What a page needs after a change. */
const savedDivision = ({ id, version, status }: Schemas["AdminDivisionDto"]) => ({
  id,
  version,
  status,
});
const saved = ({ id, version }: { id: string; version: number }) => ({ id, version });

const option = ({ id, label, hint }: Schemas["OptionDto"]) => ({ id, label, hint: hint ?? null });

export async function getOrganization(event: RequestEvent) {
  await requireOperation(event, "GET /admin/organization");
  const { divisions } = unwrap(await event.locals.api.GET("/admin/organization"));
  return { divisions: divisions.map(chartDivision) };
}

export async function listPositions(event: RequestEvent) {
  await requireOperation(event, "GET /admin/positions");
  const { items } = unwrap(await event.locals.api.GET("/admin/positions"));
  return { items: items.map(positionRow) };
}

export async function getRole(event: RequestEvent, id: string) {
  await requireOperation(event, "GET /admin/roles/{id}");
  requireId(id);
  return roleDetail(
    unwrap(await event.locals.api.GET("/admin/roles/{id}", { params: { path: { id } } })),
  );
}

export async function listPermissions(event: RequestEvent) {
  await requireOperation(event, "GET /admin/permissions");
  const { groups } = unwrap(await event.locals.api.GET("/admin/permissions"));
  return { groups: groups.map(({ module, keys }) => ({ module, keys })) };
}

export async function roleOptions(event: RequestEvent, query: OptionsQuery) {
  await requireOperation(event, "GET /admin/roles/options");
  const answer = await event.locals.api.GET("/admin/roles/options", { params: { query } });
  return { items: unwrap(answer).items.map(option) };
}

export async function createDivision(
  event: RequestEvent,
  { name, parent_id }: z.infer<typeof createDivisionForm>,
) {
  await requireOperation(event, "POST /admin/divisions");
  const body = { name, parent_id };
  return savedDivision(unwrap(await event.locals.api.POST("/admin/divisions", { body })));
}

export async function updateDivision(
  event: RequestEvent,
  id: string,
  { name, parent_id, version }: z.infer<typeof updateDivisionForm>,
) {
  await requireOperation(event, "PATCH /admin/divisions/{id}");
  requireId(id);
  const answer = await event.locals.api.PATCH("/admin/divisions/{id}", {
    params: { path: { id } },
    body: { name, parent_id, version },
  });
  return savedDivision(unwrap(answer));
}

export async function hideDivision(event: RequestEvent, id: string, { reason }: Reason) {
  await requireOperation(event, "POST /admin/divisions/{id}/hide");
  requireId(id);
  const answer = await event.locals.api.POST("/admin/divisions/{id}/hide", {
    params: { path: { id } },
    body: { reason },
  });
  return savedDivision(unwrap(answer));
}

export async function showDivision(event: RequestEvent, id: string, { reason }: Reason) {
  await requireOperation(event, "POST /admin/divisions/{id}/show");
  requireId(id);
  const answer = await event.locals.api.POST("/admin/divisions/{id}/show", {
    params: { path: { id } },
    body: { reason },
  });
  return savedDivision(unwrap(answer));
}

export async function deleteDivision(event: RequestEvent, id: string): Promise<void> {
  await requireOperation(event, "DELETE /admin/divisions/{id}");
  requireId(id);
  unwrapEmpty(await event.locals.api.DELETE("/admin/divisions/{id}", { params: { path: { id } } }));
}

export async function createPosition(
  event: RequestEvent,
  { name, is_cross_division }: z.infer<typeof positionForm>,
) {
  await requireOperation(event, "POST /admin/positions");
  const body = { name, is_cross_division };
  return saved(unwrap(await event.locals.api.POST("/admin/positions", { body })));
}

export async function updatePosition(
  event: RequestEvent,
  id: string,
  { name, is_cross_division, version }: z.infer<typeof updatePositionForm>,
) {
  await requireOperation(event, "PATCH /admin/positions/{id}");
  requireId(id);
  const answer = await event.locals.api.PATCH("/admin/positions/{id}", {
    params: { path: { id } },
    body: { name, is_cross_division, version },
  });
  return saved(unwrap(answer));
}

/** The whole order of the normal Positions; the answer is read again through the list. */
export async function orderPositions(
  event: RequestEvent,
  { positions }: z.infer<typeof positionOrderForm>,
): Promise<void> {
  await requireOperation(event, "PUT /admin/positions/order");
  const body = { positions };
  unwrap(await event.locals.api.PUT("/admin/positions/order", { body }));
}

export async function deletePosition(event: RequestEvent, id: string): Promise<void> {
  await requireOperation(event, "DELETE /admin/positions/{id}");
  requireId(id);
  unwrapEmpty(await event.locals.api.DELETE("/admin/positions/{id}", { params: { path: { id } } }));
}

export async function createRole(
  event: RequestEvent,
  { division_id, position_id }: z.infer<typeof roleForm>,
) {
  await requireOperation(event, "POST /admin/roles");
  const body = { division_id, position_id };
  return saved(unwrap(await event.locals.api.POST("/admin/roles", { body })));
}

export async function setRolePermissions(
  event: RequestEvent,
  id: string,
  { permissions, reason, version }: z.infer<typeof permissionForm>,
) {
  await requireOperation(event, "PUT /admin/roles/{id}/permissions");
  requireId(id);
  const answer = await event.locals.api.PUT("/admin/roles/{id}/permissions", {
    params: { path: { id } },
    body: { permissions, reason, version },
  });
  return saved(unwrap(answer));
}

export async function deleteRole(event: RequestEvent, id: string): Promise<void> {
  await requireOperation(event, "DELETE /admin/roles/{id}");
  requireId(id);
  unwrapEmpty(await event.locals.api.DELETE("/admin/roles/{id}", { params: { path: { id } } }));
}

export type Organization = Awaited<ReturnType<typeof getOrganization>>;
export type ChartDivision = Organization["divisions"][number];
export type ChartRole = ChartDivision["roles"][number];
export type PositionList = Awaited<ReturnType<typeof listPositions>>;
export type PositionRow = PositionList["items"][number];
export type RoleDetail = Awaited<ReturnType<typeof getRole>>;
export type PermissionRegistry = Awaited<ReturnType<typeof listPermissions>>;
export type Option = ReturnType<typeof option>;
