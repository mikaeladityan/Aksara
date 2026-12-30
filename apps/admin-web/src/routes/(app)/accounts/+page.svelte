<script lang="ts">
  import { can } from "@aksara/api-client";
  import { SecretOnce } from "@aksara/ui/secret-once";
  import { Button } from "@aksara/ui/ui/button";
  import PlusIcon from "@lucide/svelte/icons/plus";
  import { afterNavigate, goto } from "$app/navigation";
  import { resolve } from "$app/paths";
  import { page } from "$app/state";
  import type { Created } from "#lib/features/accounts/components/account-create-form.svelte";
  import AccountCreateSheet from "#lib/features/accounts/components/account-create-sheet.svelte";
  import AccountList from "#lib/features/accounts/components/account-list.svelte";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  const canCreate = $derived(can(data.actor, "POST /admin/accounts"));

  let list = $state<ReturnType<typeof AccountList>>();
  let paged = false;
  let creating = $state(false);
  // The password dialog waits until the sheet is gone, so that they do not fight for the focus.
  let waiting: Created | undefined;
  let secret = $state<Created>();

  afterNavigate(() => {
    if (paged) list?.focusTable();
    paged = false;
  });

  function navigate(query: string, kind: "filter" | "page") {
    paged = kind === "page";
    // reason of the cast: the path is a route of this app.
    void goto(resolve(`accounts?${query}` as ""), {
      replace: kind === "filter",
      reset: false,
      state: kind === "page" && query.includes("cursor=") ? { back: true } : {},
    });
  }

  function previous() {
    paged = true;
    history.back();
  }

  function closeSecret() {
    const id = secret?.id;
    secret = undefined;
    if (id) void goto(resolve(`accounts/${id}` as ""));
  }
</script>

<svelte:head><title>Akun admin · Aksara Admin</title></svelte:head>

<div class="flex w-full flex-col gap-5">
  <div class="flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
    <div>
      <h1 class="text-2xl font-bold tracking-tight">Akun admin</h1>
      <p class="text-sm text-muted-foreground">Kelola akun tim internal dan jabatannya.</p>
    </div>
    {#if canCreate}
      <Button onclick={() => (creating = true)}>
        <PlusIcon aria-hidden="true" />
        Akun baru
      </Button>
    {/if}
  </div>

  <AccountList
    bind:this={list}
    search={data.search}
    actor={data.actor}
    back={page.state.back === true}
    onNavigate={navigate}
    onBack={previous}
    onCreate={() => (creating = true)}
  />
</div>

{#if canCreate}
  <AccountCreateSheet
    data={data.createForm}
    open={creating}
    onClose={() => (creating = false)}
    onClosed={() => {
      secret = waiting;
      waiting = undefined;
    }}
    onCreated={(created) => {
      waiting = created;
      creating = false;
    }}
  />
{/if}
<SecretOnce
  open={secret !== undefined}
  title="Password sementara untuk {secret?.name}"
  help="Password ini hanya tampil sekali. Serahkan lewat jalur lain, bukan email."
  value={secret?.password ?? ""}
  onClose={closeSecret}
/>
