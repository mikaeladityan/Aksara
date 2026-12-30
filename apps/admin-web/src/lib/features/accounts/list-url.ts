import { toQuery } from "@aksara/web-core/bff";
import type { AccountSearch } from "./schema.ts";

/** The query string of the list. A default stays out, and a search text never enters it (FS11). */
export const accountQuery = ({ status, role_id, sort, dir, cursor }: AccountSearch) =>
  toQuery({
    status,
    role_id,
    sort: sort === "name" ? undefined : sort,
    dir: dir === "asc" ? undefined : dir,
    cursor,
  });
