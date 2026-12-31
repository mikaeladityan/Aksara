<script lang="ts">
  import { Button } from "@aksara/ui/ui/button";
  import { createQuery } from "@tanstack/svelte-query";
  import PasswordSheet from "#lib/features/auth/components/password-sheet.svelte";
  import RecoverySheet from "#lib/features/auth/components/recovery-sheet.svelte";
  import SessionTable from "#lib/features/auth/components/session-table.svelte";
  import { jabatanName } from "#lib/features/organization/labels.ts";
  import { sessionKeys, sessionListOptions } from "#lib/features/auth/queries.ts";
  import { useRefresh } from "#lib/query/tabs.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  const refresh = useRefresh();
  const sessions = createQuery(() => sessionListOptions());
  const refreshSessions = () => refresh(sessionKeys.all);

  let sheet = $state<"password" | "recovery">();
  const close = () => (sheet = undefined);
  // Held here: the action answers them once, and no load can give them again.
  let codes = $state.raw<string[]>();

  const facts = $derived([
    ["Nama", data.actor.name],
    ["Email", data.actor.email],
    ["Jabatan", jabatanName(data.actor.division, data.actor.position)],
  ]);
</script>

<svelte:head><title>Akun saya · Aksara Admin</title></svelte:head>

<div class="flex w-full flex-col gap-5">
  <h1 class="text-2xl font-bold tracking-tight">Akun saya</h1>

  <div class="flex flex-col gap-3 rounded-md border border-border bg-card p-4">
    <dl class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
      {#each facts as [term, value] (term)}
        <div class="min-w-0">
          <dt class="text-[10px] font-extrabold text-muted-foreground uppercase">{term}</dt>
          <dd class="text-sm font-medium break-words">{value}</dd>
        </div>
      {/each}
    </dl>
    <p class="text-xs text-muted-foreground">Data ini hanya bisa diubah oleh admin lain.</p>
  </div>

  <section aria-labelledby="security" class="flex flex-col gap-3">
    <h2 id="security" class="text-base font-bold">Keamanan</h2>
    <div class="divide-y divide-border rounded-md border border-border bg-card">
      <div class="flex flex-col items-start gap-3 p-4 sm:flex-row sm:items-center">
        <div class="flex-1">
          <p class="text-sm font-bold">Password</p>
          <p class="text-sm text-muted-foreground">
            Mengganti password mengakhiri sesi Anda di perangkat lain.
          </p>
        </div>
        <Button variant="outline" onclick={() => (sheet = "password")}>Ganti password</Button>
      </div>
      <div class="flex flex-col items-start gap-3 p-4 sm:flex-row sm:items-center">
        <div class="flex-1">
          <p class="text-sm font-bold">Kode pemulihan</p>
          <p class="text-sm text-muted-foreground">
            Kode baru membuat semua kode lama tidak berlaku.
          </p>
        </div>
        <Button variant="outline" onclick={() => (sheet = "recovery")}>Buat kode baru</Button>
      </div>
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

<PasswordSheet
  data={data.passwordForm}
  email={data.actor.email}
  open={sheet === "password"}
  onClose={close}
  onChanged={refreshSessions}
/>
<RecoverySheet
  data={data.recoveryForm}
  open={sheet === "recovery"}
  {codes}
  onCodes={(next) => (codes = next)}
  onClose={close}
  onChanged={refreshSessions}
/>
