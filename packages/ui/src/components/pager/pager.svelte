<script lang="ts">
  import ChevronLeftIcon from "@lucide/svelte/icons/chevron-left";
  import ChevronRightIcon from "@lucide/svelte/icons/chevron-right";
  import { Button } from "#ui/components/ui/button/index.ts";

  type Props = {
    count: string;
    onNext?: () => void;
    onPrevious?: () => void;
    /** For a page that was opened directly: it has no page before it in the history. */
    onFirst?: () => void;
  };
  let { count, onNext, onPrevious, onFirst }: Props = $props();

  const back = $derived(onPrevious ?? onFirst);
</script>

<nav aria-label="Halaman" class="flex flex-wrap items-center justify-between gap-2">
  <p class="text-xs text-muted-foreground">{count}</p>
  <div class="flex gap-2">
    <Button variant="outline" size="sm" disabled={!back} onclick={() => back?.()}>
      <ChevronLeftIcon aria-hidden="true" />
      {!onPrevious && onFirst ? "Halaman pertama" : "Sebelumnya"}
    </Button>
    <Button variant="outline" size="sm" disabled={!onNext} onclick={() => onNext?.()}>
      Berikutnya
      <ChevronRightIcon aria-hidden="true" />
    </Button>
  </div>
</nav>
