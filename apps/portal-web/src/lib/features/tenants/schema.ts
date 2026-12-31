import type { components } from "@aksara/api-client";
import { z } from "zod";
import { KIND_LABELS, type TenantKind } from "./labels.ts";

type Body<Name extends keyof components["schemas"]> = components["schemas"][Name];

/**
 * Every form of a tenant page extends this. `tenant_id` is the Lembaga that the page shows, filled when the page makes
 * the form. It goes to the API as X-Expected-Tenant (AB12). A missing value ends in the text of tenant_changed.
 */
export const tenantForm = z.object({ tenant_id: z.string() });

/** The body of PUT /bff/active-tenant. */
export const switchTenant = z.object({ tenant_id: z.uuid() });

export const KINDS = Object.keys(KIND_LABELS) as [TenantKind, ...TenantKind[]]; // reason: the map is not empty

const createFields = z.object({
  name: z
    .string()
    .trim()
    .min(3, "Isi nama, minimal 3 karakter.")
    .max(100, "Maksimal 100 karakter."),
  kind: z.enum(KINDS, { error: "Pilih jenis Lembaga." }),
  city_code: z.string().min(1, "Pilih kota."),
}) satisfies z.ZodType<Body<"CreateTenantRequest">>;

/** `key` is the Idempotency-Key: one for each form instance (FS09). It goes into a header, not into the body. */
export const createTenantForm = createFields.extend({ key: z.uuid() });

/** A new form picks no kind for the person. Without this, Superforms takes the first one. */
export const createDefaults = { kind: "" as TenantKind }; // reason: empty until the person picks

export const reopenTenant = z.object({ id: z.uuid() });

/** `version` is the one that the person read (BR24). The form sends JSON, so it stays a number. */
export const editTenantForm = tenantForm.extend({
  name: createFields.shape.name,
  kind: createFields.shape.kind,
  city_code: createFields.shape.city_code,
  version: z.number().int(),
}) satisfies z.ZodType<Body<"UpdateTenantRequest">>;

export const editDefaults = { kind: "" as TenantKind }; // reason: the sheet fills it from the profile

export const closeTenantForm = tenantForm.extend({
  name: z.string().trim().min(1, "Ketik nama Lembaga.").max(200, "Maksimal 200 karakter."),
  reason: z
    .string()
    .trim()
    .min(5, "Isi alasan minimal 5 karakter.")
    .max(500, "Maksimal 500 karakter.")
    // An audit row holds no name and no address (S28).
    .refine((text) => !text.includes("@"), "Hapus email dari alasan."),
}) satisfies z.ZodType<Body<"TenantCloseRequest">>;
