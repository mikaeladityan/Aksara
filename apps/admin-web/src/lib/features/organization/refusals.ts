// Why an action is off (OR3, OR4). The API refuses the same; this text shows before the click.
import { organizationTexts } from "./messages.ts";
import { holds } from "./permissions.ts";

type Division = {
  id: string;
  parent_id?: string | null;
  status: "active" | "inactive";
  is_system: boolean;
  roles: { account_count: number }[];
};

export function hideRefusal(rows: readonly Division[], id: string) {
  const division = rows.find((row) => row.id === id);
  if (division?.is_system) return organizationTexts.system_record;
  if (rows.some((row) => row.parent_id === id && row.status === "active")) {
    return organizationTexts.has_children;
  }
  return division?.roles.some((role) => role.account_count > 0)
    ? organizationTexts.has_accounts
    : undefined;
}

export function showRefusal(rows: readonly Division[], id: string) {
  const parentId = rows.find((row) => row.id === id)?.parent_id;
  const parent = rows.find((row) => row.id === parentId);
  return parent?.status === "inactive" ? organizationTexts.inactive : undefined;
}

export function deleteDivisionRefusal(rows: readonly Division[], id: string) {
  const division = rows.find((row) => row.id === id);
  if (division?.is_system) return organizationTexts.system_record;
  const used = !!division?.roles.length || rows.some((row) => row.parent_id === id);
  return used ? organizationTexts.in_use : undefined;
}

export function deleteRoleRefusal(
  actor: Parameters<typeof holds>[0],
  accounts: number,
  keys: readonly string[],
) {
  if (accounts > 0) return "Jabatan hanya bisa dihapus bila tidak ada akun di dalamnya.";
  return keys.every((key) => holds(actor, key)) ? undefined : organizationTexts.permission_not_held;
}
