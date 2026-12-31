<script lang="ts">
  import { FormSheet } from "@aksara/ui/form-sheet";
  import UserCogIcon from "@lucide/svelte/icons/user-cog";
  import type { SuperValidated } from "sveltekit-superforms";
  import type { z } from "zod";
  import DraftGuard from "#lib/components/draft-guard.svelte";
  import type { MemberRow } from "#lib/features/tenants/members.server.ts";
  import type { changeRolesForm } from "#lib/features/tenants/schema.ts";
  import type { FormMessage } from "#lib/server/form.ts";
  import MemberRolesForm from "./member-roles-form.svelte";

  type Props = {
    data: SuperValidated<z.infer<typeof changeRolesForm>, FormMessage>;
    open: boolean;
    tenantId: string;
    /** The row that the sheet was opened from. It stays while the sheet closes. */
    member: MemberRow;
    latest: MemberRow | undefined;
    canHigh: boolean;
    onFetch: () => Promise<MemberRow | undefined>;
    onSaved: () => void;
    onStale: () => void;
    onGone: () => void;
    onClose: () => void;
  };
  let {
    data,
    open,
    tenantId,
    member,
    latest,
    canHigh,
    onFetch,
    onSaved,
    onStale,
    onGone,
    onClose,
  }: Props = $props();
  let form = $state<ReturnType<typeof MemberRolesForm>>();

  const isDirty = () => open && (form?.isDirty() ?? false);
</script>

<FormSheet
  {open}
  title="Ubah peran"
  help={member.name}
  icon={UserCogIcon}
  isDirty={() => form?.isDirty() ?? false}
  {onClose}
>
  {#snippet children(cancel)}
    <MemberRolesForm
      bind:this={form}
      {data}
      {tenantId}
      {member}
      {latest}
      {canHigh}
      {onFetch}
      {onSaved}
      {onStale}
      {onGone}
      onCancel={cancel}
    />
  {/snippet}
</FormSheet>
<DraftGuard {isDirty} />
