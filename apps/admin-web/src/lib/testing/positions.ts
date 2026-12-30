// Rows of the Position list, for component tests.
import { PERMISSIONS } from "#lib/features/organization/permission-labels.ts";

const keys = Object.keys(PERMISSIONS);

export const writer = {
  role_id: "0197b1c2-0000-7000-8000-000000000001",
  permissions: keys,
  references: ["role"],
};
export const reader = { ...writer, permissions: keys.filter((key) => key.endsWith(":read")) };

const row = (n: number, name: string, over: object = {}) => ({
  id: `0197b1c2-0000-7000-8000-00000000001${n}`,
  name,
  rank: n as number | null,
  version: 1,
  role_count: 0,
  is_cross_division: false,
  is_system: false,
  ...over,
});

export const manager = row(2, "Manager", { role_count: 3 });
export const staff = row(3, "Staf");
export const positions = [
  row(1, "C-Level", { is_cross_division: true, role_count: 1 }),
  manager,
  staff,
  row(4, "Super Admin", { is_system: true, rank: null, role_count: 1 }),
];
