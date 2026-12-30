<script lang="ts">
  import { FormAlert } from "@aksara/ui/form-alert";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { Button } from "@aksara/ui/ui/button";
  import { fromAction } from "svelte/attachments";
  import { superForm, type SuperValidated } from "sveltekit-superforms";
  import { zod4Client } from "sveltekit-superforms/adapters";
  import type { z } from "zod";
  import PasswordFields from "#lib/features/auth/components/password-fields.svelte";
  import { actionUrl } from "#lib/features/auth/redirect.ts";
  import { passwordForm } from "#lib/features/auth/schema.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  type Props = {
    data: SuperValidated<z.infer<typeof passwordForm>, FormMessage>;
    email: string;
    target: string;
    signOutForm: string;
  };
  let { data, email, target, signOutForm }: Props = $props();
  // The form owns its values after the start.
  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message } = superForm(data, {
    validators: zod4Client(passwordForm),
    resetForm: false,
    invalidateAll: false,
  });
</script>

<form
  method="POST"
  action={actionUrl("password", target)}
  {@attach fromAction(enhance)}
  class="flex flex-col gap-4"
>
  <PasswordFields {form} {errors} {email} currentLabel="Password sementara" />
  <FormAlert message={$message?.text} />
  <div class="flex items-center justify-between gap-2">
    <Button variant="ghost" type="submit" form={signOutForm}>Keluar</Button>
    <SubmitButton submitting={$submitting}>Simpan dan lanjut</SubmitButton>
  </div>
</form>
