<script lang="ts">
  // The reads of the dialog. The form mounts once both are here, with its own copy of the keys.
  import { StaleBanner } from "@aksara/ui/stale-banner";
  import { Alert, AlertDescription } from "@aksara/ui/ui/alert";
  import { Button } from "@aksara/ui/ui/button";
  import { Skeleton } from "@aksara/ui/ui/skeleton";
  import { BffError } from "@aksara/web-core/bff";
  import { createQuery } from "@tanstack/svelte-query";
  import PermissionForm from "#lib/features/organization/components/permission-form.svelte";
  import PermissionHeader from "#lib/features/organization/components/permission-header.svelte";
  import { jabatanName } from "#lib/features/organization/labels.ts";
  import { permissionRegistryOptions, roleOptions } from "#lib/features/organization/queries.ts";

  type Props = {
    roleId: string;
    actor: { role_id: string; permissions: readonly string[]; references: readonly string[] };
    copy: boolean;
    onCancel: () => void;
    onDone: () => void;
  };
  let { roleId, actor, copy, onCancel, onDone }: Props = $props();

  // An open form reads the record every 60 seconds (FD11).
  const role = createQuery(() => ({ ...roleOptions(roleId), refetchInterval: 60_000 }));
  const registry = createQuery(() => permissionRegistryOptions());
  // Read both every time: a query that the template skips while it loads never tells the template.
  const loaded = $derived.by(() => {
    const record = role.data;
    const keys = registry.data;
    return record && keys ? { record, groups: keys.groups } : undefined;
  });
  const gone = $derived(role.error instanceof BffError && role.error.status === 404);
  let form = $state<ReturnType<typeof PermissionForm>>();

  export const isDirty = () => form?.isDirty() ?? false;

  const retry = () => Promise.all([role.refetch(), registry.refetch()]);
</script>

{#if loaded}
  <PermissionForm
    bind:this={form}
    role={loaded.record}
    groups={loaded.groups}
    {actor}
    {copy}
    {gone}
    onFetch={async () => (await role.refetch()).data}
    {onCancel}
    {onDone}
  />
{:else}
  <PermissionHeader
    title={role.data
      ? `Hak akses · ${jabatanName(role.data.division.name, role.data.position.name)}`
      : "Hak akses"}
  />
  <div class="flex flex-col gap-3 p-4">
    {#if gone}
      <StaleBanner gone onReload={onCancel} />
    {:else if role.isError || registry.isError}
      <Alert variant="destructive">
        <AlertDescription class="flex flex-wrap items-center justify-between gap-2">
          <span>Data belum bisa dimuat.</span>
          <Button variant="outline" size="sm" class="text-foreground" onclick={retry}>
            Coba lagi
          </Button>
        </AlertDescription>
      </Alert>
    {:else}
      {#each [1, 2, 3] as row (row)}<Skeleton class="h-24 w-full" />{/each}
    {/if}
  </div>
{/if}
