import { bffQuery } from "@aksara/web-core/bff";
import { queryOptions } from "@tanstack/svelte-query";
import { browser } from "$app/env";
import type {
  Option,
  Organization,
  PermissionRegistry,
  PositionList,
  RoleDetail,
} from "./organization.server.ts";

type OptionKind = "role";

export const organizationKeys = { all: ["organization"] as const };
export const positionKeys = { all: ["positions"] as const };
export const roleKeys = {
  all: ["roles"] as const,
  detail: (id: string) => [...roleKeys.all, "detail", id] as const,
};
export const permissionKeys = { all: ["permissions"] as const };
export const optionKeys = { kind: (kind: OptionKind) => ["options", kind] as const };

export const organizationOptions = (fetcher?: typeof fetch) =>
  queryOptions({
    queryKey: organizationKeys.all,
    queryFn: bffQuery<Organization>("/bff/organization", { fetcher }),
  });

export const positionListOptions = (fetcher?: typeof fetch) =>
  queryOptions({
    queryKey: positionKeys.all,
    queryFn: bffQuery<PositionList>("/bff/positions", { fetcher }),
  });

export const roleOptions = (id: string, fetcher?: typeof fetch) =>
  queryOptions({
    queryKey: roleKeys.detail(id),
    queryFn: bffQuery<RoleDetail>(`/bff/roles/${id}`, { fetcher }),
  });

export const permissionRegistryOptions = (fetcher?: typeof fetch) =>
  queryOptions({
    queryKey: permissionKeys.all,
    queryFn: bffQuery<PermissionRegistry>("/bff/permissions", { fetcher }),
  });

async function readOptions(kind: OptionKind, search: { q?: string; ids?: string }) {
  const query = bffQuery<{ items: Option[] }>(`/bff/options/${kind}`, { search });
  // A combobox drops a late answer itself; it does not abort the request.
  return (await query({ signal: new AbortController().signal })).items;
}

/** The `search` of a reference combobox. The API answers a missing hint as null. */
export const choices = (kind: OptionKind) => async (q?: string) =>
  (await readOptions(kind, { q })).map(({ id, label, hint }) => ({
    id,
    label,
    hint: hint ?? undefined,
  }));

/** The labels of the ids that a URL holds. At most 20. */
export const optionLabels = async (kind: OptionKind, ids: string[]): Promise<Option[]> =>
  ids.length === 0 ? [] : readOptions(kind, { ids: ids.join(",") });

/** The label of a choice that the URL holds by its id only: the combobox needs it after a reload. */
export const chosenLabelOptions = (kind: OptionKind, id: string | undefined) =>
  queryOptions({
    queryKey: [...optionKeys.kind(kind), "ids", id],
    queryFn: () => optionLabels(kind, id ? [id] : []),
    enabled: browser && id !== undefined,
    select: (items) => items[0]?.label ?? "Pilihan tidak tersedia",
  });
