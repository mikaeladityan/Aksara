<script lang="ts">
  // The filter row and the failed state of a list page.
  import { Alert, AlertDescription } from "@aksara/ui/ui/alert";
  import { Button } from "@aksara/ui/ui/button";
  import { BffError } from "@aksara/web-core/bff";
  import type { Snippet } from "svelte";

  const SEARCH_TIMEOUT = "Pencarian terlalu luas. Coba kata kunci yang lebih spesifik.";

  type Props = {
    filters: Snippet;
    filtered: boolean;
    onReset: () => void;
    /** The failure of the list, when there is nothing to show instead. */
    failure: unknown;
    failedText: string;
    /** True when a search text was part of the read. */
    searching: boolean;
    onRetry: () => void;
    children: Snippet;
  };
  let { filters, filtered, onReset, failure, failedText, searching, onRetry, children }: Props =
    $props();

  let row = $state<HTMLElement>();
  let area = $state<HTMLElement>();

  export const focusSearch = () => row?.querySelector<HTMLElement>('input[type="search"]')?.focus();
  export const tableRegion = () => area?.querySelector<HTMLElement>('[role="region"]');
  export const focusTable = () => tableRegion()?.focus();

  const text = $derived(
    searching && failure instanceof BffError && failure.status === 504
      ? SEARCH_TIMEOUT
      : failedText,
  );
</script>

<div class="flex flex-col gap-5">
  <!-- DESIGN.md, filter row: the filters at the left, the reset at the right. -->
  <div
    bind:this={row}
    class="flex flex-col gap-4 rounded-md border border-border bg-muted/50 p-4 md:flex-row md:items-center md:justify-between"
  >
    <div class="flex flex-col gap-3 md:flex-row md:flex-wrap md:items-start">
      {@render filters()}
    </div>
    {#if filtered}
      <Button variant="ghost" size="sm" class="h-9 self-start md:self-center" onclick={onReset}>
        Hapus filter
      </Button>
    {/if}
  </div>

  <div bind:this={area} class="flex flex-col gap-3">
    {#if failure}
      <!-- On the card color: the red text on the tinted canvas misses the contrast. -->
      <Alert variant="destructive" role="alert" class="bg-card">
        <AlertDescription class="flex flex-wrap items-center justify-between gap-2">
          <span>{text}</span>
          <Button variant="outline" size="sm" class="text-foreground" onclick={onRetry}>
            Coba lagi
          </Button>
        </AlertDescription>
      </Alert>
    {:else}
      {@render children()}
    {/if}
  </div>
</div>
