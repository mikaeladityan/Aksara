<script lang="ts">
  import { Alert, AlertAction, AlertDescription } from "@aksara/ui/ui/alert";
  import { Button } from "@aksara/ui/ui/button";

  let { onRetry }: { onRetry: () => void } = $props();
</script>

<Alert variant="destructive" role="alert">
  <AlertDescription>Data belum bisa dimuat.</AlertDescription>
  <AlertAction>
    <Button variant="outline" size="sm" onclick={onRetry}>Coba lagi</Button>
  </AlertAction>
</Alert>
