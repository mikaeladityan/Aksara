<script lang="ts">
  import { createQuery } from "@tanstack/svelte-query";
  import { fromAction } from "svelte/attachments";
  import { toast } from "svelte-sonner";
  import { type SuperValidated, superForm } from "sveltekit-superforms";
  import { zod4Client } from "sveltekit-superforms/adapters";
  import type { z } from "zod";
  import { useRefresh } from "#lib/query/tabs.ts";
  import type { FormMessage } from "#lib/server/form.ts";
  import Alert from "#ui/alert.svelte";
  import Button from "#ui/button.svelte";
  import Field from "#ui/field.svelte";
  import type { DivisionRow } from "../divisions.server.ts";
  import { divisionKeys, divisionWatchOptions } from "../queries.ts";
  import { editDivisionForm } from "../schema.ts";

  // The parent mounts this component when the sheet opens, so each opening is a new form.
  type Props = {
    row: DivisionRow;
    data: SuperValidated<z.infer<typeof editDivisionForm>, FormMessage>;
    onDone: () => void;
    onCancel: () => void;
    onDirty: (dirty: boolean) => void;
  };
  let { row, data, onDone, onCancel, onDirty }: Props = $props();

  const refresh = useRefresh();
  // The form starts from the row and then owns its values.
  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message, tainted, isTainted } = superForm(
    { ...data, data: { id: row.id, name: row.name, version: row.version } },
    {
      id: `edit-${row.id}`,
      validators: zod4Client(editDivisionForm),
      dataType: "json", // `version` stays a number
      resetForm: false,
      invalidateAll: false, // the default runs every load again; `refresh` names what changed (FD05)
      onUpdated: ({ form: result }) => {
        if (result.message?.type !== "success") return;
        toast.success(result.message.text);
        refresh(divisionKeys.all);
        onDone();
      },
    },
  );

  const latest = createQuery(() => divisionWatchOptions(row.id));
  const changed = $derived(latest.data !== undefined && latest.data.version !== $form.version);
  $effect(() => onDirty(isTainted($tainted)));

  function reload() {
    if (!latest.data) return;
    const { name, version } = latest.data;
    form.update((values) => ({ ...values, name, version }), { taint: false });
  }
</script>

<form
  method="POST"
  action="?/edit"
  {@attach fromAction(enhance)}
  class="flex flex-1 flex-col gap-4"
>
  {#if changed}
    <Alert tone="info" role="status">
      Data ini sudah berubah.
      {#snippet action()}<Button variant="outline" onclick={reload}>Muat ulang</Button>{/snippet}
    </Alert>
  {/if}
  <Field label="Nama divisi" name="name" bind:value={$form.name} errors={$errors.name} required />
  {#if $message?.type === "error"}<Alert tone="error" role="alert">{$message.text}</Alert>{/if}
  <div class="mt-auto flex justify-end gap-2">
    <Button variant="outline" onclick={onCancel}>Batal</Button>
    <Button type="submit" disabled={$submitting}>{$submitting ? "Menyimpan…" : "Simpan"}</Button>
  </div>
</form>
