<script lang="ts">
  import { can, type Grants } from "@aksara/api-client";
  import { DataTable, type DataColumn } from "@aksara/ui/data-table";
  import { EmptyState } from "@aksara/ui/empty-state";
  import { Pager } from "@aksara/ui/pager";
  import { ReferenceCombobox } from "@aksara/ui/reference-combobox";
  import { SearchInput } from "@aksara/ui/search-input";
  import { StatusBadge } from "@aksara/ui/status-badge";
  import { Button } from "@aksara/ui/ui/button";
  import * as Select from "@aksara/ui/ui/select";
  import { formatDateTime } from "@aksara/web-core/format";
  import ChevronRightIcon from "@lucide/svelte/icons/chevron-right";
  import { createQuery, keepPreviousData } from "@tanstack/svelte-query";
  import { tick } from "svelte";
  import { resolve } from "$app/paths";
  import ListFrame from "#lib/components/list-frame.svelte";
  import type { AccountRow } from "#lib/features/accounts/accounts.server.ts";
  import { accountState } from "#lib/features/accounts/labels.ts";
  import { accountQuery } from "#lib/features/accounts/list-url.ts";
  import { accountListOptions } from "#lib/features/accounts/queries.ts";
  import type { AccountSearch } from "#lib/features/accounts/schema.ts";
  import { chosenLabelOptions, choices } from "#lib/features/organization/queries.ts";

  type Props = {
    search: AccountSearch;
    actor: Grants;
    /** True when the page before this one is in the history. */
    back: boolean;
    /** A filter replaces the history entry. A page adds one. */
    onNavigate: (query: string, kind: "filter" | "page") => void;
    onBack: () => void;
    onCreate: () => void;
  };
  let { search, actor, back, onNavigate, onBack, onCreate }: Props = $props();

  // The search text is never in the URL (FS11).
  let text = $state("");
  let q = $state<string>();
  let resets = $state(0);
  let frame = $state<ReturnType<typeof ListFrame>>();

  const accounts = createQuery(() => ({
    ...accountListOptions(q ? { ...search, q } : search),
    placeholderData: keepPreviousData,
  }));
  const chosen = createQuery(() => chosenLabelOptions("role", search.role_id));

  const filtered = $derived(
    search.status !== undefined || search.role_id !== undefined || text.trim() !== "",
  );
  const rows = $derived(accounts.data?.items);
  const nextCursor = $derived(accounts.isPlaceholderData ? null : accounts.data?.next_cursor);

  const go = (patch: Partial<AccountSearch>, kind: "filter" | "page" = "filter") =>
    onNavigate(accountQuery({ ...search, cursor: undefined, ...patch }), kind);

  function searched(next: string | undefined) {
    if (next === q) return;
    q = next;
    if (search.cursor) go({});
  }

  async function reset() {
    text = "";
    q = undefined;
    resets += 1; // a new search box drops the send that waits
    if (search.status || search.role_id || search.cursor) {
      go({ status: undefined, role_id: undefined });
    }
    await tick();
    frame?.focusSearch();
  }

  const toggleName = () =>
    go({ sort: "name", dir: search.sort === "name" && search.dir === "asc" ? "desc" : "asc" });

  const STATUS = [
    ["all", "Semua status"],
    ["active", "Aktif"],
    ["suspended", "Ditangguhkan"],
  ] as const;
  const statusLabel = $derived(STATUS.find(([value]) => value === (search.status ?? "all"))?.[1]);

  /** The page asks for it after a page change. */
  export const focusTable = () => frame?.focusTable();

  const columns: DataColumn<AccountRow>[] = [
    { key: "name", header: "Nama", cell: name, sortable: true },
    { key: "position", header: "Jabatan", cell: position },
    { key: "status", header: "Status", cell: status },
    { key: "last_login", header: "Login terakhir", cell: lastLogin, numeric: true },
    { key: "sessions", header: "Sesi aktif", cell: sessions, numeric: true },
  ];
