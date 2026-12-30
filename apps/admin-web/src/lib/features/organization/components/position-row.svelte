<script lang="ts">
  import { StatusBadge } from "@aksara/ui/status-badge";
  import { Button } from "@aksara/ui/ui/button";
  import ArrowDownIcon from "@lucide/svelte/icons/arrow-down";
  import ArrowUpIcon from "@lucide/svelte/icons/arrow-up";
  import type { PositionRow } from "#lib/features/organization/organization.server.ts";

  type Props = {
    position: PositionRow;
    /** The place in the draft, from 1. Nothing for a system Position. */
    rank?: number;
    first?: boolean;
    last?: boolean;
    /** Ids for the up and down buttons: a move gives them the focus back. */
    upId?: string;
    downId?: string;
    writes?: boolean;
    onMove?: (step: -1 | 1) => void;
    onEdit?: () => void;
    onDelete?: () => void;
  };
  let {
    position,
    rank,
    first = false,
    last = false,
    upId,
    downId,
    writes = false,
    onMove,
    onEdit,
    onDelete,
  }: Props = $props();
  const id = $props.id();
  const used = $derived(position.role_count > 0);
</script>

<li class="flex flex-wrap items-center gap-3 rounded-md border border-border p-3">
  <span
    class="flex size-7 shrink-0 items-center justify-center rounded-full bg-muted font-mono text-sm font-bold"
    aria-hidden="true"
  >
    {rank ?? "–"}
  </span>
  <div class="flex min-w-40 flex-1 flex-col gap-0.5">
    <div class="flex flex-wrap items-center gap-2">
      <span data-name class="text-sm font-bold">{position.name}</span>
      {#if position.is_cross_division}<StatusBadge label="Lintas divisi" tone="info" />{/if}
      {#if position.is_system}<StatusBadge label="Sistem" tone="warning" />{/if}
    </div>
    <p id="{id}-use" class="text-xs text-muted-foreground">
      {position.is_system
        ? "Memegang semua izin. Tidak bisa diubah atau dihapus."
        : `Dipakai ${position.role_count} Jabatan`}
    </p>
  </div>
  {#if writes && !position.is_system}
    <div class="flex flex-wrap gap-2">
      <!-- At an end the button stays in the tab order, so the focus is not lost. -->
      <Button
        id={upId}
        variant="outline"
        size="icon"
        class={first ? "opacity-50" : undefined}
        aria-label="Naikkan {position.name}"
        aria-disabled={first}
        onclick={() => !first && onMove?.(-1)}
      >
        <ArrowUpIcon aria-hidden="true" />
      </Button>
      <Button
        id={downId}
        variant="outline"
        size="icon"
        class={last ? "opacity-50" : undefined}
        aria-label="Turunkan {position.name}"
        aria-disabled={last}
        onclick={() => !last && onMove?.(1)}
      >
        <ArrowDownIcon aria-hidden="true" />
      </Button>
      <Button variant="outline" aria-label="Ubah {position.name}" onclick={onEdit}>Ubah</Button>
      <Button
        variant="outline"
        aria-label="Hapus {position.name}"
        aria-describedby="{id}-use"
        disabled={used}
        onclick={onDelete}
      >
        Hapus
      </Button>
    </div>
  {/if}
</li>
