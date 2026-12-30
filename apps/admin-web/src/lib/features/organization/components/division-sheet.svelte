<script lang="ts">
  import { can, type Grants } from "@aksara/api-client";
  import { DiscardDialog } from "@aksara/ui/discard-dialog";
  import { FormSheet } from "@aksara/ui/form-sheet";
  import NetworkIcon from "@lucide/svelte/icons/network";
  import type { SuperValidated } from "sveltekit-superforms";
  import type { z } from "zod";
  import { guardDraft } from "#lib/draft-guard.svelte.ts";
  import type { ChartDivision } from "#lib/features/organization/organization.server.ts";
  import type {
    confirmForm,
    createDivisionForm,
    newPositionRoleForm,
    reasonForm,
    roleForm,
    updateDivisionForm,
  } from "#lib/features/organization/schema.ts";
  import { pathOf } from "#lib/features/organization/tree.ts";
  import type { FormMessage } from "#lib/server/form.ts";
  import ConfirmDialog from "./confirm-dialog.svelte";
  import DivisionActions from "./division-actions.svelte";
  import DivisionCreateSheet from "./division-create-sheet.svelte";
  import DivisionProfileForm from "./division-profile-form.svelte";
  import DivisionRoles from "./division-roles.svelte";
  import SheetSection from "./sheet-section.svelte";
  import StatusDialog from "./status-dialog.svelte";

  export type DivisionForms = {
    createForm: SuperValidated<z.infer<typeof createDivisionForm>, FormMessage>;
    renameForm: SuperValidated<z.infer<typeof updateDivisionForm>, FormMessage>;
    reasonForm: SuperValidated<z.infer<typeof reasonForm>, FormMessage>;
    confirmForm: SuperValidated<z.infer<typeof confirmForm>, FormMessage>;
    roleForm: SuperValidated<z.infer<typeof roleForm>, FormMessage>;
    positionRoleForm: SuperValidated<z.infer<typeof newPositionRoleForm>, FormMessage>;
  };

  // The page mounts this for one Division.
  type Props = {
    division: ChartDivision;
    divisions: ChartDivision[];
    actor: Grants;
    forms: DivisionForms;
    onFetch: () => Promise<ChartDivision | undefined>;
    /** `removed`: the Division left the chart, so its button is gone. */
    onClose: (removed?: boolean) => void;
    onRole: (id: string) => void;
  };
  let { division, divisions, actor, forms, onFetch, onClose, onRole }: Props = $props();

  const writable = $derived(can(actor, "PATCH /admin/divisions/{id}"));
  const path = $derived(pathOf(divisions, division.id).join(" / "));
  const parentName = $derived(
    division.parent_id ? pathOf(divisions, division.parent_id).join(" / ") : "Tanpa induk",
  );

  let profile = $state<ReturnType<typeof DivisionProfileForm>>();
  let adding = $state(false);
  let status = $state<"hide" | "show">();
  let deleting = $state(false);

  let below = $state<ReturnType<typeof DivisionCreateSheet>>();
  // One question for both drafts of this sheet.
  const guard = guardDraft(() => (profile?.isDirty() ?? false) || (below?.isDirty() ?? false));

  function close(removed = false) {
    guard.allow(); // the sheet has asked already
    onClose(removed);
  }
</script>

<FormSheet
  open
  title={division.name}
  help={path}
  icon={NetworkIcon}
  isDirty={() => profile?.isDirty() ?? false}
  onClose={() => close()}
>
  <div class="flex min-h-0 flex-1 flex-col overflow-y-auto">
    <SheetSection title="Profil divisi">
      {#if writable && !division.is_system}
        <DivisionProfileForm
          bind:this={profile}
          data={forms.renameForm}
          {division}
          {divisions}
          {onFetch}
        />
      {:else}
        <dl class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-sm">
          <dt class="text-muted-foreground">Nama</dt>
          <dd>{division.name}</dd>
          <dt class="text-muted-foreground">Induk</dt>
          <dd>{parentName}</dd>
        </dl>
      {/if}
    </SheetSection>
    <SheetSection title="Jabatan">
      <DivisionRoles
        {division}
        {actor}
        roleData={forms.roleForm}
        positionRoleData={forms.positionRoleForm}
        {onRole}
      />
    </SheetSection>
    {#if writable}
      <SheetSection title="Aksi">
        <DivisionActions
          {division}
          {divisions}
          onAddBelow={() => (adding = true)}
          onStatus={(kind) => (status = kind)}
          onDelete={() => (deleting = true)}
        />
      </SheetSection>
    {/if}
  </div>
</FormSheet>

<DivisionCreateSheet
  bind:this={below}
  nested
  data={forms.createForm}
  open={adding}
  parent={division}
  onClose={() => (adding = false)}
/>
{#if status}
  <StatusDialog
    kind={status}
    data={forms.reasonForm}
    {division}
    onClose={() => (status = undefined)}
    onDone={() => {
      const hidden = status === "hide";
      status = undefined;
      if (hidden) close(true);
    }}
  />
{/if}
{#if deleting}
  <ConfirmDialog
    data={forms.confirmForm}
    formId="delete-division"
    action="?/deleteDivision&id={division.id}"
    title="Hapus divisi {division.name}?"
    consequence="Divisi dihapus permanen."
    verb="Hapus"
    onClose={() => (deleting = false)}
    onDone={() => {
      deleting = false;
      close(true);
    }}
  />
{/if}
<DiscardDialog open={guard.asking} onDiscard={guard.leave} onCancel={guard.stay} />
