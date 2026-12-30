import type { Division } from "#lib/generated/api-schema.ts";

export const DIVISION_STATUS = { active: "Aktif", inactive: "Nonaktif" } satisfies Record<
  Division["status"],
  string
>;
