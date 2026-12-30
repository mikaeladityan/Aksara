import type { RequestEvent } from "@sveltejs/kit";
import type { z } from "zod";
import type { Division } from "#lib/generated/api-schema.ts";
import { unwrap } from "#lib/server/api-error.ts";
import { requireOperation } from "#lib/server/permission.ts";
import type { DivisionSearch, createDivisionForm, editDivisionForm } from "./schema.ts";

/** Names each field that the browser gets (FD02). */
const toRow = ({ id, name, status, version, position_count }: Division) => ({
  id,
  name,
  status,
  version,
  position_count,
});
export type DivisionRow = ReturnType<typeof toRow>;

export async function listDivisions(event: RequestEvent, query: DivisionSearch) {
  await requireOperation(event, "GET /admin/divisions");
  const page = unwrap(await event.locals.api.GET("/admin/divisions", { params: { query } }));
  return { items: page.items.map(toRow), next_cursor: page.next_cursor };
}

export async function getDivision(event: RequestEvent, id: string) {
  await requireOperation(event, "GET /admin/divisions");
  return toRow(
    unwrap(await event.locals.api.GET("/admin/divisions/{id}", { params: { path: { id } } })),
  );
}

export async function createDivision(
  event: RequestEvent,
  body: z.infer<typeof createDivisionForm>,
) {
  await requireOperation(event, "POST /admin/divisions");
  unwrap(await event.locals.api.POST("/admin/divisions", { body }));
}

export async function editDivision(
  event: RequestEvent,
  { id, ...body }: z.infer<typeof editDivisionForm>,
) {
  await requireOperation(event, "PATCH /admin/divisions/{id}");
  unwrap(await event.locals.api.PATCH("/admin/divisions/{id}", { params: { path: { id } }, body }));
}
