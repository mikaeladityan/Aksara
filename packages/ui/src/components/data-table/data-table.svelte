<script lang="ts" module>
  import type { Snippet } from "svelte";

  export type DataColumn<Row> = {
    key: string;
    header: string;
    cell: Snippet<[Row]>;
    numeric?: boolean;
    sortable?: boolean;
    class?: string;
  };
  export type DataSort = { key: string; dir: "asc" | "desc" };
</script>

<script lang="ts" generics="Row extends { id: string }">
  // The API sorts, filters, and pages (FU06): the table only holds the rows it got.
  import ArrowDownIcon from "@lucide/svelte/icons/arrow-down";
  import ArrowUpDownIcon from "@lucide/svelte/icons/arrow-up-down";
  import ArrowUpIcon from "@lucide/svelte/icons/arrow-up";
  import { type ColumnDef, createTable, tableFeatures } from "@tanstack/svelte-table";
  import { Button } from "#ui/components/ui/button/index.ts";
  import { Skeleton } from "#ui/components/ui/skeleton/index.ts";
  import * as Table from "#ui/components/ui/table/index.ts";
  import { cn } from "#ui/utils.ts";

  type Props = {
    /** Undefined until the first load answers. */
    rows: Row[] | undefined;
    columns: DataColumn<Row>[];
    sort?: DataSort;
    onSort?: (key: string) => void;
    refreshing?: boolean;
    label: string;
    empty: Snippet;
    actions?: Snippet<[Row]>;
  };
  let { rows, columns, sort, onSort, refreshing = false, label, empty, actions }: Props = $props();

  const features = tableFeatures({});
  const definitions = $derived(
    columns.map(({ key, header }): ColumnDef<typeof features, Row> => ({ id: key, header })),
  );
  // Getters keep the table on the newest values; `data: rows` would keep the first ones.
  const table = createTable({
    features,
    get columns() {
      return definitions;
    },
    get data() {
      return rows ?? [];
    },
    getRowId: (row) => row.id,
  });

  const span = $derived(columns.length + (actions ? 1 : 0));
  const ARIA_SORT = { asc: "ascending", desc: "descending", none: "none" } as const;
  const ICONS = { asc: ArrowUpIcon, desc: ArrowDownIcon };
  const headers = $derived(
    columns.map((column) => {
      const dir = sort?.key === column.key ? sort.dir : undefined;
      return {
        ...column,
        ariaSort: column.sortable ? (dir ? ARIA_SORT[dir] : ARIA_SORT.none) : undefined,
        Icon: dir ? ICONS[dir] : ArrowUpDownIcon,
      };
    }),
  );
  const CELL = "border-r border-border last:border-r-0";
</script>

<div
  class={cn(
    "rounded-md border border-border bg-card transition-opacity",
    refreshing && "opacity-60",
  )}
>
  <Table.Root
    aria-label={label}
    aria-busy={refreshing || rows === undefined}
    containerProps={{ role: "region", "aria-label": label, tabindex: 0 }}
  >
    <Table.Header class="sticky top-0">
      <Table.Row>
        {#each headers as column (column.key)}
          <Table.Head
            scope="col"
            class={cn(CELL, column.numeric && "text-right", column.class)}
            aria-sort={column.ariaSort}
          >
            {#if column.sortable}
              <Button
                variant="ghost"
                size="sm"
                class={cn(
                  "h-8 px-2 text-[10px] font-bold uppercase",
                  column.numeric ? "-mr-2" : "-ml-2",
                )}
                onclick={() => onSort?.(column.key)}
              >
                {column.header}
                <column.Icon class="size-3" aria-hidden="true" />
              </Button>
            {:else}
              {column.header}
            {/if}
          </Table.Head>
        {/each}
        {#if actions}
          <Table.Head scope="col" class={CELL}><span class="sr-only">Tindakan</span></Table.Head>
        {/if}
      </Table.Row>
    </Table.Header>
    <Table.Body>
      {#if rows === undefined}
        {#each [0, 1, 2, 3, 4] as line (line)}
          <Table.Row>
            {#each { length: span }, index (index)}
              <Table.Cell class={CELL}><Skeleton class="h-4 w-full min-w-16" /></Table.Cell>
            {/each}
          </Table.Row>
        {/each}
      {:else}
        {#each table.getRowModel().rows as row (row.id)}
          <Table.Row>
            {#each columns as column, index (column.key)}
              <Table.Cell
                class={cn(
                  CELL,
                  index === 0 && "font-bold",
                  column.numeric && "text-right tabular-nums",
                  column.class,
                )}
              >
                {@render column.cell(row.original)}
              </Table.Cell>
            {/each}
            {#if actions}
              <Table.Cell class={cn(CELL, "text-right")}>
                {@render actions(row.original)}
              </Table.Cell>
            {/if}
          </Table.Row>
        {:else}
          <Table.Row>
            <Table.Cell colspan={span} class="whitespace-normal">{@render empty()}</Table.Cell>
          </Table.Row>
        {/each}
      {/if}
    </Table.Body>
  </Table.Root>
</div>
