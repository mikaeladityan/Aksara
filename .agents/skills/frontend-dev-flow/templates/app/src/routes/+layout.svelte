<script lang="ts">
  import "../app.css";
  import { QueryClientProvider } from "@tanstack/svelte-query";
  import { Toaster } from "svelte-sonner";
  import { updated } from "$app/state";
  import Alert from "#ui/alert.svelte";
  import Button from "#ui/button.svelte";
  import type { LayoutProps } from "./$types";

  let { data, children }: LayoutProps = $props();
</script>

<QueryClientProvider client={data.queryClient}>
  {#if updated.current}
    <!-- Never reload by itself: a form can hold a draft. -->
    <Alert tone="info" role="status">
      Versi baru tersedia.
      {#snippet action()}<Button variant="outline" onclick={() => location.reload()}>
          Muat ulang
        </Button>{/snippet}
    </Alert>
  {/if}
  {@render children()}
  <Toaster containerAriaLabel="Pemberitahuan" />
</QueryClientProvider>
