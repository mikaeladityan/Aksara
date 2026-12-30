<script lang="ts">
  import DataTable from "./data-table.svelte";

  type Row = { id: string; name: string; sessions: number };
  type Props = {
    rows?: Row[];
    sort?: { key: string; dir: "asc" | "desc" };
    refreshing?: boolean;
    onSort?: (key: string) => void;
  };
  let { rows, sort, refreshing, onSort = () => {} }: Props = $props();
</script>

{#snippet name(row: Row)}{row.name}{/snippet}
{#snippet sessions(row: Row)}{row.sessions}{/snippet}
{#snippet empty()}<p>Belum ada akun.</p>{/snippet}
{#snippet actions(row: Row)}<a href="/accounts/{row.id}">Detail {row.name}</a>{/snippet}

<DataTable
  {rows}
  {sort}
  {refreshing}
  {onSort}
  {empty}
  {actions}
  label="Daftar akun"
  columns={[
    { key: "name", header: "Nama", cell: name, sortable: true },
    { key: "sessions", header: "Sesi aktif", cell: sessions, numeric: true },
  ]}
/>
