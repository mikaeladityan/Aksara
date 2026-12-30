<script lang="ts">
  // "Akun di jabatan ini" of the sheet Jabatan.
  import { can, type Grants } from "@aksara/api-client";
  import { Field } from "@aksara/ui/field";
  import { ReferenceCombobox } from "@aksara/ui/reference-combobox";
  import { Button } from "@aksara/ui/ui/button";
  import { Skeleton } from "@aksara/ui/ui/skeleton";
  import { createQuery, useQueryClient } from "@tanstack/svelte-query";
  import type { SuperValidated } from "sveltekit-superforms";
  import type { z } from "zod";
  import { resolve } from "$app/paths";
  import type { AccountDetail } from "#lib/features/accounts/accounts.server.ts";
  import { accountDetailOptions, accountListOptions } from "#lib/features/accounts/queries.ts";
  import { accountSearch, type moveIntoForm } from "#lib/features/accounts/schema.ts";
  import type { FormMessage } from "#lib/server/form.ts";
  import MoveHereDialog from "./move-here-dialog.svelte";

  type Props = {
    roleId: string;
    roleName: string;
    /** Only a Super Admin moves an account into the system Jabatan. */
    system: boolean;
    actor: Grants & { all_permissions: boolean };
    moveData: SuperValidated<z.infer<typeof moveIntoForm>, FormMessage>;
  };
  let { roleId, roleName, system, actor, moveData }: Props = $props();
  const client = useQueryClient();
  const SHOWN = 20;

  const list = createQuery(() => ({
    ...accountListOptions({ ...accountSearch.parse({}), role_id: roleId }),
    refetchInterval: 60_000,
  }));
  const rows = $derived(list.data?.items.slice(0, SHOWN));
  const canMove = $derived(
    can(actor, "POST /admin/accounts/{id}/role") && (!system || actor.all_permissions),
  );

  let picked = $state.raw<AccountDetail>();
  let failed = $state(false);

  async function choices(q?: string) {
    const query = { ...accountSearch.parse({}), ...(q ? { q } : {}) };
    const page = await client.query(accountListOptions(query));
    return page.items
      .filter((account) => account.role_id !== roleId)
      .map((account) => ({ id: account.id, label: account.name, hint: account.email }));
  }

  /** The move sends the version that it read: the list has none. */
  async function pick(id: string | undefined) {
    if (!id) return;
    failed = false;
    try {
      picked = await client.query({ ...accountDetailOptions(id), staleTime: 0 });
    } catch {
      failed = true;
    }
  }
</script>

{#if list.isError}
  <div role="alert" class="flex flex-wrap items-center justify-between gap-2 text-sm">
    <span class="text-destructive">Data akun belum bisa dimuat.</span>
    <Button variant="outline" size="sm" onclick={() => list.refetch()}>Coba lagi</Button>
  </div>
{:else if !rows}
  <div role="status" aria-label="Memuat akun"><Skeleton class="h-12 w-full" /></div>
{:else if rows.length === 0}
  <p class="text-sm text-muted-foreground">Belum ada akun di jabatan ini.</p>
{:else}
  <ul class="flex flex-col gap-2">
    {#each rows as account (account.id)}
      <li class="flex items-center justify-between gap-2">
        <span class="min-w-0 text-sm">
          <span class="block [overflow-wrap:anywhere]">{account.name}</span>
          <span class="block text-xs break-all text-muted-foreground">{account.email}</span>
        </span>
        <!-- reason of the cast: the path is a route of this app. -->
        <Button
          variant="outline"
          size="sm"
          href={resolve(`accounts/${account.id}` as "")}
          aria-label="Detail {account.name}"
        >
          Detail
        </Button>
      </li>
    {/each}
  </ul>
  {#if list.data?.next_cursor || (list.data?.items.length ?? 0) > SHOWN}
    <Button
      variant="link"
      class="self-start px-0"
      href={resolve(`accounts?role_id=${roleId}` as "")}
    >
      Lihat semua
    </Button>
  {/if}
{/if}

{#if canMove}
  <Field label="Pindahkan akun ke sini">
    {#snippet children(control)}
      <ReferenceCombobox
        {...control}
        placeholder="Cari nama atau email"
        search={choices}
        bind:value={() => undefined, pick}
      />
    {/snippet}
  </Field>
  {#if failed}<p role="alert" class="text-xs text-destructive">Data akun belum bisa dimuat.</p>{/if}
{/if}
{#if picked}
  <MoveHereDialog
    data={moveData}
    account={picked}
    {roleId}
    {roleName}
    onClose={() => (picked = undefined)}
  />
{/if}
