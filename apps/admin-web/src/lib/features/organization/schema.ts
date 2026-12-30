import type { components } from "@aksara/api-client";
import { z } from "zod";
import { reasonField, searchText, versionField } from "./common.ts";

export { reasonForm } from "./common.ts";

type Schemas = components["schemas"];

const openSheet = z.uuid().optional().catch(undefined);

/** The URL of /organization: the tab and the open sheet. A search text is not part of it (FS11). */
export const organizationSearch = z.object({
  tab: z.enum(["chart", "positions"]).catch("chart"),
  division: openSheet,
  role: openSheet,
});

const MAX_IDS = 20;
const isIdList = (text: string) => {
  const ids = text.split(",");
  return ids.length <= MAX_IDS && ids.every((id) => z.uuid().safeParse(id).success);
};

/** The query of `GET /bff/options/role`: a search text, or the ids of stored choices. */
export const optionsQuery = z
  .strictObject({ q: searchText.optional(), ids: z.string().refine(isIdList).optional() })
  .refine(({ q, ids }) => q === undefined || ids === undefined);

const name = z.string().trim().min(1, "Isi nama.").max(100, "Nama maksimal 100 karakter.");
/** Null is a top Division. */
const parent_id = z.uuid("Pilih Induk.").nullable().default(null);

export const createDivisionForm = z.object({ name, parent_id }) satisfies z.ZodType<
  Schemas["AdminCreateDivisionRequest"]
>;

/** A form with a number or a null sets `dataType: "json"`. */
export const updateDivisionForm = z.object({
  name,
  parent_id,
  version: versionField,
}) satisfies z.ZodType<Schemas["AdminUpdateDivisionRequest"]>;

export const positionForm = z.object({
  name,
  is_cross_division: z.boolean().default(false),
}) satisfies z.ZodType<Schemas["AdminCreatePositionRequest"]>;

export const updatePositionForm = z.object({
  name,
  is_cross_division: z.boolean(),
  version: versionField,
}) satisfies z.ZodType<Schemas["AdminUpdatePositionRequest"]>;

/** Every normal Position once, the first is rank 1 (OR7). */
export const positionOrderForm = z.object({
  positions: z.array(z.object({ id: z.uuid(), version: versionField })).max(100),
}) satisfies z.ZodType<Schemas["AdminPositionOrderRequest"]>;

export const roleForm = z.object({
  division_id: z.uuid("Pilih Divisi."),
  position_id: z.uuid("Pilih Posisi."),
}) satisfies z.ZodType<Schemas["AdminCreateRoleRequest"]>;

export const permissionForm = z.object({
  permissions: z.array(z.string().max(100)).max(64),
  reason: reasonField,
  version: versionField,
}) satisfies z.ZodType<Schemas["AdminSetPermissionsRequest"]>;

// The page of the organization has no id in its path: these forms name their record.
const id = z.uuid();

export const editPositionForm = updatePositionForm.extend({ id });
export const deletePositionForm = z.object({ id });
export const setPermissionsForm = permissionForm.extend({ id });

export type OrganizationSearch = z.infer<typeof organizationSearch>;
export type OptionsQuery = z.infer<typeof optionsQuery>;

/** A new Posisi and then its Jabatan in the Division. */
export const newPositionRoleForm = z.object({
  division_id: z.uuid("Pilih Divisi."),
  name,
});

/** A confirmed delete sends no field: the id is in the action. */
export const confirmForm = z.object({});
