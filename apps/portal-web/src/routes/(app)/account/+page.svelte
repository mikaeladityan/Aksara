<script lang="ts">
  import { Button } from "@aksara/ui/ui/button";
  import { createQuery } from "@tanstack/svelte-query";
  import { resolve } from "$app/paths";
  import PasswordSheet from "#lib/features/auth/components/password-sheet.svelte";
  import SessionTable from "#lib/features/auth/components/session-table.svelte";
  import { sessionKeys, sessionListOptions } from "#lib/features/auth/queries.ts";
  import { useRefresh } from "#lib/query/tabs.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  const refresh = useRefresh();
  const sessions = createQuery(() => sessionListOptions());
  const refreshSessions = () => refresh(sessionKeys.all);

  let changing = $state(false);

  const facts = $derived([
    ["Nama", data.actor.name],
    ["Email", data.actor.email],
    ["Google", data.profile.google_linked ? "Terhubung" : "Belum terhubung"],
  ]);
</script>

<svelte:head><title>Akun saya · Aksara Portal</title></svelte:head>

<div class="flex w-full flex-col gap-5">
  <h1 class="text-2xl font-bold tracking-tight">Akun saya</h1>

  <dl class="grid gap-3 rounded-md border border-border bg-card p-4 sm:grid-cols-2 lg:grid-cols-3">
    {#each facts as [term, value] (term)}
      <div class="min-w-0">
        <dt class="text-[10px] font-extrabold text-muted-foreground uppercase">{term}</dt>
        <dd class="text-sm font-medium break-words">{value}</dd>
      </div>
    {/each}
  </dl>

  <section aria-labelledby="security" class="flex flex-col gap-3">
    <h2 id="security" class="text-base font-bold">Keamanan</h2>
    <div
      class="flex flex-col items-start gap-3 rounded-md border border-border bg-card p-4 sm:flex-row sm:items-center"
    >
      <div class="flex-1">
        <p class="text-sm font-bold">Password</p>
        <p class="text-sm text-muted-foreground">
          {data.profile.has_password
            ? "Mengganti password mengakhiri sesi Anda di perangkat lain."
            : "Akun ini belum punya password."}
        </p>
      </div>
      {#if data.profile.has_password}
        <Button variant="outline" onclick={() => (changing = true)}>Ganti password</Button>
      {:else}
        <Button variant="outline" href={resolve("forgot-password")}>
          Buat password lewat Lupa password
        </Button>
      {/if}
    </div>
  </section>

  <section aria-labelledby="sessions" class="flex flex-col gap-3">
    <h2 id="sessions" class="text-base font-bold">Sesi aktif</h2>
    <div class="rounded-md border border-border bg-card">
      <SessionTable
        rows={sessions.data?.items}
        failed={sessions.isError}
        fetching={sessions.isFetching}
        onRetry={() => void sessions.refetch()}
        onEnded={refreshSessions}
      />
    </div>
  </section>
</div>

{#if data.profile.has_password}
  <PasswordSheet
    data={data.passwordForm}
    email={data.actor.email}
    open={changing}
    onClose={() => (changing = false)}
    onChanged={refreshSessions}
  />
{/if}
