<script lang="ts">
  import { FormAlert } from "@aksara/ui/form-alert";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import * as AlertDialog from "@aksara/ui/ui/alert-dialog";
  import { fromAction } from "svelte/attachments";
  import { toast } from "svelte-sonner";
  import { enhance } from "$app/forms";
  import { actionSubmit, type ActionFailure } from "#lib/features/tenants/action-submit.ts";
  import type { SentInvitation } from "#lib/features/tenants/members.server.ts";
  import { isTenantGone } from "#lib/features/tenants/tenant-gone.ts";

  // The page mounts this when the person asks: the form keeps the Lembaga of that moment (AB12).
  type Props = {
    tenantId: string;
    invitation: SentInvitation;
    onDone: () => void;
    onGone: () => void;
    /** The invitation had ended already: the list is old. */
    onEnded: () => void;
    onCancel: () => void;
  };
  let { tenantId, invitation, onDone, onGone, onEnded, onCancel }: Props = $props();

  // svelte-ignore state_referenced_locally
  const opened = { tenantId, id: invitation.id, email: invitation.email };
  let busy = $state(false);
  let error = $state<string>();

  const withdraw = actionSubmit<{ withdrawn: boolean }>({
    start: () => {
      if (busy) return false;
      busy = true;
      error = undefined;
      return true;
    },
    onDone: () => {
      toast.success("Undangan ditarik.");
      onDone();
    },
    onFailed: (text, code) => {
      busy = false;
      error = text;
      if (isTenantGone(code)) onGone();
      else if (code === "invitation_ended") onEnded();
    },
  });
</script>

<AlertDialog.Root bind:open={() => true, (next) => next || onCancel()}>
  <AlertDialog.Content>
    <AlertDialog.Header>
      <AlertDialog.Title>Tarik undangan untuk {opened.email}?</AlertDialog.Title>
      <AlertDialog.Description>Tautan di email tidak bisa dipakai lagi.</AlertDialog.Description>
    </AlertDialog.Header>
    <FormAlert message={error} />
    <form
      method="POST"
      action="?/withdraw"
      {@attach fromAction(enhance<{ withdrawn: boolean }, ActionFailure>, () => withdraw)}
    >
      <input type="hidden" name="tenant_id" value={opened.tenantId} />
      <input type="hidden" name="id" value={opened.id} />
      <AlertDialog.Footer>
        <AlertDialog.Cancel>Batal</AlertDialog.Cancel>
        <SubmitButton variant="destructive" submitting={busy}>Tarik undangan</SubmitButton>
      </AlertDialog.Footer>
    </form>
  </AlertDialog.Content>
</AlertDialog.Root>
