// The form and search rules that the accounts and the organization share.
import type { components } from "@aksara/api-client";
import { z } from "zod";

/** BR12a: a run of 3 letters or digits. The API refuses any other search text. */
export const isSearchable = (text: string) => /[\p{Alphabetic}\p{N}]{3}/u.test(text);

export const searchText = z
  .string()
  .trim()
  .min(3, "Ketik minimal 3 huruf atau angka.")
  .max(100, "Maksimal 100 karakter.")
  .refine(isSearchable, "Ketik minimal 3 huruf atau angka.");

export const reasonField = z
  .string()
  .trim()
  .min(3, "Isi alasan minimal 3 karakter.")
  .max(500, "Alasan maksimal 500 karakter.");

export const reasonForm = z.object({ reason: reasonField }) satisfies z.ZodType<
  components["schemas"]["AdminReasonRequest"]
>;

/** A number: a form that holds it sets `dataType: "json"`, or it arrives as text. */
export const versionField = z.number().int().min(1, "Muat ulang halaman, lalu coba lagi.");
