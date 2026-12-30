<script lang="ts">
  // A confirmed delete of an unused record. Its parent mounts it for one opening.
  import { FormAlert } from "@aksara/ui/form-alert";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import * as AlertDialog from "@aksara/ui/ui/alert-dialog";
  import { fromAction } from "svelte/attachments";
  import type { SuperValidated } from "sveltekit-superforms";
  import type { z } from "zod";
  import { actionForm } from "#lib/features/organization/action-form.ts";
  import { confirmForm } from "#lib/features/organization/schema.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  type Props = {
    data: SuperValidated<z.infer<typeof confirmForm>, FormMessage>;
    formId: string;
    /** The action with the id, for example `?/deleteRole&id=...`. */
    action: string;
    title: string;
    consequence: string;
    verb: string;
    onClose: () => void;
    onDone: () => void;
  };
  let { data, formId, action, title, consequence, verb, onClose, onDone }: Props = $props();

  // svelte-ignore state_referenced_locally
  const { enhance, submitting, message } = actionForm(data, {
    id: formId,
    schema: confirmForm,
    onDone: () => onDone(),
  });
</script>

<AlertDialog.Root bind:open={() => true, (next) => next || onClose()}>
  <AlertDialog.Content>
    <AlertDialog.Header>
      <AlertDialog.Title>{title}</AlertDialog.Title>
      <AlertDialog.Description>{consequence}</AlertDialog.Description>
    </AlertDialog.Header>
    <form method="POST" {action} {@attach fromAction(enhance)} class="flex flex-col gap-4">
      <FormAlert message={$message?.type === "error" ? $message.text : undefined} />
      <AlertDialog.Footer>
        <AlertDialog.Cancel type="button">Batal</AlertDialog.Cancel>
        <SubmitButton variant="destructive" submitting={$submitting}>{verb}</SubmitButton>
      </AlertDialog.Footer>
    </form>
  </AlertDialog.Content>
</AlertDialog.Root>
