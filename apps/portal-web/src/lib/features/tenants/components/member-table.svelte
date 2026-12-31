<script lang="ts">
  import { DataTable, type DataColumn } from "@aksara/ui/data-table";
  import { EmptyState } from "@aksara/ui/empty-state";
  import { Button } from "@aksara/ui/ui/button";
  import { formatDate } from "@aksara/web-core/format";
  import { roleNames } from "#lib/features/tenants/labels.ts";
  import { reachable } from "#lib/features/tenants/member-rules.ts";
  import type { MemberRow } from "#lib/features/tenants/members.server.ts";

  type Props = {
    /** Undefined until the first load answers. */
    rows: MemberRow[] | undefined;
    refreshing: boolean;
    /** A role filter is set. */
    filtered: boolean;
    /** The whole list is one person. */
    alone: boolean;
    canWrite: boolean;
    /** True for a Pemilik: the rows of a Pemilik or an Admin Lembaga take actions (BR5). */
    canHigh: boolean;
    onRoles: (row: MemberRow) => void;
    onRemove: (row: MemberRow) => void;
    onReset: () => void;
  };
  let { rows, refreshing, filtered, alone, canWrite, canHigh, onRoles, onRemove, onReset }: Props =
    $props();

  const columns: DataColumn<MemberRow>[] = [
    { key: "name", header: "Nama", cell: name },
    { key: "roles", header: "Peran", cell: roles },
    { key: "joined_at", header: "Bergabung", cell: joined, numeric: true },
  ];
</script>

{#snippet name(row: MemberRow)}
  <span class="block max-w-60 break-words whitespace-normal">{row.name}</span>
  <span
    class="block max-w-60 text-[10px] font-normal break-all whitespace-normal text-muted-foreground"
  >
    {row.email}
  </span>
  {#if row.own}
    <span class="block text-[10px] font-normal whitespace-normal text-muted-foreground">
      Ini akun Anda sendiri.
    </span>
  {/if}
{/snippet}
{#snippet roles(row: MemberRow)}
  <span class="block max-w-60 whitespace-normal">{roleNames(row.roles)}</span>
{/snippet}
{#snippet joined(row: MemberRow)}{formatDate(row.joined_at)}{/snippet}
{#snippet actions(row: MemberRow)}
  {#if canWrite && reachable(row.roles, canHigh)}
    <div class="flex justify-end gap-2">
      <Button
        variant="outline"
        size="sm"
        aria-label="Ubah peran {row.name}"
        onclick={() => onRoles(row)}
      >
        Ubah peran
      </Button>
      {#if !row.own}
        <Button
          variant="outline"
          size="sm"
          aria-label="Hapus {row.name}"
          onclick={() => onRemove(row)}
        >
          Hapus
        </Button>
      {/if}
    </div>
  {/if}
{/snippet}
{#snippet empty()}
  <EmptyState title="Tidak ada anggota yang cocok." description="Ubah atau hapus filter peran.">
    {#snippet action()}
      {#if filtered}<Button variant="outline" onclick={onReset}>Hapus filter</Button>{/if}
    {/snippet}
  </EmptyState>
{/snippet}

<div class="flex flex-col gap-2">
  <DataTable label="Anggota" {rows} {columns} {empty} {actions} {refreshing} />
  {#if alone}
    <p class="text-sm text-muted-foreground">Undang orang lain untuk membantu.</p>
  {/if}
</div>
