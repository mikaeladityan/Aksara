import { z } from "zod";
import type { CreateDivision } from "#lib/generated/api-schema.ts";

const name = z.string().trim().min(1, "Isi nama divisi.").max(100, "Maksimal 100 karakter.");

export const createDivisionForm = z.object({ name }) satisfies z.ZodType<CreateDivision>;
/** An edit sends the version that it read (D12). */
export const editDivisionForm = z.object({ id: z.uuid(), name, version: z.number().int().min(1) });

/** List state of the URL. A wrong value falls back; it never breaks the page (FD04). */
export const divisionSearch = z.object({
  status: z.enum(["active", "inactive"]).optional().catch(undefined),
  sort: z.enum(["name", "-name", "created_at", "-created_at"]).catch("name"),
  cursor: z.string().max(500).optional().catch(undefined),
});
export type DivisionSearch = z.infer<typeof divisionSearch>;
