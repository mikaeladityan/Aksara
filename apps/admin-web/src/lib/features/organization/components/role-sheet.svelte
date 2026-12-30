<script lang="ts">
  import { can, type Grants } from "@aksara/api-client";
  import { FormSheet } from "@aksara/ui/form-sheet";
  import IdCardIcon from "@lucide/svelte/icons/id-card";
  import { createQuery } from "@tanstack/svelte-query";
  import type { Snippet } from "svelte";
  import type { SuperValidated } from "sveltekit-superforms";
  import type { z } from "zod";
  import { jabatanName } from "#lib/features/organization/labels.ts";
  import type { ChartDivision, ChartRole } from "#lib/features/organization/organization.server.ts";
  import { roleOptions } from "#lib/features/organization/queries.ts";
  import { deleteRoleRefusal } from "#lib/features/organization/refusals.ts";
  import type { confirmForm } from "#lib/features/organization/schema.ts";
  import { pathOf } from "#lib/features/organization/tree.ts";
  import type { FormMessage } from "#lib/server/form.ts";
  import ConfirmDialog from "./confirm-dialog.svelte";
  import PermissionDialog from "./permission-dialog.svelte";
  import RefusableButton from "./refusable-button.svelte";
  import RoleAccess from "./role-access.svelte";
  import SheetSection from "./sheet-section.svelte";

  // The page mounts this for one Jabatan.
  type Props = {
    division: ChartDivision;
    role: ChartRole;
    divisions: ChartDivision[];
    actor: Grants & { all_permissions: boolean; role_id: string };
    confirmData: SuperValidated<z.infer<typeof confirmForm>, FormMessage>;
    /** "Akun di jabatan ini": the Accounts give it, so the organization does not import them. */
    accounts?: Snippet;
    /** `removed`: the Jabatan left the chart, so its button is gone. */
    onClose: (removed?: boolean) => void;
  };
  let { division, role, divisions, actor, confirmData, accounts, onClose }: Props = $props();

  const detail = createQuery(() => ({
    ...roleOptions(role.id),
    refetchInterval: 60_000,
  }));
  const system = $derived(role.position.is_system);
  const title = $derived(jabatanName(division.name, role.position.name));
  const refusal = $derived(
    deleteRoleRefusal(actor, role.account_count, detail.data?.permissions ?? []),
  );
  const facts = $derived([
    ["Posisi", role.position.name],
    ["Pangkat", role.position.rank === null ? "–" : String(role.position.rank)],
    ["Akun", String(role.account_count)],
    ["Lintas divisi", role.position.is_cross_division ? "Ya" : "Tidak"],
  ]);

  let editing = $state<{ copy: boolean }>();
  let deleting = $state(false);
</script>

<FormSheet
  open
  {title}
  help={pathOf(divisions, division.id).join(" / ")}
  icon={IdCardIcon}
  isDirty={() => false}
  onClose={() => onClose()}
>
  <div class="flex min-h-0 flex-1 flex-col overflow-y-auto">
    <dl class="grid grid-cols-2 gap-3 border-t border-border px-4 py-4">
      {#each facts as [label, value] (label)}
        <div>
          <dt class="text-[11px] font-bold tracking-wide text-muted-foreground uppercase">
            {label}
          </dt>
          <dd class="text-sm font-semibold [overflow-wrap:anywhere]">{value}</dd>
        </div>
      {/each}
    </dl>
    <SheetSection title="Hak akses">
      <RoleAccess
        {system}
        permissions={detail.data?.permissions}
        failed={detail.isError}
        canWrite={can(actor, "PUT /admin/roles/{id}/permissions")}
        onRetry={() => void detail.refetch()}
        onEdit={(copy) => (editing = { copy })}
      />
    </SheetSection>
    {#if accounts}
      <SheetSection title="Akun di jabatan ini">{@render accounts()}</SheetSection>
    {/if}
    {#if can(actor, "DELETE /admin/roles/{id}") && !system}
      <SheetSection title="Aksi">
        <RefusableButton variant="destructive" {refusal} onclick={() => (deleting = true)}>
          Hapus jabatan
        </RefusableButton>
      </SheetSection>
    {/if}
  </div>
</FormSheet>

<PermissionDialog
  roleId={role.id}
  {actor}
  open={editing !== undefined}
  copy={editing?.copy ?? false}
  onClose={() => (editing = undefined)}
/>
{#if deleting}
  <ConfirmDialog
    data={confirmData}
    formId="delete-role"
    action="?/deleteRole&id={role.id}"
    title="Hapus jabatan {title}?"
    consequence="Jabatan dan hak aksesnya dihapus permanen."
    verb="Hapus jabatan"
    onClose={() => (deleting = false)}
    onDone={() => {
      deleting = false;
      onClose(true);
    }}
  />
{/if}
