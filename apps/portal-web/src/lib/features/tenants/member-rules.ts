// What a person may do with a member or an invitation (ui.md → Permission matrix). UX only: the API checks again.
import type { PortalRole } from "./labels.ts";
import { ROLE_LABELS } from "./labels.ts";

/** A Pemilik and an Admin Lembaga are reached and given by a Pemilik only (BR5). */
const HIGH: readonly PortalRole[] = ["owner", "admin"];

export const reachable = (roles: readonly PortalRole[], canHigh: boolean) =>
  canHigh || !roles.some((role) => HIGH.includes(role));

export const assignableRoles = (canHigh: boolean) =>
  (Object.keys(ROLE_LABELS) as PortalRole[]).filter((role) => reachable([role], canHigh)); // reason: the keys of the map
