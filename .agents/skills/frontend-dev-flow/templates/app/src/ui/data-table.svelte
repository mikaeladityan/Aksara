<script lang="ts" generics="Row extends { id: string }">
  // Stands for the DataTable of @aksara/ui. The API sorts, filters, and pages (FU06).
  import { type ColumnDef, createTable, FlexRender, tableFeatures } from "@tanstack/svelte-table";
  import type { Snippet } from "svelte";

  const features = tableFeatures({});
  type Column = {
    key: string;
    header: string;
    value: (row: Row) => string | number;
    numeric?: boolean;
  };
  type Props = { rows: Row[]; columns: Column[]; dimmed?: boolean; actions?: Snippet<[Row]> };
  let { rows, columns, dimmed = false, actions }: Props = $props();

  const definitions = $derived(
    columns.map(({ key, header, value }): ColumnDef<typeof features, Row> => ({
      id: key,
      header,
      accessorFn: value,
    })),
  );
  const numeric = $derived(new Set(columns.filter((c) => c.numeric).map((c) => c.key)));
  // Getters keep the table on the newest values; `data: rows` would keep the first ones.
  const table = createTable({
    features,
    get columns() {
      return definitions;
    },
    get data() {
      return rows;
    },
    getRowId: (row) => row.id,
  });
</script>

<div
  class={["overflow-x-auto rounded-md border border-border bg-card", dimmed && "opacity-60"]}
  aria-busy={dimmed}
>
  <table class="w-full text-sm">
    <thead class="bg-muted text-left">
      {#each table.getHeaderGroups() as group (group.id)}
        <tr>
          {#each group.headers as header (header.id)}
            <th class={["px-3 py-2", numeric.has(header.id) && "text-right"]}>
              <FlexRender {header} />
            </th>
          {/each}
          {#if actions}<th class="px-3 py-2"><span class="sr-only">Tindakan</span></th>{/if}
        </tr>
      {/each}
    </thead>
    <tbody>
      {#each table.getRowModel().rows as row (row.id)}
        <tr class="border-t border-border">
          {#each row.getAllCells() as cell, index (cell.id)}
            <td
              class={[
                "px-3 py-2",
                index === 0 && "font-bold",
                numeric.has(cell.column.id) && "text-right tabular-nums",
              ]}
            >
              <FlexRender {cell} />
            </td>
          {/each}
          {#if actions}<td class="px-3 py-2 text-right">{@render actions(row.original)}</td>{/if}
        </tr>
      {/each}
    </tbody>
  </table>
</div>
