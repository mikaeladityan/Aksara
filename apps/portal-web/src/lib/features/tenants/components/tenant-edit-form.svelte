<script lang="ts">
  import { DiscardDialog } from "@aksara/ui/discard-dialog";
  import { Field } from "@aksara/ui/field";
  import { FormAlert } from "@aksara/ui/form-alert";
  import { ReferenceCombobox } from "@aksara/ui/reference-combobox";
  import { StaleBanner } from "@aksara/ui/stale-banner";
  import { SubmitButton } from "@aksara/ui/submit-button";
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
  import { editTenantForm, KINDS } from "#lib/features/tenants/schema.ts";
  import type { TenantProfile } from "#lib/features/tenants/tenants.server.ts";
  import { isTenantGone } from "#lib/features/tenants/tenant-gone.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  // The sheet mounts this component when it opens: the form keeps the Lembaga and the version that it opened with.
  type Props = {
    data: SuperValidated<z.infer<typeof editTenantForm>, FormMessage>;
    profile: TenantProfile;
    /** Reads the profile again. */
    onFetch: () => Promise<TenantProfile | undefined>;
    onSaved: () => void;
    /** The version is old: the page reads again. */
    onStale: () => void;
    onGone: () => void;
    onCancel: () => void;
  };
  let { data, profile, onFetch, onSaved, onStale, onGone, onCancel }: Props = $props();

  const values = ({ id, name, kind, city_code, version }: TenantProfile) => ({
    tenant_id: id,
    name,
    kind,
    city_code,
    version,
  });
  // svelte-ignore state_referenced_locally
  const opened = values(profile);

  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message, tainted, isTainted, reset } = superForm(
    { ...data, data: opened },
    {
      id: `edit-tenant-${opened.tenant_id}`,
      validators: zod4Client(editTenantForm),
      dataType: "json", // `version` stays a number
      resetForm: false,
      invalidateAll: false,
      applyAction: false,
      onUpdated: ({ form: result }) => {
        const code = result.message?.code;
        if (code === "stale_version") onStale();
        else if (isTenantGone(code)) onGone();
        if (result.message?.type !== "success") return;
        toast.success(result.message.text);
        onSaved();
      },
      onError: ({ result }) => {
        $message = { type: "error", text: result.error.message };
      },
    },
  );

  const stale = $derived($message?.code === "stale_version");
  // The form keeps the version that it opened with until "Muat ulang".
  const changed = $derived(
    profile.id === opened.tenant_id && profile.version !== $form.version && !stale,
  );
  let asking = $state(false);

  /** The sheet asks this before it closes. */
  export const isDirty = () => isTainted($tainted);

  async function load() {
    asking = false;
    const latest = await onFetch();
    // Without `data`: superforms keeps a field of `data` tainted.
    if (latest) reset({ newState: values(latest) });
  }

  function reload() {
    if (isTainted($tainted)) asking = true;
    else void load();
  }
</script>

<form
  method="POST"
  action="?/edit"
  {@attach fromAction(enhance)}
  class="flex min-h-0 flex-1 flex-col"
>
  <div class="flex flex-1 flex-col gap-4 overflow-y-auto px-4 pb-4">
    {#if changed}<StaleBanner onReload={reload} />{/if}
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
          selectedLabel={$form.city_code === profile.city_code ? profile.city : undefined}
          emptyText="Tidak ada kota yang cocok."
          failedText="Daftar kota belum bisa dimuat."
          search={regionChoices}
          bind:value={$form.city_code}
        />
      {/snippet}
    </Field>
    <FormAlert
      message={$message?.type === "error" ? $message.text : undefined}
      onReload={stale ? reload : undefined}
    />
  </div>
  <Sheet.Footer class="flex-row justify-end border-t border-border">
    <Button variant="outline" onclick={onCancel}>Batal</Button>
    <SubmitButton variant="success" submitting={$submitting}>Simpan</SubmitButton>
  </Sheet.Footer>
</form>

<DiscardDialog open={asking} onDiscard={load} onCancel={() => (asking = false)} />
