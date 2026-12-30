import { bffPost, bffQuery } from "@aksara/web-core/bff";
import { queryOptions } from "@tanstack/svelte-query";
import type { AccountDetail, AccountPage } from "./accounts.server.ts";
import type { AccountListBody } from "./schema.ts";

export const accountKeys = {
  all: ["accounts"] as const,
  list: (search: AccountListBody) => [...accountKeys.all, "list", search] as const,
  detail: (id: string) => [...accountKeys.all, "detail", id] as const,
};

export const accountListOptions = (search: AccountListBody, fetcher?: typeof fetch) =>
  queryOptions({
    queryKey: accountKeys.list(search),
    queryFn: bffPost<AccountPage>("/bff/accounts", search, { fetcher }),
  });

export const accountDetailOptions = (id: string, fetcher?: typeof fetch) =>
  queryOptions({
    queryKey: accountKeys.detail(id),
    queryFn: bffQuery<AccountDetail>(`/bff/accounts/${id}`, { fetcher }),
  });
