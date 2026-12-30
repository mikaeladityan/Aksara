<script lang="ts">
  import Button from "#ui/button.svelte";
  import DataTable from "#ui/data-table.svelte";
  import type { DivisionRow } from "../divisions.server.ts";
  import { DIVISION_STATUS } from "../labels.ts";

  type Props = {
    rows: DivisionRow[];
    dimmed: boolean;
    canEdit: boolean;
    onEdit: (row: DivisionRow) => void;
  };
  let { rows, dimmed, canEdit, onEdit }: Props = $props();

  const columns = [
    { key: "name", header: "Nama", value: (row: DivisionRow) => row.name },
    { key: "status", header: "Status", value: (row: DivisionRow) => DIVISION_STATUS[row.status] },
    {
      key: "position_count",
      header: "Jabatan",
      value: (row: DivisionRow) => row.position_count,
      numeric: true,
    },
  ];
</script>

{#snippet edit(row: DivisionRow)}
  <Button variant="outline" onclick={() => onEdit(row)} aria-label={`Ubah ${row.name}`}>
    Ubah
  </Button>
{/snippet}

<DataTable {rows} {columns} {dimmed} actions={canEdit ? edit : undefined} />
