<script lang="ts">
  import { Field } from "@aksara/ui/field";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { ReferenceCombobox } from "@aksara/ui/reference-combobox";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { Button } from "@aksara/ui/ui/button";
  import { Input } from "@aksara/ui/ui/input";
  import * as Sheet from "@aksara/ui/ui/sheet";
  import { fromAction } from "svelte/attachments";
  import { toast } from "svelte-sonner";
  import { superForm, type SuperValidated } from "sveltekit-superforms";
  import { zod4Client } from "sveltekit-superforms/adapters";
  import type { z } from "zod";
  import TemporaryPasswordField from "#lib/features/accounts/components/temporary-password-field.svelte";
  import { choices } from "#lib/features/organization/queries.ts";
  import { accountKeys } from "#lib/features/accounts/queries.ts";
  import { createAccountForm } from "#lib/features/accounts/schema.ts";
  import { keepTypedPassword } from "#lib/features/accounts/temporary-password.ts";
  import { useRefresh } from "#lib/query/tabs.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  /** `password` is what the operator typed: no answer of the server holds it. */
  export type Created = { id: string; name: string; password: string };

  // The sheet mounts this component when it opens, so each opening is a new form.
  type Props = {
    data: SuperValidated<z.infer<typeof createAccountForm>, FormMessage>;
    onCreated: (created: Created) => void;
    onCancel: () => void;
  };
  let { data, onCreated, onCancel }: Props = $props();
  const refresh = useRefresh();

  let sent = { name: "", password: "" }; // not state: nothing renders it
  let id: string | undefined;

  // The form owns its values after the start.
  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message, tainted, isTainted } = superForm(data, {
    validators: zod4Client(createAccountForm),
    resetForm: false,
    invalidateAll: false,
    applyAction: false,
    onSubmit: () => {
      sent = { name: $form.name, password: $form.password };
    },
    onResult: ({ result }) => {
      if (result.type === "success") id = result.data?.id;
    },
    onUpdate: ({ form: result }) => {
      // A field refusal or a form message, for example 409 `email_taken`.
      if (!result.valid || result.message?.type === "error") {
        keepTypedPassword(result.data, sent.password);
      }
    },
    onUpdated: ({ form: result }) => {
      if (result.message?.type !== "success" || !id) return;
      toast.success(result.message.text);
      refresh(accountKeys.all);
      onCreated({ id, ...sent });
    },
    onError: ({ result }) => {
      $message = { type: "error", text: result.error.message };
      // A dead session: the read of the list then goes to the sign-in.
      refresh(accountKeys.all);
    },
  });

  /** The sheet asks this before it closes. */
  export const isDirty = () => isTainted($tainted);
</script>

<form
  method="POST"
  action="?/create"
  {@attach fromAction(enhance)}
  class="flex min-h-0 flex-1 flex-col"
>
  <div class="flex flex-1 flex-col gap-4 overflow-y-auto px-4 pb-4">
    <Field label="Nama" required errors={$errors.name}>
      {#snippet children(control)}
        <Input {...control} name="name" autocomplete="off" bind:value={$form.name} />
      {/snippet}
    </Field>
    <Field label="Email" required errors={$errors.email}>
      {#snippet children(control)}
        <Input
          {...control}
          type="text"
          name="email"
          inputmode="email"
          autocomplete="off"
          bind:value={$form.email}
        />
      {/snippet}
    </Field>
    <Field label="Jabatan" required errors={$errors.role_id}>
      {#snippet children(control)}
        <ReferenceCombobox
          {...control}
          name="role_id"
          placeholder="Pilih Jabatan"
          search={choices("role")}
          bind:value={$form.role_id}
        />
      {/snippet}
    </Field>
    <TemporaryPasswordField bind:value={$form.password} errors={$errors.password} />
    <FormAlert message={$message?.type === "error" ? $message.text : undefined} />
  </div>
  <Sheet.Footer class="flex-row justify-end border-t border-border">
    <Button variant="outline" onclick={onCancel}>Batal</Button>
    <SubmitButton variant="success" submitting={$submitting}>Tambah akun</SubmitButton>
  </Sheet.Footer>
</form>
