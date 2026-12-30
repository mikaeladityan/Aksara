<script lang="ts">
  import InfoIcon from "@lucide/svelte/icons/info";
  import { Alert, AlertDescription } from "#ui/components/ui/alert/index.ts";
  import { Button } from "#ui/components/ui/button/index.ts";

  type Props = { gone?: boolean; onReload: () => void };
  let { gone = false, onReload }: Props = $props();
</script>

<!-- DS-M09: it takes no focus and names no person. -->
<Alert variant="info" role="status">
  <InfoIcon aria-hidden="true" />
  <AlertDescription class="flex flex-wrap items-center justify-between gap-2">
    <span>{gone ? "Data ini sudah dihapus." : "Data ini sudah berubah."}</span>
    {#if !gone}
      <Button variant="outline" size="sm" class="text-foreground" onclick={onReload}>
        Muat ulang
      </Button>
    {/if}
  </AlertDescription>
</Alert>
