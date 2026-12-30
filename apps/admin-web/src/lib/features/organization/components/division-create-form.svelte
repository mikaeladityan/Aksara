<script lang="ts">
  import { Field } from "@aksara/ui/field";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { Button } from "@aksara/ui/ui/button";
  import { Input } from "@aksara/ui/ui/input";
  import * as Sheet from "@aksara/ui/ui/sheet";
  import { fromAction } from "svelte/attachments";
  import type { SuperValidated } from "sveltekit-superforms";
  import type { z } from "zod";
  import { actionForm } from "#lib/features/organization/action-form.ts";
  import { createDivisionForm } from "#lib/features/organization/schema.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  // The sheet mounts this when it opens: each opening is a new form.
  type Props = {
    data: SuperValidated<z.infer<typeof createDivisionForm>, FormMessage>;
    parentId: string | null;
    onDone: () => void;
    onCancel: () => void;
  };
  let { data, parentId, onDone, onCancel }: Props = $props();

  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message, tainted, isTainted } = actionForm(
    { ...data, data: { name: "", parent_id: parentId } },
    { id: "create-division", schema: createDivisionForm, onDone: () => onDone() },
  );

  export const isDirty = () => isTainted($tainted);
</script>

<form
  method="POST"
  action="?/createDivision"
  {@attach fromAction(enhance)}
  class="flex min-h-0 flex-1 flex-col"
>
  <div class="flex flex-1 flex-col gap-4 overflow-y-auto px-4 pb-4">
    <Field label="Nama" required errors={$errors.name}>
      {#snippet children(control)}
        <Input {...control} name="name" autocomplete="off" bind:value={$form.name} />
      {/snippet}
    </Field>
    <FormAlert message={$message?.type === "error" ? $message.text : undefined} />
  </div>
  <Sheet.Footer class="flex-row justify-end border-t border-border">
    <Button variant="outline" onclick={onCancel}>Batal</Button>
    <SubmitButton variant="success" submitting={$submitting}>Simpan</SubmitButton>
  </Sheet.Footer>
</form>
