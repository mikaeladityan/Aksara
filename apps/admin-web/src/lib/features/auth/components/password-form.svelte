<script lang="ts">
  import { FormAlert } from "@aksara/ui/form-alert";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { Button } from "@aksara/ui/ui/button";
  import * as Sheet from "@aksara/ui/ui/sheet";
  import { fromAction } from "svelte/attachments";
  import { toast } from "svelte-sonner";
  import { superForm, type SuperValidated } from "sveltekit-superforms";
  import { zod4Client } from "sveltekit-superforms/adapters";
  import type { z } from "zod";
  import PasswordFields from "#lib/features/auth/components/password-fields.svelte";
  import { changePasswordForm } from "#lib/features/auth/schema.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  // The sheet mounts this component when it opens, so each opening is a new form.
  type Props = {
    data: SuperValidated<z.infer<typeof changePasswordForm>, FormMessage>;
    email: string;
    onDone: () => void;
    onCancel: () => void;
    onChanged: () => void;
  };
  let { data, email, onDone, onCancel, onChanged }: Props = $props();

  // The form owns its values after the start.
  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message, tainted, isTainted } = superForm(data, {
    validators: zod4Client(changePasswordForm),
    resetForm: false,
    invalidateAll: false,
    applyAction: false,
    onUpdated: ({ form: result }) => {
      if (result.message?.type !== "success") return;
      toast.success(result.message.text);
      onChanged();
      onDone();
    },
    onError: ({ result }) => {
      $message = { type: "error", text: result.error.message };
      // A dead session: the read of the list then goes to the sign-in.
      onChanged();
    },
  });

  /** The sheet asks this before it closes. */
  export const isDirty = () => isTainted($tainted);
</script>

<form
  method="POST"
  action="?/password"
  {@attach fromAction(enhance)}
  class="flex min-h-0 flex-1 flex-col"
>
  <div class="flex flex-1 flex-col gap-4 overflow-y-auto px-4 pb-4">
    <PasswordFields {form} {errors} {email} currentLabel="Password sekarang" />
    <FormAlert message={$message?.type === "error" ? $message.text : undefined} />
  </div>
  <Sheet.Footer class="flex-row justify-end border-t border-border">
    <Button variant="outline" onclick={onCancel}>Batal</Button>
    <SubmitButton variant="success" submitting={$submitting}>Simpan</SubmitButton>
  </Sheet.Footer>
</form>
