import { toQuery } from "@aksara/web-core/bff";
import type { MemberSearch } from "./schema.ts";

/** The query string of the members page. A default stays out. */
export const membersQuery = ({ tab, role, cursor }: MemberSearch) =>
  toQuery({ tab: tab === "members" ? undefined : tab, role, cursor });
