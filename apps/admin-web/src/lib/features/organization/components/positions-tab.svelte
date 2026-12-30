<script lang="ts">
  import { can } from "@aksara/api-client";
  import { EmptyState } from "@aksara/ui/empty-state";
  import { Alert, AlertDescription } from "@aksara/ui/ui/alert";
  import { Button } from "@aksara/ui/ui/button";
  import { Skeleton } from "@aksara/ui/ui/skeleton";
  import { createQuery } from "@tanstack/svelte-query";
  import PositionDelete from "#lib/features/organization/components/position-delete.svelte";
  import PositionOrder from "#lib/features/organization/components/position-order.svelte";
  import PositionSheet from "#lib/features/organization/components/position-sheet.svelte";
  import type { PositionRow } from "#lib/features/organization/organization.server.ts";
  import { positionListOptions } from "#lib/features/organization/queries.ts";

  type Props = {
    actor: { permissions: readonly string[]; references: readonly string[] };
    /** Opens the sheet "Posisi baru", for the primary button of the page. */
    create: boolean;
    onCreateClosed: () => void;
  };
  let { actor, create, onCreateClosed }: Props = $props();

  // An open sheet reads again, so it sees a change of another person (FD11).
  const list = createQuery(() => ({ ...positionListOptions(), refetchInterval: 60_000 }));
  const rows = $derived(list.data?.items ?? []);
  const normal = $derived(
    rows.filter((row) => !row.is_system).toSorted((a, b) => (a.rank ?? 0) - (b.rank ?? 0)),
  );
  const system = $derived(rows.filter((row) => row.is_system));
  const writes = $derived(can(actor, "PATCH /admin/positions/{id}"));
  const creates = $derived(can(actor, "POST /admin/positions"));

  let creating = $state(false);
  let editing = $state.raw<PositionRow>();
  let removing = $state.raw<PositionRow>();
  const latest = $derived(rows.find((row) => row.id === editing?.id));

  const fetchLatest = async () => {
    const answer = await list.refetch();
    return answer.data?.items.find((row) => row.id === editing?.id);
  };

  function closeCreate() {
    creating = false;
    onCreateClosed();
  }
</script>

{#if list.isError && !list.data}
  <Alert variant="destructive" class="max-w-3xl">
    <AlertDescription class="flex flex-wrap items-center justify-between gap-2">
      <span>Data belum bisa dimuat.</span>
      <Button variant="outline" size="sm" class="text-foreground" onclick={() => list.refetch()}>
        Coba lagi
      </Button>
    </AlertDescription>
  </Alert>
{:else if !list.data}
  <div class="flex max-w-3xl flex-col gap-3" aria-busy="true">
    {#each [1, 2, 3, 4] as row (row)}<Skeleton class="h-16 w-full" />{/each}
  </div>
{:else if normal.length === 0}
  <EmptyState title="Belum ada posisi" description="Tambahkan posisi untuk menyusun pangkat.">
    {#snippet action()}
      {#if creates}<Button onclick={() => (creating = true)}>Posisi baru</Button>{/if}
    {/snippet}
  </EmptyState>
{:else}
  <PositionOrder
    {normal}
    {system}
    {writes}
    onEdit={(position) => (editing = position)}
    onDelete={(position) => (removing = position)}
  />
{/if}

<PositionSheet open={create || creating} onClose={closeCreate} />
<PositionSheet
  open={editing !== undefined}
  position={editing}
  {latest}
  gone={editing !== undefined && list.data !== undefined && latest === undefined}
  onFetch={fetchLatest}
  onClose={() => (editing = undefined)}
/>
{#if removing}
  <PositionDelete position={removing} onClose={() => (removing = undefined)} />
{/if}
