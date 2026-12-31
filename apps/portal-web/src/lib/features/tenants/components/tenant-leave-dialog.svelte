<script lang="ts">
  import { FormAlert } from "@aksara/ui/form-alert";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import * as AlertDialog from "@aksara/ui/ui/alert-dialog";
  import { fromAction } from "svelte/attachments";
  import { toast } from "svelte-sonner";
  import { enhance } from "$app/forms";
  import { actionSubmit, type ActionFailure } from "#lib/features/tenants/action-submit.ts";
  import { isTenantGone } from "#lib/features/tenants/tenant-gone.ts";

  // The page mounts this when the person asks: the form keeps the Lembaga of that moment (AB12).
  type Props = {
    tenant: { id: string; name: string };
    onDone: () => void;
    onGone: () => void;
    onCancel: () => void;
  };
  let { tenant, onDone, onGone, onCancel }: Props = $props();

  // svelte-ignore state_referenced_locally
  const opened = { ...tenant };
  let busy = $state(false);
  let error = $state<string>();

  const leave = actionSubmit<{ left: boolean }>({
    start: () => {
      if (busy) return false;
      busy = true;
      error = undefined;
      return true;
    },
    onDone: () => {
      toast.success(`Anda keluar dari ${opened.name}.`);
      onDone();
    },
    onFailed: (text, code) => {
      busy = false;
      error = text;
      if (isTenantGone(code)) onGone();
    },
  });
</script>

<AlertDialog.Root bind:open={() => true, (next) => next || onCancel()}>
  <AlertDialog.Content>
    <AlertDialog.Header>
      <AlertDialog.Title>Keluar dari {opened.name}?</AlertDialog.Title>
      <AlertDialog.Description>
        Anda tidak bisa membuka Lembaga ini lagi sampai diundang kembali.
      </AlertDialog.Description>
    </AlertDialog.Header>
    <FormAlert message={error} />
    <form
      method="POST"
      action="?/leave"
      {@attach fromAction(enhance<{ left: boolean }, ActionFailure>, () => leave)}
    >
      <input type="hidden" name="tenant_id" value={opened.id} />
      <AlertDialog.Footer>
        <AlertDialog.Cancel>Batal</AlertDialog.Cancel>
        <SubmitButton variant="destructive" submitting={busy}>Keluar dari Lembaga</SubmitButton>
      </AlertDialog.Footer>
    </form>
  </AlertDialog.Content>
</AlertDialog.Root>
