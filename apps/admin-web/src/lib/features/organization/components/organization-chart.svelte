<script lang="ts">
  import { EmptyState } from "@aksara/ui/empty-state";
  import { Alert, AlertDescription } from "@aksara/ui/ui/alert";
  import { Button } from "@aksara/ui/ui/button";
  import { Skeleton } from "@aksara/ui/ui/skeleton";
  import { createQuery } from "@tanstack/svelte-query";
  import { SvelteSet } from "svelte/reactivity";
  import type { ChartDivision } from "#lib/features/organization/organization.server.ts";
  import { organizationKeys } from "#lib/features/organization/queries.ts";
  import { treeRows } from "#lib/features/organization/chart.ts";
  import { buildTree, foldableIds, searchTree } from "#lib/features/organization/tree.ts";
  import ChartToolbar from "./chart-toolbar.svelte";
  import ChartTree from "./chart-tree.svelte";

  type Props = {
    divisions?: ChartDivision[];
    failed: boolean;
    canWrite: boolean;
    /** The Jabatan of the Accounts that the API finds. Without it the search stays in the chart. */
    findAccounts?: (text: string) => Promise<string[]>;
    openId?: string;
    onRetry: () => void;
    onCreate: () => void;
    onDivision: (id: string) => void;
    onRole: (id: string) => void;
  };
  let {
    divisions,
    failed,
    canWrite,
    findAccounts,
    openId,
    onRetry,
    onCreate,
    onDivision,
    onRole,
  }: Props = $props();

  // FS11: the search text stays here, never in the URL.
  let text = $state("");
  let accountText = $state<string>();
  let zoom = $state(100);
  const folded = new SvelteSet<string>();
  let area = $state<HTMLElement>();

  const found = createQuery(() => ({
    queryKey: [...organizationKeys.all, "account-search", accountText],
    queryFn: () => findAccounts!(accountText ?? ""), // reason: `enabled` needs both
    enabled: findAccounts !== undefined && accountText !== undefined,
  }));
  const tree = $derived(buildTree(treeRows(divisions ?? [])));
  const matches = $derived(searchTree(tree, text, (accountText && found.data) || []));
  const foldable = $derived(foldableIds(tree));
  const allFolded = $derived(foldable.length > 0 && foldable.every((id) => folded.has(id)));

  function foldAll() {
    const open = allFolded;
    folded.clear();
    if (!open) for (const id of foldable) folded.add(id);
  }
  const toggle = (id: string) => (folded.has(id) ? folded.delete(id) : folded.add(id));

  /** A wide chart opens on its top Divisi, not on its left edge. */
  function showTop(region: HTMLElement) {
    const top = region.querySelector("[data-node]")?.closest(".org-box");
    if (!top) return;
    const box = top.getBoundingClientRect();
    const view = region.getBoundingClientRect();
    region.scrollLeft += box.left - view.left - (view.width - box.width) / 2;
  }

  /** After a sheet closes: its button, or the chart when the record is gone. */
  export function focusNode(id?: string) {
    const node = id ? area?.querySelector<HTMLElement>(`[data-node="${id}"]`) : null;
    (node ?? area)?.focus();
  }
</script>

{#if failed && !divisions}
  <Alert variant="destructive" role="alert" class="bg-card">
    <AlertDescription class="flex flex-wrap items-center justify-between gap-2">
      <span>Bagan belum bisa dimuat.</span>
      <Button variant="outline" size="sm" class="text-foreground" onclick={onRetry}>
        Coba lagi
      </Button>
    </AlertDescription>
  </Alert>
{:else if !divisions}
  <div role="status" aria-label="Memuat bagan" class="flex flex-col gap-3">
    <Skeleton class="h-9 w-72" />
    <Skeleton class="h-64 w-full" />
  </div>
{:else if divisions.length === 0}
  <EmptyState
    title="Belum ada divisi"
    description="Tambahkan divisi puncak untuk mulai menyusun bagan."
  >
    {#snippet action()}
      {#if canWrite}<Button variant="outline" onclick={onCreate}>Divisi puncak</Button>{/if}
    {/snippet}
  </EmptyState>
{:else}
  <ChartToolbar
    bind:text
    bind:zoom
    {allFolded}
    accounts={findAccounts !== undefined}
    onAccountSearch={(next) => (accountText = next)}
    onFoldAll={foldAll}
  />
  {#if found.isError}
    <p role="alert" class="text-xs text-destructive">Pencarian akun belum bisa dimuat.</p>
  {/if}
  <div
    bind:this={area}
    {@attach (region) => {
      void zoom; // a new size moves the boxes: look for the top again
      showTop(region as HTMLElement); // reason: the attachment sits on a div
    }}
    role="region"
    aria-label="Bagan organisasi"
    tabindex="-1"
    class="overflow-auto rounded-md border border-border bg-muted/40 p-4 md:p-6"
  >
    {#if matches && matches.visible.size === 0}
      <p role="status" class="py-8 text-center text-sm text-muted-foreground">
        Tidak ada divisi, jabatan, atau akun yang cocok.
      </p>
    {:else}
      <div class="md:mx-auto md:w-max" style:zoom={zoom / 100}>
        <ChartTree
          nodes={tree}
          {folded}
          {matches}
          {openId}
          label="Divisi"
          root
          onToggle={toggle}
          {onDivision}
          {onRole}
        />
      </div>
    {/if}
  </div>
{/if}
