<script lang="ts">
  import { Field } from "@aksara/ui/field";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { ReferenceCombobox } from "@aksara/ui/reference-combobox";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import { Alert, AlertDescription } from "@aksara/ui/ui/alert";
  import { Button } from "@aksara/ui/ui/button";
  import { Input } from "@aksara/ui/ui/input";
  import * as Select from "@aksara/ui/ui/select";
  import * as Sheet from "@aksara/ui/ui/sheet";
  import { fromAction } from "svelte/attachments";
  import { toast } from "svelte-sonner";
  import { superForm, type SuperValidated } from "sveltekit-superforms";
  import { zod4Client } from "sveltekit-superforms/adapters";
  import type { z } from "zod";
  import { KIND_LABELS } from "#lib/features/tenants/labels.ts";
  import { regionChoices } from "#lib/features/tenants/queries.ts";
  import { createTenantForm, KINDS } from "#lib/features/tenants/schema.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  // The sheet mounts this component when it opens, so each opening is a new form and a new key.
  type Props = {
    data: SuperValidated<z.infer<typeof createTenantForm>, FormMessage>;
    onCreated: () => void;
    /** "Periksa Data": reads the own list again, after an answer got lost. */
    onCheck: () => void;
    onCancel: () => void;
  };
  let { data, onCreated, onCheck, onCancel }: Props = $props();

  // A lost answer is not a failure: the Lembaga can exist (DS-M07).
  const UNCERTAIN = ["timeout", "service_unavailable", "idempotency_in_progress"];
  let lost = $state(false);

  // The form owns its values after the start.
  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message, tainted, isTainted } = superForm(data, {
    validators: zod4Client(createTenantForm),
    resetForm: false,
    invalidateAll: false,
    applyAction: false,
    onSubmit: () => {
      lost = false;
    },
    onUpdated: ({ form: result }) => {
      lost = UNCERTAIN.includes(result.message?.code ?? "");
      if (result.message?.type !== "success") return;
      toast.success(result.message.text);
      onCreated();
    },
    // No answer at all.
    onError: () => {
      lost = true;
    },
  });
  // One Idempotency-Key for this instance (FS09). It is not a change of the person.
  form.update((values) => ({ ...values, key: crypto.randomUUID() }), { taint: false });

  /** The sheet asks this before it closes. */
  export const isDirty = () => isTainted($tainted);
</script>

<form
  method="POST"
  action="?/create"
  {@attach fromAction(enhance)}
  class="flex min-h-0 flex-1 flex-col"
>
  <input type="hidden" name="key" value={$form.key} />
  <div class="flex flex-1 flex-col gap-4 overflow-y-auto px-4 pb-4">
    <Field label="Nama Lembaga" required errors={$errors.name}>
      {#snippet children(control)}
        <Input {...control} name="name" autocomplete="off" bind:value={$form.name} />
      {/snippet}
    </Field>
    <Field label="Jenis" required errors={$errors.kind}>
      {#snippet children(control)}
        <Select.Root type="single" name="kind" bind:value={$form.kind}>
          <Select.Trigger {...control} class="w-full" aria-label="Jenis">
            {KIND_LABELS[$form.kind] ?? "Pilih jenis"}
          </Select.Trigger>
          <Select.Content>
            {#each KINDS as kind (kind)}
              <Select.Item value={kind} label={KIND_LABELS[kind]} />
            {/each}
          </Select.Content>
        </Select.Root>
      {/snippet}
    </Field>
    <Field label="Kota" required errors={$errors.city_code}>
      {#snippet children(control)}
        <ReferenceCombobox
          {...control}
          aria-label="Kota"
          name="city_code"
          placeholder="Pilih kota atau kabupaten"
          searchPlaceholder="Cari kota atau kabupaten"
          emptyText="Tidak ada kota yang cocok."
          failedText="Daftar kota belum bisa dimuat."
          search={regionChoices}
          bind:value={$form.city_code}
        />
      {/snippet}
    </Field>
    {#if lost}
      <Alert variant="info" role="status">
        <AlertDescription>
          <p class="font-bold">Status penyimpanan belum pasti</p>
          <p>Kirim ulang, atau periksa daftar Lembaga Anda dulu.</p>
          <Button variant="outline" size="sm" class="mt-2 flex text-foreground" onclick={onCheck}>
            Periksa Data
          </Button>
        </AlertDescription>
      </Alert>
    {:else}
      <FormAlert message={$message?.type === "error" ? $message.text : undefined} />
    {/if}
  </div>
  <Sheet.Footer class="flex-row justify-end border-t border-border">
    <Button variant="outline" onclick={onCancel}>Batal</Button>
    <SubmitButton variant="success" submitting={$submitting}>
      {lost ? "Kirim Ulang" : "Buat"}
    </SubmitButton>
  </Sheet.Footer>
</form>