</script>

{#snippet name(row: AccountRow)}
  <!-- A long email breaks, so the last column stays in view. -->
  <span class="block max-w-60 break-words whitespace-normal">{row.name}</span>
  <span
    class="block max-w-60 text-[10px] font-normal break-all whitespace-normal text-muted-foreground"
  >
    {row.email}
  </span>
{/snippet}
{#snippet position(row: AccountRow)}
  <span class="block">{row.position.name}</span>
  <span class="block text-[10px] text-muted-foreground">{row.division.name}</span>
{/snippet}
{#snippet status(row: AccountRow)}<StatusBadge {...accountState(row)} />{/snippet}
{#snippet lastLogin(row: AccountRow)}
  {row.last_login_at ? formatDateTime(row.last_login_at) : "–"}
{/snippet}
{#snippet sessions(row: AccountRow)}{row.live_session_count}{/snippet}
{#snippet detail(row: AccountRow)}
  <!-- reason of the cast: the path is a route of this app. -->
  <Button
    variant="outline"
    size="sm"
    href={resolve(`accounts/${row.id}` as "")}
    aria-label="Detail {row.name}"
  >
    Detail
    <ChevronRightIcon aria-hidden="true" />
  </Button>
{/snippet}
{#snippet empty()}
  {#if filtered}
    <EmptyState title="Tidak ada akun yang cocok" description="Ubah pencarian atau filter.">
      {#snippet action()}<Button variant="outline" onclick={reset}>Hapus filter</Button>{/snippet}
    </EmptyState>
  {:else}
    <EmptyState title="Belum ada akun" description="Akun anggota tim muncul di sini.">
      {#snippet action()}
        {#if can(actor, "POST /admin/accounts")}
          <Button variant="outline" onclick={onCreate}>Akun baru</Button>
        {/if}
      {/snippet}
    </EmptyState>
  {/if}
{/snippet}

{#snippet filters()}
  {#key resets}
    <SearchInput
      class="md:w-72"
      label="Cari nama atau email"
      onSearch={searched}
      bind:value={text}
    />
  {/key}
  <Select.Root
    type="single"
    bind:value={
      () => search.status ?? "all",
      (value) => go({ status: value === "active" || value === "suspended" ? value : undefined })
    }
  >
    <Select.Trigger
      aria-label="Status"
      class="w-full bg-card text-xs data-[size=default]:h-9 md:w-40"
    >
      {statusLabel}
    </Select.Trigger>
    <Select.Content>
      {#each STATUS as [value, label] (value)}
        <Select.Item {value} {label}>{label}</Select.Item>
      {/each}
    </Select.Content>
  </Select.Root>
  {#if can(actor, "GET /admin/roles/options")}
    <ReferenceCombobox
      aria-label="Jabatan"
      class="h-9 bg-card text-xs md:w-48"
      placeholder="Semua jabatan"
      emptyLabel="Semua jabatan"
      search={choices("role")}
      selectedLabel={chosen.data}
      bind:value={() => search.role_id, (role_id) => go({ role_id })}
    />
  {/if}
{/snippet}

<ListFrame
  bind:this={frame}
  {filters}
  {filtered}
  onReset={reset}
  failure={accounts.isError ? accounts.error : undefined}
  failedText="Data akun belum bisa dimuat."
  searching={q !== undefined}
  onRetry={() => void accounts.refetch()}
>
  <DataTable
    label="Akun admin"
    {rows}
    {columns}
    {empty}
    actions={detail}
    sort={{ key: search.sort, dir: search.dir }}
    onSort={toggleName}
    refreshing={accounts.isPlaceholderData}
  />
  {#if rows}
    <Pager
      count="{rows.length} akun di halaman ini"
      onNext={nextCursor ? () => go({ cursor: nextCursor }, "page") : undefined}
      onPrevious={back ? onBack : undefined}
      onFirst={!back && search.cursor ? () => go({}, "page") : undefined}
    />
  {/if}
</ListFrame>
