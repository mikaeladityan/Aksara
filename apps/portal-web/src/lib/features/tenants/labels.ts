// The Indonesian names of the kinds and the roles, one map for every screen.
import type { components } from "@aksara/api-client";

export type TenantKind = components["schemas"]["TenantKind"];
export type PortalRole = components["schemas"]["PortalRole"];

export const KIND_LABELS: Record<TenantKind, string> = {
  school: "Sekolah",
  campus: "Kampus",
  course: "Bimbel atau kursus",
  company: "Perusahaan",
  committee: "Panitia",
  other: "Lainnya",
};

export const ROLE_LABELS: Record<PortalRole, string> = {
  owner: "Pemilik",
  admin: "Admin Lembaga",
  operator: "Operator",
  teacher: "Pengajar",
  proctor: "Pengawas",
};

export const roleNames = (roles: PortalRole[]) => roles.map((role) => ROLE_LABELS[role]).join(", ");
