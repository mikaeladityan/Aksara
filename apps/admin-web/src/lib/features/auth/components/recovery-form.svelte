<script lang="ts">
  import { Field } from "@aksara/ui/field";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { Button } from "@aksara/ui/ui/button";
  import { Input } from "@aksara/ui/ui/input";
  import * as Sheet from "@aksara/ui/ui/sheet";
  import { fromAction } from "svelte/attachments";
  import { superForm, type SuperValidated } from "sveltekit-superforms";
  import { zod4Client } from "sveltekit-superforms/adapters";
  import type { z } from "zod";
  import { codeForm } from "#lib/features/auth/schema.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  type Props = {
    data: SuperValidated<z.infer<typeof codeForm>, FormMessage>;
    onCodes: (codes: string[]) => void;
    onCancel: () => void;
    onChanged: () => void;
  };
  let { data, onCodes, onCancel, onChanged }: Props = $props();

  // The form owns its values after the start.
  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message, tainted, isTainted } = superForm(data, {
    validators: zod4Client(codeForm),
    resetForm: false,
    invalidateAll: false,
    // The codes stay in this sheet: nothing of the answer goes into the page state.
    applyAction: false,
    onResult({ result }) {
      if (result.type === "success" && result.data?.recovery_codes) {
        onCodes(result.data.recovery_codes);
      }
    },
    onError: ({ result }) => {
      $message = { type: "error", text: result.error.message };
      onChanged();
    },
  });

  /** The sheet asks this before it closes. */
  export const isDirty = () => isTainted($tainted);
</script>

<form
  method="POST"
  action="?/recovery"
  {@attach fromAction(enhance)}
  class="flex min-h-0 flex-1 flex-col"
>
  <div class="flex flex-1 flex-col gap-4 overflow-y-auto px-4 pb-4">
    <Field label="Kode 6 digit" required requiredMark={false} errors={$errors.code}>
      {#snippet children(control)}
        <Input
          {...control}
          type="text"
          name="code"
          inputmode="numeric"
          autocomplete="one-time-code"
          bind:value={$form.code}
        />
      {/snippet}
    </Field>
    <FormAlert message={$message?.text} />
  </div>
  <Sheet.Footer class="flex-row justify-end border-t border-border">
    <Button variant="outline" onclick={onCancel}>Batal</Button>
    <SubmitButton submitting={$submitting}>Buat kode baru</SubmitButton>
  </Sheet.Footer>
</form>
