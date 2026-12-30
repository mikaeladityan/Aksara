// Here, not in a feature: it names keys of two features, and a feature never imports in a circle (FA03).
import { accountKeys } from "#lib/features/accounts/queries.ts";
import {
  optionKeys,
  organizationKeys,
  positionKeys,
  roleKeys,
} from "#lib/features/organization/queries.ts";

/** What a change of a Division, a Position, or a Role refreshes: `refresh(...structureKeys)`. */
export const structureKeys = [
  organizationKeys.all,
  positionKeys.all,
  roleKeys.all,
  optionKeys.kind("role"),
  accountKeys.all,
] as const;
