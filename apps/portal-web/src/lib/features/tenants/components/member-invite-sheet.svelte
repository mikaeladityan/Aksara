<script lang="ts">
  import { FormSheet } from "@aksara/ui/form-sheet";
  import UserPlusIcon from "@lucide/svelte/icons/user-plus";
  import type { SuperValidated } from "sveltekit-superforms";
  import type { z } from "zod";
  import DraftGuard from "#lib/components/draft-guard.svelte";
  import type { inviteMemberForm } from "#lib/features/tenants/schema.ts";
  import type { FormMessage } from "#lib/server/form.ts";
  import MemberInviteForm from "./member-invite-form.svelte";

  type Props = {
    data: SuperValidated<z.infer<typeof inviteMemberForm>, FormMessage>;
    open: boolean;
    tenantId: string;
    canHigh: boolean;
    onInvited: () => void;
    onGone: () => void;
    onCheck: () => void;
    onClose: () => void;
  };
  let { data, open, tenantId, canHigh, onInvited, onGone, onCheck, onClose }: Props = $props();
  let form = $state<ReturnType<typeof MemberInviteForm>>();

  const isDirty = () => open && (form?.isDirty() ?? false);
</script>

<FormSheet
  {open}
  title="Undang anggota"
  help="Undangan dikirim lewat email dan berlaku 7 hari."
  icon={UserPlusIcon}
  isDirty={() => form?.isDirty() ?? false}
  {onClose}
>
  {#snippet children(cancel)}
    <MemberInviteForm
      bind:this={form}
      {data}
      {tenantId}
      {canHigh}
      {onInvited}
      {onGone}
      {onCheck}
      onCancel={cancel}
    />
  {/snippet}
</FormSheet>
<DraftGuard {isDirty} />
