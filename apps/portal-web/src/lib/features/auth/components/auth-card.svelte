<script lang="ts">
  import type { Snippet } from "svelte";
  import Logo from "#lib/components/logo.svelte";

  type Props = {
    heading: string;
    /** One muted line below the heading. */
    line?: string;
    notice?: Snippet;
    children: Snippet;
    footer?: Snippet;
  };
  let { heading, line, notice, children, footer }: Props = $props();
</script>

<main class="flex min-h-screen w-full flex-col items-center justify-center p-4">
  <div class="flex w-full max-w-105 flex-col gap-6">
    <header class="flex flex-col items-center gap-1 text-center">
      <Logo class="mb-3 h-10" />
      <p class="text-[10px] font-black tracking-widest text-primary uppercase">Aksara Portal</p>
      <h1 class="text-2xl font-bold tracking-tight">{heading}</h1>
      {#if line}<p class="text-sm break-all text-muted-foreground">{line}</p>{/if}
    </header>
    {@render notice?.()}
    <div class="flex flex-col gap-5 rounded-md border border-border bg-card p-4 shadow-card md:p-6">
      {@render children()}
      {#if footer}
        <div class="flex flex-col items-center gap-2 text-sm text-muted-foreground">
          {@render footer()}
        </div>
      {/if}
    </div>
  </div>
</main>
