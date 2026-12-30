// The rows and blank forms of the component tests of the chart.
import { superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import type { ChartDivision } from "../organization.server.ts";
import { PERMISSIONS } from "../permission-labels.ts";
import * as schema from "../schema.ts";

const uuid = (n: number) => `0197b1c2-0000-7000-8000-${String(n).padStart(12, "0")}`;
export const ids = {
  top: uuid(1),
  ops: uuid(2),
  idle: uuid(3),
  hidden: uuid(4),
  manager: uuid(5),
  staff: uuid(6),
  role: uuid(7),
  account: uuid(8),
};

const position = (id: string, name: string, rank: number) => ({
  id,
  name,
  rank,
  is_cross_division: false,
  is_system: false,
});

const division = (
  id: string,
  parent_id: string | null,
  name: string,
  extra: Partial<ChartDivision> = {},
): ChartDivision => ({
  id,
  parent_id,
  name,
  status: "active",
  is_system: false,
  version: 2,
  roles: [],
  ...extra,
});

export const role = {
  id: ids.role,
  position: position(ids.manager, "Manager", 1),
  permission_count: 1,
  account_count: 0,
  version: 1,
};

export const divisions = [
  division(ids.top, null, "Direksi"),
  division(ids.ops, ids.top, "Operasional", { roles: [role] }),
  division(ids.idle, ids.top, "Gudang"),
  division(ids.hidden, ids.top, "Lama", { status: "inactive" }),
];

export const positions = [
  { ...position(ids.manager, "Manager", 1), version: 1, role_count: 1 },
  { ...position(ids.staff, "Staf", 2), version: 1, role_count: 0 },
];

/** Every key, read from the labels: a key is written by hand in one place only (FS12). */
export const writer = { permissions: Object.keys(PERMISSIONS), all_permissions: false };

export const forms = async () => ({
  createForm: await superValidate(zod4(schema.createDivisionForm)),
  renameForm: await superValidate(zod4(schema.updateDivisionForm)),
  reasonForm: await superValidate(zod4(schema.reasonForm)),
  confirmForm: await superValidate(zod4(schema.confirmForm)),
  roleForm: await superValidate(zod4(schema.roleForm)),
  positionRoleForm: await superValidate(zod4(schema.newPositionRoleForm)),
});
