// The data of the permission dialog, for component tests.
import { PERMISSIONS } from "#lib/features/organization/permission-labels.ts";

export const keys = Object.keys(PERMISSIONS);
const [accountRead = "", accountWrite = "", orgRead = "", orgWrite = ""] = keys;
export const K = { accountRead, accountWrite, orgRead, orgWrite };

export const roleId = "0197b1c2-0000-7000-8000-000000000021";
export const otherRoleId = "0197b1c2-0000-7000-8000-000000000022";

export const actor = { role_id: otherRoleId, permissions: keys, references: ["role"] };

export const role = {
  id: roleId,
  division: { id: "d1", name: "Dukungan Pelanggan", status: "active" },
  position: {
    id: "p1",
    name: "Kepala Unit",
    rank: 3,
    is_cross_division: false,
    is_system: false,
  },
  permissions: [accountRead, orgRead],
  account_count: 1,
  version: 3,
};

export const source = {
  ...role,
  id: otherRoleId,
  division: { id: "d2", name: "Keuangan", status: "active" },
  position: { ...role.position, name: "Manager" },
  permissions: [accountRead, accountWrite],
};

export const registry = {
  groups: [
    { module: "admin_accounts", keys: [accountRead, accountWrite] },
    { module: "admin_org", keys: [orgRead, orgWrite] },
  ],
};

const actions = ["read", "write", "export", "import", "publish", "void"];
/** Twelve modules of six permissions: the size that the layout must hold. */
export const bigRegistry = {
  groups: Array.from({ length: 12 }, (_, index) => {
    const module = `modul_${String(index + 1).padStart(2, "0")}`;
    return { module, keys: actions.map((action) => `${module}:${action}`) };
  }),
};
