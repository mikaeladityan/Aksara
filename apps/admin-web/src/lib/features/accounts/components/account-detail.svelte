<script lang="ts">
  import type { Grants } from "@aksara/api-client";
  import { ObjectHeader } from "@aksara/ui/object-header";
  import { SecretOnce } from "@aksara/ui/secret-once";
  import { StatusBadge } from "@aksara/ui/status-badge";
  import { Alert, AlertDescription } from "@aksara/ui/ui/alert";
  import { Button } from "@aksara/ui/ui/button";
  import { Skeleton } from "@aksara/ui/ui/skeleton";
  import { BffError } from "@aksara/web-core/bff";
  import { createQuery } from "@tanstack/svelte-query";
  import { tick } from "svelte";
  import { resolve } from "$app/paths";
  import { access, menuActions, type ActionName } from "#lib/features/accounts/actions.ts";
  import AccountActionDialog, {
    type ActionForms,
  } from "#lib/features/accounts/components/account-action-dialog.svelte";
  import AccountActions from "#lib/features/accounts/components/account-actions.svelte";
  import AccountEditSheet from "#lib/features/accounts/components/account-edit-sheet.svelte";
  import AccountFacts from "#lib/features/accounts/components/account-facts.svelte";
  import { jabatanName } from "#lib/features/organization/labels.ts";
  import { accountState } from "#lib/features/accounts/labels.ts";
  import { accountDetailOptions } from "#lib/features/accounts/queries.ts";
  import type { editAccountForm } from "#lib/features/accounts/schema.ts";
  import type { FormMessage } from "#lib/server/form.ts";
  import type { SuperValidated } from "sveltekit-superforms";
  import type { z } from "zod";

  type Props = {
    id: string;
    actor: Grants & { id: string };
    superAdmin: boolean;
    editForm: SuperValidated<z.infer<typeof editAccountForm>, FormMessage>;
    forms: ActionForms;
  };
  let { id, actor, superAdmin, editForm, forms }: Props = $props();

  let editing = $state(false);
  // An open edit form reads the record again: see `live-updates`.
  const record = createQuery(() => ({
    ...accountDetailOptions(id),
    refetchInterval: editing ? 60_000 : (false as const),
  }));
  const account = $derived(record.data);
  const gone = $derived(record.error instanceof BffError && record.error.status === 404);
  const mode = $derived(account ? access(actor, account, superAdmin) : "read");

  // What the dialog was opened with stays, whatever the record says later.
  let dialog = $state.raw<{ action: ActionName; account: NonNullable<typeof account> }>();
  let actions = $state<ReturnType<typeof AccountActions>>();
  let secret = $state.raw<{ name: string; password: string }>();
  let waiting: typeof secret;

  async function closeDialog() {
    dialog = undefined;
    await tick();
    secret = waiting;
    waiting = undefined;
    if (!secret) actions?.focusMore();
  }

  async function closeSecret() {
    secret = undefined;
    await tick();
    actions?.focusMore();
  }

  const fetchLatest = async () => (await record.refetch()).data;

  const BLOCKED = {
    own: "Ini akun Anda sendiri. Ubah lewat Akun saya.",
    protected: "Akun Super Admin. Hanya Super Admin yang bisa mengubahnya.",
  };
</script>

{#snippet badge()}
  {#if account}<StatusBadge {...accountState(account)} />{/if}
{/snippet}
{#snippet headerActions()}
  {#if account}
    <AccountActions
      bind:this={actions}
      offered={menuActions(account)}
      onEdit={() => (editing = true)}
      onAction={(action) => account && (dialog = { action, account })}
    />
  {/if}
{/snippet}

<div class="flex w-full flex-col gap-5">
  {#if account}
    <ObjectHeader
      backHref={resolve("accounts" as "")}
      backLabel="Akun admin"
      title={account.name}
      subtitle={jabatanName(account.division.name, account.position.name)}
      {badge}
      actions={mode === "actions" ? headerActions : undefined}
    />
    {#if mode === "own" || mode === "protected"}
      <Alert variant="info" role="status">
        <AlertDescription>{BLOCKED[mode]}</AlertDescription>
      </Alert>
    {/if}
    <AccountFacts {account} />
  {:else if record.isError}
    <Alert variant="destructive" role="alert">
      <AlertDescription class="flex flex-wrap items-center justify-between gap-2">
        <span>Data akun belum bisa dimuat.</span>
        <Button
          variant="outline"
          size="sm"
          class="text-foreground"
          onclick={() => record.refetch()}
        >
          Coba lagi
        </Button>
      </AlertDescription>
    </Alert>
  {:else}
    <div role="status" aria-label="Memuat akun" class="flex flex-col gap-3">
      <Skeleton class="h-8 w-64" />
      <Skeleton class="h-32 w-full" />
    </div>
  {/if}
</div>

{#if account}
  <AccountEditSheet
    data={editForm}
    {account}
    {gone}
    open={editing}
    onFetch={fetchLatest}
    onClose={() => (editing = false)}
  />
{/if}
{#if dialog}
  <AccountActionDialog
    action={dialog.action}
    account={dialog.account}
    {forms}
    onClose={closeDialog}
    onDone={(password) => {
      if (password) waiting = { name: dialog?.account.name ?? "", password };
      void closeDialog();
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
