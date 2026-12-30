<script lang="ts">
  import { resolve } from "$app/paths";
  import { shortcuts } from "#lib/navigation.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
</script>

<svelte:head><title>Beranda · Aksara Admin</title></svelte:head>

<div class="flex w-full flex-col gap-5">
  <h1 class="text-2xl font-bold tracking-tight">Selamat datang, {data.actor.name}</h1>
  <div class="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
    {#each shortcuts(data.actor) as item (item.href)}
      <!-- reason of the cast: each href is a path of this app. -->
      <a
        href={resolve(item.href.slice(1) as "")}
        class="rounded-md border border-border bg-card p-4 outline-hidden hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring"
      >
        <p class="text-sm font-bold">{item.label}</p>
        <p class="text-sm text-muted-foreground">{item.help}</p>
      </a>
    {/each}
  </div>
</div>
