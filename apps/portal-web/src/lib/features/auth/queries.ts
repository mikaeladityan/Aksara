import { bffQuery } from "@aksara/web-core/bff";
import { queryOptions } from "@tanstack/svelte-query";
import type { SessionRow } from "./sessions.server.ts";

export const sessionKeys = {
  all: ["sessions"] as const,
  list: () => [...sessionKeys.all, "list"] as const,
};

export const sessionListOptions = (fetcher?: typeof fetch) =>
  queryOptions({
    queryKey: sessionKeys.list(),
    queryFn: bffQuery<{ items: SessionRow[] }>("/bff/sessions", { fetcher }),
  });
