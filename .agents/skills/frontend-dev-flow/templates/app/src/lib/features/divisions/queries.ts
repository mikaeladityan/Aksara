import { queryOptions } from "@tanstack/svelte-query";
import { bffQuery } from "#lib/query/bff.ts";
import type { DivisionRow } from "./divisions.server.ts";
import type { DivisionSearch } from "./schema.ts";

export const divisionKeys = {
  all: ["divisions"] as const,
  list: (search: DivisionSearch) => [...divisionKeys.all, "list", search] as const,
  detail: (id: string) => [...divisionKeys.all, "detail", id] as const,
};

export const divisionListOptions = (search: DivisionSearch, fetcher?: typeof fetch) =>
  queryOptions({
    queryKey: divisionKeys.list(search),
    queryFn: bffQuery<{ items: DivisionRow[]; next_cursor: string | null }>("/bff/divisions", {
      search,
      fetcher,
    }),
  });

/** Runs while the edit form is open: a new `version` shows the notice (FD11). It pauses in a hidden tab. */
export const divisionWatchOptions = (id: string) =>
  queryOptions({
    queryKey: divisionKeys.detail(id),
    queryFn: bffQuery<DivisionRow>(`/bff/divisions/${id}`),
    refetchInterval: 60_000,
  });
