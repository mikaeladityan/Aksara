<script lang="ts">
  import "../app.css";
  import { Toaster } from "@aksara/ui/toaster";
  import { Alert, AlertAction, AlertDescription } from "@aksara/ui/ui/alert";
  import { Button } from "@aksara/ui/ui/button";
  import { QueryClientProvider } from "@tanstack/svelte-query";
  import { updated } from "$app/state";
  import type { LayoutProps } from "./$types";

  let { data, children }: LayoutProps = $props();
</script>

<QueryClientProvider client={data.queryClient}>
  {#if updated.current}
    <!-- Never reload by itself: a form can hold a draft. -->
    <Alert variant="info" role="status">
      <AlertDescription>Versi baru tersedia.</AlertDescription>
      <AlertAction>
        <Button variant="outline" size="sm" onclick={() => location.reload()}>Muat ulang</Button>
      </AlertAction>
    </Alert>
  {/if}
  {@render children()}
  <Toaster containerAriaLabel="Pemberitahuan" />
</QueryClientProvider>
