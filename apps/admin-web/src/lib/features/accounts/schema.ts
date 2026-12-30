import type { components } from "@aksara/api-client";
import { z } from "zod";
import { reasonField, searchText, versionField } from "#lib/features/organization/common.ts";

export { reasonForm } from "#lib/features/organization/common.ts";

type Schemas = components["schemas"];

/** The list state in the URL. The search text is not part of it (FS11). */
export const accountSearch = z.object({
  status: z.enum(["active", "suspended"]).optional().catch(undefined),
  role_id: z.uuid().optional().catch(undefined),
  sort: z.enum(["name", "email", "created_at"]).catch("name"),
  dir: z.enum(["asc", "desc"]).catch("asc"),
  cursor: z.string().max(512).optional().catch(undefined),
});

/** The body of `POST /bff/accounts`. */
export const accountListBody = z.strictObject({
  ...accountSearch.shape,
  q: searchText.optional(),
});

const name = z.string().trim().min(1, "Isi nama.").max(120, "Nama maksimal 120 karakter.");
// The rule of the sign-in form.
const email = z
  .email("Isi email yang benar, contohnya nama@email.com.")
  .max(254, "Email maksimal 254 karakter.");
const role_id = z.uuid("Pilih Jabatan.");
const password = z
  .string()
  .min(12, "Minimal 12 karakter.")
  .max(128, "Password maksimal 128 karakter.");

export const createAccountForm = z.object({
  name,
  email,
  password,
  role_id,
}) satisfies z.ZodType<Schemas["AdminCreateAccountRequest"]>;

export const editAccountForm = z.object({
  name,
  email,
  version: versionField,
}) satisfies z.ZodType<Schemas["AdminUpdateAccountRequest"]>;

export const moveAccountForm = z.object({
  role_id,
  reason: reasonField,
  version: versionField,
}) satisfies z.ZodType<Schemas["AdminMoveAccountRequest"]>;

export const resetPasswordForm = z.object({
  password,
  reason: reasonField,
}) satisfies z.ZodType<Schemas["AdminPasswordResetRequest"]>;

export type AccountSearch = z.infer<typeof accountSearch>;
export type AccountListBody = z.infer<typeof accountListBody>;

/** "Pindahkan akun ke sini": the move, from the side of the Jabatan. */
export const moveIntoForm = moveAccountForm.extend({ account_id: z.uuid("Pilih akun.") });
